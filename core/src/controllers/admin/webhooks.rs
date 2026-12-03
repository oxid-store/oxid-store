use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::services::{
    auth::AuthStrictAdmin,
    events,
    webhooks::{self, CreateWebhookInput, ListDeliveriesFilter, UpdateWebhookInput},
};

async fn list(_admin: AuthStrictAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(webhooks::list_subscriptions(&ctx).await?)
}

async fn supported_events(_admin: AuthStrictAdmin) -> Result<Response> {
    format::json(json!({ "events": events::ALL_EVENT_TYPES }))
}

async fn get_one(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::get_subscription(&ctx, id).await?)
}

async fn create(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateWebhookInput>,
) -> Result<Response> {
    format::json(webhooks::create_subscription(&ctx, input).await?)
}

async fn update(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateWebhookInput>,
) -> Result<Response> {
    format::json(webhooks::update_subscription(&ctx, id, input).await?)
}

async fn remove(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    webhooks::delete_subscription(&ctx, id).await?;
    format::empty()
}

async fn rotate_secret(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::rotate_secret(&ctx, id).await?)
}

async fn send_test(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::send_test_event(&ctx, id).await?)
}

async fn list_deliveries(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListDeliveriesFilter>,
) -> Result<Response> {
    format::json(webhooks::list_deliveries(&ctx, filter).await?)
}

async fn list_subscription_deliveries(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Query(mut filter): Query<ListDeliveriesFilter>,
) -> Result<Response> {
    filter.subscription_id = Some(id);
    format::json(webhooks::list_deliveries(&ctx, filter).await?)
}

async fn redeliver(
    _admin: AuthStrictAdmin,
    State(ctx): State<AppContext>,
    Path(delivery_id): Path<Uuid>,
) -> Result<Response> {
    format::json(webhooks::redeliver(&ctx, delivery_id).await?)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/webhooks")
        .add("/", get(list))
        .add("/", post(create))
        .add("/events", get(supported_events))
        .add("/deliveries", get(list_deliveries))
        .add("/deliveries/{delivery_id}/redeliver", post(redeliver))
        .add("/{id}", get(get_one))
        .add("/{id}", patch(update))
        .add("/{id}", delete(remove))
        .add("/{id}/rotate-secret", post(rotate_secret))
        .add("/{id}/test", post(send_test))
        .add("/{id}/deliveries", get(list_subscription_deliveries))
}
