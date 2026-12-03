use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::{
    plugins::manager::{self as plugin_manager, ShippingRatesInput},
    services::{
        auth::{AuthUser, OptionalAuthUser},
        checkout::{self, CheckoutInput, ListOrdersFilter},
    },
};

async fn create_order(
    OptionalAuthUser(user): OptionalAuthUser,
    State(ctx): State<AppContext>,
    Json(mut input): Json<CheckoutInput>,
) -> Result<Response> {
    if input.customer_email.is_none() {
        input.customer_email = user.as_ref().map(|u| u.email.clone());
    }
    let customer_id = user.map(|u| u.id);
    let order = checkout::checkout_from_cart(&ctx, input, customer_id).await?;
    format::json(order)
}

async fn list_my_orders(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListOrdersFilter>,
) -> Result<Response> {
    let orders = checkout::list_orders(&ctx, Some(auth.user.id), filter).await?;
    format::json(orders)
}

async fn get_my_order(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let order = checkout::get_order_by_id(&ctx, id).await?;
    if order.customer_id != Some(auth.user.id) && !auth.user.is_admin_panel_user() {
        return Err(Error::Unauthorized("cannot access this order".to_string()));
    }
    format::json(order)
}

async fn calculate_shipping(
    State(ctx): State<AppContext>,
    Json(input): Json<ShippingRatesInput>,
) -> Result<Response> {
    let quotes = plugin_manager::calculate_shipping_rates(&ctx, input).await?;
    format::json(quotes)
}

async fn lookup_address(
    State(ctx): State<AppContext>,
    Path(zip): Path<String>,
) -> Result<Response> {
    let address = plugin_manager::lookup_address(&ctx, &zip).await?;
    format::json(address)
}

async fn list_payment_methods(State(ctx): State<AppContext>) -> Result<Response> {
    let methods = plugin_manager::list_active_payment_methods(&ctx).await?;
    format::json(methods)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/storefront")
        .add("/checkout", post(create_order))
        .add("/payment-methods", get(list_payment_methods))
        .add("/shipping/rates", post(calculate_shipping))
        .add("/address/{zip}", get(lookup_address))
        .add("/orders", get(list_my_orders))
        .add("/orders/{id}", get(get_my_order))
}
