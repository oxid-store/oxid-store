use axum::extract::Path;
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    discounts::{self, CreateDiscountInput, ToggleDiscountInput, UpdateDiscountInput},
};

async fn list(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let items = discounts::list_discounts(&ctx).await?;
    format::json(items)
}

async fn create(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateDiscountInput>,
) -> Result<Response> {
    let item = discounts::create_discount(&ctx, input, &admin.audit_actor()).await?;
    format::json(item)
}

async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDiscountInput>,
) -> Result<Response> {
    let item = discounts::update_discount(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(item)
}

async fn toggle(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ToggleDiscountInput>,
) -> Result<Response> {
    let item = discounts::toggle_discount(&ctx, id, input.is_active, &admin.audit_actor()).await?;
    format::json(item)
}

async fn remove(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    discounts::delete_discount(&ctx, id, &admin.audit_actor()).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/discounts")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{id}/toggle", patch(toggle))
        .add("/{id}", put(update))
        .add("/{id}", delete(remove))
}
