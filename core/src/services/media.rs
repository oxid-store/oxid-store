use std::path::Path;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Expr, Func},
    EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{models::media_assets, plugins::manager};

const ALLOWED_IMAGE_EXTS: [&str; 6] = ["jpg", "jpeg", "png", "webp", "gif", "avif"];

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ListMediaFilter {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    /// Busca parcial (sem diferenciar maiúsculas) no nome do arquivo.
    pub search: Option<String>,
    /// created_at (padrão), size_bytes, filename.
    pub sort: Option<String>,
    /// `asc` ou `desc` (padrão `desc`).
    pub order: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedMedia {
    pub active_provider: String,
    pub items: Vec<media_assets::Model>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
}

fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "avif" => "image/avif",
        _ => "application/octet-stream",
    }
}

pub async fn list_media(ctx: &AppContext, filter: ListMediaFilter) -> Result<PaginatedMedia> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(40).clamp(1, 100);

    let (_provider, active_provider, _cfg) = manager::resolve_active_storage_provider(ctx).await?;

    let mut query = media_assets::Entity::find();

    if let Some(term) = filter.search.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        use sea_orm::ExprTrait;
        let escaped = term
            .to_lowercase()
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        query = query.filter(
            Expr::expr(Func::lower(Expr::col(media_assets::Column::Filename)))
                .like(format!("%{escaped}%")),
        );
    }

    let direction = match filter.order.as_deref() {
        Some("asc") => Order::Asc,
        _ => Order::Desc,
    };
    query = match filter.sort.as_deref() {
        Some("size_bytes") => query
            .order_by(media_assets::Column::SizeBytes, direction)
            .order_by_desc(media_assets::Column::CreatedAt),
        Some("filename") => query
            .order_by(media_assets::Column::Filename, direction)
            .order_by_desc(media_assets::Column::CreatedAt),
        _ => query.order_by(media_assets::Column::CreatedAt, direction),
    };
    let paginator = query.paginate(&ctx.db, per_page);
    let total = paginator.num_items().await?;
    let items = paginator.fetch_page(page - 1).await?;

    Ok(PaginatedMedia {
        active_provider,
        items,
        page,
        per_page,
        total,
    })
}

/// Faz upload de uma mídia usando o `StorageProvider` ativo (`local-storage` ou plugin Wasm S3/R2/MinIO)
/// e registra o asset na Galeria de Mídia (`media_assets`).
pub async fn upload_media(
    ctx: &AppContext,
    key_prefix: &str,
    original_filename: &str,
    bytes: Vec<u8>,
    alt_text: Option<String>,
) -> Result<media_assets::Model> {
    if bytes.is_empty() {
        return Err(Error::BadRequest("file is empty".to_string()));
    }

    let ext = Path::new(original_filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    if !ALLOWED_IMAGE_EXTS.contains(&ext.as_str()) {
        return Err(Error::BadRequest(format!(
            "unsupported image extension '{ext}'. Allowed: jpg, jpeg, png, webp, gif, avif"
        )));
    }

    let id = Uuid::new_v4();
    let size_bytes = bytes.len() as i64;
    let mime_type = mime_for_ext(&ext).to_string();
    let prefix = key_prefix.trim_matches('/');
    let key = format!("{prefix}/{id}.{ext}");

    let (provider, provider_slug, config) = manager::resolve_active_storage_provider(ctx).await?;
    let stored = provider
        .upload(key, mime_type.clone(), bytes, config)
        .await?;

    let asset = media_assets::ActiveModel {
        id: Set(id),
        storage_provider: Set(provider_slug),
        storage_key: Set(stored.key),
        url: Set(stored.url),
        filename: Set(original_filename.to_string()),
        mime_type: Set(mime_type),
        size_bytes: Set(size_bytes),
        alt_text: Set(alt_text),
        created_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&ctx.db)
    .await?;

    Ok(asset)
}

pub async fn delete_media(ctx: &AppContext, id: Uuid) -> Result<()> {
    let asset = media_assets::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    if let Ok((provider, config)) =
        manager::resolve_storage_provider_by_slug(ctx, &asset.storage_provider).await
    {
        let _ = provider.delete(asset.storage_key.clone(), config).await;
    }

    media_assets::Entity::delete_by_id(asset.id)
        .exec(&ctx.db)
        .await?;
    Ok(())
}
