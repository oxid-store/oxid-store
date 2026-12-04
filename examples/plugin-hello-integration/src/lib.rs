//! Smallest useful `integration` plugin: prepares a shipment when an order is paid, lets a carrier
//! update it through a webhook and runs a scheduled heartbeat.

use extism_pdk::*;
use serde_json::{json, Value};

#[plugin_fn]
pub fn on_event(Json(input): Json<Value>) -> FnResult<Json<Value>> {
    let mut actions = Vec::new();
    if input["event"]["type"] == "order.paid" {
        if let Some(number) = input["order"]["order_number"].as_str() {
            let carrier = input["config"]["carrier"].as_str().unwrap_or("Hello Carrier");
            actions.push(json!({
                "type": "upsert_shipment",
                "order_id": input["order"]["id"],
                "carrier": carrier,
                "tracking_code": format!("HELLO-{number}"),
                "status": "preparing",
                // The same event can arrive twice: the external id keeps one shipment.
                "external_id": format!("hello-{number}"),
            }));
        }
    }
    Ok(Json(json!({ "ok": true, "actions": actions })))
}

#[plugin_fn]
pub fn on_webhook(Json(input): Json<Value>) -> FnResult<Json<Value>> {
    let secret = input["config"]["webhook_secret"].as_str().unwrap_or("");
    // Always check who is calling: this address is public.
    if secret.is_empty() || input["headers"]["x-hello-secret"].as_str() != Some(secret) {
        return Ok(Json(json!({ "ok": false, "status": 401 })));
    }
    let body: Value = serde_json::from_str(input["body"].as_str().unwrap_or(""))?;
    let number = body["order_number"].as_str().unwrap_or("");
    Ok(Json(json!({
        "ok": true,
        "actions": [{
            "type": "upsert_shipment",
            "order_id": body["order_id"],
            "carrier": input["config"]["carrier"].as_str().unwrap_or("Hello Carrier"),
            "external_id": format!("hello-{number}"),
            "status": body["status"],
        }]
    })))
}

#[plugin_fn]
pub fn on_schedule(Json(input): Json<Value>) -> FnResult<Json<Value>> {
    info!("hello integration ran at {}", input["now"]);
    Ok(Json(json!({ "ok": true, "actions": [] })))
}
