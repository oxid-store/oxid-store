use std::path::{Component, PathBuf};

use axum::{
    extract::Path,
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
};
use loco_rs::prelude::*;
use rust_embed::RustEmbed;

use crate::services::{seo, themes};

#[derive(RustEmbed)]
#[folder = "../storefront/dist"]
struct StorefrontAssets;

pub fn storefront_dir() -> PathBuf {
    crate::services::storage::themes_dir()
}

fn sanitize_relative(path: &str) -> Option<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in std::path::Path::new(path).components() {
        match comp {
            // O histórico de temas mora dentro da pasta servida e nunca é público.
            Component::Normal(part) if part == crate::services::themes::HISTORY_DIR => return None,
            // The e-mail templates of the theme are read by the core, not served.
            Component::Normal(part) if clean.as_os_str().is_empty() && part == crate::services::email_theme::DIR => {
                return None
            }
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(clean)
}

fn is_immutable_asset(target: &str) -> bool {
    target.starts_with("store-assets/")
        || target.starts_with("assets/")
        || target.starts_with("_astro/")
        || target.starts_with("_next/static/")
}

fn build_static_response(bytes: Vec<u8>, content_type: String, cache: &str, is_html: bool) -> Response {
    let mut builder = axum::http::Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, cache)
        .header("x-content-type-options", "nosniff")
        .header("referrer-policy", "strict-origin-when-cross-origin");
    if is_html {
        builder = builder.header("x-frame-options", "SAMEORIGIN");
    }
    builder
        .body(axum::body::Body::from(bytes))
        .unwrap_or_else(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Response error").into_response())
}

fn serve_disk_file(file_path: &std::path::Path, target_label: &str) -> Option<Response> {
    let bytes = std::fs::read(file_path).ok()?;
    let mime = mime_guess::from_path(file_path).first_or_octet_stream();
    let cache = if is_immutable_asset(target_label) {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let is_html = mime.type_() == "text" && mime.subtype() == "html";
    Some(build_static_response(bytes, mime.as_ref().to_string(), cache, is_html))
}

/// The HTML shell of the active theme, used for every page of the storefront.
fn theme_index() -> Option<Vec<u8>> {
    let custom = storefront_dir().join("index.html");
    if custom.is_file() {
        return std::fs::read(custom).ok();
    }
    StorefrontAssets::get("index.html").map(|f| f.data.into_owned())
}

/// Pages the active theme declares in its `theme.json`.
fn theme_pages() -> Vec<themes::ThemePage> {
    let custom = storefront_dir();
    let raw = if custom.join("index.html").is_file() {
        std::fs::read(custom.join(themes::THEME_FILE)).ok()
    } else {
        StorefrontAssets::get(themes::THEME_FILE).map(|f| f.data.into_owned())
    };
    raw.map(|raw| themes::parse_pages(&raw)).unwrap_or_default()
}

/// A static file of the active theme. `None` means the path is a page.
fn serve_file(target: &str) -> Option<Response> {
    // Neither the theme history nor the e-mail templates are public, built-in or on disk.
    sanitize_relative(target)?;
    // 1. Custom Storefront override on disk (storage/themes/index.html)
    let custom_root = storefront_dir();
    if custom_root.join("index.html").is_file() {
        let candidate = custom_root.join(sanitize_relative(target)?);
        return candidate
            .is_file()
            .then(|| serve_disk_file(&candidate, target))
            .flatten();
    }

    // 2. Fallback to built-in rust-embed Storefront
    let file = StorefrontAssets::get(target)?;
    let mime = mime_guess::from_path(target).first_or_octet_stream();
    let cache = if is_immutable_asset(target) {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let is_html = mime.type_() == "text" && mime.subtype() == "html";
    Some(build_static_response(
        file.data.into_owned(),
        mime.as_ref().to_string(),
        cache,
        is_html,
    ))
}

async fn serve_page(ctx: &AppContext, path: &str) -> Response {
    let Some(bytes) = theme_index() else {
        return (
            StatusCode::NOT_FOUND,
            "Storefront SPA not built. Run `npm run build` inside storefront/.",
        )
            .into_response();
    };
    let mut status = StatusCode::OK;
    let html = match (std::str::from_utf8(&bytes), seo::page(ctx, path, &theme_pages()).await) {
        (Ok(html), Ok(meta)) => {
            if meta.not_found {
                status = StatusCode::NOT_FOUND;
            }
            seo::inject(html, &meta).into_bytes()
        }
        // The store must open even when its metadata cannot be built.
        (_, Err(err)) => {
            tracing::warn!(error = %err, "storefront page served without metadata");
            bytes
        }
        (Err(_), Ok(_)) => bytes,
    };
    let mut response = build_static_response(
        html,
        "text/html; charset=utf-8".to_string(),
        "no-cache",
        true,
    );
    *response.status_mut() = status;
    response
}

async fn serve_asset(ctx: &AppContext, path: &str, headers: &HeaderMap) -> Response {
    let trimmed = path.trim_start_matches('/');

    // Never shadow API, Admin, Media, or health routes
    if trimmed == "admin"
        || trimmed.starts_with("admin/")
        || trimmed.starts_with("api/")
        || trimmed.starts_with("media/")
        || trimmed == "_ping"
        || trimmed == "_health"
    {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    if !trimmed.is_empty() && trimmed != "index.html" {
        if let Some(response) = serve_file(trimmed) {
            // Only the browser sends this header, and only for a service worker a theme must not provide.
            if headers.get("service-worker").is_some_and(|v| v == "script") {
                return (StatusCode::NOT_FOUND, "Not Found").into_response();
            }
            return response;
        }
    }
    serve_page(ctx, trimmed).await
}

pub(crate) async fn store_index(State(ctx): State<AppContext>, headers: HeaderMap) -> Response {
    serve_asset(&ctx, "", &headers).await
}

pub(crate) async fn store_wildcard(
    State(ctx): State<AppContext>,
    Path(path): Path<String>,
    headers: HeaderMap,
) -> Response {
    serve_asset(&ctx, &path, &headers).await
}

fn document(content_type: &str, body: String) -> Response {
    build_static_response(
        body.into_bytes(),
        content_type.to_string(),
        "public, max-age=3600",
        false,
    )
}

pub(crate) async fn robots(State(ctx): State<AppContext>) -> Result<Response> {
    Ok(document("text/plain; charset=utf-8", seo::robots(&ctx).await?))
}

pub(crate) async fn sitemap(State(ctx): State<AppContext>) -> Result<Response> {
    Ok(document("application/xml; charset=utf-8", seo::sitemap(&ctx, &theme_pages()).await?))
}

pub(crate) async fn llms(State(ctx): State<AppContext>) -> Result<Response> {
    let body = seo::llms(&ctx).await?.ok_or_else(|| Error::NotFound)?;
    Ok(document("text/plain; charset=utf-8", body))
}

pub(crate) async fn product_feed(State(ctx): State<AppContext>) -> Result<Response> {
    let body = seo::product_feed(&ctx).await?.ok_or_else(|| Error::NotFound)?;
    Ok(document("application/rss+xml; charset=utf-8", body))
}

#[cfg(test)]
mod tests {
    use super::sanitize_relative;

    #[test]
    fn the_history_and_the_e_mail_templates_are_never_served() {
        assert!(sanitize_relative("emails/order.paid.html").is_none());
        assert!(sanitize_relative("emails").is_none());
        assert!(sanitize_relative(".oxid-versions/x").is_none());
        assert!(sanitize_relative("assets/emails/x.png").is_some());
        assert!(sanitize_relative("../etc/passwd").is_none());
    }
}
