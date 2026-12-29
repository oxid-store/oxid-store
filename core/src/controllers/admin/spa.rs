use async_trait::async_trait;
use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::IntoResponse,
    routing::get as axum_get,
    Router as AxumRouter,
};
use loco_rs::{
    app::{AppContext, Initializer},
    prelude::*,
};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../admin/dist"]
struct AdminAssets;

/// The Admin never opens inside another page: a frame could trick a signed-in owner into clicking.
const SECURITY_HEADERS: [(&str, &str); 4] = [
    ("x-frame-options", "DENY"),
    ("content-security-policy", "frame-ancestors 'none'"),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "strict-origin-when-cross-origin"),
];

fn serve_asset(path: &str) -> Response {
    let trimmed = path.trim_start_matches('/');
    let target = if trimmed.is_empty() {
        "index.html"
    } else {
        trimmed
    };

    // Tenta servir o arquivo exato (JS, CSS, ícones). Se não existir, cai no index.html (SPA history mode).
    if let Some(file) = AdminAssets::get(target) {
        let mime = mime_guess::from_path(target).first_or_octet_stream();
        let cache = if target.starts_with("assets/") {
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
            SECURITY_HEADERS,
            file.data.into_owned(),
        )
            .into_response();
    }

    if let Some(index) = AdminAssets::get("index.html") {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
                (header::CACHE_CONTROL, "no-cache".to_string()),
            ],
            SECURITY_HEADERS,
            index.data.into_owned(),
        )
            .into_response();
    }

    (
        StatusCode::NOT_FOUND,
        "Admin SPA not built. Run `npm run build` inside admin/.",
    )
        .into_response()
}

pub(crate) async fn admin_index() -> Response {
    serve_asset("index.html")
}

pub(crate) async fn admin_wildcard(Path(path): Path<String>) -> Response {
    serve_asset(&path)
}

/// Garante que `GET /admin/` (com barra final) também sirva o SPA embutido,
/// já que o `Routes::add` do Loco normaliza trailing slashes.
pub struct AdminTrailingSlashInitializer;

#[async_trait]
impl Initializer for AdminTrailingSlashInitializer {
    fn name(&self) -> String {
        "admin-trailing-slash".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, _ctx: &AppContext) -> Result<AxumRouter> {
        Ok(router.route("/admin/", axum_get(admin_index)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_pages_refuse_to_be_framed() {
        let res = serve_asset("index.html");
        if res.status() == StatusCode::NOT_FOUND {
            return; // Admin not built
        }
        for page in ["index.html", "orders/123"] {
            let res = serve_asset(page);
            for (name, value) in SECURITY_HEADERS {
                assert_eq!(res.headers().get(name).unwrap(), value, "{page}: {name}");
            }
        }
    }
}
