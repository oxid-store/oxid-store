use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::services::{
    auth::AuthStrictAdmin,
    events,
    webhooks::{self, CreateWebhookInput, ListDeliveriesFilter, UpdateWebhookInput},
};

pub(crate) async fn list(_admin: AuthStrictAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(webhooks::list_subscriptions(&ctx).await?)
}

pub(crate) async fn supported_events(_admin: AuthStrictAdmin) -> Result<Response> {
    format::json(json!({ "events": events::ALL_EVENT_TYPES }))
}

pub(crate) async fn get_one(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::get_subscription(&ctx, id).await?)
}

pub(crate) async fn create(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateWebhookInput>,
) -> Result<Response> {
    format::json(webhooks::create_subscription(&ctx, input).await?)
}

pub(crate) async fn update(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateWebhookInput>,
) -> Result<Response> {
    format::json(webhooks::update_subscription(&ctx, id, input).await?)
}

pub(crate) async fn remove(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    webhooks::delete_subscription(&ctx, id).await?;
    format::empty()
}

pub(crate) async fn rotate_secret(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::rotate_secret(&ctx, id).await?)
}

pub(crate) async fn send_test(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::send_test_event(&ctx, id).await?)
}

pub(crate) async fn list_deliveries(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListDeliveriesFilter>,
) -> Result<Response> {
    format::json(webhooks::list_deliveries(&ctx, filter).await?)
}

pub(crate) async fn list_subscription_deliveries(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Query(mut filter): Query<ListDeliveriesFilter>,
) -> Result<Response> {
    filter.subscription_id = Some(id);
    format::json(webhooks::list_deliveries(&ctx, filter).await?)
}

pub(crate) async fn redeliver(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(delivery_id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::redeliver(&ctx, delivery_id).await?)
}
