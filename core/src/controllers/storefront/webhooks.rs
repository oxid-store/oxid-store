use std::collections::HashMap;

use axum::{body::Bytes, extract::Path, http::HeaderMap};
use loco_rs::prelude::*;
use serde_json::json;

use crate::{
    plugins::{self, traits::WebhookAction},
    services::{audit::AuditActor, checkout},
};

async fn handle_plugin_webhook(
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response> {
    let (provider, canonical_slug, provider_config) =
        plugins::manager::resolve_payment_provider(&ctx, &slug).await?;

    let mut header_map = HashMap::new();
    for (k, v) in &headers {
        if let Ok(val) = v.to_str() {
            header_map.insert(k.as_str().to_lowercase(), val.to_string());
        }
    }

    let result = provider
        .handle_webhook(header_map, body.to_vec(), provider_config)
        .await?;

    let plugin_actor = AuditActor::plugin(&canonical_slug);
    match result.action {
        WebhookAction::MarkPaid => {
            let order = checkout::confirm_payment_by_external_id(
                &ctx,
                &result.external_id,
                &plugin_actor,
            )
            .await?;
            format::json(json!({
                "processed": true,
                "action": "mark_paid",
                "order_id": order.id,
                "status": order.status
            }))
        }
        WebhookAction::MarkCanceled => {
            let order = checkout::cancel_order_by_external_id(
                &ctx,
                &result.external_id,
                &plugin_actor,
            )
            .await?;
            format::json(json!({
                "processed": true,
                "action": "mark_canceled",
                "order_id": order.id,
                "status": order.status
            }))
        }
        WebhookAction::Ignore => format::json(json!({
            "processed": true,
            "action": "ignore"
        })),
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/webhooks/plugins")
        .add("/{slug}", post(handle_plugin_webhook))
}
