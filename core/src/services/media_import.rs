//! Image ingestion for AI agents (MCP): base64 payloads, remote URLs and multipart files,
//! with optional attachment to a product or variant in the same call.

use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    time::Duration,
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use loco_rs::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use ureq::{
    config::Config,
    http::Uri,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
    Agent,
};
use uuid::Uuid;

use crate::services::{audit::AuditActor, catalog, media};

/// Largest image accepted from a file upload or a remote URL.
pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
/// Largest image accepted inline as base64 (it travels inside the JSON-RPC body).
pub const MAX_INLINE_IMAGE_BYTES: usize = 5 * 1024 * 1024;

const FETCH_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ImportTarget {
    pub alt_text: Option<String>,
    /// Attach the new asset to this product's gallery.
    pub product_id: Option<Uuid>,
    /// Gallery order (0 = cover).
    pub position: Option<i32>,
    /// Also set the asset as this variant's image. Requires `product_id`.
    pub variant_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UploadMediaArgs {
    pub filename: Option<String>,
    pub data_base64: Option<String>,
    pub source_url: Option<String>,
    #[serde(flatten)]
    pub target: ImportTarget,
}

fn bad(message: impl Into<String>) -> Error {
    Error::BadRequest(message.into())
}

/// Identifies the image format from its magic bytes. The client's file name is not trusted.
fn sniff_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" && matches!(&bytes[8..12], b"avif" | b"avis")
    {
        Some("avif")
    } else {
        None
    }
}

fn normalized_filename(requested: Option<&str>, ext: &str) -> String {
    let name = requested
        .and_then(|n| n.rsplit(['/', '\\']).next())
        .unwrap_or_default();
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let stem: String = stem.chars().filter(|c| !c.is_control()).take(120).collect();
    let stem = stem.trim();
    let stem = if stem.is_empty() { "image" } else { stem };
    format!("{stem}.{ext}")
}

fn decode_inline(data: &str) -> Result<Vec<u8>> {
    // Accepts both raw base64 and `data:image/png;base64,...`.
    let payload = match data.split_once(',') {
        Some((head, body)) if head.starts_with("data:") => body,
        _ => data,
    };
    let compact: String = payload.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if compact.len() / 4 * 3 > MAX_INLINE_IMAGE_BYTES + 2 {
        return Err(bad("inline image is larger than 5 MB; use source_url or POST /api/v1/mcp/media"));
    }
    STANDARD
        .decode(compact)
        .map_err(|e| bad(format!("invalid base64 in 'data_base64': {e}")))
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b == 18 || b == 19)))
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_public_v4(v4);
    }
    let s = ip.segments();
    // Only global unicast (2000::/3), minus Teredo, documentation and 6to4.
    (s[0] & 0xE000) == 0x2000
        && !(s[0] == 0x2001 && (s[1] == 0 || s[1] == 0x0db8))
        && s[0] != 0x2002
}

pub(crate) fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => is_public_v6(v6),
    }
}

/// Rejects hosts that resolve to non-public addresses (SSRF). Filtering inside the resolver means
/// the address that is checked is the address that gets connected.
#[derive(Debug, Default)]
pub(crate) struct PublicOnlyResolver(DefaultResolver);

impl Resolver for PublicOnlyResolver {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> std::result::Result<ResolvedSocketAddrs, ureq::Error> {
        let resolved = self.0.resolve(uri, config, timeout)?;
        if resolved.iter().all(|addr| is_public_ip(addr.ip())) {
            Ok(resolved)
        } else {
            Err(ureq::Error::HostNotFound)
        }
    }
}

fn fetch_blocking(url: &str) -> Result<Vec<u8>> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(bad("'source_url' must start with http:// or https://"));
    }
    let config = Agent::config_builder()
        .timeout_global(Some(FETCH_TIMEOUT))
        .max_redirects(0)
        .max_redirects_will_error(false)
        // A proxy would resolve names on its side and bypass the address filter.
        .proxy(None)
        .build();
    let agent = Agent::with_parts(config, DefaultConnector::default(), PublicOnlyResolver::default());

    let mut response = agent
        .get(url)
        .header("User-Agent", "OxidStore-MediaImport")
        .call()
        .map_err(|e| bad(format!("could not download 'source_url' (public hosts only): {e}")))?;

    if !response.status().is_success() {
        return Err(bad(format!(
            "'source_url' answered HTTP {} (redirects are not followed)",
            response.status().as_u16()
        )));
    }

    response
        .body_mut()
        .with_config()
        .limit(MAX_IMAGE_BYTES as u64)
        .read_to_vec()
        .map_err(|e| bad(format!("failed to read 'source_url' (limit 10 MB): {e}")))
}

async fn fetch_remote(url: String) -> Result<Vec<u8>> {
    tokio::task::spawn_blocking(move || fetch_blocking(&url))
        .await
        .map_err(|e| bad(format!("download task failed: {e}")))?
}

/// Fails early, so a wrong id does not leave an orphan file in storage.
async fn check_target(ctx: &AppContext, target: &ImportTarget) -> Result<()> {
    match (target.product_id, target.variant_id) {
        (None, Some(_)) => Err(bad("'variant_id' requires 'product_id'")),
        (None, None) => Ok(()),
        (Some(product_id), variant_id) => {
            let product = serde_json::to_value(catalog::get_product_by_id(ctx, product_id).await?)?;
            let Some(variant_id) = variant_id else {
                return Ok(());
            };
            let wanted = variant_id.to_string();
            let found = product["variants"]
                .as_array()
                .is_some_and(|list| list.iter().any(|v| v["id"] == wanted.as_str()));
            if found {
                Ok(())
            } else {
                Err(bad("'variant_id' does not belong to 'product_id'"))
            }
        }
    }
}

/// Stores the image in the active storage provider and applies the requested attachments.
pub async fn import_bytes(
    ctx: &AppContext,
    filename: Option<&str>,
    bytes: Vec<u8>,
    target: ImportTarget,
    actor: &AuditActor,
) -> Result<Value> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(bad("image is larger than 10 MB"));
    }
    let ext = sniff_extension(&bytes)
        .ok_or_else(|| bad("content is not a supported image (png, jpg, gif, webp, avif)"))?;
    check_target(ctx, &target).await?;

    let name = normalized_filename(filename, ext);
    let asset = media::upload_media(ctx, "gallery", &name, bytes, target.alt_text.clone()).await?;

    if let Some(product_id) = target.product_id {
        catalog::attach_media_to_product(ctx, product_id, asset.id, target.position.unwrap_or(0))
            .await?;
        if let Some(variant_id) = target.variant_id {
            let input = serde_json::from_value(json!({ "image_url": asset.url.clone() }))?;
            catalog::update_variant(ctx, product_id, variant_id, input, actor).await?;
        }
    }

    Ok(json!({
        "media": asset,
        "attached_to_product": target.product_id,
        "set_on_variant": target.variant_id,
    }))
}

/// Entry point of the `upload_media` MCP tool.
pub async fn upload_from_args(
    ctx: &AppContext,
    args: UploadMediaArgs,
    actor: &AuditActor,
) -> Result<Value> {
    let (bytes, fallback_name) = match (args.data_base64, args.source_url) {
        (Some(data), None) => (decode_inline(&data)?, None),
        (None, Some(url)) => {
            let path = url.split(['?', '#']).next().unwrap_or_default();
            let name = path.rsplit('/').next().map(ToString::to_string);
            (fetch_remote(url).await?, name)
        }
        _ => return Err(bad("send exactly one of 'data_base64' or 'source_url'")),
    };
    let name = args.filename.or(fallback_name);
    import_bytes(ctx, name.as_deref(), bytes, args.target, actor).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_non_public_addresses() {
        for ip in [
            "127.0.0.1", "10.0.0.5", "172.16.3.1", "192.168.0.14", "169.254.169.254", "100.64.0.1",
            "0.0.0.0", "255.255.255.255", "::1", "::", "fe80::1", "fc00::1", "::ffff:127.0.0.1",
            "2002:7f00:1::", "64:ff9b::a00:1",
        ] {
            assert!(!is_public_ip(ip.parse().unwrap()), "{ip} must be blocked");
        }
        for ip in ["8.8.8.8", "93.184.216.34", "2606:4700:4700::1111"] {
            assert!(is_public_ip(ip.parse().unwrap()), "{ip} must be allowed");
        }
    }

    #[test]
    fn sniffs_images_and_rejects_other_content() {
        assert_eq!(sniff_extension(b"\x89PNG\r\n\x1a\nrest"), Some("png"));
        assert_eq!(sniff_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(sniff_extension(b"RIFF0000WEBPVP8 "), Some("webp"));
        assert_eq!(sniff_extension(b"<svg onload=alert(1)>"), None);
    }

    #[test]
    fn filename_takes_the_real_extension_and_drops_paths() {
        assert_eq!(normalized_filename(Some("../../etc/photo.exe"), "png"), "photo.png");
        assert_eq!(normalized_filename(None, "jpg"), "image.jpg");
    }

    #[test]
    fn decodes_data_urls() {
        assert_eq!(decode_inline("data:image/png;base64,aGk=").unwrap(), b"hi");
        assert!(decode_inline("not base64!").is_err());
    }

    #[test]
    fn refuses_to_download_from_loopback() {
        assert!(fetch_blocking("http://127.0.0.1:5150/_ping").is_err());
        assert!(fetch_blocking("file:///etc/passwd").is_err());
    }
}
