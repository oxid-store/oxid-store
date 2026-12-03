use std::{collections::HashMap, path::PathBuf};

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseTransaction, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, Set, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    models::{
        cart_items, collection_products, collections, media_assets, order_items, product_images,
        product_variants, products,
    },
    services::{
        audit::{self, AuditActor, StockChangeEntry},
        events::{self, DomainEventInput},
        media,
    },
};

const ALLOWED_STATUSES: [&str; 3] = ["draft", "active", "archived"];

#[derive(Clone, Debug, Serialize)]
pub struct VariantDto {
    pub id: Uuid,
    pub product_id: Uuid,
    pub sku: String,
    pub title: String,
    pub price_cents: i64,
    pub compare_at_price_cents: Option<i64>,
    pub stock_quantity: i32,
    pub reserved_quantity: i32,
    pub available_stock: i32,
    pub weight_grams: i32,
    pub length_cm: i32,
    pub width_cm: i32,
    pub height_cm: i32,
    pub image_url: Option<String>,
    pub attributes: Value,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

impl From<product_variants::Model> for VariantDto {
    fn from(v: product_variants::Model) -> Self {
        let available_stock = v.available_stock();
        Self {
            id: v.id,
            product_id: v.product_id,
            sku: v.sku,
            title: v.title,
            price_cents: v.price_cents,
            compare_at_price_cents: v.compare_at_price_cents,
            stock_quantity: v.stock_quantity,
            reserved_quantity: v.reserved_quantity,
            available_stock,
            weight_grams: v.weight_grams,
            length_cm: v.length_cm,
            width_cm: v.width_cm,
            height_cm: v.height_cm,
            image_url: v.image_url,
            attributes: v.attributes,
            created_at: v.created_at,
            updated_at: v.updated_at,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ProductDetail {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub status: String,
    pub metadata: Value,
    pub collection_ids: Vec<Uuid>,
    pub collections: Vec<collections::Model>,
    pub variants: Vec<VariantDto>,
    pub images: Vec<product_images::Model>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedProducts {
    pub items: Vec<ProductDetail>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ListProductsFilter {
    pub status: Option<String>,
    pub search: Option<String>,
    pub collection: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CreateProductInput {
    pub title: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub status: Option<String>,
    pub metadata: Option<Value>,
    pub collection_ids: Option<Vec<Uuid>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateProductInput {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub status: Option<String>,
    pub metadata: Option<Value>,
    pub collection_ids: Option<Vec<Uuid>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CreateVariantInput {
    pub sku: String,
    pub title: String,
    pub price_cents: i64,
    pub compare_at_price_cents: Option<i64>,
    pub stock_quantity: Option<i32>,
    pub weight_grams: Option<i32>,
    pub length_cm: Option<i32>,
    pub width_cm: Option<i32>,
    pub height_cm: Option<i32>,
    pub image_url: Option<String>,
    pub attributes: Option<Value>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateVariantInput {
    pub sku: Option<String>,
    pub title: Option<String>,
    pub price_cents: Option<i64>,
    pub compare_at_price_cents: Option<i64>,
    pub stock_quantity: Option<i32>,
    pub weight_grams: Option<i32>,
    pub length_cm: Option<i32>,
    pub width_cm: Option<i32>,
    pub height_cm: Option<i32>,
    pub image_url: Option<String>,
    pub attributes: Option<Value>,
    /// Motivo opcional da alteração de estoque (padrão `manual_adjustment`).
    pub stock_reason: Option<String>,
}

pub fn storage_base_path(ctx: &AppContext) -> PathBuf {
    if let Some(settings) = &ctx.config.settings {
        if let Some(path) = settings.get("storage_path").and_then(|v| v.as_str()) {
            return PathBuf::from(path);
        }
    }
    PathBuf::from(std::env::var("STORAGE_PATH").unwrap_or_else(|_| "/data/storage".to_string()))
}

pub fn slugify(input: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;

    for ch in input.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }

    slug.trim_matches('-').to_string()
}

fn validate_status(status: &str) -> Result<()> {
    if ALLOWED_STATUSES.contains(&status) {
        Ok(())
    } else {
        Err(Error::BadRequest(format!(
            "invalid status '{status}'. Allowed: draft, active, archived"
        )))
    }
}

/// Enriquece uma lista de produtos carregando variações e imagens em lote (sem N+1).
async fn hydrate_products<C: ConnectionTrait>(
    db: &C,
    items: Vec<products::Model>,
) -> Result<Vec<ProductDetail>> {
    if items.is_empty() {
        return Ok(vec![]);
    }

    let product_ids: Vec<Uuid> = items.iter().map(|p| p.id).collect();

    let all_variants = product_variants::Entity::find()
        .filter(product_variants::Column::ProductId.is_in(product_ids.clone()))
        .order_by_asc(product_variants::Column::CreatedAt)
        .all(db)
        .await?;

    let all_images = product_images::Entity::find()
        .filter(product_images::Column::ProductId.is_in(product_ids.clone()))
        .order_by_asc(product_images::Column::Position)
        .order_by_asc(product_images::Column::CreatedAt)
        .all(db)
        .await?;

    let all_links = collection_products::Entity::find()
        .filter(collection_products::Column::ProductId.is_in(product_ids))
        .all(db)
        .await?;

    let col_ids: Vec<Uuid> = all_links.iter().map(|l| l.collection_id).collect();
    let all_cols = if col_ids.is_empty() {
        vec![]
    } else {
        collections::Entity::find()
            .filter(collections::Column::Id.is_in(col_ids))
            .order_by_asc(collections::Column::Position)
            .all(db)
            .await?
    };
    let col_map: HashMap<Uuid, collections::Model> =
        all_cols.into_iter().map(|c| (c.id, c)).collect();

    let mut cols_by_product: HashMap<Uuid, Vec<collections::Model>> = HashMap::new();
    for link in all_links {
        if let Some(col) = col_map.get(&link.collection_id) {
            cols_by_product
                .entry(link.product_id)
                .or_default()
                .push(col.clone());
        }
    }

    let mut variants_by_product: HashMap<Uuid, Vec<VariantDto>> = HashMap::new();
    for v in all_variants {
        variants_by_product
            .entry(v.product_id)
            .or_default()
            .push(v.into());
    }

    let mut images_by_product: HashMap<Uuid, Vec<product_images::Model>> = HashMap::new();
    for img in all_images {
        images_by_product
            .entry(img.product_id)
            .or_default()
            .push(img);
    }

    Ok(items
        .into_iter()
        .map(|p| {
            let cols = cols_by_product.remove(&p.id).unwrap_or_default();
            let collection_ids = cols.iter().map(|c| c.id).collect();
            ProductDetail {
                variants: variants_by_product.remove(&p.id).unwrap_or_default(),
                images: images_by_product.remove(&p.id).unwrap_or_default(),
                collection_ids,
                collections: cols,
                id: p.id,
                title: p.title,
                slug: p.slug,
                description: p.description,
                brand: p.brand,
                seo_title: p.seo_title,
                seo_description: p.seo_description,
                status: p.status,
                metadata: p.metadata,
                created_at: p.created_at,
                updated_at: p.updated_at,
            }
        })
        .collect())
}

async fn sync_product_collections<C: ConnectionTrait>(
    db: &C,
    product_id: Uuid,
    collection_ids: Vec<Uuid>,
) -> Result<()> {
    collection_products::Entity::delete_many()
        .filter(collection_products::Column::ProductId.eq(product_id))
        .exec(db)
        .await?;

    for col_id in collection_ids {
        collection_products::ActiveModel {
            collection_id: Set(col_id),
            product_id: Set(product_id),
        }
        .insert(db)
        .await?;
    }
    Ok(())
}

pub async fn list_products(
    ctx: &AppContext,
    only_active: bool,
    filter: ListProductsFilter,
) -> Result<PaginatedProducts> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(20).clamp(1, 100);

    let mut query = products::Entity::find().order_by_desc(products::Column::CreatedAt);

    if only_active {
        query = query.filter(products::Column::Status.eq("active"));
    } else if let Some(status) = filter.status {
        validate_status(&status)?;
        query = query.filter(products::Column::Status.eq(status));
    }

    if let Some(search) = filter.search {
        let term = search.trim();
        if !term.is_empty() {
            let pattern = format!("%{term}%");
            query = query.filter(products::Column::Title.like(pattern));
        }
    }

    if let Some(col_slug) = filter.collection {
        let trimmed = col_slug.trim();
        if !trimmed.is_empty() {
            if let Some(col) = collections::Entity::find()
                .filter(collections::Column::Slug.eq(trimmed))
                .one(&ctx.db)
                .await?
            {
                let links = collection_products::Entity::find()
                    .filter(collection_products::Column::CollectionId.eq(col.id))
                    .all(&ctx.db)
                    .await?;
                let pids: Vec<Uuid> = links.into_iter().map(|l| l.product_id).collect();
                if pids.is_empty() {
                    return Ok(PaginatedProducts {
                        items: vec![],
                        page,
                        per_page,
                        total: 0,
                    });
                }
                query = query.filter(products::Column::Id.is_in(pids));
            } else {
                return Ok(PaginatedProducts {
                    items: vec![],
                    page,
                    per_page,
                    total: 0,
                });
            }
        }
    }

    let paginator = query.paginate(&ctx.db, per_page);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;
    let items = hydrate_products(&ctx.db, rows).await?;

    Ok(PaginatedProducts {
        items,
        page,
        per_page,
        total,
    })
}

pub async fn get_product_by_id(ctx: &AppContext, id: Uuid) -> Result<ProductDetail> {
    let product = products::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut hydrated = hydrate_products(&ctx.db, vec![product]).await?;
    hydrated.pop().ok_or_else(|| Error::NotFound)
}

pub async fn get_active_product_by_slug(ctx: &AppContext, slug: &str) -> Result<ProductDetail> {
    let product = products::Entity::find()
        .filter(products::Column::Slug.eq(slug))
        .filter(products::Column::Status.eq("active"))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut hydrated = hydrate_products(&ctx.db, vec![product]).await?;
    hydrated.pop().ok_or_else(|| Error::NotFound)
}

fn product_audit_snapshot(p: &ProductDetail) -> Value {
    json!({
        "title": p.title,
        "slug": p.slug,
        "description": p.description,
        "brand": p.brand,
        "seo_title": p.seo_title,
        "seo_description": p.seo_description,
        "status": p.status,
        "metadata": p.metadata,
        "collection_ids": p.collection_ids,
    })
}

fn variant_audit_snapshot(v: &product_variants::Model) -> Value {
    json!({
        "sku": v.sku,
        "title": v.title,
        "price_cents": v.price_cents,
        "compare_at_price_cents": v.compare_at_price_cents,
        "stock_quantity": v.stock_quantity,
        "weight_grams": v.weight_grams,
        "length_cm": v.length_cm,
        "width_cm": v.width_cm,
        "height_cm": v.height_cm,
        "image_url": v.image_url,
        "attributes": v.attributes,
    })
}

pub async fn create_product(
    ctx: &AppContext,
    input: CreateProductInput,
    actor: &AuditActor,
) -> Result<ProductDetail> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(Error::BadRequest("title is required".to_string()));
    }

    let slug = match input.slug {
        Some(raw) if !raw.trim().is_empty() => slugify(&raw),
        _ => slugify(&title),
    };
    if slug.is_empty() {
        return Err(Error::BadRequest("could not derive a valid slug".to_string()));
    }

    let status = input.status.unwrap_or_else(|| "draft".to_string());
    validate_status(&status)?;

    let existing = products::Entity::find()
        .filter(products::Column::Slug.eq(&slug))
        .one(&ctx.db)
        .await?;
    if existing.is_some() {
        return Err(Error::BadRequest(format!("slug '{slug}' already exists")));
    }

    let txn = ctx.db.begin().await?;
    let now = Utc::now().fixed_offset();
    let model = products::ActiveModel {
        id: Set(Uuid::new_v4()),
        title: Set(title),
        slug: Set(slug),
        description: Set(input.description),
        brand: Set(input.brand),
        seo_title: Set(input.seo_title),
        seo_description: Set(input.seo_description),
        status: Set(status),
        metadata: Set(input.metadata.unwrap_or_else(|| serde_json::json!({}))),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;

    if let Some(col_ids) = input.collection_ids {
        sync_product_collections(&txn, model.id, col_ids).await?;
    }

    events::publish(
        &txn,
        DomainEventInput::new(
            events::PRODUCT_CREATED,
            "product",
            model.id,
            json!({
                "id": model.id,
                "title": model.title,
                "slug": model.slug,
                "brand": model.brand,
                "status": model.status,
                "created_at": model.created_at.to_rfc3339(),
            }),
        ),
    )
    .await?;

    let detail = hydrate_products(&txn, vec![model])
        .await?
        .pop()
        .ok_or_else(|| Error::NotFound)?;
    let changes = audit::diff_objects(&json!({}), &product_audit_snapshot(&detail));
    audit::record(
        &txn,
        actor,
        "product.create",
        "product",
        detail.id.to_string(),
        changes,
    )
    .await?;

    txn.commit().await?;
    Ok(detail)
}

pub async fn update_product(
    ctx: &AppContext,
    id: Uuid,
    input: UpdateProductInput,
    actor: &AuditActor,
) -> Result<ProductDetail> {
    let before_detail = get_product_by_id(ctx, id).await?;
    let before_snap = product_audit_snapshot(&before_detail);

    let existing = products::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut active: products::ActiveModel = existing.into();

    if let Some(title) = input.title {
        let trimmed = title.trim().to_string();
        if trimmed.is_empty() {
            return Err(Error::BadRequest("title cannot be empty".to_string()));
        }
        active.title = Set(trimmed);
    }

    if let Some(raw_slug) = input.slug {
        let slug = slugify(&raw_slug);
        if slug.is_empty() {
            return Err(Error::BadRequest("slug cannot be empty".to_string()));
        }
        let conflict = products::Entity::find()
            .filter(products::Column::Slug.eq(&slug))
            .filter(products::Column::Id.ne(id))
            .one(&ctx.db)
            .await?;
        if conflict.is_some() {
            return Err(Error::BadRequest(format!("slug '{slug}' already exists")));
        }
        active.slug = Set(slug);
    }

    if let Some(description) = input.description {
        active.description = Set(Some(description));
    }
    if let Some(brand) = input.brand {
        active.brand = Set(if brand.trim().is_empty() { None } else { Some(brand) });
    }
    if let Some(seo_title) = input.seo_title {
        active.seo_title = Set(if seo_title.trim().is_empty() { None } else { Some(seo_title) });
    }
    if let Some(seo_description) = input.seo_description {
        active.seo_description = Set(if seo_description.trim().is_empty() {
            None
        } else {
            Some(seo_description)
        });
    }

    if let Some(status) = input.status {
        validate_status(&status)?;
        active.status = Set(status);
    }

    if let Some(metadata) = input.metadata {
        active.metadata = Set(metadata);
    }

    let txn = ctx.db.begin().await?;
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&txn).await?;

    if let Some(col_ids) = input.collection_ids {
        sync_product_collections(&txn, id, col_ids).await?;
    }

    events::publish(
        &txn,
        DomainEventInput::new(
            events::PRODUCT_UPDATED,
            "product",
            updated.id,
            json!({
                "id": updated.id,
                "title": updated.title,
                "slug": updated.slug,
                "brand": updated.brand,
                "status": updated.status,
                "updated_at": updated.updated_at.to_rfc3339(),
            }),
        ),
    )
    .await?;

    let detail = hydrate_products(&txn, vec![updated])
        .await?
        .pop()
        .ok_or_else(|| Error::NotFound)?;
    let diff = audit::diff_objects(&before_snap, &product_audit_snapshot(&detail));
    if diff.as_object().is_some_and(|m| !m.is_empty()) {
        audit::record(
            &txn,
            actor,
            "product.update",
            "product",
            id.to_string(),
            diff,
        )
        .await?;
    }

    txn.commit().await?;
    Ok(detail)
}

/// Prepares variants for deletion. Order history is permanent, so it blocks the deletion;
/// cart lines are disposable and are removed.
async fn release_variants(
    txn: &DatabaseTransaction,
    variant_ids: Vec<Uuid>,
    blocked_message: &str,
) -> Result<()> {
    if variant_ids.is_empty() {
        return Ok(());
    }
    let ordered = order_items::Entity::find()
        .filter(order_items::Column::VariantId.is_in(variant_ids.clone()))
        .count(txn)
        .await?;
    if ordered > 0 {
        return Err(Error::BadRequest(blocked_message.to_string()));
    }
    cart_items::Entity::delete_many()
        .filter(cart_items::Column::VariantId.is_in(variant_ids))
        .exec(txn)
        .await?;
    Ok(())
}

pub async fn delete_product(ctx: &AppContext, id: Uuid, actor: &AuditActor) -> Result<()> {
    let txn = ctx.db.begin().await?;

    let existing = products::Entity::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let variant_ids = product_variants::Entity::find()
        .filter(product_variants::Column::ProductId.eq(id))
        .all(&txn)
        .await?
        .into_iter()
        .map(|v| v.id)
        .collect();
    release_variants(
        &txn,
        variant_ids,
        "this product has orders and cannot be deleted; change its status to 'archived' to remove it from the store",
    )
    .await?;

    let result = products::Entity::delete_by_id(id).exec(&txn).await?;
    if result.rows_affected == 0 {
        return Err(Error::NotFound);
    }

    events::publish(
        &txn,
        DomainEventInput::new(
            events::PRODUCT_DELETED,
            "product",
            existing.id,
            json!({
                "id": existing.id,
                "title": existing.title,
                "slug": existing.slug,
                "deleted_at": Utc::now().fixed_offset().to_rfc3339(),
            }),
        ),
    )
    .await?;

    audit::record(
        &txn,
        actor,
        "product.delete",
        "product",
        id.to_string(),
        json!({
            "title": { "before": existing.title, "after": Value::Null },
            "slug": { "before": existing.slug, "after": Value::Null },
            "status": { "before": existing.status, "after": Value::Null },
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(())
}

pub async fn create_variant(
    ctx: &AppContext,
    product_id: Uuid,
    input: CreateVariantInput,
    actor: &AuditActor,
) -> Result<VariantDto> {
    // Garante que o produto pai existe
    products::Entity::find_by_id(product_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let sku = input.sku.trim().to_uppercase();
    let title = input.title.trim().to_string();
    if sku.is_empty() || title.is_empty() {
        return Err(Error::BadRequest("sku and title are required".to_string()));
    }
    if input.price_cents < 0 {
        return Err(Error::BadRequest(
            "price_cents must be zero or positive".to_string(),
        ));
    }
    let stock_quantity = input.stock_quantity.unwrap_or(0);
    if stock_quantity < 0 {
        return Err(Error::BadRequest(
            "stock_quantity must be zero or positive".to_string(),
        ));
    }

    let conflict = product_variants::Entity::find()
        .filter(product_variants::Column::Sku.eq(&sku))
        .one(&ctx.db)
        .await?;
    if conflict.is_some() {
        return Err(Error::BadRequest(format!("sku '{sku}' already exists")));
    }

    let txn = ctx.db.begin().await?;
    let now = Utc::now().fixed_offset();
    let variant = product_variants::ActiveModel {
        id: Set(Uuid::new_v4()),
        product_id: Set(product_id),
        sku: Set(sku),
        title: Set(title),
        price_cents: Set(input.price_cents),
        compare_at_price_cents: Set(input.compare_at_price_cents),
        stock_quantity: Set(stock_quantity),
        reserved_quantity: Set(0),
        weight_grams: Set(input.weight_grams.unwrap_or(0).max(0)),
        length_cm: Set(input.length_cm.unwrap_or(0).max(0)),
        width_cm: Set(input.width_cm.unwrap_or(0).max(0)),
        height_cm: Set(input.height_cm.unwrap_or(0).max(0)),
        image_url: Set(input.image_url.filter(|s| !s.trim().is_empty())),
        attributes: Set(input.attributes.unwrap_or_else(|| serde_json::json!({}))),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;

    let mut changes = audit::diff_objects(&json!({}), &variant_audit_snapshot(&variant));
    if let Some(obj) = changes.as_object_mut() {
        obj.insert("product_id".to_string(), json!(product_id));
    }
    audit::record(
        &txn,
        actor,
        "variant.create",
        "variant",
        variant.id.to_string(),
        changes,
    )
    .await?;

    if variant.stock_quantity > 0 {
        events::publish(
            &txn,
            DomainEventInput::new(
                events::STOCK_CHANGED,
                "product_variant",
                variant.id,
                json!({
                    "variant_id": variant.id,
                    "product_id": variant.product_id,
                    "sku": variant.sku,
                    "previous_stock_quantity": 0,
                    "stock_quantity": variant.stock_quantity,
                    "previous_reserved_quantity": 0,
                    "reserved_quantity": variant.reserved_quantity,
                    "available_stock": variant.available_stock(),
                    "reason": "variant_created",
                }),
            ),
        )
        .await?;

        audit::record_stock_change(
            &txn,
            actor,
            StockChangeEntry {
                variant_id: variant.id,
                product_id,
                sku: &variant.sku,
                reason: "initial_stock",
                stock_before: 0,
                stock_after: variant.stock_quantity,
                reserved_before: 0,
                reserved_after: 0,
                order_id: None,
            },
        )
        .await?;
    }

    txn.commit().await?;
    Ok(variant.into())
}

pub async fn update_variant(
    ctx: &AppContext,
    product_id: Uuid,
    variant_id: Uuid,
    input: UpdateVariantInput,
    actor: &AuditActor,
) -> Result<VariantDto> {
    let txn = ctx.db.begin().await?;
    let existing = product_variants::Entity::find_by_id(variant_id)
        .filter(product_variants::Column::ProductId.eq(product_id))
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let before_snap = variant_audit_snapshot(&existing);
    let stock_before = existing.stock_quantity;
    let reserved = existing.reserved_quantity;
    let mut active: product_variants::ActiveModel = existing.into();

    if let Some(raw_sku) = input.sku {
        let sku = raw_sku.trim().to_uppercase();
        if sku.is_empty() {
            return Err(Error::BadRequest("sku cannot be empty".to_string()));
        }
        let conflict = product_variants::Entity::find()
            .filter(product_variants::Column::Sku.eq(&sku))
            .filter(product_variants::Column::Id.ne(variant_id))
            .one(&txn)
            .await?;
        if conflict.is_some() {
            return Err(Error::BadRequest(format!("sku '{sku}' already exists")));
        }
        active.sku = Set(sku);
    }

    if let Some(title) = input.title {
        let trimmed = title.trim().to_string();
        if trimmed.is_empty() {
            return Err(Error::BadRequest("title cannot be empty".to_string()));
        }
        active.title = Set(trimmed);
    }

    if let Some(price_cents) = input.price_cents {
        if price_cents < 0 {
            return Err(Error::BadRequest(
                "price_cents must be zero or positive".to_string(),
            ));
        }
        active.price_cents = Set(price_cents);
    }

    if let Some(compare_at) = input.compare_at_price_cents {
        active.compare_at_price_cents = Set(if compare_at > 0 { Some(compare_at) } else { None });
    }

    if let Some(stock_quantity) = input.stock_quantity {
        if stock_quantity < reserved {
            return Err(Error::BadRequest(format!(
                "stock_quantity cannot be lower than reserved_quantity ({reserved})"
            )));
        }
        active.stock_quantity = Set(stock_quantity);
    }

    if let Some(w) = input.weight_grams {
        active.weight_grams = Set(w.max(0));
    }
    if let Some(l) = input.length_cm {
        active.length_cm = Set(l.max(0));
    }
    if let Some(w) = input.width_cm {
        active.width_cm = Set(w.max(0));
    }
    if let Some(h) = input.height_cm {
        active.height_cm = Set(h.max(0));
    }
    if let Some(img) = input.image_url {
        active.image_url = Set(if img.trim().is_empty() { None } else { Some(img) });
    }

    if let Some(attributes) = input.attributes {
        active.attributes = Set(attributes);
    }

    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&txn).await?;

    let mut diff = audit::diff_objects(&before_snap, &variant_audit_snapshot(&updated));
    if diff.as_object().is_some_and(|m| !m.is_empty()) {
        if let Some(obj) = diff.as_object_mut() {
            obj.insert("product_id".to_string(), json!(product_id));
            obj.entry("sku".to_string())
                .or_insert_with(|| json!(updated.sku));
        }
        audit::record(
            &txn,
            actor,
            "variant.update",
            "variant",
            updated.id.to_string(),
            diff,
        )
        .await?;
    }

    if updated.stock_quantity != stock_before {
        events::publish(
            &txn,
            DomainEventInput::new(
                events::STOCK_CHANGED,
                "product_variant",
                updated.id,
                json!({
                    "variant_id": updated.id,
                    "product_id": updated.product_id,
                    "sku": updated.sku,
                    "previous_stock_quantity": stock_before,
                    "stock_quantity": updated.stock_quantity,
                    "previous_reserved_quantity": reserved,
                    "reserved_quantity": updated.reserved_quantity,
                    "available_stock": updated.available_stock(),
                    "reason": "manual_update",
                }),
            ),
        )
        .await?;

        let reason = input
            .stock_reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("manual_adjustment");
        audit::record_stock_change(
            &txn,
            actor,
            StockChangeEntry {
                variant_id: updated.id,
                product_id,
                sku: &updated.sku,
                reason,
                stock_before,
                stock_after: updated.stock_quantity,
                reserved_before: reserved,
                reserved_after: updated.reserved_quantity,
                order_id: None,
            },
        )
        .await?;
    }

    txn.commit().await?;
    Ok(updated.into())
}

pub async fn delete_variant(
    ctx: &AppContext,
    product_id: Uuid,
    variant_id: Uuid,
    actor: &AuditActor,
) -> Result<()> {
    let existing = product_variants::Entity::find_by_id(variant_id)
        .filter(product_variants::Column::ProductId.eq(product_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let txn = ctx.db.begin().await?;
    release_variants(
        &txn,
        vec![existing.id],
        "this variant has orders and cannot be deleted; set its stock to 0 to stop selling it",
    )
    .await?;
    product_variants::Entity::delete_by_id(existing.id)
        .exec(&txn)
        .await?;

    audit::record(
        &txn,
        actor,
        "variant.delete",
        "variant",
        existing.id.to_string(),
        json!({
            "product_id": product_id,
            "sku": { "before": existing.sku, "after": Value::Null },
            "title": { "before": existing.title, "after": Value::Null },
            "price_cents": { "before": existing.price_cents, "after": Value::Null },
            "stock_quantity": { "before": existing.stock_quantity, "after": Value::Null },
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(())
}

pub async fn save_product_image(
    ctx: &AppContext,
    product_id: Uuid,
    original_filename: &str,
    bytes: Vec<u8>,
    position: i32,
) -> Result<product_images::Model> {
    products::Entity::find_by_id(product_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let prefix = format!("products/{product_id}");
    let asset = media::upload_media(ctx, &prefix, original_filename, bytes, None).await?;

    let model = product_images::ActiveModel {
        id: Set(Uuid::new_v4()),
        product_id: Set(product_id),
        url: Set(asset.url),
        position: Set(position),
        created_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&ctx.db)
    .await?;

    Ok(model)
}

pub async fn attach_media_to_product(
    ctx: &AppContext,
    product_id: Uuid,
    media_id: Uuid,
    position: i32,
) -> Result<product_images::Model> {
    products::Entity::find_by_id(product_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let asset = media_assets::Entity::find_by_id(media_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let model = product_images::ActiveModel {
        id: Set(Uuid::new_v4()),
        product_id: Set(product_id),
        url: Set(asset.url),
        position: Set(position),
        created_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&ctx.db)
    .await?;

    Ok(model)
}

pub async fn reorder_product_images(
    ctx: &AppContext,
    product_id: Uuid,
    image_ids: Vec<Uuid>,
) -> Result<Vec<product_images::Model>> {
    for (idx, image_id) in image_ids.into_iter().enumerate() {
        if let Some(img) = product_images::Entity::find_by_id(image_id)
            .filter(product_images::Column::ProductId.eq(product_id))
            .one(&ctx.db)
            .await?
        {
            let mut active: product_images::ActiveModel = img.into();
            active.position = Set(idx as i32);
            active.update(&ctx.db).await?;
        }
    }

    let ordered = product_images::Entity::find()
        .filter(product_images::Column::ProductId.eq(product_id))
        .order_by_asc(product_images::Column::Position)
        .order_by_asc(product_images::Column::CreatedAt)
        .all(&ctx.db)
        .await?;
    Ok(ordered)
}

pub async fn delete_product_image(
    ctx: &AppContext,
    product_id: Uuid,
    image_id: Uuid,
) -> Result<()> {
    let image = product_images::Entity::find_by_id(image_id)
        .filter(product_images::Column::ProductId.eq(product_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    product_images::Entity::delete_by_id(image.id)
        .exec(&ctx.db)
        .await?;

    if let Some(rel_path) = image.url.strip_prefix("/media/") {
        let file_path = storage_base_path(ctx).join(rel_path);
        let _ = tokio::fs::remove_file(file_path).await;
    }

    Ok(())
}
