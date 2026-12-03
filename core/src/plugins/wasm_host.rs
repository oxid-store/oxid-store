use std::{collections::HashMap, path::PathBuf, time::Duration};

use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine};
use extism::{Manifest, Plugin, Wasm};
use loco_rs::{Error, Result};
use serde_json::{json, Value};

use crate::plugins::traits::{
    AddressLookup, OrderPaymentContext, PaymentIntent, PaymentProvider, ShippingItem, ShippingProvider,
    ShippingRate, StorageProvider, StoredObject, WebhookResult,
};

const WASM_EXEC_TIMEOUT_MS: u64 = 10_000;
const WASM_MAX_MEMORY_PAGES: u32 = 1024; // 64 MB max linear memory per plugin call
const BLOCKED_METADATA_HOSTS: [&str; 4] = [
    "169.254.169.254",
    "metadata.google.internal",
    "metadata.goog",
    "100.100.100.200",
];

/// Executa uma função exportada em um módulo Wasm/Extism dentro de `spawn_blocking`
/// com sandbox HTTP restrito aos domínios declarados em `permissions`.
pub(crate) async fn call_extism_json(
    wasm_path: PathBuf,
    allowed_hosts: Vec<String>,
    function_name: String,
    payload: Value,
) -> Result<Value> {
    let input_str = serde_json::to_string(&payload)
        .map_err(|e| Error::string(&format!("failed to serialize plugin input: {e}")))?;

    tokio::task::spawn_blocking(move || {
        let mut manifest = Manifest::new([Wasm::file(&wasm_path)])
            .with_timeout(Duration::from_millis(WASM_EXEC_TIMEOUT_MS))
            .with_memory_max(WASM_MAX_MEMORY_PAGES);

        if !allowed_hosts.is_empty() {
            // Extism compara apenas o hostname (sem `:porta`); também bloqueamos hosts de metadata cloud (SSRF).
            let normalized: Vec<String> = allowed_hosts
                .into_iter()
                .map(|h| h.split(':').next().unwrap_or(&h).trim().to_ascii_lowercase())
                .filter(|h| !h.is_empty() && !BLOCKED_METADATA_HOSTS.contains(&h.as_str()))
                .collect();
            if !normalized.is_empty() {
                manifest = manifest.with_allowed_hosts(normalized.into_iter());
            }
        }

        let mut plugin = Plugin::new(&manifest, [], true)
            .map_err(|e| Error::string(&format!("failed to load wasm plugin: {e}")))?;

        let raw_output = plugin
            .call::<&str, String>(&function_name, &input_str)
            .map_err(|e| {
                // Exibe a causa raiz amigável no toast do Admin (ex.: Connection refused, 403, 404)
                let root = e.root_cause().to_string();
                Error::BadRequest(format!("wasm plugin '{function_name}' failed: {root}"))
            })?;

        serde_json::from_str::<Value>(&raw_output).map_err(|e| {
            Error::string(&format!(
                "wasm plugin '{function_name}' returned invalid JSON: {e}"
            ))
        })
    })
    .await
    .map_err(|e| Error::string(&format!("wasm plugin task panicked: {e}")))?
}

pub struct ExtismPaymentProvider {
    pub slug: String,
    pub wasm_path: PathBuf,
    pub allowed_hosts: Vec<String>,
}

#[async_trait]
impl PaymentProvider for ExtismPaymentProvider {
    fn slug(&self) -> &'static str {
        // Retorna um identificador genérico; o slug real do plugin é persistido pelo chamador
        "extism-wasm"
    }

    async fn create_payment(
        &self,
        order_ctx: OrderPaymentContext,
        config: Value,
    ) -> Result<PaymentIntent> {
        let input = json!({
            "order": order_ctx,
            "config": config,
        });

        let out = call_extism_json(
            self.wasm_path.clone(),
            self.allowed_hosts.clone(),
            "create_payment".to_string(),
            input,
        )
        .await?;

        serde_json::from_value::<PaymentIntent>(out)
            .map_err(|e| Error::string(&format!("invalid PaymentIntent from wasm plugin: {e}")))
    }

    async fn handle_webhook(
        &self,
        headers: HashMap<String, String>,
        body: Vec<u8>,
        config: Value,
    ) -> Result<WebhookResult> {
        let body_text = String::from_utf8_lossy(&body).to_string();
        let input = json!({
            "headers": headers,
            "body": body_text,
            "config": config,
        });

        let out = call_extism_json(
            self.wasm_path.clone(),
            self.allowed_hosts.clone(),
            "handle_webhook".to_string(),
            input,
        )
        .await?;

        serde_json::from_value::<WebhookResult>(out)
            .map_err(|e| Error::string(&format!("invalid WebhookResult from wasm plugin: {e}")))
    }
}

pub struct ExtismShippingProvider {
    pub slug: String,
    pub wasm_path: PathBuf,
    pub allowed_hosts: Vec<String>,
}

#[async_trait]
impl ShippingProvider for ExtismShippingProvider {
    fn slug(&self) -> &'static str {
        "extism-wasm"
    }

    async fn calculate_rates(
        &self,
        origin_zip: String,
        dest_zip: String,
        items: Vec<ShippingItem>,
        config: Value,
    ) -> Result<Vec<ShippingRate>> {
        let input = json!({
            "origin_zip": origin_zip,
            "dest_zip": dest_zip,
            "items": items,
            "config": config,
        });

        let out = call_extism_json(
            self.wasm_path.clone(),
            self.allowed_hosts.clone(),
            "calculate_rates".to_string(),
            input,
        )
        .await?;

        serde_json::from_value::<Vec<ShippingRate>>(out)
            .map_err(|e| Error::string(&format!("invalid ShippingRate[] from wasm plugin: {e}")))
    }
}

/// Carrega o módulo no sandbox, sem rede e sem chamar funções, e devolve os exports ausentes.
pub async fn missing_exports(wasm: Vec<u8>, required: &'static [&'static str]) -> Result<Vec<String>> {
    tokio::task::spawn_blocking(move || {
        let manifest = Manifest::new([Wasm::data(wasm)])
            .with_timeout(Duration::from_millis(WASM_EXEC_TIMEOUT_MS))
            .with_memory_max(WASM_MAX_MEMORY_PAGES);
        let plugin = Plugin::new(&manifest, [], true)
            .map_err(|e| Error::BadRequest(format!("failed to load wasm plugin: {e}")))?;
        Ok(required
            .iter()
            .filter(|name| !plugin.function_exists(name))
            .map(|name| (*name).to_string())
            .collect())
    })
    .await
    .map_err(|e| Error::string(&format!("wasm inspection task panicked: {e}")))?
}

/// Consulta um plugin do tipo `address`. `None` significa código postal não encontrado.
pub async fn lookup_address(
    wasm_path: PathBuf,
    allowed_hosts: Vec<String>,
    zip: String,
    config: Value,
) -> Result<Option<AddressLookup>> {
    let input = json!({ "zip": zip, "config": config });
    let out = call_extism_json(wasm_path, allowed_hosts, "lookup_address".to_string(), input).await?;

    serde_json::from_value::<Option<AddressLookup>>(out)
        .map_err(|e| Error::string(&format!("invalid AddressLookup from wasm plugin: {e}")))
}

pub struct ExtismStorageProvider {
    pub slug: String,
    pub wasm_path: PathBuf,
    pub allowed_hosts: Vec<String>,
}

#[async_trait]
impl StorageProvider for ExtismStorageProvider {
    fn slug(&self) -> &'static str {
        "extism-wasm"
    }

    async fn upload(
        &self,
        key: String,
        content_type: String,
        bytes: Vec<u8>,
        config: Value,
    ) -> Result<StoredObject> {
        let now = chrono::Utc::now();
        let input = json!({
            "key": key,
            "content_type": content_type,
            "data_base64": STANDARD.encode(&bytes),
            "amz_date": now.format("%Y%m%dT%H%M%SZ").to_string(),
            "date_stamp": now.format("%Y%m%d").to_string(),
            "config": config,
        });

        let out = call_extism_json(
            self.wasm_path.clone(),
            self.allowed_hosts.clone(),
            "upload_object".to_string(),
            input,
        )
        .await?;

        serde_json::from_value::<StoredObject>(out)
            .map_err(|e| Error::string(&format!("invalid StoredObject from wasm plugin: {e}")))
    }

    async fn delete(&self, key: String, config: Value) -> Result<()> {
        let now = chrono::Utc::now();
        let input = json!({
            "key": key,
            "amz_date": now.format("%Y%m%dT%H%M%SZ").to_string(),
            "date_stamp": now.format("%Y%m%d").to_string(),
            "config": config,
        });

        let _ = call_extism_json(
            self.wasm_path.clone(),
            self.allowed_hosts.clone(),
            "delete_object".to_string(),
            input,
        )
        .await?;

        Ok(())
    }
}
