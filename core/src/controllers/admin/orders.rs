use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    checkout::{self, ListOrdersFilter, UpdateOrderInput, UpdateOrderStatusInput},
    order_messages::{self, ListConversationsFilter, NewMessageInput, ResolveInput},
};

async fn list(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListOrdersFilter>,
) -> Result<Response> {
    let orders = checkout::list_orders(&ctx, None, filter).await?;
    format::json(orders)
}

async fn counts(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let counts = checkout::order_status_counts(&ctx).await?;
    format::json(counts)
}

async fn get_one(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let order = checkout::get_order_by_id(&ctx, id).await?;
    format::json(order)
}

async fn update_status(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateOrderStatusInput>,
) -> Result<Response> {
    let order =
        checkout::update_order_status(&ctx, id, input.status, &admin.audit_actor()).await?;
    format::json(order)
}

async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateOrderInput>,
) -> Result<Response> {
    let order = checkout::update_order(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(order)
}

async fn list_messages(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(order_messages::read_thread(&ctx, id, true).await?)
}

async fn post_message(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<NewMessageInput>,
) -> Result<Response> {
    format::json(order_messages::post_message(&ctx, id, true, input).await?)
}

async fn list_conversations(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListConversationsFilter>,
) -> Result<Response> {
    format::json(order_messages::list_conversations(&ctx, filter).await?)
}

async fn resolve_messages(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ResolveInput>,
) -> Result<Response> {
    order_messages::resolve(&ctx, id, input).await?;
    format::empty()
}

async fn dashboard(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let stats = checkout::get_dashboard_stats(&ctx).await?;
    format::json(stats)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/dashboard", get(dashboard))
        .add("/orders", get(list))
        .add("/orders/counts", get(counts))
        .add("/orders/{id}", get(get_one))
        .add("/orders/{id}", patch(update))
        .add("/orders/{id}/status", patch(update_status))
        .add("/orders/{id}/messages", get(list_messages))
        .add("/orders/{id}/messages", post(post_message))
        .add("/orders/{id}/messages/resolve", post(resolve_messages))
        .add("/messages", get(list_conversations))
}
