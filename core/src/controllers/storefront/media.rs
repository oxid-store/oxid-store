use std::path::{Component, Path as StdPath};

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::IntoResponse,
};
use loco_rs::prelude::*;

use crate::services::catalog;

async fn serve_media(
    State(ctx): State<AppContext>,
    Path(req_path): Path<String>,
) -> Result<Response> {
    // Bloqueia qualquer tentativa de path traversal (`..`, caminhos absolutos, etc.)
    let rel = StdPath::new(&req_path);
    for component in rel.components() {
        match component {
            Component::Normal(_) => {}
            _ => return Err(Error::BadRequest("invalid media path".to_string())),
        }
    }

    let full_path = catalog::storage_base_path(&ctx).join(rel);
    let bytes = tokio::fs::read(&full_path)
        .await
        .map_err(|_| Error::NotFound)?;

    let content_type = match full_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        _ => "application/octet-stream",
    };

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        bytes,
    )
        .into_response())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/media").add("/{*path}", get(serve_media))
}
