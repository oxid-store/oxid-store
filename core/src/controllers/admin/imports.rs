use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use crate::services::{
    auth::{AuthAdmin, AuthAdminOnly},
    catalog_health, catalog_import,
};

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ViewQuery {
    filter: Option<String>,
    page: Option<usize>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ApplyBody {
    confirmation_code: String,
}

pub(crate) async fn list(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(catalog_import::list(&ctx).await?)
}

pub(crate) async fn show(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Query(query): Query<ViewQuery>,
) -> Result<Response> {
    let page = query.page.unwrap_or(1);
    format::json(catalog_import::view(&ctx, id, query.filter.as_deref(), page).await?)
}

pub(crate) async fn apply(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(body): Json<ApplyBody>,
) -> Result<Response> {
    let actor = admin.audit_actor();
    format::json(catalog_import::apply(&ctx, id, &body.confirmation_code, &actor).await?)
}

pub(crate) async fn revert(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(catalog_import::revert(&ctx, id, &admin.audit_actor()).await?)
}

pub(crate) async fn health(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(catalog_health::report(&ctx).await?)
}
