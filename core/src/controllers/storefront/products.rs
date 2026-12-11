use axum::extract::{Path, Query};
use loco_rs::prelude::*;

use crate::services::{
    catalog::{self, ListProductsFilter},
    collections, manufacturers,
};

pub(crate) async fn list(
    State(ctx): State<AppContext>,
    Query(filter): Query<ListProductsFilter>,
) -> Result<Response> {
    let result = catalog::list_storefront_products(&ctx, filter).await?;
    format::json(result)
}

#[derive(serde::Deserialize)]
pub(crate) struct PreviewQuery {
    preview: Option<String>,
}

pub(crate) async fn get_by_slug(
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Query(query): Query<PreviewQuery>,
) -> Result<Response> {
    if let Some(token) = query.preview {
        let product = catalog::get_preview_product_by_slug(&ctx, &slug, &token).await?;
        let mut response = format::json(product)?;
        response.headers_mut().insert(
            axum::http::header::CACHE_CONTROL,
            axum::http::HeaderValue::from_static("no-store"),
        );
        return Ok(response);
    }
    let product = catalog::get_storefront_product_by_slug(&ctx, &slug).await?;
    format::json(product)
}

pub(crate) async fn list_collections(State(ctx): State<AppContext>) -> Result<Response> {
    let items = collections::list_collections(&ctx).await?;
    format::json(items)
}

pub(crate) async fn list_manufacturers(State(ctx): State<AppContext>) -> Result<Response> {
    let items = manufacturers::list_storefront_manufacturers(&ctx).await?;
    format::json(items)
}
