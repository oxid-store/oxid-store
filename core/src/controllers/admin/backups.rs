use axum::{
    body::Body,
    extract::{Path, Query},
    http::{header, StatusCode},
};
use loco_rs::prelude::*;
use serde::Deserialize;
use tokio_util::io::ReaderStream;

use crate::services::{auth::AuthAdminOnly, backup};

pub(crate) async fn overview(_admin: AuthAdminOnly, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(backup::overview(&ctx).await?)
}

pub(crate) async fn update_settings(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Json(input): Json<backup::SettingsInput>,
) -> Result<Response> {
    format::json(backup::update_settings(&ctx, input, &admin.audit_actor()).await?)
}

pub(crate) async fn create(_admin: AuthAdminOnly, State(ctx): State<AppContext>) -> Result<Response> {
    backup::start(&ctx, false).await?;
    let mut response = format::json(backup::overview(&ctx).await?)?;
    *response.status_mut() = StatusCode::ACCEPTED;
    Ok(response)
}

pub(crate) async fn remove(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(name): Path<String>,
) -> Result<Response> {
    backup::delete(&ctx, &name, &admin.audit_actor()).await?;
    format::json(backup::overview(&ctx).await?)
}

pub(crate) async fn link(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(name): Path<String>,
) -> Result<Response> {
    let url = backup::download_link(&ctx, &name, &admin.audit_actor()).await?;
    format::json(serde_json::json!({ "url": url }))
}

#[derive(Deserialize)]
pub(crate) struct SignedDownload {
    name: String,
    expires: i64,
    signature: String,
}

/// No session here: the signed, short-lived address from `link` is the authorization.
pub(crate) async fn download(
    State(ctx): State<AppContext>,
    Query(query): Query<SignedDownload>,
) -> Result<Response> {
    let path = backup::verified_path(&ctx, &query.name, query.expires, &query.signature)?;
    let file = tokio::fs::File::open(&path).await.map_err(|_| Error::NotFound)?;
    let size = file.metadata().await.map_err(|_| Error::NotFound)?.len();
    Response::builder()
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_LENGTH, size)
        .header(header::CACHE_CONTROL, "no-store")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", query.name),
        )
        .body(Body::from_stream(ReaderStream::new(file)))
        .map_err(|e| Error::string(&e.to_string()))
}
