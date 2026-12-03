use std::io::{Cursor, Read};

use loco_rs::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zip::ZipArchive;

const ALLOWED_TYPES: [&str; 5] = ["payment", "shipping", "storage", "address", "event_hook"];
const MAX_AGENTS_MD_BYTES: u64 = 64 * 1024;
const WASM_MAGIC: [u8; 4] = [0x00, 0x61, 0x73, 0x6d]; // \0asm

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConfigField {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub field_type: String, // text | password | boolean | number | select
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub secret: bool,
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginManifest {
    pub slug: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(rename = "type")]
    pub plugin_type: String,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub config_schema: Vec<ConfigField>,
    /// Conteúdo do `AGENTS.md` opcional do pacote: instruções para quem integra o plugin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents_md: Option<String>,
}

pub struct ExtractedPluginPackage {
    pub manifest: PluginManifest,
    pub manifest_raw: Vec<u8>,
    pub wasm_bytes: Vec<u8>,
}

/// Funções que o `plugin.wasm` precisa exportar para cada tipo.
pub fn required_exports(plugin_type: &str) -> &'static [&'static str] {
    match plugin_type {
        "payment" => &["create_payment", "handle_webhook"],
        "shipping" => &["calculate_rates"],
        "storage" => &["upload_object", "delete_object"],
        "address" => &["lookup_address"],
        _ => &[],
    }
}

fn validate_slug(slug: &str) -> Result<()> {
    let valid = !slug.is_empty()
        && slug.len() <= 64
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

    if !valid || slug == "pix-mock" || slug == "local-storage" {
        return Err(Error::BadRequest(format!(
            "invalid or reserved plugin slug '{slug}' (use lowercase a-z, 0-9 and '-')"
        )));
    }
    Ok(())
}

/// Valida e extrai `manifest.json` e `plugin.wasm` de um pacote `.zip` / `.oxid`.
pub fn parse_plugin_zip(bytes: Vec<u8>) -> Result<ExtractedPluginPackage> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor)
        .map_err(|e| Error::BadRequest(format!("invalid .zip/.oxid archive: {e}")))?;

    let mut manifest_raw: Option<Vec<u8>> = None;
    let mut wasm_bytes: Option<Vec<u8>> = None;

    let mut agents_md: Option<String> = None;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| Error::BadRequest(format!("failed to read archive entry: {e}")))?;

        let name = file.name().trim_start_matches("./").to_string();
        if name.contains("..") {
            return Err(Error::BadRequest(
                "archive contains unsafe path traversal".to_string(),
            ));
        }

        if name == "manifest.json" || name.ends_with("/manifest.json") {
            let mut buf = Vec::new();
            file.read_to_end(&mut buf)
                .map_err(|e| Error::BadRequest(format!("failed to read manifest.json: {e}")))?;
            manifest_raw = Some(buf);
        } else if name == "plugin.wasm" || name.ends_with("/plugin.wasm") {
            let mut buf = Vec::new();
            file.read_to_end(&mut buf)
                .map_err(|e| Error::BadRequest(format!("failed to read plugin.wasm: {e}")))?;
            wasm_bytes = Some(buf);
        } else if name == "AGENTS.md" || name.ends_with("/AGENTS.md") {
            let mut text = String::new();
            file.take(MAX_AGENTS_MD_BYTES + 1)
                .read_to_string(&mut text)
                .map_err(|e| Error::BadRequest(format!("failed to read AGENTS.md: {e}")))?;
            if text.len() as u64 > MAX_AGENTS_MD_BYTES {
                return Err(Error::BadRequest("AGENTS.md exceeds 64 KB".to_string()));
            }
            agents_md = Some(text);
        }
    }

    let manifest_raw = manifest_raw
        .ok_or_else(|| Error::BadRequest("package is missing manifest.json".to_string()))?;
    let wasm_bytes = wasm_bytes
        .ok_or_else(|| Error::BadRequest("package is missing plugin.wasm".to_string()))?;

    if wasm_bytes.len() < 8 || wasm_bytes[..4] != WASM_MAGIC {
        return Err(Error::BadRequest(
            "plugin.wasm is not a valid WebAssembly module".to_string(),
        ));
    }

    let mut manifest: PluginManifest = serde_json::from_slice(&manifest_raw)
        .map_err(|e| Error::BadRequest(format!("invalid manifest.json: {e}")))?;

    // Só o arquivo do pacote vale; um `agents_md` escrito no manifest.json é descartado.
    manifest.agents_md = agents_md;

    validate_slug(&manifest.slug)?;

    if !ALLOWED_TYPES.contains(&manifest.plugin_type.as_str()) {
        return Err(Error::BadRequest(format!(
            "invalid plugin type '{}'. Allowed: payment, shipping, storage, address, event_hook",
            manifest.plugin_type
        )));
    }

    Ok(ExtractedPluginPackage {
        manifest,
        manifest_raw,
        wasm_bytes,
    })
}
