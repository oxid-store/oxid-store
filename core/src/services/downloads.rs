//! Delivery of digital products. An order that is paid, and not refunded in full, may download
//! the files of the digital products in it, through signed links that expire and are counted.
//! Access is checked again on every download, so a refund or cancellation ends it at once.

use std::path::PathBuf;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseBackend, EntityTrait, QueryFilter, QueryOrder, Set,
    Statement,
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    models::{download_grants, orders, product_files, refunds, users},
    plugins::crypto,
    services::{
        audit::{self, AuditActor},
        email_texts,
        events::{self, DomainEventInput},
        license_keys, mail, product_files as files, store_settings, webhooks,
    },
};

const DEFAULT_MAX_DOWNLOADS: i32 = 5;
/// How long a link in a page or an e-mail works.
const LINK_TTL_SECS: i64 = 7 * 24 * 3600;
const PAID_STATUSES: [&str; 4] = ["paid", "processing", "shipped", "delivered"];

fn max_downloads() -> i32 {
    std::env::var("DOWNLOAD_MAX")
        .ok()
        .and_then(|v| v.trim().parse::<i32>().ok())
        .filter(|n| (1..=1000).contains(n))
        .unwrap_or(DEFAULT_MAX_DOWNLOADS)
}

#[derive(Clone, Debug, Serialize)]
pub struct DownloadView {
    pub grant_id: Uuid,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub downloads_left: i32,
    pub download_count: i32,
    pub max_downloads: i32,
    pub revoked: bool,
    /// Signed link, relative to the store's address. `None` once access is closed.
    pub url: Option<String>,
}

fn sign(grant_id: Uuid, exp: i64) -> Result<String> {
    Ok(webhooks::compute_hmac_sha256_hex(
        &crypto::signing_key()?,
        format!("{grant_id}.{exp}").as_bytes(),
    ))
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn signed_path(grant_id: Uuid) -> Result<String> {
    let exp = Utc::now().timestamp() + LINK_TTL_SECS;
    Ok(format!(
        "/api/v1/storefront/downloads/{grant_id}?exp={exp}&sig={}",
        sign(grant_id, exp)?
    ))
}

/// Does the order still deserve its files: paid, and not refunded in full.
pub async fn order_has_access(ctx: &AppContext, order: &orders::Model) -> Result<bool> {
    if !PAID_STATUSES.contains(&order.status.as_str()) {
        return Ok(false);
    }
    // A subscription order gives access only while the subscription lasts.
    if super::subscriptions::blocks_access(ctx, order.id).await? {
        return Ok(false);
    }
    let refunded: i64 = refunds::Entity::find()
        .filter(refunds::Column::OrderId.eq(order.id))
        .filter(refunds::Column::Status.ne("failed"))
        .all(&ctx.db)
        .await?
        .iter()
        .map(|r| r.amount_cents)
        .sum();
    Ok(refunded < order.total_cents)
}

/// Files of the digital products in an order.
async fn order_files(ctx: &AppContext, order_id: Uuid) -> Result<Vec<product_files::Model>> {
    let rows = ctx
        .db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "SELECT DISTINCT f.id FROM order_items oi \
             JOIN product_variants v ON v.id = oi.variant_id \
             JOIN products p ON p.id = v.product_id AND p.product_type = 'digital' \
             JOIN product_files f ON f.product_id = p.id \
             WHERE oi.order_id = $1",
            [order_id.into()],
        ))
        .await?;
    let ids: Vec<Uuid> = rows
        .iter()
        .filter_map(|r| r.try_get::<Uuid>("", "id").ok())
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(product_files::Entity::find()
        .filter(product_files::Column::Id.is_in(ids))
        .order_by_asc(product_files::Column::CreatedAt)
        .all(&ctx.db)
        .await?)
}

/// The downloads of an order. Creates the missing grants on the way.
pub async fn list_for_order(ctx: &AppContext, order_id: Uuid) -> Result<Vec<DownloadView>> {
    let order = orders::Entity::find_by_id(order_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    let access = order_has_access(ctx, &order).await?;
    // Keys are revoked only when the order is canceled or fully refunded: closing the downloads
    // for a while must not take the customer's key away for good.
    if access {
        license_keys::assign_for_order(ctx, order_id).await?;
    }
    let files = if access {
        order_files(ctx, order_id).await?
    } else {
        // No new grants for an order without access; show the ones it already has, closed.
        let existing = download_grants::Entity::find()
            .filter(download_grants::Column::OrderId.eq(order_id))
            .all(&ctx.db)
            .await?;
        let ids: Vec<Uuid> = existing.iter().map(|g| g.file_id).collect();
        product_files::Entity::find()
            .filter(product_files::Column::Id.is_in(ids))
            .all(&ctx.db)
            .await?
    };

    let mut out = Vec::with_capacity(files.len());
    for file in files {
        let grant = match download_grants::Entity::find()
            .filter(download_grants::Column::OrderId.eq(order_id))
            .filter(download_grants::Column::FileId.eq(file.id))
            .one(&ctx.db)
            .await?
        {
            Some(g) => g,
            None => {
                let row = download_grants::ActiveModel {
                    id: Set(Uuid::new_v4()),
                    order_id: Set(order_id),
                    file_id: Set(file.id),
                    download_count: Set(0),
                    max_downloads: Set(max_downloads()),
                    last_download_at: Set(None),
                    revoked_at: Set(None),
                    created_at: Set(Utc::now().fixed_offset()),
                };
                // A second request may have created it first; read it back then.
                match row.insert(&ctx.db).await {
                    Ok(g) => {
                        // Only ids and names: the link itself never leaves the store in an event.
                        events::publish(
                            &ctx.db,
                            DomainEventInput::new(
                                events::DOWNLOAD_GRANTED,
                                "order",
                                order_id,
                                serde_json::json!({
                                    "order_id": order_id,
                                    "grant_id": g.id,
                                    "file_name": file.file_name,
                                    "max_downloads": g.max_downloads,
                                }),
                            ),
                        )
                        .await?;
                        g
                    }
                    Err(_) => download_grants::Entity::find()
                        .filter(download_grants::Column::OrderId.eq(order_id))
                        .filter(download_grants::Column::FileId.eq(file.id))
                        .one(&ctx.db)
                        .await?
                        .ok_or_else(|| Error::NotFound)?,
                }
            }
        };
        let open = access && grant.revoked_at.is_none();
        out.push(DownloadView {
            grant_id: grant.id,
            file_name: file.file_name,
            content_type: file.content_type,
            size_bytes: file.size_bytes,
            downloads_left: (grant.max_downloads - grant.download_count).max(0),
            download_count: grant.download_count,
            max_downloads: grant.max_downloads,
            revoked: grant.revoked_at.is_some(),
            url: if open { Some(signed_path(grant.id)?) } else { None },
        });
    }
    Ok(out)
}

/// The store's public address, needed to build links that work outside the store.
fn public_base() -> Option<String> {
    std::env::var("PUBLIC_URL")
        .ok()
        .map(|u| u.trim().trim_end_matches('/').to_string())
        .filter(|u| u.starts_with("http"))
}

/// The downloads part of an e-mail: the links when `PUBLIC_URL` is set, otherwise a pointer to
/// the order page. `None` when the order has nothing to download.
pub fn email_block(list: &[DownloadView], language: email_texts::Language) -> Option<String> {
    if list.is_empty() {
        return None;
    }
    let base = public_base();
    let links: Vec<String> = list
        .iter()
        .filter_map(|d| Some(format!("{}: {}{}", d.file_name, base.as_deref()?, d.url.as_ref()?)))
        .collect();
    if links.is_empty() {
        return Some(
            language
                .pick(
                    "Seus downloads estão disponíveis na página do pedido.",
                    "Sus descargas están disponibles en la página del pedido.",
                    "Your downloads are available on your order page.",
                )
                .to_string(),
        );
    }
    Some(format!(
        "{}\n{}",
        language.pick(
            "Seus downloads (os links expiram em 7 dias; peça outros na página do pedido):",
            "Sus descargas (los enlaces caducan en 7 días; pida otros en la página del pedido):",
            "Your downloads (links expire in 7 days; get new ones on your order page):",
        ),
        links.join("\n")
    ))
}

/// Admin: e-mail the order's download links and license keys again.
pub async fn resend(ctx: &AppContext, order_id: Uuid, actor: &AuditActor) -> Result<()> {
    if !mail::is_configured(ctx).await? {
        return Err(Error::BadRequest("e-mail sending is not set up".to_string()));
    }
    let order = orders::Entity::find_by_id(order_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    let to = match order.customer_id {
        Some(id) => users::Entity::find_by_id(id).one(&ctx.db).await?.map(|u| u.email),
        None => None,
    }
    .or_else(|| order.customer_email.clone())
    .filter(|e| e.contains('@'))
    .ok_or_else(|| Error::BadRequest("the order has no e-mail address".to_string()))?;
    let list = list_for_order(ctx, order_id).await?;
    let open_downloads: Vec<DownloadView> = list.into_iter().filter(|d| d.url.is_some()).collect();
    let keys = license_keys::list_for_order(&ctx.db, order_id).await?;
    let language_store = store_settings::get_settings(ctx).await?;
    let language = email_texts::Language::from_locale(&language_store.default_locale);
    let key_block = license_keys::email_block(&keys, language);
    if !open_downloads.is_empty() && public_base().is_none() && key_block.is_none() {
        return Err(Error::BadRequest(
            "set PUBLIC_URL to the store's address to e-mail download links".to_string(),
        ));
    }
    let dl_block = if public_base().is_some() {
        email_block(&open_downloads, language)
    } else {
        None
    };
    let block = [dl_block, key_block]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n\n");
    if block.is_empty() {
        return Err(Error::BadRequest("this order has no open downloads".to_string()));
    }
    let email = email_texts::downloads_message(
        language,
        &language_store.store_name,
        &to,
        &order.order_number,
        &block,
    );
    mail::enqueue(&ctx.db, email).await?;
    audit::record(&ctx.db, actor, "download.resend", "order", order_id.to_string(),
        serde_json::json!({})).await?;
    Ok(())
}

pub struct Opened {
    pub path: PathBuf,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
}

/// Checks a signed link and counts the download. The caller streams the file.
pub async fn open(ctx: &AppContext, grant_id: Uuid, exp: i64, sig: &str) -> Result<Opened> {
    if !same(&sign(grant_id, exp)?, sig) {
        return Err(Error::NotFound);
    }
    if exp < Utc::now().timestamp() {
        return Err(Error::BadRequest(
            "this download link has expired; open your order to get a new one".to_string(),
        ));
    }
    let grant = download_grants::Entity::find_by_id(grant_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    let order = orders::Entity::find_by_id(grant.order_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    if grant.revoked_at.is_some() || !order_has_access(ctx, &order).await? {
        return Err(Error::BadRequest("this download is no longer available".to_string()));
    }
    // Count atomically, so two requests cannot both take the last download.
    let counted = ctx
        .db
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE download_grants SET download_count = download_count + 1, last_download_at = now() \
             WHERE id = $1 AND revoked_at IS NULL AND download_count < max_downloads",
            [grant_id.into()],
        ))
        .await?;
    if counted.rows_affected() == 0 {
        return Err(Error::BadRequest(
            "download limit reached; contact the store for more".to_string(),
        ));
    }
    let file = product_files::Entity::find_by_id(grant.file_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    Ok(Opened {
        path: files::path_of(ctx, file.id),
        file_name: file.file_name,
        content_type: file.content_type,
        size_bytes: file.size_bytes,
    })
}

/// Admin: grant more downloads on one file.
pub async fn reset(
    ctx: &AppContext,
    order_id: Uuid,
    grant_id: Uuid,
    actor: &AuditActor,
) -> Result<()> {
    let grant = find_grant(ctx, order_id, grant_id).await?;
    ctx.db
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE download_grants SET download_count = 0 WHERE id = $1",
            [grant.id.into()],
        ))
        .await?;
    audit::record(&ctx.db, actor, "download.reset", "order", order_id.to_string(),
        serde_json::json!({ "grant_id": grant.id })).await?;
    Ok(())
}

/// Admin: close or reopen access to one file.
pub async fn set_revoked(
    ctx: &AppContext,
    order_id: Uuid,
    grant_id: Uuid,
    revoked: bool,
    actor: &AuditActor,
) -> Result<()> {
    let grant = find_grant(ctx, order_id, grant_id).await?;
    let mut active: download_grants::ActiveModel = grant.into();
    active.revoked_at = Set(revoked.then(|| Utc::now().fixed_offset()));
    active.update(&ctx.db).await?;
    if revoked {
        events::publish(
            &ctx.db,
            DomainEventInput::new(
                events::DOWNLOAD_REVOKED,
                "order",
                order_id,
                serde_json::json!({ "order_id": order_id, "grant_id": grant_id }),
            ),
        )
        .await?;
    }
    audit::record(&ctx.db, actor, if revoked { "download.revoke" } else { "download.restore" },
        "order", order_id.to_string(), serde_json::json!({ "grant_id": grant_id })).await?;
    Ok(())
}

async fn find_grant(ctx: &AppContext, order_id: Uuid, grant_id: Uuid) -> Result<download_grants::Model> {
    download_grants::Entity::find_by_id(grant_id)
        .filter(download_grants::Column::OrderId.eq(order_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_matches_only_its_grant_and_time() {
        let id = Uuid::new_v4();
        let sig = sign(id, 1000).unwrap();
        assert!(same(&sig, &sign(id, 1000).unwrap()));
        assert!(!same(&sig, &sign(id, 1001).unwrap()));
        assert!(!same(&sig, &sign(Uuid::new_v4(), 1000).unwrap()));
        assert!(!same(&sig, "short"));
    }
}
