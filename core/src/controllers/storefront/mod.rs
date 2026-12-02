pub mod auth;
pub mod carts;
pub mod checkout;
pub mod media;
pub mod products;
pub mod spa;
pub mod webhooks;

use loco_rs::prelude::*;
use serde::Serialize;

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

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/storefront")
        .add("/status", get(status))
}
