use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    subscriptions::{self, Action, PlanInput, PlanUpdate},
};

pub(crate) async fn list_plans(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(subscriptions::plan_views(&ctx, false).await?)
}

pub(crate) async fn create_plan(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<PlanInput>,
) -> Result<Response> {
    format::json(subscriptions::create_plan(&ctx, input, &admin.audit_actor()).await?)
}

pub(crate) async fn update_plan(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<PlanUpdate>,
) -> Result<Response> {
    format::json(subscriptions::update_plan(&ctx, id, input, &admin.audit_actor()).await?)
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ListQuery {
    status: Option<String>,
    customer_id: Option<Uuid>,
}

pub(crate) async fn list(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(q): Query<ListQuery>,
) -> Result<Response> {
    format::json(subscriptions::list(&ctx, q.customer_id, q.status).await?)
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ActionInput {
    action: Action,
}

pub(crate) async fn act(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ActionInput>,
) -> Result<Response> {
    format::json(subscriptions::act(&ctx, id, None, input.action, &admin.audit_actor()).await?)
}
