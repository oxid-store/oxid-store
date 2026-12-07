use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    customers::{self, ListCustomersFilter, ToggleCustomerInput, UpdateCustomerInput},
};

pub(crate) async fn list(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListCustomersFilter>,
) -> Result<Response> {
    let res = customers::list_customers(&ctx, filter).await?;
    format::json(res)
}

pub(crate) async fn get_one(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let res = customers::get_customer_detail(&ctx, id).await?;
    format::json(res)
}

pub(crate) async fn panels(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(crate::services::admin_panels::customer_panels(&ctx, id).await?)
}

pub(crate) async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCustomerInput>,
) -> Result<Response> {
    let res = customers::update_customer(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(res)
}

pub(crate) async fn toggle(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ToggleCustomerInput>,
) -> Result<Response> {
    let res = customers::toggle_customer(&ctx, id, input.is_active, &admin.audit_actor()).await?;
    format::json(res)
}
