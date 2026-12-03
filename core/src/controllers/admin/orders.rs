use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    checkout::{self, ListOrdersFilter, UpdateOrderStatusInput},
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
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateOrderStatusInput>,
) -> Result<Response> {
    let order = checkout::update_order_status(&ctx, id, input.status).await?;
    format::json(order)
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
        .add("/orders/{id}/status", patch(update_status))
}
