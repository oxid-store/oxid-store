pub mod after_sales;
pub mod ai;
pub mod audit_logs;
pub mod auth;
pub mod backups;
pub mod collections;
pub mod customers;
pub mod discounts;
pub mod email;
pub mod email_templates;
pub mod imports;
pub mod manufacturers;
pub mod mcp;
pub mod media;
pub mod orders;
pub mod plugins;
pub mod privacy;
pub mod products;
pub mod social_login;
pub mod reviews;
pub mod spa;
pub mod storefront_theme;
pub mod subscriptions;
pub mod system;
pub mod team;
pub mod webhooks;

use loco_rs::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
struct AdminStatus {
    service: String,
    api: String,
    status: String,
}

pub(crate) async fn status() -> Result<Response> {
    format::json(AdminStatus {
        service: "oxidstore".to_string(),
        api: "admin-v1".to_string(),
        status: "ok".to_string(),
    })
}
