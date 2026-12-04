//! Gerenciamento de assinaturas de webhooks de saída, assinatura HMAC-SHA256,
//! proteção contra SSRF, entrega assíncrona com retentativa exponencial e log de entregas.

use std::{
    collections::HashSet,
    net::{IpAddr, ToSocketAddrs},
    time::Duration,
};

use async_trait::async_trait;
use chrono::Utc;
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{
    ColumnTrait, DatabaseBackend, DatabaseTransaction, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, Set, Statement, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use ureq::{
    http::Uri,
    unversioned::transport::DefaultConnector,
    Agent,
};
use uuid::Uuid;

use crate::{
    models::{domain_events, webhook_deliveries, webhook_subscriptions},
    plugins::crypto,
    services::{
        events::{self, EventSubscriber},
        media_import::{self, PublicOnlyResolver},
    },
};

pub const DEFAULT_MAX_ATTEMPTS: i32 = 5;
pub const DELIVERY_TIMEOUT: Duration = Duration::from_secs(10);
pub const BASE_BACKOFF_SECS: i64 = 30;
pub const MAX_BACKOFF_SECS: i64 = 3600;
const MAX_RESPONSE_BODY_BYTES: usize = 2048;
const LEASE_TIMEOUT_SECONDS: i64 = 120;

pub const ALLOW_PRIVATE_TARGETS_ENV: &str = "WEBHOOKS_ALLOW_PRIVATE_TARGETS";

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateWebhookInput {
    pub url: String,
    pub events: Vec<String>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateWebhookInput {
    pub url: Option<String>,
    pub events: Option<Vec<String>>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ListDeliveriesFilter {
    pub subscription_id: Option<Uuid>,
    pub status: Option<String>,
    pub event_type: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct WebhookSubscriptionView {
    pub id: Uuid,
    pub url: String,
    pub events: Vec<String>,
    pub secret_prefix: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CreatedWebhookSubscription {
    pub subscription: WebhookSubscriptionView,
    pub signing_secret: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct WebhookDeliveryView {
    pub id: Uuid,
    pub subscription_id: Uuid,
    pub event_id: Uuid,
    pub event_type: String,
    pub status: String,
    pub attempts: i32,
    pub max_attempts: i32,
    pub next_attempt_at: chrono::DateTime<chrono::FixedOffset>,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub last_error: Option<String>,
    pub delivered_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedWebhookDeliveries {
    pub items: Vec<WebhookDeliveryView>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
}

#[derive(Clone, Debug)]
pub struct HttpDeliveryOutcome {
    pub succeeded: bool,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub error: Option<String>,
}

/// Verifica se a variável de ambiente explícita libera destinos privados/loopback (desenvolvimento local).
pub fn allow_private_targets() -> bool {
    std::env::var(ALLOW_PRIVATE_TARGETS_ENV)
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false)
}

/// Calcula o atraso (em segundos) de backoff exponencial após a n-ésima tentativa falha (1-indexada).
pub fn compute_backoff_seconds(failed_attempt: i32) -> i64 {
    let shift = failed_attempt.max(1).saturating_sub(1).min(20) as u32;
    BASE_BACKOFF_SECS
        .saturating_mul(1_i64.checked_shl(shift).unwrap_or(i64::MAX))
        .min(MAX_BACKOFF_SECS)
}

/// Implementação padrão RFC 2104 de HMAC-SHA256 em hexadecimal minúsculo.
pub fn compute_hmac_sha256_hex(secret: &[u8], message: &[u8]) -> String {
    const BLOCK_SIZE: usize = 64;
    let mut key_block = [0u8; BLOCK_SIZE];
    if secret.len() > BLOCK_SIZE {
        let digest = Sha256::digest(secret);
        key_block[..digest.len()].copy_from_slice(&digest);
    } else {
        key_block[..secret.len()].copy_from_slice(secret);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(message);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let mac = outer.finalize();

    mac.iter().map(|b| format!("{b:02x}")).collect()
}

/// Assina `"{timestamp}.{body}"` com HMAC-SHA256 no formato `t={timestamp},v1={hex}`.
pub fn sign_payload(secret: &str, timestamp: i64, body: &[u8]) -> String {
    let prefix = format!("{timestamp}.");
    let mut msg = Vec::with_capacity(prefix.len() + body.len());
    msg.extend_from_slice(prefix.as_bytes());
    msg.extend_from_slice(body);
    let hex = compute_hmac_sha256_hex(secret.as_bytes(), &msg);
    format!("t={timestamp},v1={hex}")
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Verifica o cabeçalho `X-OxidStore-Signature` (`t=<ts>,v1=<hex>`) em tempo constante.
pub fn verify_signature(secret: &str, timestamp: i64, body: &[u8], signature_header: &str) -> bool {
    let mut parsed_ts: Option<i64> = None;
    let mut parsed_v1: Option<&str> = None;

    for part in signature_header.split(',') {
        let Some((k, v)) = part.trim().split_once('=') else {
            continue;
        };
        match k.trim() {
            "t" => parsed_ts = v.trim().parse::<i64>().ok(),
            "v1" => parsed_v1 = Some(v.trim()),
            _ => {}
        }
    }

    let (Some(ts), Some(provided_hex)) = (parsed_ts, parsed_v1) else {
        return false;
    };
    if ts != timestamp {
        return false;
    }

    let expected = sign_payload(secret, timestamp, body);
    let Some((_, expected_hex)) = expected.split_once(",v1=") else {
        return false;
    };
    constant_time_eq(provided_hex.as_bytes(), expected_hex.as_bytes())
}

fn generate_signing_secret() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("whsec_{hex}")
}

fn normalize_events(events: Vec<String>) -> Result<Vec<String>> {
    if events.is_empty() {
        return Err(Error::BadRequest(
            "at least one event type is required".to_string(),
        ));
    }
    let mut seen = HashSet::new();
    let mut normalized = Vec::with_capacity(events.len());
    for raw in events {
        let ev = raw.trim().to_string();
        if !events::is_valid_subscription_event(&ev) {
            return Err(Error::BadRequest(format!(
                "invalid webhook event '{ev}'. Allowed: * or {}",
                events::ALL_EVENT_TYPES.join(", ")
            )));
        }
        if seen.insert(ev.clone()) {
            normalized.push(ev);
        }
    }
    Ok(normalized)
}

/// Valida o esquema, o host e (quando `allow_private == false`) impede destinos privados/loopback,
/// inclusive após resolução DNS, reutilizando a checagem de `media_import::is_public_ip`.
pub fn validate_target_url(raw_url: &str, allow_private: bool) -> Result<String> {
    let trimmed = raw_url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(Error::BadRequest(
            "webhook url must start with http:// or https://".to_string(),
        ));
    }

    let uri: Uri = trimmed
        .parse()
        .map_err(|_| Error::BadRequest("invalid webhook url".to_string()))?;

    let authority = uri
        .authority()
        .ok_or_else(|| Error::BadRequest("webhook url must include a host".to_string()))?;

    if authority.as_str().contains('@') {
        return Err(Error::BadRequest(
            "webhook url must not include embedded credentials".to_string(),
        ));
    }

    let host = uri
        .host()
        .ok_or_else(|| Error::BadRequest("webhook url must include a host".to_string()))?;
    let host_unbracketed = host.trim_start_matches('[').trim_end_matches(']');

    let port = uri.port_u16().unwrap_or_else(|| {
        if uri.scheme_str() == Some("https") {
            443
        } else {
            80
        }
    });

    if !allow_private {
        if host_unbracketed.eq_ignore_ascii_case("localhost")
            || host_unbracketed.to_ascii_lowercase().ends_with(".localhost")
        {
            return Err(Error::BadRequest(
                "webhook url target is not a public address".to_string(),
            ));
        }

        if let Ok(ip) = host_unbracketed.parse::<IpAddr>() {
            if !media_import::is_public_ip(ip) {
                return Err(Error::BadRequest(
                    "webhook url target is not a public address".to_string(),
                ));
            }
        } else {
            let resolved: Vec<_> = (host_unbracketed, port)
                .to_socket_addrs()
                .map_err(|_| {
                    Error::BadRequest(format!(
                        "could not resolve webhook host '{host_unbracketed}'"
                    ))
                })?
                .collect();
            if resolved.is_empty()
                || !resolved
                    .iter()
                    .all(|addr| media_import::is_public_ip(addr.ip()))
            {
                return Err(Error::BadRequest(
                    "webhook url resolves to a non-public address".to_string(),
                ));
            }
        }
    }

    Ok(trimmed.to_string())
}

fn to_subscription_view(m: webhook_subscriptions::Model) -> WebhookSubscriptionView {
    let events: Vec<String> = serde_json::from_value(m.events).unwrap_or_default();
    WebhookSubscriptionView {
        id: m.id,
        url: m.url,
        events,
        secret_prefix: m.secret_prefix,
        description: m.description,
        is_active: m.is_active,
        created_at: m.created_at,
        updated_at: m.updated_at,
    }
}

fn to_delivery_view(m: webhook_deliveries::Model) -> WebhookDeliveryView {
    WebhookDeliveryView {
        id: m.id,
        subscription_id: m.subscription_id,
        event_id: m.event_id,
        event_type: m.event_type,
        status: m.status,
        attempts: m.attempts,
        max_attempts: m.max_attempts,
        next_attempt_at: m.next_attempt_at,
        response_status: m.response_status,
        response_body: m.response_body,
        last_error: m.last_error,
        delivered_at: m.delivered_at,
        created_at: m.created_at,
        updated_at: m.updated_at,
    }
}

pub async fn list_subscriptions(ctx: &AppContext) -> Result<Vec<WebhookSubscriptionView>> {
    let rows = webhook_subscriptions::Entity::find()
        .order_by_desc(webhook_subscriptions::Column::CreatedAt)
        .all(&ctx.db)
        .await?;
    Ok(rows.into_iter().map(to_subscription_view).collect())
}

pub async fn get_subscription(ctx: &AppContext, id: Uuid) -> Result<WebhookSubscriptionView> {
    let row = webhook_subscriptions::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    Ok(to_subscription_view(row))
}

pub async fn create_subscription(
    ctx: &AppContext,
    input: CreateWebhookInput,
) -> Result<CreatedWebhookSubscription> {
    let allow_private = allow_private_targets();
    let url = validate_target_url(&input.url, allow_private)?;
    let events_list = normalize_events(input.events)?;
    let events_json = serde_json::to_value(&events_list)
        .map_err(|e| Error::string(&format!("events serialize error: {e}")))?;

    let raw_secret = generate_signing_secret();
    let secret_prefix: String = raw_secret.chars().take(14).collect();
    let encrypted_secret = crypto::encrypt_secret(&raw_secret)?;
    let description = input
        .description
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty());

    let now = Utc::now().fixed_offset();
    let created = webhook_subscriptions::ActiveModel {
        id: Set(Uuid::new_v4()),
        url: Set(url),
        events: Set(events_json),
        signing_secret_encrypted: Set(encrypted_secret),
        secret_prefix: Set(secret_prefix),
        description: Set(description),
        is_active: Set(input.is_active.unwrap_or(true)),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&ctx.db)
    .await?;

    Ok(CreatedWebhookSubscription {
        subscription: to_subscription_view(created),
        signing_secret: raw_secret,
    })
}

pub async fn update_subscription(
    ctx: &AppContext,
    id: Uuid,
    input: UpdateWebhookInput,
) -> Result<WebhookSubscriptionView> {
    let existing = webhook_subscriptions::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut active: webhook_subscriptions::ActiveModel = existing.into();

    if let Some(raw_url) = input.url {
        let url = validate_target_url(&raw_url, allow_private_targets())?;
        active.url = Set(url);
    }

    if let Some(raw_events) = input.events {
        let events_list = normalize_events(raw_events)?;
        let events_json = serde_json::to_value(&events_list)
            .map_err(|e| Error::string(&format!("events serialize error: {e}")))?;
        active.events = Set(events_json);
    }

    if let Some(desc) = input.description {
        let trimmed = desc.trim().to_string();
        active.description = Set(if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        });
    }

    if let Some(is_active) = input.is_active {
        active.is_active = Set(is_active);
    }

    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;
    Ok(to_subscription_view(updated))
}

pub async fn rotate_secret(ctx: &AppContext, id: Uuid) -> Result<CreatedWebhookSubscription> {
    let existing = webhook_subscriptions::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let raw_secret = generate_signing_secret();
    let secret_prefix: String = raw_secret.chars().take(14).collect();
    let encrypted_secret = crypto::encrypt_secret(&raw_secret)?;

    let mut active: webhook_subscriptions::ActiveModel = existing.into();
    active.signing_secret_encrypted = Set(encrypted_secret);
    active.secret_prefix = Set(secret_prefix);
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;

    Ok(CreatedWebhookSubscription {
        subscription: to_subscription_view(updated),
        signing_secret: raw_secret,
    })
}

pub async fn delete_subscription(ctx: &AppContext, id: Uuid) -> Result<()> {
    let res = webhook_subscriptions::Entity::delete_by_id(id)
        .exec(&ctx.db)
        .await?;
    if res.rows_affected == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

pub async fn list_deliveries(
    ctx: &AppContext,
    filter: ListDeliveriesFilter,
) -> Result<PaginatedWebhookDeliveries> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(25).clamp(1, 100);

    let mut query = webhook_deliveries::Entity::find()
        .order_by_desc(webhook_deliveries::Column::CreatedAt);

    if let Some(sub_id) = filter.subscription_id {
        query = query.filter(webhook_deliveries::Column::SubscriptionId.eq(sub_id));
    }
    if let Some(status) = filter.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(webhook_deliveries::Column::Status.eq(status));
    }
    if let Some(ev) = filter.event_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(webhook_deliveries::Column::EventType.eq(ev));
    }

    let paginator = query.paginate(&ctx.db, per_page);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;

    Ok(PaginatedWebhookDeliveries {
        items: rows.into_iter().map(to_delivery_view).collect(),
        page,
        per_page,
        total,
    })
}

/// Assinante da fila de outbox que enfileira entregas HTTP para assinaturas de webhook ativas.
pub struct WebhookEventSubscriber;

#[async_trait]
impl EventSubscriber for WebhookEventSubscriber {
    fn kind(&self) -> &'static str {
        "outbound_webhooks"
    }

    async fn on_event(
        &self,
        txn: &DatabaseTransaction,
        event: &domain_events::Model,
    ) -> Result<u64> {
        let active_subs = webhook_subscriptions::Entity::find()
            .filter(webhook_subscriptions::Column::IsActive.eq(true))
            .all(txn)
            .await?;

        if active_subs.is_empty() {
            return Ok(0);
        }

        let envelope = events::build_envelope(event);
        let now = Utc::now().fixed_offset();
        let mut enqueued = 0u64;

        for sub in active_subs {
            let subscribed: Vec<String> = serde_json::from_value(sub.events).unwrap_or_default();
            let matches = subscribed
                .iter()
                .any(|e| e == "*" || e == &event.event_type);
            if !matches {
                continue;
            }

            webhook_deliveries::ActiveModel {
                id: Set(Uuid::new_v4()),
                subscription_id: Set(sub.id),
                event_id: Set(event.id),
                event_type: Set(event.event_type.clone()),
                payload: Set(envelope.clone()),
                status: Set("pending".to_string()),
                attempts: Set(0),
                max_attempts: Set(DEFAULT_MAX_ATTEMPTS),
                next_attempt_at: Set(now),
                locked_at: Set(None),
                response_status: Set(None),
                response_body: Set(None),
                last_error: Set(None),
                delivered_at: Set(None),
                created_at: Set(now),
                updated_at: Set(now),
            }
            .insert(txn)
            .await?;

            enqueued += 1;
        }

        Ok(enqueued)
    }
}

/// Executa uma entrega HTTP síncrona (via `ureq`) com assinatura HMAC-SHA256,
/// timeout por requisição, sem seguir redirecionamentos e proteção SSRF no resolver.
pub fn send_http_blocking(
    url: &str,
    signing_secret: &str,
    event_id: Uuid,
    delivery_id: Uuid,
    event_type: &str,
    body_bytes: &[u8],
    allow_private: bool,
    timeout: Duration,
) -> HttpDeliveryOutcome {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return HttpDeliveryOutcome {
            succeeded: false,
            response_status: None,
            response_body: None,
            error: Some("invalid webhook url scheme (expected http or https)".to_string()),
        };
    }

    let timestamp = Utc::now().timestamp();
    let signature = sign_payload(signing_secret, timestamp, body_bytes);

    let config = Agent::config_builder()
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        // Um proxy resolveria nomes externamente e burlaria a checagem de IP público.
        .proxy(None)
        .build();

    let agent = if allow_private {
        Agent::new_with_config(config)
    } else {
        Agent::with_parts(
            config,
            DefaultConnector::default(),
            PublicOnlyResolver::default(),
        )
    };

    let call_result = agent
        .post(url)
        .header("Content-Type", "application/json")
        .header("User-Agent", "OxidStore-Webhooks/1.0")
        .header("X-OxidStore-Event", event_type)
        .header("X-OxidStore-Event-Id", &event_id.to_string())
        .header("X-OxidStore-Delivery-Id", &delivery_id.to_string())
        .header("X-OxidStore-Timestamp", &timestamp.to_string())
        .header("X-OxidStore-Signature", &signature)
        .send(body_bytes);

    match call_result {
        Ok(mut response) => {
            let status_u16 = response.status().as_u16();
            let body_text = response
                .body_mut()
                .with_config()
                .limit(MAX_RESPONSE_BODY_BYTES as u64)
                .read_to_vec()
                .ok()
                .map(|b| String::from_utf8_lossy(&b).trim().to_string())
                .filter(|s| !s.is_empty());

            if (200..300).contains(&status_u16) {
                HttpDeliveryOutcome {
                    succeeded: true,
                    response_status: Some(i32::from(status_u16)),
                    response_body: body_text,
                    error: None,
                }
            } else if (300..400).contains(&status_u16) {
                HttpDeliveryOutcome {
                    succeeded: false,
                    response_status: Some(i32::from(status_u16)),
                    response_body: body_text,
                    error: Some(format!(
                        "redirects are not followed (HTTP {status_u16})"
                    )),
                }
            } else {
                HttpDeliveryOutcome {
                    succeeded: false,
                    response_status: Some(i32::from(status_u16)),
                    response_body: body_text,
                    error: Some(format!("endpoint returned HTTP {status_u16}")),
                }
            }
        }
        Err(err) => {
            let msg = if !allow_private && matches!(err, ureq::Error::HostNotFound) {
                "host not found or resolved to a non-public address (SSRF protection)".to_string()
            } else {
                format!("delivery request failed: {err}")
            };
            HttpDeliveryOutcome {
                succeeded: false,
                response_status: None,
                response_body: None,
                error: Some(msg),
            }
        }
    }
}

async fn execute_delivery_record(
    ctx: &AppContext,
    delivery: webhook_deliveries::Model,
) -> Result<webhook_deliveries::Model> {
    let sub = webhook_subscriptions::Entity::find_by_id(delivery.subscription_id)
        .one(&ctx.db)
        .await?;

    let now = Utc::now().fixed_offset();
    let Some(sub) = sub else {
        let mut active: webhook_deliveries::ActiveModel = delivery.into();
        active.status = Set("failed".to_string());
        active.locked_at = Set(None);
        active.last_error = Set(Some("webhook subscription no longer exists".to_string()));
        active.updated_at = Set(now);
        return Ok(active.update(&ctx.db).await?);
    };

    let signing_secret = match crypto::decrypt_secret(&sub.signing_secret_encrypted) {
        Ok(s) => s,
        Err(err) => {
            let mut active: webhook_deliveries::ActiveModel = delivery.into();
            active.attempts = Set(active.attempts.as_ref() + 1);
            active.status = Set("failed".to_string());
            active.locked_at = Set(None);
            active.last_error = Set(Some(format!("failed to decrypt signing secret: {err}")));
            active.updated_at = Set(now);
            return Ok(active.update(&ctx.db).await?);
        }
    };

    let mut sanitized_payload = delivery.payload.clone();
    events::sanitize_payload(&mut sanitized_payload);
    let body_bytes = serde_json::to_vec(&sanitized_payload)
        .map_err(|e| Error::string(&format!("webhook payload serialize error: {e}")))?;

    let url = sub.url.clone();
    let event_id = delivery.event_id;
    let delivery_id = delivery.id;
    let event_type = delivery.event_type.clone();
    let allow_private = allow_private_targets();

    let outcome = tokio::task::spawn_blocking(move || {
        send_http_blocking(
            &url,
            &signing_secret,
            event_id,
            delivery_id,
            &event_type,
            &body_bytes,
            allow_private,
            DELIVERY_TIMEOUT,
        )
    })
    .await
    .map_err(|e| Error::string(&format!("webhook delivery task failed: {e}")))?;

    let finished_at = Utc::now().fixed_offset();
    let next_attempts = delivery.attempts + 1;
    let max_attempts = delivery.max_attempts;

    let mut active: webhook_deliveries::ActiveModel = delivery.into();
    active.attempts = Set(next_attempts);
    active.locked_at = Set(None);
    active.response_status = Set(outcome.response_status);
    active.response_body = Set(outcome.response_body);
    active.last_error = Set(outcome.error);
    active.updated_at = Set(finished_at);

    if outcome.succeeded {
        active.status = Set("delivered".to_string());
        active.delivered_at = Set(Some(finished_at));
    } else if next_attempts >= max_attempts {
        active.status = Set("failed".to_string());
    } else {
        let delay = compute_backoff_seconds(next_attempts);
        active.status = Set("retrying".to_string());
        active.next_attempt_at = Set(finished_at + chrono::Duration::seconds(delay));
    }

    Ok(active.update(&ctx.db).await?)
}

/// Reserva e processa um lote de entregas pendentes ou com retentativa vencida,
/// usando `FOR UPDATE SKIP LOCKED` para segurança sob múltiplos workers concorrentes
/// e recuperação automática de leases vencidos após reinicializações.
pub async fn process_due_deliveries(ctx: &AppContext, batch_size: i64) -> Result<u64> {
    let txn = ctx.db.begin().await?;
    let now = Utc::now().fixed_offset();
    let stale_before = now - chrono::Duration::seconds(LEASE_TIMEOUT_SECONDS);

    let stmt = Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        r#"
        UPDATE webhook_deliveries
        SET status = 'processing',
            locked_at = $1,
            updated_at = $1
        WHERE id IN (
            SELECT id
            FROM webhook_deliveries
            WHERE (
                (status IN ('pending', 'retrying') AND next_attempt_at <= $1)
                OR (status = 'processing' AND locked_at <= $2)
            )
            ORDER BY next_attempt_at ASC, created_at ASC
            LIMIT $3
            FOR UPDATE SKIP LOCKED
        )
        RETURNING
            id, subscription_id, event_id, event_type, payload, status,
            attempts, max_attempts, next_attempt_at, locked_at,
            response_status, response_body, last_error, delivered_at,
            created_at, updated_at
        "#,
        vec![now.into(), stale_before.into(), batch_size.max(1).into()],
    );

    let claimed = webhook_deliveries::Entity::find()
        .from_raw_sql(stmt)
        .all(&txn)
        .await?;

    // Confirma o lease imediatamente para não segurar locks de banco durante I/O HTTP.
    txn.commit().await?;

    let count = claimed.len() as u64;
    for delivery in claimed {
        if let Err(err) = execute_delivery_record(ctx, delivery).await {
            tracing::error!(error = %err, "failed to update webhook delivery result");
        }
    }

    Ok(count)
}

/// Envia um evento sintético `webhook.test` para validar conectividade e assinatura da assinatura.
pub async fn send_test_event(
    ctx: &AppContext,
    subscription_id: Uuid,
) -> Result<WebhookDeliveryView> {
    let sub = webhook_subscriptions::Entity::find_by_id(subscription_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let now = Utc::now().fixed_offset();
    let event_id = Uuid::new_v4();
    let envelope = json!({
        "id": event_id,
        "type": "webhook.test",
        "entity_type": "webhook_subscription",
        "entity_id": sub.id,
        "created_at": now.to_rfc3339(),
        "data": {
            "message": "Test event from OxidStore",
            "subscription_id": sub.id,
            "sent_at": now.to_rfc3339(),
        }
    });

    let delivery = webhook_deliveries::ActiveModel {
        id: Set(Uuid::new_v4()),
        subscription_id: Set(sub.id),
        event_id: Set(event_id),
        event_type: Set("webhook.test".to_string()),
        payload: Set(envelope),
        status: Set("processing".to_string()),
        attempts: Set(0),
        max_attempts: Set(1),
        next_attempt_at: Set(now),
        locked_at: Set(Some(now)),
        response_status: Set(None),
        response_body: Set(None),
        last_error: Set(None),
        delivered_at: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&ctx.db)
    .await?;

    let result = execute_delivery_record(ctx, delivery).await?;
    Ok(to_delivery_view(result))
}

/// Cria uma nova entrega manual para o mesmo evento e assinatura de um registro do log e tenta entregá-la imediatamente.
pub async fn redeliver(ctx: &AppContext, delivery_id: Uuid) -> Result<WebhookDeliveryView> {
    let original = webhook_deliveries::Entity::find_by_id(delivery_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    webhook_subscriptions::Entity::find_by_id(original.subscription_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let now = Utc::now().fixed_offset();
    let delivery = webhook_deliveries::ActiveModel {
        id: Set(Uuid::new_v4()),
        subscription_id: Set(original.subscription_id),
        event_id: Set(original.event_id),
        event_type: Set(original.event_type),
        payload: Set(original.payload),
        status: Set("processing".to_string()),
        attempts: Set(0),
        max_attempts: Set(DEFAULT_MAX_ATTEMPTS),
        next_attempt_at: Set(now),
        locked_at: Set(Some(now)),
        response_status: Set(None),
        response_body: Set(None),
        last_error: Set(None),
        delivered_at: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&ctx.db)
    .await?;

    let result = execute_delivery_record(ctx, delivery).await?;
    Ok(to_delivery_view(result))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use axum::{
        body::Bytes,
        http::{HeaderMap, StatusCode},
        routing::post,
        Router,
    };
    use tokio::net::TcpListener;

    use super::*;

    #[test]
    fn hmac_sha256_matches_rfc4231_test_vectors() {
        // RFC 4231 Test Case 2: Key = "Jefe", Data = "what do ya want for nothing?"
        assert_eq!(
            compute_hmac_sha256_hex(b"Jefe", b"what do ya want for nothing?"),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );

        // RFC 4231 Test Case 6: Key > block size (131 bytes of 0xaa)
        let long_key = vec![0xaa_u8; 131];
        assert_eq!(
            compute_hmac_sha256_hex(
                &long_key,
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            ),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn sign_and_verify_payload_checks_timestamp_body_and_secret() {
        let secret = "whsec_test_secret_1234567890";
        let ts = 1_764_788_000_i64;
        let body = br#"{"id":"evt-1","type":"order.created"}"#;

        let header = sign_payload(secret, ts, body);
        assert!(header.starts_with("t=1764788000,v1="));
        assert!(verify_signature(secret, ts, body, &header));
        assert!(!verify_signature("whsec_wrong", ts, body, &header));
        assert!(!verify_signature(secret, ts + 1, body, &header));
        assert!(!verify_signature(secret, ts, br#"{"id":"evt-2"}"#, &header));
        assert!(!verify_signature(secret, ts, body, "invalid-header"));
    }

    #[test]
    fn exponential_backoff_schedule_doubles_and_caps() {
        assert_eq!(compute_backoff_seconds(1), 30);
        assert_eq!(compute_backoff_seconds(2), 60);
        assert_eq!(compute_backoff_seconds(3), 120);
        assert_eq!(compute_backoff_seconds(4), 240);
        assert_eq!(compute_backoff_seconds(5), 480);
        assert_eq!(compute_backoff_seconds(8), 3600);
        assert_eq!(compute_backoff_seconds(20), 3600);
    }

    #[test]
    fn ssrf_refuses_private_loopback_link_local_and_invalid_schemes() {
        for blocked in [
            "http://127.0.0.1:8080/hook",
            "http://[::1]:8080/hook",
            "http://localhost:8080/hook",
            "http://10.0.0.1/hook",
            "http://172.16.0.5/hook",
            "http://192.168.1.10/hook",
            "http://169.254.169.254/latest/meta-data/",
            "ftp://example.com/hook",
            "file:///etc/passwd",
            "https://user:pass@example.com/hook",
        ] {
            assert!(
                validate_target_url(blocked, false).is_err(),
                "{blocked} must be rejected when allow_private is false"
            );
        }

        // Quando explicitamente liberado para dev local, loopback HTTP passa na validação.
        assert!(validate_target_url("http://127.0.0.1:8080/hook", true).is_ok());

        // Proteção também ativa no momento da entrega HTTP.
        let outcome = send_http_blocking(
            "http://127.0.0.1:1/hook",
            "whsec_test",
            Uuid::new_v4(),
            Uuid::new_v4(),
            "order.created",
            b"{}",
            false,
            Duration::from_secs(2),
        );
        assert!(!outcome.succeeded);
        assert!(outcome.response_status.is_none());
        assert!(outcome.error.is_some());
    }

    #[tokio::test]
    async fn delivers_signed_request_to_local_server_and_refuses_redirects() {
        #[derive(Clone, Debug)]
        struct Captured {
            event: Option<String>,
            event_id: Option<String>,
            delivery_id: Option<String>,
            timestamp: Option<String>,
            signature: Option<String>,
            body: Vec<u8>,
        }

        let captured: Arc<Mutex<Option<Captured>>> = Arc::new(Mutex::new(None));
        let captured_ok = captured.clone();

        let app = Router::new()
            .route(
                "/hook",
                post(move |headers: HeaderMap, body: Bytes| {
                    let slot = captured_ok.clone();
                    async move {
                        let get_h = |name: &str| {
                            headers
                                .get(name)
                                .and_then(|v| v.to_str().ok())
                                .map(ToString::to_string)
                        };
                        *slot.lock().unwrap() = Some(Captured {
                            event: get_h("x-oxidstore-event"),
                            event_id: get_h("x-oxidstore-event-id"),
                            delivery_id: get_h("x-oxidstore-delivery-id"),
                            timestamp: get_h("x-oxidstore-timestamp"),
                            signature: get_h("x-oxidstore-signature"),
                            body: body.to_vec(),
                        });
                        (StatusCode::OK, "received")
                    }
                }),
            )
            .route(
                "/redirect",
                post(|| async {
                    (
                        StatusCode::FOUND,
                        [(axum::http::header::LOCATION, "/hook")],
                        "redirecting",
                    )
                }),
            );

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let secret = "whsec_local_integration_test_key";
        let event_id = Uuid::new_v4();
        let delivery_id = Uuid::new_v4();
        let body = serde_json::to_vec(&json!({
            "id": event_id,
            "type": "order.created",
            "data": { "order_number": "OX-20261203-ABC123", "total_cents": 19900 }
        }))
        .unwrap();

        // 1. Entrega bloqueada quando allow_private = false (SSRF)
        let blocked_url = format!("http://{addr}/hook");
        let blocked_body = body.clone();
        let blocked = tokio::task::spawn_blocking(move || {
            send_http_blocking(
                &blocked_url,
                secret,
                event_id,
                delivery_id,
                "order.created",
                &blocked_body,
                false,
                Duration::from_secs(3),
            )
        })
        .await
        .unwrap();
        assert!(!blocked.succeeded);
        assert!(captured.lock().unwrap().is_none());

        // 2. Entrega bem-sucedida quando allow_private = true
        let ok_url = format!("http://{addr}/hook");
        let ok_body = body.clone();
        let outcome = tokio::task::spawn_blocking(move || {
            send_http_blocking(
                &ok_url,
                secret,
                event_id,
                delivery_id,
                "order.created",
                &ok_body,
                true,
                Duration::from_secs(3),
            )
        })
        .await
        .unwrap();

        assert!(outcome.succeeded, "expected success, got: {:?}", outcome);
        assert_eq!(outcome.response_status, Some(200));
        assert_eq!(outcome.response_body.as_deref(), Some("received"));

        let req = captured.lock().unwrap().clone().expect("request captured");
        assert_eq!(req.event.as_deref(), Some("order.created"));
        assert_eq!(req.event_id.as_deref(), Some(event_id.to_string().as_str()));
        assert_eq!(
            req.delivery_id.as_deref(),
            Some(delivery_id.to_string().as_str())
        );
        let ts: i64 = req.timestamp.expect("timestamp header").parse().unwrap();
        let sig = req.signature.expect("signature header");
        assert!(verify_signature(secret, ts, &req.body, &sig));
        assert_eq!(req.body, body);

        // 3. Redirecionamento 302 não deve ser seguido
        *captured.lock().unwrap() = None;
        let redirect_url = format!("http://{addr}/redirect");
        let redirect_body = body.clone();
        let redirect_outcome = tokio::task::spawn_blocking(move || {
            send_http_blocking(
                &redirect_url,
                secret,
                event_id,
                delivery_id,
                "order.created",
                &redirect_body,
                true,
                Duration::from_secs(3),
            )
        })
        .await
        .unwrap();
        assert!(!redirect_outcome.succeeded);
        assert_eq!(redirect_outcome.response_status, Some(302));
        assert!(captured.lock().unwrap().is_none());

        server.abort();
    }
}
