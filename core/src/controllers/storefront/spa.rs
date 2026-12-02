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

fn serve_asset(path: &str) -> Response {
    let trimmed = path.trim_start_matches('/');
    let target = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed
    };

    if let Some(file) = StorefrontAssets::get(target) {
        let mime = mime_guess::from_path(target).first_or_octet_stream();
        let cache = if target.starts_with("store-assets/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, mime.as_ref().to_string()),
                (header::CACHE_CONTROL, cache.to_string()),
            ],
            file.data.into_owned(),
        )
            .into_response();
    }

    if let Some(index) = StorefrontAssets::get("index.html") {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
                (header::CACHE_CONTROL, "no-cache".to_string()),
            ],
            index.data.into_owned(),
        )
            .into_response();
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

async fn store_asset(Path(path): Path<String>) -> Response {
    serve_asset(&format!("store-assets/{path}"))
}

async fn store_spa_page() -> Response {
    serve_asset("index.html")
}

async fn store_product_page(Path(_slug): Path<String>) -> Response {
    serve_asset("index.html")
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/", get(store_index))
        .add("/store-assets/{*path}", get(store_asset))
        .add("/p/{slug}", get(store_product_page))
        .add("/cart", get(store_spa_page))
        .add("/checkout", get(store_spa_page))
        .add("/account", get(store_spa_page))
}
