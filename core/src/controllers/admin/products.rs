use axum::extract::{Multipart, Path, Query};
use loco_rs::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    catalog::{
        self, CreateProductInput, CreateVariantInput, ListProductsFilter, UpdateProductInput,
        UpdateVariantInput,
    },
};

async fn list(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListProductsFilter>,
) -> Result<Response> {
    let result = catalog::list_products(&ctx, false, filter).await?;
    format::json(result)
}

async fn create(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateProductInput>,
) -> Result<Response> {
    let product = catalog::create_product(&ctx, input, &admin.audit_actor()).await?;
    format::json(product)
}

async fn get_one(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let product = catalog::get_product_by_id(&ctx, id).await?;
    format::json(product)
}

async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateProductInput>,
) -> Result<Response> {
    let product = catalog::update_product(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(product)
}

async fn remove(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    catalog::delete_product(&ctx, id, &admin.audit_actor()).await?;
    format::empty()
}

async fn create_variant(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<CreateVariantInput>,
) -> Result<Response> {
    let variant = catalog::create_variant(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(variant)
}

async fn update_variant(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path((id, variant_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateVariantInput>,
) -> Result<Response> {
    let variant =
        catalog::update_variant(&ctx, id, variant_id, input, &admin.audit_actor()).await?;
    format::json(variant)
}

async fn delete_variant(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path((id, variant_id)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    catalog::delete_variant(&ctx, id, variant_id, &admin.audit_actor()).await?;
    format::empty()
}

async fn upload_image(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<Response> {
    let mut file_name: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut position: i32 = 0;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| Error::BadRequest(format!("invalid multipart payload: {e}")))?
    {
        match field.name() {
            Some("position") => {
                if let Ok(text) = field.text().await {
                    if let Ok(parsed) = text.trim().parse::<i32>() {
                        position = parsed;
                    }
                }
            }
            Some("file") => {
                file_name = field.file_name().map(ToString::to_string);
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| Error::BadRequest(format!("failed to read file bytes: {e}")))?;
                file_bytes = Some(data.to_vec());
            }
            _ => {}
        }
    }

    let original_name =
        file_name.ok_or_else(|| Error::BadRequest("multipart field 'file' is required".to_string()))?;
    let bytes =
        file_bytes.ok_or_else(|| Error::BadRequest("multipart field 'file' is required".to_string()))?;

    let image = catalog::save_product_image(&ctx, id, &original_name, bytes, position).await?;
    format::json(image)
}

#[derive(Deserialize)]
struct AttachMediaInput {
    media_id: Uuid,
    position: Option<i32>,
}

async fn attach_image(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<AttachMediaInput>,
) -> Result<Response> {
    let image =
        catalog::attach_media_to_product(&ctx, id, input.media_id, input.position.unwrap_or(0))
            .await?;
    format::json(image)
}

#[derive(Deserialize)]
struct ReorderImagesInput {
    image_ids: Vec<Uuid>,
}

async fn reorder_images(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReorderImagesInput>,
) -> Result<Response> {
    let images = catalog::reorder_product_images(&ctx, id, input.image_ids).await?;
    format::json(images)
}

async fn delete_image(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path((id, image_id)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    catalog::delete_product_image(&ctx, id, image_id).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/products")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{id}", get(get_one))
        .add("/{id}", put(update))
        .add("/{id}", delete(remove))
        .add("/{id}/variants", post(create_variant))
        .add("/{id}/variants/{variant_id}", put(update_variant))
        .add("/{id}/variants/{variant_id}", delete(delete_variant))
        .add("/{id}/images", post(upload_image))
        .add("/{id}/images/attach", post(attach_image))
        .add("/{id}/images/reorder", put(reorder_images))
        .add("/{id}/images/{image_id}", delete(delete_image))
}
