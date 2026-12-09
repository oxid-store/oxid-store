use std::collections::HashMap;

use axum::{
    body::Bytes,
    extract::{Path, Query},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use loco_rs::prelude::*;
use serde_json::json;

use crate::{
    plugins::{self, traits::WebhookAction},
    services::{after_sales, audit::AuditActor, checkout, integrations},
};

pub(crate) async fn handle_plugin_webhook(
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response> {
    let mut header_map = HashMap::new();
    for (k, v) in &headers {
        if let Ok(val) = v.to_str() {
            header_map.insert(k.as_str().to_lowercase(), val.to_string());
        }
    }

    if integrations::find_active(&ctx, &slug).await?.is_some() {
        let (status, reply) =
            integrations::handle_webhook(&ctx, &slug, header_map, query, &body).await?;
        let status = StatusCode::from_u16(status).unwrap_or(StatusCode::OK);
        return Ok((status, axum::Json(reply)).into_response());
    }

    let (provider, canonical_slug, provider_config) =
        plugins::manager::resolve_payment_provider(&ctx, &slug).await?;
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
        WebhookAction::Refunded | WebhookAction::ChargebackOpened => {
            let disputed = result.action == WebhookAction::ChargebackOpened;
            let refund = after_sales::record_gateway_refund(
                &ctx,
                &result.external_id,
                disputed,
                &plugin_actor,
            )
            .await?;
            format::json(json!({
                "processed": true,
                "action": if disputed { "chargeback_opened" } else { "refunded" },
                "refund_id": refund.map(|r| r.id)
            }))
        }
        WebhookAction::Ignore => format::json(json!({
            "processed": true,
            "action": "ignore"
        })),
    }
}
