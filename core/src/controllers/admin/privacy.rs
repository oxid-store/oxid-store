use axum::extract::Path;
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::{
    models::users,
    services::{
        auth::{AuthAdmin, AuthAdminOnly},
        privacy::{self, LegalPageInput},
    },
};

pub(crate) async fn pages(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(privacy::all_pages(&ctx).await?)
}

pub(crate) async fn save_page(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Json(input): Json<LegalPageInput>,
) -> Result<Response> {
    format::json(privacy::save_page(&ctx, &slug, input, &admin.audit_actor()).await?)
}

pub(crate) async fn export_customer(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let user = users::find_by_id(&ctx.db, id)
        .await?
        .filter(|u| u.role == "customer")
        .ok_or_else(|| Error::NotFound)?;
    format::json(privacy::export(&ctx, &user).await?)
}

pub(crate) async fn anonymize_customer(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    privacy::anonymize(&ctx, id, &admin.audit_actor()).await?;
    format::json(serde_json::json!({ "ok": true }))
}
