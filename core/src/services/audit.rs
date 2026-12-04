//! Registro imutável de auditoria (writes de admin/MCP, mudanças de estoque, pedidos, plugins e tema).

use std::collections::{BTreeSet, HashSet};

use axum::http::HeaderMap;
use chrono::{DateTime, FixedOffset, NaiveDate, TimeZone, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Expr, Func},
    ColumnTrait, Condition, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::{
    models::{audit_logs, users},
    plugins::manifest::PluginManifest,
    services::api_tokens::ApiTokenView,
};

pub const REDACTED: &str = "[REDACTED]";

/// Identifica quem executou uma ação auditada.
#[derive(Clone, Debug)]
pub struct AuditActor {
    pub actor_type: String,
    pub actor_id: Option<String>,
    pub actor_label: String,
    pub ip: Option<String>,
}

impl AuditActor {
    pub fn admin(user: &users::Model, ip: Option<String>) -> Self {
        Self {
            actor_type: "admin_user".to_string(),
            actor_id: Some(user.id.to_string()),
            actor_label: format!("{} <{}>", user.name, user.email),
            ip,
        }
    }

    pub fn api_token(token: &ApiTokenView, ip: Option<String>) -> Self {
        Self {
            actor_type: "api_token".to_string(),
            actor_id: Some(token.id.to_string()),
            actor_label: format!("{} ({})", token.name, token.token_prefix),
            ip,
        }
    }

    pub fn customer(user: &users::Model, ip: Option<String>) -> Self {
        Self {
            actor_type: "customer".to_string(),
            actor_id: Some(user.id.to_string()),
            actor_label: format!("{} <{}>", user.name, user.email),
            ip,
        }
    }

    pub fn guest_customer(email: Option<&str>, ip: Option<String>) -> Self {
        Self {
            actor_type: "customer".to_string(),
            actor_id: None,
            actor_label: email
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("guest")
                .to_string(),
            ip,
        }
    }

    pub fn system(label: &str) -> Self {
        Self {
            actor_type: "system".to_string(),
            actor_id: None,
            actor_label: label.to_string(),
            ip: None,
        }
    }

    pub fn plugin(slug: &str) -> Self {
        Self {
            actor_type: "plugin".to_string(),
            actor_id: Some(slug.to_string()),
            actor_label: slug.to_string(),
            ip: None,
        }
    }
}

/// Extrai o IP de origem a partir de headers de proxy (`X-Forwarded-For` / `X-Real-IP`).
pub fn extract_ip(headers: &HeaderMap) -> Option<String> {
    let forwarded = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|raw| raw.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let real_ip = headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    forwarded
        .or(real_ip)
        .map(|s| s.chars().take(64).collect::<String>())
}

fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    if matches!(lower.as_str(), "token_prefix" | "token_version") {
        return false;
    }
    const PATTERNS: [&str; 10] = [
        "password",
        "secret",
        "token",
        "api_key",
        "apikey",
        "private_key",
        "access_key",
        "credential",
        "authorization",
        "config_encrypted",
    ];
    PATTERNS.iter().any(|p| lower.contains(p))
}

fn redact_value(v: Value) -> Value {
    match v {
        Value::Null => Value::Null,
        Value::Object(map)
            if map.len() == 2 && map.contains_key("before") && map.contains_key("after") =>
        {
            let before = match map.get("before") {
                Some(Value::Null) | None => Value::Null,
                _ => Value::String(REDACTED.to_string()),
            };
            let after = match map.get("after") {
                Some(Value::Null) | None => Value::Null,
                _ => Value::String(REDACTED.to_string()),
            };
            json!({ "before": before, "after": after })
        }
        _ => Value::String(REDACTED.to_string()),
    }
}

/// Remove recursivamente senhas, tokens e segredos de qualquer payload JSON antes da gravação.
pub fn sanitize_changes(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = Map::with_capacity(map.len());
            for (k, v) in map {
                if is_sensitive_key(&k) {
                    out.insert(k, redact_value(v));
                } else {
                    out.insert(k, sanitize_changes(v));
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sanitize_changes).collect()),
        other => other,
    }
}

/// Calcula o diff entre dois objetos JSON contendo apenas campos alterados (`{ campo: { before, after } }`).
pub fn diff_objects(before: &Value, after: &Value) -> Value {
    let empty = Map::new();
    let before_map = before.as_object().unwrap_or(&empty);
    let after_map = after.as_object().unwrap_or(&empty);

    let mut keys: BTreeSet<&String> = BTreeSet::new();
    keys.extend(before_map.keys());
    keys.extend(after_map.keys());

    let mut diff = Map::new();
    for key in keys {
        let old = before_map.get(key).unwrap_or(&Value::Null);
        let new = after_map.get(key).unwrap_or(&Value::Null);
        if old != new {
            diff.insert(
                key.clone(),
                json!({
                    "before": old,
                    "after": new,
                }),
            );
        }
    }

    sanitize_changes(Value::Object(diff))
}

/// Calcula diff de configuração de plugin sem nunca armazenar segredos declarados no manifest.
pub fn diff_plugin_config(manifest: &PluginManifest, before: &Value, after: &Value) -> Value {
    let secret_keys: HashSet<&str> = manifest
        .config_schema
        .iter()
        .filter(|f| f.is_secret())
        .map(|f| f.key.as_str())
        .collect();

    let empty = Map::new();
    let before_map = before.as_object().unwrap_or(&empty);
    let after_map = after.as_object().unwrap_or(&empty);

    let mut keys: BTreeSet<&String> = BTreeSet::new();
    keys.extend(before_map.keys());
    keys.extend(after_map.keys());

    let mut diff = Map::new();
    for key in keys {
        let old = before_map.get(key).unwrap_or(&Value::Null);
        let new = after_map.get(key).unwrap_or(&Value::Null);
        if old == new {
            continue;
        }
        if secret_keys.contains(key.as_str()) || is_sensitive_key(key) {
            diff.insert(
                key.clone(),
                json!({
                    "before": if old.is_null() { Value::Null } else { Value::String(REDACTED.to_string()) },
                    "after": if new.is_null() { Value::Null } else { Value::String(REDACTED.to_string()) },
                }),
            );
        } else {
            diff.insert(
                key.clone(),
                json!({
                    "before": sanitize_changes(old.clone()),
                    "after": sanitize_changes(new.clone()),
                }),
            );
        }
    }

    Value::Object(diff)
}

/// Registra um evento de auditoria em uma linha. Aceita `&ctx.db` ou `&txn` (dentro de transação).
pub async fn record<C: ConnectionTrait>(
    db: &C,
    actor: &AuditActor,
    action: &str,
    entity_type: &str,
    entity_id: impl Into<String>,
    changes: Value,
) -> Result<()> {
    let sanitized = sanitize_changes(changes);
    let actor_label: String = actor.actor_label.chars().take(255).collect();
    let entity_id_str: String = entity_id.into().chars().take(128).collect();
    let ip = actor.ip.as_deref().map(|s| s.chars().take(64).collect());

    audit_logs::ActiveModel {
        id: Set(Uuid::new_v4()),
        actor_type: Set(actor.actor_type.clone()),
        actor_id: Set(actor.actor_id.clone()),
        actor_label: Set(actor_label),
        action: Set(action.to_string()),
        entity_type: Set(entity_type.to_string()),
        entity_id: Set(entity_id_str),
        changes: Set(sanitized),
        ip: Set(ip),
        created_at: Set(Utc::now().fixed_offset()),
    }
    .insert(db)
    .await?;

    Ok(())
}

/// Dados estruturados de uma movimentação de estoque (histórico por variação).
pub struct StockChangeEntry<'a> {
    pub variant_id: Uuid,
    pub product_id: Uuid,
    pub sku: &'a str,
    pub reason: &'a str,
    pub stock_before: i32,
    pub stock_after: i32,
    pub reserved_before: i32,
    pub reserved_after: i32,
    pub order_id: Option<Uuid>,
}

/// Registra uma movimentação de estoque com motivo e delta na trilha de auditoria.
pub async fn record_stock_change<C: ConnectionTrait>(
    db: &C,
    actor: &AuditActor,
    entry: StockChangeEntry<'_>,
) -> Result<()> {
    let delta = entry.stock_after - entry.stock_before;
    let reserved_delta = entry.reserved_after - entry.reserved_before;
    if delta == 0 && reserved_delta == 0 {
        return Ok(());
    }

    let mut payload = json!({
        "product_id": entry.product_id,
        "sku": entry.sku,
        "reason": entry.reason,
        "delta": delta,
        "reserved_delta": reserved_delta,
        "stock_quantity": {
            "before": entry.stock_before,
            "after": entry.stock_after,
        },
        "reserved_quantity": {
            "before": entry.reserved_before,
            "after": entry.reserved_after,
        }
    });

    if let Some(oid) = entry.order_id {
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("order_id".to_string(), json!(oid));
        }
    }

    record(
        db,
        actor,
        "variant.stock_change",
        "variant",
        entry.variant_id.to_string(),
        payload,
    )
    .await
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ListAuditLogsFilter {
    pub entity_type: Option<String>,
    /// Aceita um único ID ou uma lista separada por vírgula (ex.: produto + variações).
    pub entity_id: Option<String>,
    /// Busca por `actor_label`, `actor_id` ou `actor_type`.
    pub actor: Option<String>,
    pub actor_type: Option<String>,
    /// Exato (ex.: `product.update`) ou prefixo (ex.: `product` / `product.`).
    pub action: Option<String>,
    #[serde(alias = "date_from")]
    pub from: Option<String>,
    #[serde(alias = "date_to")]
    pub to: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedAuditLogs {
    pub items: Vec<audit_logs::Model>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct StockHistoryFilter {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct StockHistoryItem {
    pub id: Uuid,
    pub variant_id: Uuid,
    pub product_id: Option<String>,
    pub sku: Option<String>,
    pub reason: String,
    pub delta: i32,
    pub reserved_delta: i32,
    pub stock_before: i32,
    pub stock_after: i32,
    pub reserved_before: i32,
    pub reserved_after: i32,
    pub order_id: Option<String>,
    pub actor_type: String,
    pub actor_id: Option<String>,
    pub actor_label: String,
    pub ip: Option<String>,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedStockHistory {
    pub items: Vec<StockHistoryItem>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
}

fn parse_date_bound(raw: &str, is_end: bool) -> Result<DateTime<FixedOffset>> {
    let trimmed = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt);
    }
    if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        let naive = if is_end {
            date.and_hms_nano_opt(23, 59, 59, 999_999_999)
        } else {
            date.and_hms_opt(0, 0, 0)
        }
        .ok_or_else(|| Error::BadRequest(format!("invalid date '{trimmed}'")))?;
        let utc = Utc.from_utc_datetime(&naive).fixed_offset();
        return Ok(utc);
    }
    Err(Error::BadRequest(format!(
        "invalid date '{trimmed}' (expected RFC3339 or YYYY-MM-DD)"
    )))
}

fn escape_like(term: &str) -> String {
    term.to_lowercase()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

pub async fn list_audit_logs(
    ctx: &AppContext,
    filter: ListAuditLogsFilter,
) -> Result<PaginatedAuditLogs> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(25).clamp(1, 100);

    let mut query = audit_logs::Entity::find()
        .order_by_desc(audit_logs::Column::CreatedAt)
        .order_by_desc(audit_logs::Column::Id);

    if let Some(et) = filter
        .entity_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        query = query.filter(audit_logs::Column::EntityType.eq(et));
    }

    if let Some(raw_ids) = filter
        .entity_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let ids: Vec<String> = raw_ids
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        if ids.len() == 1 {
            query = query.filter(audit_logs::Column::EntityId.eq(ids[0].clone()));
        } else if !ids.is_empty() {
            query = query.filter(audit_logs::Column::EntityId.is_in(ids));
        }
    }

    if let Some(at) = filter
        .actor_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        query = query.filter(audit_logs::Column::ActorType.eq(at));
    }

    if let Some(actor_term) = filter
        .actor
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        use sea_orm::ExprTrait;
        let pattern = format!("%{}%", escape_like(actor_term));
        query = query.filter(
            Condition::any()
                .add(
                    Expr::expr(Func::lower(Expr::col(audit_logs::Column::ActorLabel)))
                        .like(pattern.clone()),
                )
                .add(
                    Expr::expr(Func::lower(Expr::col(audit_logs::Column::ActorId)))
                        .like(pattern.clone()),
                )
                .add(
                    Expr::expr(Func::lower(Expr::col(audit_logs::Column::ActorType)))
                        .like(pattern),
                ),
        );
    }

    if let Some(act) = filter
        .action
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if act.contains('.') && !act.ends_with('.') {
            query = query.filter(audit_logs::Column::Action.eq(act));
        } else {
            use sea_orm::ExprTrait;
            let prefix = format!("{}%", escape_like(act));
            query = query.filter(
                Expr::expr(Func::lower(Expr::col(audit_logs::Column::Action))).like(prefix),
            );
        }
    }

    if let Some(from_raw) = filter
        .from
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let from_dt = parse_date_bound(from_raw, false)?;
        query = query.filter(audit_logs::Column::CreatedAt.gte(from_dt));
    }

    if let Some(to_raw) = filter
        .to
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let to_dt = parse_date_bound(to_raw, true)?;
        query = query.filter(audit_logs::Column::CreatedAt.lte(to_dt));
    }

    let paginator = query.paginate(&ctx.db, per_page);
    let total = paginator.num_items().await?;
    let items = paginator.fetch_page(page - 1).await?;

    Ok(PaginatedAuditLogs {
        items,
        page,
        per_page,
        total,
    })
}

pub async fn list_variant_stock_history(
    ctx: &AppContext,
    variant_id: Uuid,
    filter: StockHistoryFilter,
) -> Result<PaginatedStockHistory> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(25).clamp(1, 100);

    let query = audit_logs::Entity::find()
        .filter(audit_logs::Column::EntityType.eq("variant"))
        .filter(audit_logs::Column::EntityId.eq(variant_id.to_string()))
        .filter(audit_logs::Column::Action.eq("variant.stock_change"))
        .order_by_desc(audit_logs::Column::CreatedAt)
        .order_by_desc(audit_logs::Column::Id);

    let paginator = query.paginate(&ctx.db, per_page);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;

    let items = rows
        .into_iter()
        .map(|row| {
            let c = &row.changes;
            StockHistoryItem {
                id: row.id,
                variant_id,
                product_id: c
                    .get("product_id")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                sku: c.get("sku").and_then(Value::as_str).map(str::to_string),
                reason: c
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string(),
                delta: c.get("delta").and_then(Value::as_i64).unwrap_or(0) as i32,
                reserved_delta: c
                    .get("reserved_delta")
                    .and_then(Value::as_i64)
                    .unwrap_or(0) as i32,
                stock_before: c
                    .pointer("/stock_quantity/before")
                    .and_then(Value::as_i64)
                    .unwrap_or(0) as i32,
                stock_after: c
                    .pointer("/stock_quantity/after")
                    .and_then(Value::as_i64)
                    .unwrap_or(0) as i32,
                reserved_before: c
                    .pointer("/reserved_quantity/before")
                    .and_then(Value::as_i64)
                    .unwrap_or(0) as i32,
                reserved_after: c
                    .pointer("/reserved_quantity/after")
                    .and_then(Value::as_i64)
                    .unwrap_or(0) as i32,
                order_id: c
                    .get("order_id")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                actor_type: row.actor_type,
                actor_id: row.actor_id,
                actor_label: row.actor_label,
                ip: row.ip,
                created_at: row.created_at,
            }
        })
        .collect();

    Ok(PaginatedStockHistory {
        items,
        page,
        per_page,
        total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_objects_keeps_only_changed_fields() {
        let before = json!({ "title": "Old", "status": "draft", "price_cents": 1000 });
        let after = json!({ "title": "New", "status": "draft", "price_cents": 1500 });
        let diff = diff_objects(&before, &after);

        assert_eq!(
            diff,
            json!({
                "price_cents": { "before": 1000, "after": 1500 },
                "title": { "before": "Old", "after": "New" }
            })
        );
        assert!(diff.get("status").is_none());
    }

    #[test]
    fn sanitize_changes_redacts_passwords_tokens_and_secrets() {
        let raw = json!({
            "password": { "before": "oldpass", "after": "newpass" },
            "api_token": "oxid_mcp_supersecret",
            "token_prefix": "oxid_mcp_1234567",
            "nested": {
                "webhook_secret": "whsec_123",
                "sandbox": true
            }
        });

        let cleaned = sanitize_changes(raw);
        assert_eq!(
            cleaned["password"],
            json!({ "before": REDACTED, "after": REDACTED })
        );
        assert_eq!(cleaned["api_token"], REDACTED);
        assert_eq!(cleaned["token_prefix"], "oxid_mcp_1234567");
        assert_eq!(cleaned["nested"]["webhook_secret"], REDACTED);
        assert_eq!(cleaned["nested"]["sandbox"], true);
    }

    #[test]
    fn diff_plugin_config_never_stores_manifest_secret_values() {
        let manifest: PluginManifest = serde_json::from_value(json!({
            "slug": "stripe-like",
            "name": "Stripe Like",
            "version": "1.0.0",
            "type": "payment",
            "config_schema": [
                { "key": "signing_key", "label": "Signing key", "type": "text", "secret": true },
                { "key": "sandbox", "label": "Sandbox", "type": "boolean" }
            ]
        }))
        .unwrap();

        let before = json!({ "signing_key": "raw_old_secret", "sandbox": true });
        let after = json!({ "signing_key": "raw_new_secret", "sandbox": false });

        let diff = diff_plugin_config(&manifest, &before, &after);
        let serialized = serde_json::to_string(&diff).unwrap();
        assert!(!serialized.contains("raw_old_secret"));
        assert!(!serialized.contains("raw_new_secret"));
        assert_eq!(
            diff["signing_key"],
            json!({ "before": REDACTED, "after": REDACTED })
        );
        assert_eq!(diff["sandbox"], json!({ "before": true, "after": false }));
    }

    #[test]
    fn parse_date_bound_accepts_date_and_rfc3339() {
        let start = parse_date_bound("2025-05-01", false).unwrap();
        let end = parse_date_bound("2025-05-01", true).unwrap();
        assert!(end > start);
        assert!(parse_date_bound("2025-05-01T12:30:00Z", false).is_ok());
        assert!(parse_date_bound("not-a-date", false).is_err());
    }
}
