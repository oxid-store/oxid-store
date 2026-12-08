use axum::extract::Path;
use loco_rs::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use crate::services::{
    auth::AuthUser,
    subscriptions::{self, Action},
};

/// Plans anyone can see, for the product page.
pub(crate) async fn plans(State(ctx): State<AppContext>) -> Result<Response> {
    format::json(subscriptions::plan_views(&ctx, true).await?)
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct SubscribeInput {
    plan_id: Uuid,
    payment_plugin_id: Option<String>,
}

pub(crate) async fn subscribe(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Json(input): Json<SubscribeInput>,
) -> Result<Response> {
    let started = subscriptions::subscribe(
        &ctx,
        &auth.user,
        input.plan_id,
        input.payment_plugin_id,
        &auth.audit_actor(),
    )
    .await?;
    format::json(serde_json::json!({
        "subscription_id": started.subscription_id,
        "order_id": started.order_id,
    }))
}

pub(crate) async fn mine(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(subscriptions::list(&ctx, Some(auth.user.id), None).await?)
}

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ActionInput {
    action: Action,
}

pub(crate) async fn act(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ActionInput>,
) -> Result<Response> {
    let view =
        subscriptions::act(&ctx, id, Some(auth.user.id), input.action, &auth.audit_actor()).await?;
    format::json(view)
}
