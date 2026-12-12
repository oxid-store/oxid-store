use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    reviews::{self, ListReviewsFilter, ModerateReviewInput, ReplyReviewInput},
};

pub(crate) async fn list(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListReviewsFilter>,
) -> Result<Response> {
    format::json(reviews::list_admin(&ctx, filter).await?)
}

pub(crate) async fn get_one(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(reviews::get_admin(&ctx, id).await?)
}

pub(crate) async fn moderate(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ModerateReviewInput>,
) -> Result<Response> {
    format::json(reviews::moderate(&ctx, id, input, &admin.audit_actor()).await?)
}

pub(crate) async fn reply(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReplyReviewInput>,
) -> Result<Response> {
    format::json(reviews::reply(&ctx, id, input, &admin.audit_actor()).await?)
}

pub(crate) async fn remove(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    reviews::delete_admin(&ctx, id, &admin.audit_actor()).await?;
    format::empty()
}
