pub mod account;
pub mod auth;
pub mod carts;
pub mod checkout;
pub mod media;
pub mod products;
pub mod spa;
pub mod webhooks;

use loco_rs::prelude::*;
use serde::Serialize;

use crate::services::store_settings;

#[derive(Serialize)]
struct StorefrontStatus {
    service: String,
    api: String,
    status: String,
}

async fn status() -> Result<Response> {
    format::json(StorefrontStatus {
        service: "oxidstore".to_string(),
        api: "storefront-v1".to_string(),
        status: "ok".to_string(),
    })
}

async fn public_settings(State(ctx): State<AppContext>) -> Result<Response> {
    let settings = store_settings::get_settings(&ctx).await?;
    format::json(settings)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/storefront")
        .add("/status", get(status))
        .add("/settings", get(public_settings))
}
