pub mod audit_logs;
pub mod auth;
pub mod collections;
pub mod customers;
pub mod discounts;
pub mod manufacturers;
pub mod mcp;
pub mod media;
pub mod orders;
pub mod plugins;
pub mod products;
pub mod spa;
pub mod storefront_theme;
pub mod system;
pub mod webhooks;

use loco_rs::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
struct AdminStatus {
    service: String,
    api: String,
    status: String,
}

async fn status() -> Result<Response> {
    format::json(AdminStatus {
        service: "oxidstore".to_string(),
        api: "admin-v1".to_string(),
        status: "ok".to_string(),
    })
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/status", get(status))
}
