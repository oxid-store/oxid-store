pub mod account;
pub mod after_sales;
pub mod auth;
pub mod carts;
pub mod checkout;
pub mod media;
pub mod privacy;
pub mod products;
pub mod reviews;
pub mod spa;
pub mod subscriptions;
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

pub(crate) async fn status() -> Result<Response> {
    format::json(StorefrontStatus {
        service: "oxidstore".to_string(),
        api: "storefront-v1".to_string(),
        status: "ok".to_string(),
    })
}

pub(crate) async fn public_settings(State(ctx): State<AppContext>) -> Result<Response> {
    let mut settings = store_settings::get_settings(&ctx).await?;
    settings.customer_login_mode = crate::services::customer_login::mode(&ctx).await?;
    // Sign-in providers the theme may offer: on and complete. Nothing is listed otherwise.
    let mut body = serde_json::to_value(settings)?;
    body["social_logins"] = serde_json::json!(crate::services::social_login::public_providers(&ctx).await?);
    format::json(body)
}
