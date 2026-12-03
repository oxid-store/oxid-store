use axum::{
    extract::{Path, Query},
    http::HeaderMap,
};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::{
    plugins::manager::{self as plugin_manager, ShippingRatesInput},
    services::{
        audit::{self, AuditActor},
        auth::{AuthUser, OptionalAuthUser},
        checkout::{
            self, CheckoutInput, ListOrdersFilter, OrderDetail, PaginatedStorefrontOrders,
            StorefrontOrderDetail,
        },
        order_messages::{self, NewMessageInput},
    },
};

async fn create_order(
    OptionalAuthUser(user): OptionalAuthUser,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(mut input): Json<CheckoutInput>,
) -> Result<Response> {
    if input.customer_email.is_none() {
        input.customer_email = user.as_ref().map(|u| u.email.clone());
    }
    let ip = audit::extract_ip(&headers);
    let actor = match &user {
        Some(u) => AuditActor::customer(u, ip),
        None => AuditActor::guest_customer(input.customer_email.as_deref(), ip),
    };
    let customer_id = user.map(|u| u.id);
    let order = checkout::checkout_from_cart(&ctx, input, customer_id, &actor).await?;
    format::json(StorefrontOrderDetail::from(order))
}

async fn list_my_orders(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListOrdersFilter>,
) -> Result<Response> {
    let orders = checkout::list_orders(&ctx, Some(auth.user.id), filter).await?;
    format::json(PaginatedStorefrontOrders::from(orders))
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
    format::json(StorefrontOrderDetail::from(order))
}

/// Pedido do próprio cliente. `404` para os demais, sem revelar que existem.
async fn own_order(ctx: &AppContext, auth: &AuthUser, id: Uuid) -> Result<OrderDetail> {
    let order = checkout::get_order_by_id(ctx, id).await?;
    if order.customer_id != Some(auth.user.id) {
        return Err(Error::NotFound);
    }
    Ok(order)
}

async fn pay_my_order(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    own_order(&ctx, &auth, id).await?;
    let order = checkout::resume_payment(&ctx, id, auth.user.email).await?;
    format::json(StorefrontOrderDetail::from(order))
}

async fn cancel_my_order(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    own_order(&ctx, &auth, id).await?;
    let order =
        checkout::cancel_pending_order(&ctx, id, "order_canceled", &auth.audit_actor()).await?;
    format::json(StorefrontOrderDetail::from(order))
}

async fn list_my_messages(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    own_order(&ctx, &auth, id).await?;
    format::json(order_messages::read_thread(&ctx, id, false).await?)
}

async fn post_my_message(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<NewMessageInput>,
) -> Result<Response> {
    own_order(&ctx, &auth, id).await?;
    format::json(order_messages::post_message(&ctx, id, false, input).await?)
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
        .add("/orders/{id}/pay", post(pay_my_order))
        .add("/orders/{id}/cancel", post(cancel_my_order))
        .add("/orders/{id}/messages", get(list_my_messages))
        .add("/orders/{id}/messages", post(post_my_message))
}
