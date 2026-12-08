use axum::extract::Path;
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::services::{
    auth::AuthAdminOnly,
    email_templates::{self, DraftInput},
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SaveInput {
    pub subject: String,
    pub body: String,
}

pub(crate) async fn list(_admin: AuthAdminOnly, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(email_templates::list(&ctx).await?)
}

pub(crate) async fn save(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(key): Path<String>,
    Json(input): Json<SaveInput>,
) -> Result<Response> {
    email_templates::save(&ctx, &key, &input.subject, &input.body, &admin.audit_actor()).await?;
    format::json(serde_json::json!({ "saved": true }))
}

pub(crate) async fn reset(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(key): Path<String>,
) -> Result<Response> {
    email_templates::reset(&ctx, &key, &admin.audit_actor()).await?;
    format::json(serde_json::json!({ "reset": true }))
}

pub(crate) async fn preview(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(key): Path<String>,
    Json(input): Json<DraftInput>,
) -> Result<Response> {
    format::json(email_templates::preview(&ctx, &key, &input).await?)
}

pub(crate) async fn send_test(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(key): Path<String>,
    Json(input): Json<DraftInput>,
) -> Result<Response> {
    email_templates::send_test(&ctx, &key, &input).await?;
    format::json(serde_json::json!({ "sent": true }))
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct EnabledInput {
    pub enabled: bool,
}

pub(crate) async fn set_enabled(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(key): Path<String>,
    Json(input): Json<EnabledInput>,
) -> Result<Response> {
    email_templates::set_enabled(&ctx, &key, input.enabled, &admin.audit_actor()).await?;
    format::json(serde_json::json!({ "enabled": input.enabled }))
}
