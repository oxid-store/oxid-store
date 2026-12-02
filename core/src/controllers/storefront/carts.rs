use axum::{body::Bytes, extract::Path};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::{AuthUser, OptionalAuthUser},
    cart::{self, AddCartItemInput, ApplyCouponInput, CreateCartInput, UpdateCartItemInput},
};

async fn create(
    OptionalAuthUser(user): OptionalAuthUser,
    State(ctx): State<AppContext>,
    body: Bytes,
) -> Result<Response> {
    let input = if body.is_empty() {
        None
    } else {
        let parsed: CreateCartInput = serde_json::from_slice(&body)
            .map_err(|e| Error::BadRequest(format!("invalid json payload: {e}")))?;
        Some(parsed)
    };
    let customer_id = user.map(|u| u.id);
    let cart = cart::create_cart(&ctx, customer_id, input).await?;
    format::json(cart)
}

async fn get_one(State(ctx): State<AppContext>, Path(id): Path<Uuid>) -> Result<Response> {
    let cart = cart::get_cart(&ctx, id).await?;
    format::json(cart)
}

async fn add_item(
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<AddCartItemInput>,
) -> Result<Response> {
    let cart = cart::add_item(&ctx, id, input).await?;
    format::json(cart)
}

async fn update_item(
    State(ctx): State<AppContext>,
    Path((id, item_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateCartItemInput>,
) -> Result<Response> {
    let cart = cart::update_item_quantity(&ctx, id, item_id, input).await?;
    format::json(cart)
}

async fn remove_item(
    State(ctx): State<AppContext>,
    Path((id, item_id)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    let cart = cart::remove_item(&ctx, id, item_id).await?;
    format::json(cart)
}

async fn attach(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let cart = cart::attach_cart_to_customer(&ctx, id, auth.user.id).await?;
    format::json(cart)
}

async fn apply_coupon(
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ApplyCouponInput>,
) -> Result<Response> {
    let cart = cart::apply_coupon(&ctx, id, &input.code).await?;
    format::json(cart)
}

async fn remove_coupon(
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let cart = cart::remove_coupon(&ctx, id).await?;
    format::json(cart)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/storefront/carts")
        .add("/", post(create))
        .add("/{id}", get(get_one))
        .add("/{id}/items", post(add_item))
        .add("/{id}/items/{item_id}", patch(update_item))
        .add("/{id}/items/{item_id}", delete(remove_item))
        .add("/{id}/attach", post(attach))
        .add("/{id}/coupon", post(apply_coupon))
        .add("/{id}/coupon", delete(remove_coupon))
}
