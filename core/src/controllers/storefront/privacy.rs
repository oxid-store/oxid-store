use axum::extract::Path;
use loco_rs::prelude::*;

use crate::services::{
    auth::{AuthUser, OptionalAuthUser},
    privacy::{self, ConsentInput, DeleteAccountInput},
};

pub(crate) async fn page(State(ctx): State<AppContext>, Path(slug): Path<String>) -> Result<Response> {
    let page = privacy::published_page(&ctx, &slug)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    format::json(page)
}

pub(crate) async fn consent(
    auth: OptionalAuthUser,
    State(ctx): State<AppContext>,
    Json(input): Json<ConsentInput>,
) -> Result<Response> {
    privacy::record_consent(&ctx, input, auth.0.as_ref()).await?;
    format::json(serde_json::json!({ "ok": true }))
}

pub(crate) async fn export(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(privacy::export(&ctx, &auth.user).await?)
}

pub(crate) async fn delete_account(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Json(input): Json<DeleteAccountInput>,
) -> Result<Response> {
    privacy::delete_account(&ctx, auth.user, input).await?;
    format::json(serde_json::json!({ "ok": true }))
}
