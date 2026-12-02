use axum::extract::{Path, Query};
use loco_rs::prelude::*;

use crate::services::{
    catalog::{self, ListProductsFilter},
    collections,
};

async fn list(
    State(ctx): State<AppContext>,
    Query(filter): Query<ListProductsFilter>,
) -> Result<Response> {
    let result = catalog::list_products(&ctx, true, filter).await?;
    format::json(result)
}

async fn get_by_slug(
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
) -> Result<Response> {
    let product = catalog::get_active_product_by_slug(&ctx, &slug).await?;
    format::json(product)
}

async fn list_collections(State(ctx): State<AppContext>) -> Result<Response> {
    let items = collections::list_collections(&ctx).await?;
    format::json(items)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/storefront")
        .add("/collections", get(list_collections))
        .add("/products", get(list))
        .add("/products/{slug}", get(get_by_slug))
}
