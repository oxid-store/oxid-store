//! Shows the plugin storage of an `integration` plugin. The webhook runs one scenario per call, so
//! you can see each behavior with `curl`. The plugin never touches the database: it asks the core
//! through four host functions, and the core keeps the data apart for this plugin.

use extism_pdk::*;
use serde_json::{json, Value};

// Available because manifest.json asks for `capabilities.storage`. Without that, the store owner
// is not asked to approve it and the module does not load.
#[host_fn]
extern "ExtismHost" {
    fn store_get(key: String) -> String;
    fn store_set(body: String) -> String;
    fn store_delete(key: String) -> String;
    fn store_list(prefix: String) -> String;
}

// Every reply is JSON with "ok": true, or "ok": false and an "error" you can show or log.
fn parse(raw: String) -> Value {
    serde_json::from_str(&raw).unwrap_or(Value::Null)
}
fn get(key: &str) -> Value {
    parse(unsafe { store_get(key.to_string()) }.unwrap_or_default())
}
fn set(key: &str, value: Value) -> Value {
    parse(unsafe { store_set(json!({ "key": key, "value": value }).to_string()) }.unwrap_or_default())
}
fn del(key: &str) -> Value {
    parse(unsafe { store_delete(key.to_string()) }.unwrap_or_default())
}
fn list(prefix: &str) -> Value {
    parse(unsafe { store_list(prefix.to_string()) }.unwrap_or_default())
}

#[plugin_fn]
pub fn on_webhook(Json(input): Json<Value>) -> FnResult<Json<Value>> {
    // Always check who is calling: this address is public.
    let secret = input["config"]["webhook_secret"].as_str().unwrap_or("");
    if secret.is_empty() || input["headers"]["x-demo-secret"].as_str() != Some(secret) {
        return Ok(Json(json!({ "ok": false, "status": 401 })));
    }

    let body: Value = serde_json::from_str(input["body"].as_str().unwrap_or("{}"))?;
    let mut out = json!({});
    match body["op"].as_str().unwrap_or("") {
        // Write, read, list, delete, and a key the core refuses.
        "basic" => {
            out["set"] = set("counter", json!({ "n": 1 }));
            out["set_prefixed"] = set("cart:1", json!("a"));
            out["get"] = get("counter");
            out["get_missing"] = get("nope");
            out["list_all"] = list("");
            out["list_cart"] = list("cart:");
            out["delete"] = del("counter");
            out["delete_again"] = del("counter");
            out["bad_key"] = set("bad key!", json!(1));
        }
        // A value over 64 KB is refused.
        "big" => out["big"] = set("big", json!("x".repeat(70_000))),
        // Fills the quota (256 KB here) and shows the refusal.
        "quota" => {
            let mut stored = 0;
            let mut refused = Value::Null;
            for i in 0..50 {
                let reply = set(&format!("q{i}"), json!("x".repeat(60_000)));
                if reply["ok"] == true {
                    stored += 1;
                } else {
                    refused = reply;
                    break;
                }
            }
            out["stored"] = json!(stored);
            out["refused_with"] = refused;
        }
        // A run may make 500 storage calls; the next ones are refused.
        "flood" => {
            let mut last = Value::Null;
            for _ in 0..600 {
                last = get("counter");
                if last["ok"] == false {
                    break;
                }
            }
            out["last"] = last;
        }
        // Deletes what the other scenarios left behind.
        "clean" => {
            let items = list("");
            for item in items["items"].as_array().cloned().unwrap_or_default() {
                del(item["key"].as_str().unwrap_or(""));
            }
            out["cleaned"] = list("");
        }
        _ => out["error"] = json!("op must be basic, big, quota, flood or clean"),
    }
    Ok(Json(json!({ "ok": true, "response": out })))
}
