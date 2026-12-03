use std::path::{Component, PathBuf};

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::IntoResponse,
};
use loco_rs::prelude::*;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../storefront/dist"]
struct StorefrontAssets;

pub fn storefront_dir() -> PathBuf {
    PathBuf::from(
        std::env::var("STOREFRONT_PATH").unwrap_or_else(|_| "/data/storefront".to_string()),
    )
}

fn sanitize_relative(path: &str) -> Option<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in std::path::Path::new(path).components() {
        match comp {
            // O histórico de temas mora dentro da pasta servida e nunca é público.
            Component::Normal(part) if part == crate::services::themes::HISTORY_DIR => return None,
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

fn serve_asset(path: &str) -> Response {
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

    let target = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed
    };

    // 1. Custom Storefront override on disk (STOREFRONT_PATH/index.html)
    let custom_root = storefront_dir();
    let custom_index = custom_root.join("index.html");
    if custom_index.is_file() {
        if let Some(rel) = sanitize_relative(target) {
            let candidate = custom_root.join(&rel);
            if candidate.is_file() {
                if let Some(resp) = serve_disk_file(&candidate, target) {
                    return resp;
                }
            }
        }
        if let Some(resp) = serve_disk_file(&custom_index, "index.html") {
            return resp;
        }
    }

    // 2. Fallback to built-in rust-embed Storefront
    if let Some(file) = StorefrontAssets::get(target) {
        let mime = mime_guess::from_path(target).first_or_octet_stream();
        let cache = if is_immutable_asset(target) {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        let is_html = mime.type_() == "text" && mime.subtype() == "html";
        return build_static_response(file.data.into_owned(), mime.as_ref().to_string(), cache, is_html);
    }

    if let Some(index) = StorefrontAssets::get("index.html") {
        return build_static_response(
            index.data.into_owned(),
            "text/html; charset=utf-8".to_string(),
            "no-cache",
            true,
        );
    }

    (
        StatusCode::NOT_FOUND,
        "Storefront SPA not built. Run `npm run build` inside storefront/.",
    )
        .into_response()
}

async fn store_index() -> Response {
    serve_asset("index.html")
}

async fn store_wildcard(Path(path): Path<String>) -> Response {
    serve_asset(&path)
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/", get(store_index))
        .add("/{*path}", get(store_wildcard))
}
