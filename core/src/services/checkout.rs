use std::collections::{HashMap, HashSet};

use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Expr, Func},
    ColumnTrait, Condition, EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    models::{
        cart_items, carts, discounts as discounts_model, order_items, order_messages, orders,
        product_variants, products, users,
    },
    plugins::{self, traits::OrderPaymentContext},
    services::{
        discounts,
        events::{self, DomainEventInput},
        store_settings,
    },
};

const RESERVATION_TTL_MINUTES: i64 = 30;
const ALLOWED_ADMIN_STATUSES: [&str; 6] = [
    "pending_payment",
    "paid",
    "processing",
    "shipped",
    "delivered",
    "canceled",
];

#[derive(Clone, Debug, Deserialize)]
pub struct CheckoutInput {
    pub cart_id: Uuid,
    pub shipping_address: Value,
    pub shipping_cents: Option<i64>,
    pub discount_cents: Option<i64>,
    pub coupon_code: Option<String>,
    pub payment_plugin_id: Option<String>,
    pub customer_email: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ListOrdersFilter {
    pub status: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    /// Busca por número do pedido, e-mail ou nome do cliente.
    pub search: Option<String>,
    /// Coluna de ordenação: created_at (padrão), order_number, total_cents, status.
    pub sort: Option<String>,
    /// `asc` ou `desc` (padrão `desc`).
    pub order: Option<String>,
    /// `true`: só pedidos com mensagens do cliente aguardando resposta.
    pub awaiting_reply: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateOrderStatusInput {
    pub status: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct OrderDetail {
    pub id: Uuid,
    pub order_number: String,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub customer_email: Option<String>,
    pub status: String,
    pub subtotal_cents: i64,
    pub shipping_cents: i64,
    pub discount_cents: i64,
    pub discount_code: Option<String>,
    pub total_cents: i64,
    pub shipping_address: Value,
    pub payment_plugin_id: Option<String>,
    pub payment_external_id: Option<String>,
    pub payment_payload: Value,
    pub reservation_expires_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub items: Vec<order_items::Model>,
    pub awaiting_reply: bool,
    pub unread_from_staff: u32,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedOrders {
    pub items: Vec<OrderDetail>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct DashboardStats {
    pub total_products: u64,
    pub active_products: u64,
    pub total_orders: u64,
    pub pending_payment_orders: u64,
    pub paid_orders: u64,
    pub paid_revenue_cents: i64,
    pub low_stock_variants: u64,
}

fn generate_order_number() -> String {
    let date = Utc::now().format("%Y%m%d");
    let suffix = Uuid::new_v4().simple().to_string();
    format!("OX-{}-{}", date, suffix[..6].to_uppercase())
}

async fn hydrate_orders(
    db: &DatabaseConnection,
    rows: Vec<orders::Model>,
) -> Result<Vec<OrderDetail>> {
    if rows.is_empty() {
        return Ok(vec![]);
    }

    let order_ids: Vec<Uuid> = rows.iter().map(|o| o.id).collect();
    let all_items = order_items::Entity::find()
        .filter(order_items::Column::OrderId.is_in(order_ids))
        .order_by_asc(order_items::Column::CreatedAt)
        .all(db)
        .await?;

    let mut items_by_order: HashMap<Uuid, Vec<order_items::Model>> = HashMap::new();
    for item in all_items {
        items_by_order.entry(item.order_id).or_default().push(item);
    }

    let customer_ids: Vec<Uuid> = rows.iter().filter_map(|o| o.customer_id).collect();
    let mut customers_by_id: HashMap<Uuid, (String, String)> = HashMap::new();
    if !customer_ids.is_empty() {
        for u in users::Entity::find()
            .filter(users::Column::Id.is_in(customer_ids))
            .all(db)
            .await?
        {
            customers_by_id.insert(u.id, (u.name, u.email));
        }
    }

    let mut unread_from_staff: HashMap<Uuid, u32> = HashMap::new();
    let mut awaiting: HashSet<Uuid> = HashSet::new();
    for m in order_messages::Entity::find()
        .filter(order_messages::Column::OrderId.is_in(rows.iter().map(|o| o.id)))
        .all(db)
        .await?
    {
        if m.needs_reply {
            awaiting.insert(m.order_id);
        }
        if m.from_staff && m.read_at.is_none() {
            *unread_from_staff.entry(m.order_id).or_default() += 1;
        }
    }

    Ok(rows
        .into_iter()
        .map(|o| OrderDetail {
            awaiting_reply: awaiting.contains(&o.id),
            unread_from_staff: unread_from_staff.get(&o.id).copied().unwrap_or(0),
            items: items_by_order.remove(&o.id).unwrap_or_default(),
            id: o.id,
            order_number: o.order_number,
            customer_name: o
                .customer_id
                .and_then(|cid| customers_by_id.get(&cid).map(|c| c.0.clone())),
            customer_email: o
                .customer_id
                .and_then(|cid| customers_by_id.get(&cid).map(|c| c.1.clone())),
            customer_id: o.customer_id,
            status: o.status,
            subtotal_cents: o.subtotal_cents,
            shipping_cents: o.shipping_cents,
            discount_cents: o.discount_cents,
            discount_code: o.discount_code,
            total_cents: o.total_cents,
            shipping_address: o.shipping_address,
            payment_plugin_id: o.payment_plugin_id,
            payment_external_id: o.payment_external_id,
            payment_payload: o.payment_payload,
            reservation_expires_at: o.reservation_expires_at,
            created_at: o.created_at,
            updated_at: o.updated_at,
        })
        .collect())
}

/// Converte um carrinho em pedido usando transação SQL com `SELECT ... FOR UPDATE`
/// para reservar estoque sem risco de overselling, e inicia o pagamento no provider escolhido.
pub async fn checkout_from_cart(
    ctx: &AppContext,
    input: CheckoutInput,
    authenticated_customer_id: Option<Uuid>,
) -> Result<OrderDetail> {
    let shipping_cents = input.shipping_cents.unwrap_or(0);
    let discount_cents = input.discount_cents.unwrap_or(0);
    if shipping_cents < 0 || discount_cents < 0 {
        return Err(Error::BadRequest(
            "shipping_cents and discount_cents must be zero or positive".to_string(),
        ));
    }

    let provider_slug = input
        .payment_plugin_id
        .unwrap_or_else(|| "pix-mock".to_string());
    let (provider, canonical_slug, provider_config) =
        plugins::manager::resolve_payment_provider(ctx, &provider_slug).await?;

    // Inicia transação ACID para travar variantes e reservar estoque
    let txn = ctx.db.begin().await?;

    let cart = carts::Entity::find_by_id(input.cart_id)
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut raw_items = cart_items::Entity::find()
        .filter(cart_items::Column::CartId.eq(cart.id))
        .all(&txn)
        .await?;

    if raw_items.is_empty() {
        return Err(Error::BadRequest("cart is empty".to_string()));
    }

    // Ordenação determinística por variant_id evita deadlocks em checkouts concorrentes
    raw_items.sort_by_key(|item| item.variant_id);

    let now = Utc::now().fixed_offset();
    let mut subtotal_cents: i64 = 0;
    let mut snapshots: Vec<(Uuid, String, String, i32, i64)> = Vec::with_capacity(raw_items.len());
    let mut stock_events: Vec<Value> = Vec::with_capacity(raw_items.len());

    for item in &raw_items {
        // SELECT ... FOR UPDATE na linha da variação (bloqueio pessimista contra overselling)
        let variant = product_variants::Entity::find_by_id(item.variant_id)
            .lock_exclusive()
            .one(&txn)
            .await?
            .ok_or_else(|| Error::BadRequest("variant no longer exists".to_string()))?;

        let product = products::Entity::find_by_id(variant.product_id)
            .one(&txn)
            .await?
            .ok_or_else(|| Error::BadRequest("product no longer exists".to_string()))?;

        if product.status != "active" {
            return Err(Error::BadRequest(format!(
                "product '{}' is not active",
                product.title
            )));
        }

        let available = variant.available_stock();
        if item.quantity > available {
            return Err(Error::BadRequest(format!(
                "insufficient stock for SKU '{}': requested {}, available {available}",
                variant.sku, item.quantity
            )));
        }

        let prev_stock = variant.stock_quantity;
        let prev_reserved = variant.reserved_quantity;
        let new_reserved = variant.reserved_quantity + item.quantity;
        let unit_price_cents = variant.price_cents;
        let title_snapshot = format!("{} - {}", product.title, variant.title);
        let sku_snapshot = variant.sku.clone();
        let product_id = variant.product_id;

        let mut active_variant: product_variants::ActiveModel = variant.into();
        active_variant.reserved_quantity = Set(new_reserved);
        active_variant.updated_at = Set(now);
        let updated_variant = active_variant.update(&txn).await?;

        stock_events.push(json!({
            "variant_id": updated_variant.id,
            "product_id": product_id,
            "sku": sku_snapshot.clone(),
            "previous_stock_quantity": prev_stock,
            "stock_quantity": updated_variant.stock_quantity,
            "previous_reserved_quantity": prev_reserved,
            "reserved_quantity": updated_variant.reserved_quantity,
            "available_stock": updated_variant.available_stock(),
            "reason": "order_reserved",
        }));

        subtotal_cents += unit_price_cents * i64::from(item.quantity);
        snapshots.push((
            item.variant_id,
            sku_snapshot,
            title_snapshot,
            item.quantity,
            unit_price_cents,
        ));
    }

    // Aplica e consome cupom atomicamente com SELECT ... FOR UPDATE (previne race condition em max_uses)
    let requested_coupon = input
        .coupon_code
        .as_deref()
        .or(cart.discount_code.as_deref())
        .map(discounts::normalize_code)
        .filter(|s| !s.is_empty());

    let mut applied_discount_cents = discount_cents;
    let mut applied_discount_code: Option<String> = None;

    if let Some(code) = requested_coupon {
        let discount = discounts_model::Entity::find()
            .filter(discounts_model::Column::Code.eq(&code))
            .lock_exclusive()
            .one(&txn)
            .await?
            .ok_or_else(|| Error::BadRequest(format!("coupon '{code}' not found")))?;

        let computed = discounts::evaluate_discount(&discount, subtotal_cents, shipping_cents)?;
        let new_uses = discount.uses_count + 1;
        let canonical_code = discount.code.clone();

        let mut active_discount: discounts_model::ActiveModel = discount.into();
        active_discount.uses_count = Set(new_uses);
        active_discount.updated_at = Set(now);
        active_discount.update(&txn).await?;

        applied_discount_cents = computed;
        applied_discount_code = Some(canonical_code);
    }

    let total_cents = (subtotal_cents + shipping_cents - applied_discount_cents).max(0);
    let order_id = Uuid::new_v4();
    let order_number = generate_order_number();
    let customer_id = authenticated_customer_id.or(cart.customer_id);
    let expires_at = (Utc::now() + Duration::minutes(RESERVATION_TTL_MINUTES)).fixed_offset();

    orders::ActiveModel {
        id: Set(order_id),
        order_number: Set(order_number.clone()),
        customer_id: Set(customer_id),
        status: Set("pending_payment".to_string()),
        subtotal_cents: Set(subtotal_cents),
        shipping_cents: Set(shipping_cents),
        discount_cents: Set(applied_discount_cents),
        discount_code: Set(applied_discount_code.clone()),
        total_cents: Set(total_cents),
        shipping_address: Set(input.shipping_address),
        payment_plugin_id: Set(Some(canonical_slug.clone())),
        payment_external_id: Set(None),
        payment_payload: Set(json!({})),
        reservation_expires_at: Set(Some(expires_at)),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;

    let mut order_items_payload: Vec<Value> = Vec::with_capacity(snapshots.len());
    for (variant_id, sku_snapshot, title_snapshot, quantity, unit_price_cents) in snapshots {
        order_items_payload.push(json!({
            "variant_id": variant_id,
            "sku": sku_snapshot,
            "title": title_snapshot,
            "quantity": quantity,
            "unit_price_cents": unit_price_cents,
        }));
        order_items::ActiveModel {
            id: Set(Uuid::new_v4()),
            order_id: Set(order_id),
            variant_id: Set(variant_id),
            sku_snapshot: Set(sku_snapshot),
            title_snapshot: Set(title_snapshot),
            quantity: Set(quantity),
            unit_price_cents: Set(unit_price_cents),
            created_at: Set(now),
        }
        .insert(&txn)
        .await?;
    }

    // Limpa os itens e o cupom do carrinho após gerar o pedido
    cart_items::Entity::delete_many()
        .filter(cart_items::Column::CartId.eq(cart.id))
        .exec(&txn)
        .await?;

    let cart_currency = cart.currency.clone();
    let mut active_cart: carts::ActiveModel = cart.into();
    active_cart.discount_code = Set(None);
    active_cart.updated_at = Set(now);
    active_cart.update(&txn).await?;

    for mut stock_payload in stock_events {
        if let Some(obj) = stock_payload.as_object_mut() {
            obj.insert("order_id".to_string(), json!(order_id));
        }
        let variant_id = stock_payload["variant_id"]
            .as_str()
            .and_then(|s| Uuid::parse_str(s).ok())
            .unwrap_or(order_id);
        events::publish(
            &txn,
            DomainEventInput::new(
                events::STOCK_CHANGED,
                "product_variant",
                variant_id,
                stock_payload,
            ),
        )
        .await?;
    }

    events::publish(
        &txn,
        DomainEventInput::new(
            events::ORDER_CREATED,
            "order",
            order_id,
            json!({
                "id": order_id,
                "order_number": order_number,
                "customer_id": customer_id,
                "status": "pending_payment",
                "subtotal_cents": subtotal_cents,
                "shipping_cents": shipping_cents,
                "discount_cents": applied_discount_cents,
                "discount_code": applied_discount_code,
                "total_cents": total_cents,
                "currency": cart_currency,
                "payment_plugin_id": canonical_slug,
                "items": order_items_payload,
                "created_at": now.to_rfc3339(),
            }),
        ),
    )
    .await?;

    txn.commit().await?;

    // Chama o PaymentProvider fora da transação de banco para não segurar locks durante I/O externo
    let intent = provider
        .create_payment(
            OrderPaymentContext {
                order_id,
                order_number,
                total_cents,
                currency: cart_currency,
                customer_email: input.customer_email,
            },
            provider_config,
        )
        .await?;

    let saved = orders::Entity::find_by_id(order_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut active_order: orders::ActiveModel = saved.into();
    active_order.payment_external_id = Set(Some(intent.external_id));
    active_order.payment_payload = Set(intent.payload);
    active_order.updated_at = Set(Utc::now().fixed_offset());
    active_order.update(&ctx.db).await?;

    get_order_by_id(ctx, order_id).await
}

/// Gera a cobrança de um pedido pendente que ficou sem ela (o gateway falhou no checkout).
/// Uma cobrança existente nunca é substituída: o webhook da antiga deixaria de ser reconhecido.
pub async fn resume_payment(
    ctx: &AppContext,
    order_id: Uuid,
    customer_email: String,
) -> Result<OrderDetail> {
    let order = orders::Entity::find_by_id(order_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let expired = order
        .reservation_expires_at
        .is_some_and(|at| at <= Utc::now().fixed_offset());
    if order.status != "pending_payment" || expired {
        return Err(Error::BadRequest(
            "this order can no longer be paid".to_string(),
        ));
    }
    if order.payment_external_id.is_some() {
        return get_order_by_id(ctx, order_id).await;
    }

    let slug = order
        .payment_plugin_id
        .clone()
        .unwrap_or_else(|| "pix-mock".to_string());
    let (provider, _, provider_config) =
        plugins::manager::resolve_payment_provider(ctx, &slug).await?;
    let currency = store_settings::get_settings(ctx).await?.default_currency;
    let intent = provider
        .create_payment(
            OrderPaymentContext {
                order_id,
                order_number: order.order_number,
                total_cents: order.total_cents,
                currency,
                customer_email: Some(customer_email),
            },
            provider_config,
        )
        .await?;

    // Só grava se ninguém gravou antes: em chamadas concorrentes vale a primeira cobrança.
    orders::Entity::update_many()
        .col_expr(orders::Column::PaymentExternalId, Expr::value(intent.external_id))
        .col_expr(orders::Column::PaymentPayload, Expr::value(intent.payload))
        .col_expr(orders::Column::UpdatedAt, Expr::value(Utc::now().fixed_offset()))
        .filter(orders::Column::Id.eq(order_id))
        .filter(orders::Column::PaymentExternalId.is_null())
        .exec(&ctx.db)
        .await?;

    get_order_by_id(ctx, order_id).await
}

/// Confirma pagamento via webhook: baixa definitivamente o estoque físico e limpa a reserva.
pub async fn confirm_payment_by_external_id(
    ctx: &AppContext,
    external_id: &str,
) -> Result<OrderDetail> {
    let txn = ctx.db.begin().await?;

    let order = orders::Entity::find()
        .filter(orders::Column::PaymentExternalId.eq(external_id))
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let order_id = order.id;

    // Idempotência: se já foi pago, apenas retorna o pedido
    if order.status == "paid" {
        txn.commit().await?;
        return get_order_by_id(ctx, order_id).await;
    }

    if order.status != "pending_payment" {
        return Err(Error::BadRequest(format!(
            "cannot mark order in status '{}' as paid",
            order.status
        )));
    }

    let mut items = order_items::Entity::find()
        .filter(order_items::Column::OrderId.eq(order_id))
        .all(&txn)
        .await?;
    items.sort_by_key(|i| i.variant_id);

    let now = Utc::now().fixed_offset();
    for item in items {
        if let Some(variant) = product_variants::Entity::find_by_id(item.variant_id)
            .lock_exclusive()
            .one(&txn)
            .await?
        {
            let prev_stock = variant.stock_quantity;
            let prev_reserved = variant.reserved_quantity;
            let product_id = variant.product_id;
            let sku = variant.sku.clone();
            let new_stock = (variant.stock_quantity - item.quantity).max(0);
            let new_reserved = (variant.reserved_quantity - item.quantity).max(0);
            let mut active: product_variants::ActiveModel = variant.into();
            active.stock_quantity = Set(new_stock);
            active.reserved_quantity = Set(new_reserved);
            active.updated_at = Set(now);
            let updated_variant = active.update(&txn).await?;

            events::publish(
                &txn,
                DomainEventInput::new(
                    events::STOCK_CHANGED,
                    "product_variant",
                    updated_variant.id,
                    json!({
                        "variant_id": updated_variant.id,
                        "product_id": product_id,
                        "sku": sku,
                        "previous_stock_quantity": prev_stock,
                        "stock_quantity": updated_variant.stock_quantity,
                        "previous_reserved_quantity": prev_reserved,
                        "reserved_quantity": updated_variant.reserved_quantity,
                        "available_stock": updated_variant.available_stock(),
                        "reason": "order_paid",
                        "order_id": order_id,
                    }),
                ),
            )
            .await?;
        }
    }

    let previous_status = order.status.clone();
    let order_number = order.order_number.clone();
    let customer_id = order.customer_id;
    let subtotal_cents = order.subtotal_cents;
    let shipping_cents = order.shipping_cents;
    let discount_cents = order.discount_cents;
    let total_cents = order.total_cents;
    let payment_plugin_id = order.payment_plugin_id.clone();

    let mut active_order: orders::ActiveModel = order.into();
    active_order.status = Set("paid".to_string());
    active_order.reservation_expires_at = Set(None);
    active_order.updated_at = Set(now);
    active_order.update(&txn).await?;

    events::publish(
        &txn,
        DomainEventInput::new(
            events::ORDER_PAID,
            "order",
            order_id,
            json!({
                "id": order_id,
                "order_number": order_number,
                "customer_id": customer_id,
                "status": "paid",
                "subtotal_cents": subtotal_cents,
                "shipping_cents": shipping_cents,
                "discount_cents": discount_cents,
                "total_cents": total_cents,
                "payment_plugin_id": payment_plugin_id,
                "paid_at": now.to_rfc3339(),
            }),
        ),
    )
    .await?;

    events::publish(
        &txn,
        DomainEventInput::new(
            events::ORDER_STATUS_CHANGED,
            "order",
            order_id,
            json!({
                "id": order_id,
                "order_number": order_number,
                "customer_id": customer_id,
                "previous_status": previous_status,
                "status": "paid",
                "total_cents": total_cents,
                "updated_at": now.to_rfc3339(),
            }),
        ),
    )
    .await?;

    txn.commit().await?;
    get_order_by_id(ctx, order_id).await
}

/// Cancela um pedido e, se ainda estava aguardando pagamento, libera o estoque reservado.
pub async fn cancel_order_by_id(ctx: &AppContext, order_id: Uuid) -> Result<OrderDetail> {
    cancel_order(ctx, order_id, false).await
}

/// Cancela apenas se o pedido ainda aguarda pagamento (cliente e expiração automática).
/// A checagem roda com a linha travada, então um pagamento confirmado no meio não é desfeito.
pub async fn cancel_pending_order(ctx: &AppContext, order_id: Uuid) -> Result<OrderDetail> {
    cancel_order(ctx, order_id, true).await
}

async fn cancel_order(ctx: &AppContext, order_id: Uuid, only_pending: bool) -> Result<OrderDetail> {
    let txn = ctx.db.begin().await?;

    let order = orders::Entity::find_by_id(order_id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    if order.status == "canceled" {
        txn.commit().await?;
        return get_order_by_id(ctx, order_id).await;
    }

    if only_pending && order.status != "pending_payment" {
        return Err(Error::BadRequest(
            "only orders awaiting payment can be canceled".to_string(),
        ));
    }

    let should_release_reservation = order.status == "pending_payment";
    let previous_status = order.status.clone();
    let order_number = order.order_number.clone();
    let customer_id = order.customer_id;
    let total_cents = order.total_cents;
    let now = Utc::now().fixed_offset();

    if should_release_reservation {
        let mut items = order_items::Entity::find()
            .filter(order_items::Column::OrderId.eq(order_id))
            .all(&txn)
            .await?;
        items.sort_by_key(|i| i.variant_id);

        for item in items {
            if let Some(variant) = product_variants::Entity::find_by_id(item.variant_id)
                .lock_exclusive()
                .one(&txn)
                .await?
            {
                let prev_stock = variant.stock_quantity;
                let prev_reserved = variant.reserved_quantity;
                let product_id = variant.product_id;
                let sku = variant.sku.clone();
                let new_reserved = (variant.reserved_quantity - item.quantity).max(0);
                let mut active: product_variants::ActiveModel = variant.into();
                active.reserved_quantity = Set(new_reserved);
                active.updated_at = Set(now);
                let updated_variant = active.update(&txn).await?;

                events::publish(
                    &txn,
                    DomainEventInput::new(
                        events::STOCK_CHANGED,
                        "product_variant",
                        updated_variant.id,
                        json!({
                            "variant_id": updated_variant.id,
                            "product_id": product_id,
                            "sku": sku,
                            "previous_stock_quantity": prev_stock,
                            "stock_quantity": updated_variant.stock_quantity,
                            "previous_reserved_quantity": prev_reserved,
                            "reserved_quantity": updated_variant.reserved_quantity,
                            "available_stock": updated_variant.available_stock(),
                            "reason": "order_canceled",
                            "order_id": order_id,
                        }),
                    ),
                )
                .await?;
            }
        }
    }

    let mut active_order: orders::ActiveModel = order.into();
    active_order.status = Set("canceled".to_string());
    active_order.reservation_expires_at = Set(None);
    active_order.updated_at = Set(now);
    active_order.update(&txn).await?;

    events::publish(
        &txn,
        DomainEventInput::new(
            events::ORDER_CANCELED,
            "order",
            order_id,
            json!({
                "id": order_id,
                "order_number": order_number,
                "customer_id": customer_id,
                "previous_status": previous_status,
                "status": "canceled",
                "total_cents": total_cents,
                "canceled_at": now.to_rfc3339(),
            }),
        ),
    )
    .await?;

    events::publish(
        &txn,
        DomainEventInput::new(
            events::ORDER_STATUS_CHANGED,
            "order",
            order_id,
            json!({
                "id": order_id,
                "order_number": order_number,
                "customer_id": customer_id,
                "previous_status": previous_status,
                "status": "canceled",
                "total_cents": total_cents,
                "updated_at": now.to_rfc3339(),
            }),
        ),
    )
    .await?;

    txn.commit().await?;
    get_order_by_id(ctx, order_id).await
}

pub async fn cancel_order_by_external_id(
    ctx: &AppContext,
    external_id: &str,
) -> Result<OrderDetail> {
    let order = orders::Entity::find()
        .filter(orders::Column::PaymentExternalId.eq(external_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    cancel_order_by_id(ctx, order.id).await
}

/// Libera reservas de estoque de pedidos `pending_payment` expirados.
pub async fn release_expired_reservations(ctx: &AppContext) -> Result<u64> {
    let now = Utc::now().fixed_offset();
    let expired = orders::Entity::find()
        .filter(orders::Column::Status.eq("pending_payment"))
        .filter(orders::Column::ReservationExpiresAt.lte(now))
        .all(&ctx.db)
        .await?;

    let mut released = 0u64;
    for order in expired {
        if cancel_pending_order(ctx, order.id).await.is_ok() {
            released += 1;
        }
    }

    Ok(released)
}

pub async fn list_orders(
    ctx: &AppContext,
    customer_id: Option<Uuid>,
    filter: ListOrdersFilter,
) -> Result<PaginatedOrders> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(20).clamp(1, 100);

    let mut query = orders::Entity::find();

    if let Some(term) = filter.search.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        use sea_orm::ExprTrait;
        let escaped = term
            .to_lowercase()
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let pattern = format!("%{escaped}%");
        let matching_users: Vec<Uuid> = users::Entity::find()
            .filter(
                Condition::any()
                    .add(Expr::expr(Func::lower(Expr::col(users::Column::Email))).like(pattern.clone()))
                    .add(Expr::expr(Func::lower(Expr::col(users::Column::Name))).like(pattern.clone())),
            )
            .limit(500)
            .all(&ctx.db)
            .await?
            .into_iter()
            .map(|u| u.id)
            .collect();
        let mut cond = Condition::any().add(
            Expr::expr(Func::lower(Expr::col(orders::Column::OrderNumber))).like(pattern),
        );
        if !matching_users.is_empty() {
            cond = cond.add(orders::Column::CustomerId.is_in(matching_users));
        }
        query = query.filter(cond);
    }

    let direction = match filter.order.as_deref() {
        Some("asc") => Order::Asc,
        _ => Order::Desc,
    };
    query = match filter.sort.as_deref() {
        Some("order_number") => query.order_by(orders::Column::OrderNumber, direction),
        Some("total_cents") => query
            .order_by(orders::Column::TotalCents, direction)
            .order_by_desc(orders::Column::CreatedAt),
        Some("status") => query
            .order_by(orders::Column::Status, direction)
            .order_by_desc(orders::Column::CreatedAt),
        _ => query.order_by(orders::Column::CreatedAt, direction),
    };

    if let Some(cid) = customer_id {
        query = query.filter(orders::Column::CustomerId.eq(cid));
    }

    if filter.awaiting_reply == Some(true) {
        let ids: Vec<Uuid> = order_messages::Entity::find()
            .filter(order_messages::Column::NeedsReply.eq(true))
            .all(&ctx.db)
            .await?
            .into_iter()
            .map(|m| m.order_id)
            .collect();
        query = query.filter(orders::Column::Id.is_in(ids));
    }

    if let Some(status) = filter.status {
        if !ALLOWED_ADMIN_STATUSES.contains(&status.as_str()) {
            return Err(Error::BadRequest(format!("invalid order status '{status}'")));
        }
        query = query.filter(orders::Column::Status.eq(status));
    }

    let paginator = query.paginate(&ctx.db, per_page);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;
    let items = hydrate_orders(&ctx.db, rows).await?;

    Ok(PaginatedOrders {
        items,
        page,
        per_page,
        total,
    })
}

/// Contagem de pedidos por status (para as abas do painel). Inclui a chave `all`.
pub async fn order_status_counts(ctx: &AppContext) -> Result<HashMap<String, u64>> {
    let mut counts = HashMap::new();
    let mut all = 0u64;
    for status in ALLOWED_ADMIN_STATUSES {
        let n = orders::Entity::find()
            .filter(orders::Column::Status.eq(status))
            .count(&ctx.db)
            .await?;
        all += n;
        counts.insert(status.to_string(), n);
    }
    counts.insert("all".to_string(), all);
    Ok(counts)
}

pub async fn get_order_by_id(ctx: &AppContext, order_id: Uuid) -> Result<OrderDetail> {
    let order = orders::Entity::find_by_id(order_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut hydrated = hydrate_orders(&ctx.db, vec![order]).await?;
    hydrated.pop().ok_or_else(|| Error::NotFound)
}

pub async fn update_order_status(
    ctx: &AppContext,
    order_id: Uuid,
    new_status: String,
) -> Result<OrderDetail> {
    if !ALLOWED_ADMIN_STATUSES.contains(&new_status.as_str()) {
        return Err(Error::BadRequest(format!(
            "invalid order status '{new_status}'"
        )));
    }

    if new_status == "canceled" {
        return cancel_order_by_id(ctx, order_id).await;
    }

    let txn = ctx.db.begin().await?;
    let order = orders::Entity::find_by_id(order_id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    if new_status == "paid" && order.status == "pending_payment" {
        if let Some(ext_id) = order.payment_external_id.clone() {
            drop(txn);
            return confirm_payment_by_external_id(ctx, &ext_id).await;
        }
    }

    let previous_status = order.status.clone();
    let order_number = order.order_number.clone();
    let customer_id = order.customer_id;
    let subtotal_cents = order.subtotal_cents;
    let shipping_cents = order.shipping_cents;
    let discount_cents = order.discount_cents;
    let total_cents = order.total_cents;
    let payment_plugin_id = order.payment_plugin_id.clone();

    if previous_status == new_status {
        txn.commit().await?;
        return get_order_by_id(ctx, order_id).await;
    }

    let now = Utc::now().fixed_offset();
    let mut active: orders::ActiveModel = order.into();
    active.status = Set(new_status.clone());
    active.updated_at = Set(now);
    active.update(&txn).await?;

    if new_status == "paid" {
        events::publish(
            &txn,
            DomainEventInput::new(
                events::ORDER_PAID,
                "order",
                order_id,
                json!({
                    "id": order_id,
                    "order_number": order_number,
                    "customer_id": customer_id,
                    "status": "paid",
                    "subtotal_cents": subtotal_cents,
                    "shipping_cents": shipping_cents,
                    "discount_cents": discount_cents,
                    "total_cents": total_cents,
                    "payment_plugin_id": payment_plugin_id,
                    "paid_at": now.to_rfc3339(),
                }),
            ),
        )
        .await?;
    }

    events::publish(
        &txn,
        DomainEventInput::new(
            events::ORDER_STATUS_CHANGED,
            "order",
            order_id,
            json!({
                "id": order_id,
                "order_number": order_number,
                "customer_id": customer_id,
                "previous_status": previous_status,
                "status": new_status,
                "total_cents": total_cents,
                "updated_at": now.to_rfc3339(),
            }),
        ),
    )
    .await?;

    txn.commit().await?;
    get_order_by_id(ctx, order_id).await
}

pub async fn get_dashboard_stats(ctx: &AppContext) -> Result<DashboardStats> {
    let total_products = products::Entity::find().count(&ctx.db).await?;
    let active_products = products::Entity::find()
        .filter(products::Column::Status.eq("active"))
        .count(&ctx.db)
        .await?;

    let all_orders = orders::Entity::find().all(&ctx.db).await?;
    let total_orders = all_orders.len() as u64;
    let mut pending_payment_orders = 0u64;
    let mut paid_orders = 0u64;
    let mut paid_revenue_cents = 0i64;

    for order in all_orders {
        match order.status.as_str() {
            "pending_payment" => pending_payment_orders += 1,
            "paid" | "processing" | "shipped" | "delivered" => {
                paid_orders += 1;
                paid_revenue_cents += order.total_cents;
            }
            _ => {}
        }
    }

    let variants = product_variants::Entity::find().all(&ctx.db).await?;
    let low_stock_variants = variants
        .into_iter()
        .filter(|v| v.available_stock() <= 5)
        .count() as u64;

    Ok(DashboardStats {
        total_products,
        active_products,
        total_orders,
        pending_payment_orders,
        paid_orders,
        paid_revenue_cents,
        low_stock_variants,
    })
}
