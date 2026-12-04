use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use crate::services::{
    after_sales::{
        self, RefundInput, ReturnInput, ShipmentInput, UpdateRefundInput, UpdateReturnInput,
    },
    auth::{AuthAdmin, AuthAdminOnly},
    integrations,
};

#[derive(Deserialize, schemars::JsonSchema)]
pub(crate) struct ReturnFilter {
    status: Option<String>,
}

pub(crate) async fn overview(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(after_sales::overview(&ctx, id).await?)
}

pub(crate) async fn create_shipment(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ShipmentInput>,
) -> Result<Response> {
    format::json(after_sales::save_shipment(&ctx, id, None, input, &admin.audit_actor()).await?)
}

pub(crate) async fn update_shipment(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ShipmentInput>,
) -> Result<Response> {
    format::json(after_sales::update_shipment(&ctx, id, input, &admin.audit_actor()).await?)
}

pub(crate) async fn list_returns(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ReturnFilter>,
) -> Result<Response> {
    format::json(after_sales::list_returns(&ctx, filter.status).await?)
}

pub(crate) async fn create_return(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReturnInput>,
) -> Result<Response> {
    format::json(after_sales::request_return(&ctx, id, None, input, &admin.audit_actor()).await?)
}

pub(crate) async fn update_return(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateReturnInput>,
) -> Result<Response> {
    format::json(after_sales::update_return(&ctx, id, input, &admin.audit_actor()).await?)
}

pub(crate) async fn create_refund(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<RefundInput>,
) -> Result<Response> {
    format::json(after_sales::create_refund(&ctx, id, input, &admin.audit_actor()).await?)
}

pub(crate) async fn update_refund(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateRefundInput>,
) -> Result<Response> {
    format::json(after_sales::update_refund(&ctx, id, input, &admin.audit_actor()).await?)
}

pub(crate) async fn plugin_jobs(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
) -> Result<Response> {
    format::json(integrations::recent_jobs(&ctx, &slug).await?)
}
