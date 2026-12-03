use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    customers::{self, ListCustomersFilter, ToggleCustomerInput, UpdateCustomerInput},
};

async fn list(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListCustomersFilter>,
) -> Result<Response> {
    let res = customers::list_customers(&ctx, filter).await?;
    format::json(res)
}

async fn get_one(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let res = customers::get_customer_detail(&ctx, id).await?;
    format::json(res)
}

async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCustomerInput>,
) -> Result<Response> {
    let res = customers::update_customer(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(res)
}

async fn toggle(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ToggleCustomerInput>,
) -> Result<Response> {
    let res = customers::toggle_customer(&ctx, id, input.is_active, &admin.audit_actor()).await?;
    format::json(res)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/customers")
        .add("/", get(list))
        .add("/{id}", get(get_one))
        .add("/{id}", patch(update))
        .add("/{id}/toggle", patch(toggle))
}
