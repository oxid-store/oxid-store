use axum::extract::Path;
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    discounts::{self, CreateDiscountInput, ToggleDiscountInput, UpdateDiscountInput},
};

pub(crate) async fn list(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let items = discounts::list_discounts(&ctx).await?;
    format::json(items)
}

pub(crate) async fn create(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateDiscountInput>,
) -> Result<Response> {
    let item = discounts::create_discount(&ctx, input, &admin.audit_actor()).await?;
    format::json(item)
}

pub(crate) async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDiscountInput>,
) -> Result<Response> {
    let item = discounts::update_discount(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(item)
}

pub(crate) async fn toggle(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ToggleDiscountInput>,
) -> Result<Response> {
    let item = discounts::toggle_discount(&ctx, id, input.is_active, &admin.audit_actor()).await?;
    format::json(item)
}

pub(crate) async fn remove(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    discounts::delete_discount(&ctx, id, &admin.audit_actor()).await?;
    format::empty()
}
