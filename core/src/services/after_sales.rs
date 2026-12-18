//! Pós-venda: envios com rastreio, pedidos de devolução e registros de reembolso. O core guarda os
//! dados e as regras; etiquetas, logística reversa e o estorno do dinheiro ficam em plugins.

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
    TransactionTrait,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    models::{
        order_items, orders, product_variants, refunds, return_items, return_requests, shipments,
    },
    plugins,
    services::{
        audit::{self, AuditActor, StockChangeEntry},
        checkout,
        events::{self, DomainEventInput},
        store_settings,
    },
};

pub const SHIPMENT_STATUSES: [&str; 4] = ["preparing", "shipped", "delivered", "failed"];
/// Devoluções que ainda esperam alguém.
pub const OPEN_RETURNS: [&str; 2] = ["requested", "approved"];
const MAX_SHIPMENTS: usize = 20;

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ShipmentInput {
    pub carrier: Option<String>,
    pub tracking_code: Option<String>,
    pub tracking_url: Option<String>,
    pub status: Option<String>,
    pub external_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ReturnItemInput {
    pub order_item_id: Uuid,
    pub quantity: i32,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ReturnInput {
    pub reason: String,
    pub items: Vec<ReturnItemInput>,
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct UpdateReturnInput {
    pub status: Option<String>,
    pub store_note: Option<String>,
    pub return_code: Option<String>,
    pub return_url: Option<String>,
    /// Puts the items back in stock. Only for a received return, once.
    #[serde(default)]
    pub restock: bool,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct RefundInput {
    pub amount_cents: i64,
    pub return_id: Option<Uuid>,
    /// `manual` (the store already returned the money) or `gateway` (the payment plugin refunds).
    pub method: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateRefundInput {
    pub status: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReturnLine {
    pub order_item_id: Uuid,
    pub title: String,
    pub sku: String,
    pub quantity: i32,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReturnView {
    #[serde(flatten)]
    pub request: return_requests::Model,
    pub order_number: String,
    pub items: Vec<ReturnLine>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AfterSales {
    pub shipments: Vec<shipments::Model>,
    pub returns: Vec<ReturnView>,
    pub refunds: Vec<refunds::Model>,
    pub refunded_cents: i64,
}

impl AfterSales {
    /// O que o cliente pode ver: sem anotações internas nem referências de sistemas externos.
    #[must_use]
    pub fn for_customer(mut self) -> Self {
        for shipment in &mut self.shipments {
            shipment.external_id = None;
        }
        for refund in &mut self.refunds {
            refund.note = None;
            refund.external_id = None;
        }
        self
    }
}

fn text(field: &str, value: Option<&str>, max: usize) -> Result<Option<String>> {
    let value = value.map(str::trim).filter(|v| !v.is_empty());
    if value.is_some_and(|v| v.chars().count() > max) {
        return Err(Error::BadRequest(format!(
            "{field} must have at most {max} characters"
        )));
    }
    Ok(value.map(str::to_string))
}

fn link(field: &str, value: Option<&str>) -> Result<Option<String>> {
    let value = text(field, value, 500)?;
    if value.as_deref().is_some_and(|v| {
        !(v.starts_with("https://") || v.starts_with("http://")) || v.contains(char::is_whitespace)
    }) {
        return Err(Error::BadRequest(format!("{field} must be a web address")));
    }
    Ok(value)
}

async fn lock_order(txn: &DatabaseTransaction, order_id: Uuid) -> Result<orders::Model> {
    orders::Entity::find_by_id(order_id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(|| Error::NotFound)
}

async fn return_view(ctx: &AppContext, request: return_requests::Model) -> Result<ReturnView> {
    let order_number = orders::Entity::find_by_id(request.order_id)
        .one(&ctx.db)
        .await?
        .map(|o| o.order_number)
        .unwrap_or_default();
    let lines = return_items::Entity::find()
        .filter(return_items::Column::ReturnId.eq(request.id))
        .all(&ctx.db)
        .await?;
    let mut items = Vec::new();
    for line in lines {
        let item = order_items::Entity::find_by_id(line.order_item_id)
            .one(&ctx.db)
            .await?;
        items.push(ReturnLine {
            order_item_id: line.order_item_id,
            title: item
                .as_ref()
                .map(|i| i.title_snapshot.clone())
                .unwrap_or_default(),
            sku: item.map(|i| i.sku_snapshot).unwrap_or_default(),
            quantity: line.quantity,
        });
    }
    Ok(ReturnView {
        request,
        order_number,
        items,
    })
}

pub async fn overview(ctx: &AppContext, order_id: Uuid) -> Result<AfterSales> {
    let shipments = shipments::Entity::find()
        .filter(shipments::Column::OrderId.eq(order_id))
        .order_by_asc(shipments::Column::CreatedAt)
        .all(&ctx.db)
        .await?;
    let requests = return_requests::Entity::find()
        .filter(return_requests::Column::OrderId.eq(order_id))
        .order_by_asc(return_requests::Column::CreatedAt)
        .all(&ctx.db)
        .await?;
    let mut returns = Vec::new();
    for request in requests {
        returns.push(return_view(ctx, request).await?);
    }
    let refunds = refunds::Entity::find()
        .filter(refunds::Column::OrderId.eq(order_id))
        .order_by_asc(refunds::Column::CreatedAt)
        .all(&ctx.db)
        .await?;
    let refunded_cents = refunds
        .iter()
        .filter(|r| r.status == "completed")
        .map(|r| r.amount_cents)
        .sum();
    Ok(AfterSales {
        shipments,
        returns,
        refunds,
        refunded_cents,
    })
}

/// O pedido, só se for do cliente.
pub async fn owned_order(
    ctx: &AppContext,
    customer_id: Uuid,
    order_id: Uuid,
) -> Result<orders::Model> {
    orders::Entity::find_by_id(order_id)
        .filter(orders::Column::CustomerId.eq(customer_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)
}

fn shipment_payload(order: &orders::Model, s: &shipments::Model) -> Value {
    json!({
        "id": s.id,
        "order_id": s.order_id,
        "order_number": order.order_number,
        "carrier": s.carrier,
        "tracking_code": s.tracking_code,
        "tracking_url": s.tracking_url,
        "status": s.status,
    })
}

/// O andamento dos envios leva o pedido junto: enviado, e entregue quando todos chegaram.
async fn follow_shipments(ctx: &AppContext, order_id: Uuid, actor: &AuditActor) -> Result<()> {
    let Some(order) = orders::Entity::find_by_id(order_id).one(&ctx.db).await? else {
        return Ok(());
    };
    let live: Vec<_> = shipments::Entity::find()
        .filter(shipments::Column::OrderId.eq(order_id))
        .all(&ctx.db)
        .await?
        .into_iter()
        .filter(|s| s.status != "failed")
        .collect();
    let next = if !live.is_empty()
        && live.iter().all(|s| s.status == "delivered")
        && matches!(order.status.as_str(), "paid" | "processing" | "shipped")
    {
        "delivered"
    } else if live
        .iter()
        .any(|s| matches!(s.status.as_str(), "shipped" | "delivered"))
        && matches!(order.status.as_str(), "paid" | "processing")
    {
        "shipped"
    } else {
        return Ok(());
    };
    checkout::update_order_status(ctx, order_id, next.to_string(), false, actor).await?;
    Ok(())
}

/// Cria (`id` vazio) ou altera um envio. Sem mudança nada é gravado nem publicado.
pub async fn save_shipment(
    ctx: &AppContext,
    order_id: Uuid,
    id: Option<Uuid>,
    input: ShipmentInput,
    actor: &AuditActor,
) -> Result<shipments::Model> {
    if let Some(status) = &input.status {
        if !SHIPMENT_STATUSES.contains(&status.as_str()) {
            return Err(Error::BadRequest(format!(
                "shipment status must be one of: {}",
                SHIPMENT_STATUSES.join(", ")
            )));
        }
    }
    let carrier = text("carrier", input.carrier.as_deref(), 100)?;
    let tracking_code = text("tracking_code", input.tracking_code.as_deref(), 100)?;
    let tracking_url = link("tracking_url", input.tracking_url.as_deref())?;
    let external_id = text("external_id", input.external_id.as_deref(), 120)?;

    let txn = ctx.db.begin().await?;
    let order = lock_order(&txn, order_id).await?;
    if matches!(order.status.as_str(), "pending_payment" | "canceled") {
        return Err(Error::BadRequest(
            "only paid orders can be shipped".to_string(),
        ));
    }
    let now = Utc::now().fixed_offset();
    let current = match id {
        Some(id) => Some(
            shipments::Entity::find_by_id(id)
                .filter(shipments::Column::OrderId.eq(order_id))
                .one(&txn)
                .await?
                .ok_or_else(|| Error::NotFound)?,
        ),
        None => None,
    };
    let mut next = match &current {
        Some(model) => model.clone(),
        None => {
            let count = shipments::Entity::find()
                .filter(shipments::Column::OrderId.eq(order_id))
                .all(&txn)
                .await?
                .len();
            if count >= MAX_SHIPMENTS {
                return Err(Error::BadRequest("shipment limit reached".to_string()));
            }
            shipments::Model {
                id: Uuid::new_v4(),
                order_id,
                carrier: carrier
                    .clone()
                    .ok_or_else(|| Error::BadRequest("carrier is required".to_string()))?,
                tracking_code: None,
                tracking_url: None,
                status: "preparing".to_string(),
                external_id: None,
                shipped_at: None,
                delivered_at: None,
                created_at: now,
                updated_at: now,
            }
        }
    };
    // Campo ausente mantém o valor; texto vazio limpa os opcionais.
    if let Some(carrier) = carrier {
        next.carrier = carrier;
    }
    if input.tracking_code.is_some() {
        next.tracking_code = tracking_code;
    }
    if input.tracking_url.is_some() {
        next.tracking_url = tracking_url;
    }
    if input.external_id.is_some() {
        next.external_id = external_id;
    }
    if let Some(status) = input.status {
        next.status = status;
    }
    if matches!(next.status.as_str(), "shipped" | "delivered") && next.shipped_at.is_none() {
        next.shipped_at = Some(now);
    }
    if next.status == "delivered" && next.delivered_at.is_none() {
        next.delivered_at = Some(now);
    }
    if current.as_ref() == Some(&next) {
        txn.commit().await?;
        return Ok(next);
    }
    next.updated_at = now;
    let mut active: shipments::ActiveModel = next.clone().into();
    active = active.reset_all();
    let saved = if current.is_some() {
        active.update(&txn).await?
    } else {
        active.insert(&txn).await?
    };
    events::publish(
        &txn,
        DomainEventInput::new(
            events::SHIPMENT_UPDATED,
            "shipment",
            saved.id,
            shipment_payload(&order, &saved),
        ),
    )
    .await?;
    audit::record(
        &txn,
        actor,
        "shipment.save",
        "order",
        order_id.to_string(),
        shipment_payload(&order, &saved),
    )
    .await?;
    txn.commit().await?;
    follow_shipments(ctx, order_id, actor).await?;
    Ok(saved)
}

pub async fn update_shipment(
    ctx: &AppContext,
    id: Uuid,
    input: ShipmentInput,
    actor: &AuditActor,
) -> Result<shipments::Model> {
    let current = shipments::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    save_shipment(ctx, current.order_id, Some(id), input, actor).await
}

fn return_payload(order_number: &str, r: &return_requests::Model) -> Value {
    json!({
        "id": r.id,
        "order_id": r.order_id,
        "order_number": order_number,
        "status": r.status,
        "return_code": r.return_code,
        "restocked": r.restocked,
    })
}

/// Abre um pedido de devolução. `customer_id` limita ao dono do pedido e a pedidos entregues.
pub async fn request_return(
    ctx: &AppContext,
    order_id: Uuid,
    customer_id: Option<Uuid>,
    input: ReturnInput,
    actor: &AuditActor,
) -> Result<ReturnView> {
    let reason = text("reason", Some(&input.reason), 1000)?
        .ok_or_else(|| Error::BadRequest("reason is required".to_string()))?;
    if input.items.is_empty() || input.items.len() > 100 {
        return Err(Error::BadRequest("choose the items to return".to_string()));
    }

    let txn = ctx.db.begin().await?;
    let order = lock_order(&txn, order_id).await?;
    if customer_id.is_some_and(|id| order.customer_id != Some(id)) {
        return Err(Error::NotFound);
    }
    let allowed: &[&str] = if customer_id.is_some() {
        &["delivered"]
    } else {
        &["shipped", "delivered"]
    };
    if !allowed.contains(&order.status.as_str()) {
        return Err(Error::BadRequest(
            "only delivered orders can be returned".to_string(),
        ));
    }

    let ordered = order_items::Entity::find()
        .filter(order_items::Column::OrderId.eq(order_id))
        .all(&txn)
        .await?;
    let earlier: Vec<Uuid> = return_requests::Entity::find()
        .filter(return_requests::Column::OrderId.eq(order_id))
        .filter(return_requests::Column::Status.is_not_in(["rejected", "canceled"]))
        .all(&txn)
        .await?
        .into_iter()
        .map(|r| r.id)
        .collect();
    let taken = return_items::Entity::find()
        .filter(return_items::Column::ReturnId.is_in(earlier))
        .all(&txn)
        .await?;

    let mut seen = Vec::new();
    for wanted in &input.items {
        let item = ordered
            .iter()
            .find(|i| i.id == wanted.order_item_id)
            .ok_or_else(|| Error::BadRequest("item does not belong to this order".to_string()))?;
        let used: i32 = taken
            .iter()
            .filter(|t| t.order_item_id == item.id)
            .map(|t| t.quantity)
            .sum();
        if wanted.quantity < 1 || wanted.quantity > item.quantity - used || seen.contains(&item.id)
        {
            return Err(Error::BadRequest(format!(
                "invalid return quantity for '{}'",
                item.title_snapshot
            )));
        }
        seen.push(item.id);
    }

    let now = Utc::now().fixed_offset();
    let request = return_requests::ActiveModel {
        id: Set(Uuid::new_v4()),
        order_id: Set(order_id),
        status: Set("requested".to_string()),
        reason: Set(reason),
        store_note: Set(None),
        return_code: Set(None),
        return_url: Set(None),
        restocked: Set(false),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;
    for wanted in input.items {
        return_items::ActiveModel {
            id: Set(Uuid::new_v4()),
            return_id: Set(request.id),
            order_item_id: Set(wanted.order_item_id),
            quantity: Set(wanted.quantity),
        }
        .insert(&txn)
        .await?;
    }
    events::publish(
        &txn,
        DomainEventInput::new(
            events::RETURN_REQUESTED,
            "return",
            request.id,
            return_payload(&order.order_number, &request),
        ),
    )
    .await?;
    audit::record(
        &txn,
        actor,
        "return.request",
        "order",
        order_id.to_string(),
        return_payload(&order.order_number, &request),
    )
    .await?;
    txn.commit().await?;
    return_view(ctx, request).await
}

fn can_move(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("requested", "approved" | "rejected" | "canceled")
            | ("approved", "received" | "rejected" | "canceled")
    )
}

async fn restock(
    txn: &DatabaseTransaction,
    request: &return_requests::Model,
    actor: &AuditActor,
) -> Result<()> {
    let lines = return_items::Entity::find()
        .filter(return_items::Column::ReturnId.eq(request.id))
        .all(txn)
        .await?;
    for line in lines {
        let Some(item) = order_items::Entity::find_by_id(line.order_item_id)
            .one(txn)
            .await?
        else {
            continue;
        };
        let Some(variant) = product_variants::Entity::find_by_id(item.variant_id)
            .lock_exclusive()
            .one(txn)
            .await?
        else {
            continue;
        };
        let before = variant.stock_quantity;
        let reserved = variant.reserved_quantity;
        let (variant_id, product_id, sku) = (variant.id, variant.product_id, variant.sku.clone());
        let mut active: product_variants::ActiveModel = variant.into();
        active.stock_quantity = Set(before.saturating_add(line.quantity));
        active.updated_at = Set(Utc::now().fixed_offset());
        let updated = active.update(txn).await?;
        audit::record_stock_change(
            txn,
            actor,
            StockChangeEntry {
                variant_id,
                product_id,
                sku: &sku,
                reason: "return",
                stock_before: before,
                stock_after: updated.stock_quantity,
                reserved_before: reserved,
                reserved_after: reserved,
                order_id: Some(request.order_id),
            },
        )
        .await?;
        events::publish(
            txn,
            DomainEventInput::new(
                events::STOCK_CHANGED,
                "product_variant",
                variant_id,
                json!({
                    "variant_id": variant_id,
                    "product_id": product_id,
                    "sku": sku,
                    "previous_stock_quantity": before,
                    "stock_quantity": updated.stock_quantity,
                    "previous_reserved_quantity": reserved,
                    "reserved_quantity": reserved,
                    "available_stock": updated.available_stock(),
                    "reason": "return",
                    "order_id": request.order_id,
                }),
            ),
        )
        .await?;
    }
    Ok(())
}

/// When every unit of the order is back in the store, the order becomes `returned`. A partial
/// return leaves the order as it is. The caller holds the order row locked inside `txn`.
async fn mark_returned_when_complete(
    txn: &DatabaseTransaction,
    order: orders::Model,
    actor: &AuditActor,
) -> Result<()> {
    if !matches!(order.status.as_str(), "shipped" | "delivered") {
        return Ok(());
    }
    let ordered: i32 = order_items::Entity::find()
        .filter(order_items::Column::OrderId.eq(order.id))
        .all(txn)
        .await?
        .iter()
        .map(|i| i.quantity)
        .sum();
    let received: Vec<Uuid> = return_requests::Entity::find()
        .filter(return_requests::Column::OrderId.eq(order.id))
        .filter(return_requests::Column::Status.eq("received"))
        .all(txn)
        .await?
        .into_iter()
        .map(|r| r.id)
        .collect();
    let back: i32 = return_items::Entity::find()
        .filter(return_items::Column::ReturnId.is_in(received))
        .all(txn)
        .await?
        .iter()
        .map(|l| l.quantity)
        .sum();
    if ordered == 0 || back < ordered {
        return Ok(());
    }

    let previous = order.status.clone();
    let (order_id, order_number, customer_id, total_cents) =
        (order.id, order.order_number.clone(), order.customer_id, order.total_cents);
    let now = Utc::now().fixed_offset();
    let mut active: orders::ActiveModel = order.into();
    active.status = Set("returned".to_string());
    active.updated_at = Set(now);
    active.update(txn).await?;
    audit::record(
        txn,
        actor,
        "order.returned",
        "order",
        order_id.to_string(),
        json!({
            "order_number": order_number,
            "status": { "before": previous, "after": "returned" },
        }),
    )
    .await?;
    events::publish(
        txn,
        DomainEventInput::new(
            events::ORDER_STATUS_CHANGED,
            "order",
            order_id,
            json!({
                "id": order_id,
                "order_number": order_number,
                "customer_id": customer_id,
                "previous_status": previous,
                "status": "returned",
                "total_cents": total_cents,
                "updated_at": now.to_rfc3339(),
            }),
        ),
    )
    .await?;
    Ok(())
}

pub async fn update_return(
    ctx: &AppContext,
    id: Uuid,
    input: UpdateReturnInput,
    actor: &AuditActor,
) -> Result<ReturnView> {
    let note = text("store_note", input.store_note.as_deref(), 1000)?;
    let code = text("return_code", input.return_code.as_deref(), 100)?;
    let url = link("return_url", input.return_url.as_deref())?;
    let order_id = return_requests::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?
        .order_id;

    let txn = ctx.db.begin().await?;
    let order = lock_order(&txn, order_id).await?;
    let current = return_requests::Entity::find_by_id(id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    let mut next = current.clone();
    if let Some(status) = input.status.filter(|s| *s != current.status) {
        if !can_move(&current.status, &status) {
            return Err(Error::BadRequest(format!(
                "a return cannot go from {} to {status}",
                current.status
            )));
        }
        next.status = status;
    }
    if input.store_note.is_some() {
        next.store_note = note;
    }
    if input.return_code.is_some() {
        next.return_code = code;
    }
    if input.return_url.is_some() {
        next.return_url = url;
    }
    if input.restock && !current.restocked {
        if next.status != "received" {
            return Err(Error::BadRequest(
                "items go back to stock only after the return is received".to_string(),
            ));
        }
        restock(&txn, &current, actor).await?;
        next.restocked = true;
    }
    if next == current {
        txn.commit().await?;
        return return_view(ctx, current).await;
    }
    next.updated_at = Utc::now().fixed_offset();
    let active: return_requests::ActiveModel = next.into();
    let saved = active.reset_all().update(&txn).await?;
    if saved.status == "received" && current.status != "received" {
        mark_returned_when_complete(&txn, order.clone(), actor).await?;
    }
    events::publish(
        &txn,
        DomainEventInput::new(
            events::RETURN_UPDATED,
            "return",
            saved.id,
            return_payload(&order.order_number, &saved),
        ),
    )
    .await?;
    audit::record(
        &txn,
        actor,
        "return.update",
        "order",
        order_id.to_string(),
        return_payload(&order.order_number, &saved),
    )
    .await?;
    txn.commit().await?;
    return_view(ctx, saved).await
}

/// O cliente desiste de uma devolução que a loja ainda não respondeu.
pub async fn cancel_own_return(
    ctx: &AppContext,
    customer_id: Uuid,
    id: Uuid,
    actor: &AuditActor,
) -> Result<ReturnView> {
    let request = return_requests::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    owned_order(ctx, customer_id, request.order_id).await?;
    if request.status != "requested" {
        return Err(Error::BadRequest(
            "this return can no longer be canceled".to_string(),
        ));
    }
    update_return(
        ctx,
        id,
        UpdateReturnInput {
            status: Some("canceled".to_string()),
            ..Default::default()
        },
        actor,
    )
    .await
}

pub async fn list_returns(ctx: &AppContext, status: Option<String>) -> Result<Vec<ReturnView>> {
    let mut query = return_requests::Entity::find()
        .order_by_desc(return_requests::Column::CreatedAt)
        .limit(100);
    if let Some(status) = status.filter(|s| !s.is_empty()) {
        query = query.filter(return_requests::Column::Status.eq(status));
    }
    let mut views = Vec::new();
    for request in query.all(&ctx.db).await? {
        views.push(return_view(ctx, request).await?);
    }
    Ok(views)
}

fn refund_payload(r: &refunds::Model) -> Value {
    json!({
        "id": r.id,
        "order_id": r.order_id,
        "return_id": r.return_id,
        "amount_cents": r.amount_cents,
        "method": r.method,
        "status": r.status,
    })
}

async fn announce_refund(
    txn: &DatabaseTransaction,
    refund: &refunds::Model,
    actor: &AuditActor,
) -> Result<()> {
    events::publish(
        txn,
        DomainEventInput::new(
            events::REFUND_UPDATED,
            "refund",
            refund.id,
            refund_payload(refund),
        ),
    )
    .await?;
    audit::record(
        txn,
        actor,
        "refund.save",
        "order",
        refund.order_id.to_string(),
        refund_payload(refund),
    )
    .await?;
    Ok(())
}

async fn finish_refund(
    ctx: &AppContext,
    id: Uuid,
    status: &str,
    external_id: Option<String>,
    note: Option<String>,
    actor: &AuditActor,
) -> Result<refunds::Model> {
    let txn = ctx.db.begin().await?;
    let current = refunds::Entity::find_by_id(id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    if current.status != "pending" {
        return Err(Error::BadRequest(
            "this refund is already closed".to_string(),
        ));
    }
    let mut active: refunds::ActiveModel = current.into();
    active.status = Set(status.to_string());
    if external_id.is_some() {
        active.external_id = Set(external_id);
    }
    if note.is_some() {
        active.note = Set(note);
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    let saved = active.update(&txn).await?;
    announce_refund(&txn, &saved, actor).await?;
    if status == "completed" {
        if let Some(order) = orders::Entity::find_by_id(saved.order_id).one(&txn).await? {
            let refunded: i64 = refunds::Entity::find()
                .filter(refunds::Column::OrderId.eq(saved.order_id))
                .filter(refunds::Column::Status.ne("failed"))
                .all(&txn)
                .await?
                .iter()
                .map(|r| r.amount_cents)
                .sum();
            if refunded >= order.total_cents {
                crate::services::license_keys::revoke_for_order(&txn, saved.order_id).await?;
            }
        }
    }
    txn.commit().await?;
    Ok(saved)
}

/// Registra um reembolso. A soma dos reembolsos não falhos nunca passa do total do pedido.
pub async fn create_refund(
    ctx: &AppContext,
    order_id: Uuid,
    input: RefundInput,
    actor: &AuditActor,
) -> Result<refunds::Model> {
    let gateway = match input.method.as_str() {
        "manual" => false,
        "gateway" => true,
        _ => {
            return Err(Error::BadRequest(
                "method must be manual or gateway".to_string(),
            ))
        }
    };
    let note = text("note", input.note.as_deref(), 500)?;

    let txn = ctx.db.begin().await?;
    let order = lock_order(&txn, order_id).await?;
    if order.status == "pending_payment" {
        return Err(Error::BadRequest(
            "this order has not been paid".to_string(),
        ));
    }
    if let Some(return_id) = input.return_id {
        return_requests::Entity::find_by_id(return_id)
            .filter(return_requests::Column::OrderId.eq(order_id))
            .one(&txn)
            .await?
            .ok_or_else(|| Error::BadRequest("return does not belong to this order".to_string()))?;
    }
    let committed: i64 = refunds::Entity::find()
        .filter(refunds::Column::OrderId.eq(order_id))
        .filter(refunds::Column::Status.ne("failed"))
        .all(&txn)
        .await?
        .iter()
        .map(|r| r.amount_cents)
        .sum();
    let left = order.total_cents - committed;
    if input.amount_cents <= 0 || input.amount_cents > left {
        return Err(Error::BadRequest(format!(
            "amount must be between 1 and {left} cents"
        )));
    }
    let payment = if gateway {
        let (slug, external) = order
            .payment_plugin_id
            .clone()
            .zip(order.payment_external_id.clone())
            .ok_or_else(|| Error::BadRequest("this order has no gateway payment".to_string()))?;
        // Falha antes de gravar quando o plugin não sabe estornar.
        plugins::refunds::ensure_supported(ctx, &slug).await?;
        Some((slug, external))
    } else {
        None
    };

    let now = Utc::now().fixed_offset();
    let refund = refunds::ActiveModel {
        id: Set(Uuid::new_v4()),
        order_id: Set(order_id),
        return_id: Set(input.return_id),
        amount_cents: Set(input.amount_cents),
        method: Set(input.method),
        status: Set(if gateway { "pending" } else { "completed" }.to_string()),
        external_id: Set(None),
        note: Set(note),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;
    announce_refund(&txn, &refund, actor).await?;
    if committed + refund.amount_cents >= order.total_cents {
        crate::services::license_keys::revoke_for_order(&txn, order_id).await?;
    }
    txn.commit().await?;

    let Some((slug, payment_external_id)) = payment else {
        return Ok(refund);
    };
    let currency = store_settings::get_settings(ctx).await?.default_currency;
    let request = json!({
        "refund_id": refund.id,
        "payment_external_id": payment_external_id,
        "order_number": order.order_number,
        "amount_cents": refund.amount_cents,
        // For a gateway that refunds a card plan, not each installment.
        "installments": order.installments,
        "order_total_cents": order.total_cents,
        "currency": currency,
    });
    match plugins::refunds::refund(ctx, &slug, request).await {
        Ok(outcome) if outcome.status == "pending" => {
            let mut active: refunds::ActiveModel = refund.into();
            active.external_id = Set(outcome.external_id);
            Ok(active.update(&ctx.db).await?)
        }
        Ok(outcome) => {
            finish_refund(
                ctx,
                refund.id,
                &outcome.status,
                outcome.external_id,
                outcome.error,
                actor,
            )
            .await
        }
        // Sem resposta não se sabe se o dinheiro saiu: continua pendente para não estornar de novo.
        Err(err) => {
            tracing::error!(refund_id = %refund.id, error = %err, "gateway refund without answer");
            let mut active: refunds::ActiveModel = refund.into();
            active.note = Set(Some(
                "No answer from the payment gateway. Check there before closing this refund."
                    .to_string(),
            ));
            Ok(active.update(&ctx.db).await?)
        }
    }
}

/// A paid order was canceled before preparation: ask the payment plugin to give back what is left.
/// The cancellation already happened and stays even if this fails, so nothing is returned as an
/// error: the refund record shows a failure from the gateway, and a refund that could not even be
/// asked for (an order paid some other way) is left to the owner and noted in the audit log.
pub async fn refund_canceled_order(ctx: &AppContext, order_id: Uuid, actor: &AuditActor) {
    let outcome = async {
        let order = orders::Entity::find_by_id(order_id)
            .one(&ctx.db)
            .await?
            .ok_or_else(|| Error::NotFound)?;
        let committed: i64 = refunds::Entity::find()
            .filter(refunds::Column::OrderId.eq(order_id))
            .filter(refunds::Column::Status.ne("failed"))
            .all(&ctx.db)
            .await?
            .iter()
            .map(|r| r.amount_cents)
            .sum();
        let left = order.total_cents - committed;
        if left <= 0 {
            return Ok(());
        }
        create_refund(
            ctx,
            order_id,
            RefundInput {
                amount_cents: left,
                return_id: None,
                method: "gateway".to_string(),
                note: Some("Order canceled before preparation.".to_string()),
            },
            actor,
        )
        .await
        .map(|_| ())
    }
    .await;
    if let Err(err) = outcome {
        tracing::warn!(%order_id, error = %err, "refund of a canceled order was not made");
        let note = async {
            let txn = ctx.db.begin().await?;
            audit::record(
                &txn,
                actor,
                "order.cancel_refund_skipped",
                "order",
                order_id.to_string(),
                json!({ "reason": err.to_string() }),
            )
            .await?;
            txn.commit().await?;
            Ok::<(), Error>(())
        }
        .await;
        if let Err(note_err) = note {
            tracing::error!(%order_id, error = %note_err, "could not record the skipped refund");
        }
    }
}

/// What a gateway notice about a refund or a chargeback does to the refunds of an order.
#[derive(Debug, PartialEq, Eq)]
enum GatewayRefund {
    Nothing,
    /// A refund that waited for the gateway is now done.
    ClosePending(Uuid),
    Create { amount_cents: i64, pending: bool },
}

fn plan_gateway_refund(
    total_cents: i64,
    committed_cents: i64,
    pending: Option<Uuid>,
    disputed: bool,
) -> GatewayRefund {
    let left = total_cents - committed_cents;
    match (disputed, pending) {
        // Same notice twice, or the money is already accounted for.
        (true, Some(_)) => GatewayRefund::Nothing,
        (false, Some(id)) => GatewayRefund::ClosePending(id),
        (_, None) if left <= 0 => GatewayRefund::Nothing,
        (_, None) => GatewayRefund::Create { amount_cents: left, pending: disputed },
    }
}

/// Records that the gateway returned the money (`disputed` false) or that the customer opened a
/// chargeback (`disputed` true). A chargeback stays pending: the owner closes it when the dispute
/// ends. Repeated notices change nothing, because only what is left of the order is recorded.
pub async fn record_gateway_refund(
    ctx: &AppContext,
    plugin_slug: &str,
    payment_external_id: &str,
    disputed: bool,
    actor: &AuditActor,
) -> Result<Option<refunds::Model>> {
    let found = orders::Entity::find()
        .filter(orders::Column::PaymentExternalId.eq(payment_external_id))
        .filter(orders::Column::PaymentPluginId.eq(plugin_slug))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let txn = ctx.db.begin().await?;
    let order = lock_order(&txn, found.id).await?;
    if order.status == "pending_payment" || order.status == "canceled" {
        return Ok(None);
    }
    let all = refunds::Entity::find()
        .filter(refunds::Column::OrderId.eq(order.id))
        .filter(refunds::Column::Status.ne("failed"))
        .all(&txn)
        .await?;
    let committed: i64 = all.iter().map(|r| r.amount_cents).sum();
    let pending = all.iter().find(|r| r.status == "pending").map(|r| r.id);

    match plan_gateway_refund(order.total_cents, committed, pending, disputed) {
        GatewayRefund::Nothing => Ok(None),
        GatewayRefund::ClosePending(id) => {
            txn.commit().await?;
            let note = Some("Confirmed by the payment gateway.".to_string());
            Ok(Some(finish_refund(ctx, id, "completed", None, note, actor).await?))
        }
        GatewayRefund::Create { amount_cents, pending } => {
            let now = Utc::now().fixed_offset();
            let note = if pending {
                "Chargeback opened at the payment gateway. Close this refund when the dispute ends: completed if the money is lost, failed if you win."
            } else {
                "Reported by the payment gateway."
            };
            let refund = refunds::ActiveModel {
                id: Set(Uuid::new_v4()),
                order_id: Set(order.id),
                return_id: Set(None),
                amount_cents: Set(amount_cents),
                method: Set("gateway".to_string()),
                status: Set(if pending { "pending" } else { "completed" }.to_string()),
                external_id: Set(None),
                note: Set(Some(note.to_string())),
                created_at: Set(now),
                updated_at: Set(now),
            }
            .insert(&txn)
            .await?;
            announce_refund(&txn, &refund, actor).await?;
            if committed + refund.amount_cents >= order.total_cents {
                crate::services::license_keys::revoke_for_order(&txn, order.id).await?;
            }
            txn.commit().await?;
            Ok(Some(refund))
        }
    }
}

pub async fn update_refund(
    ctx: &AppContext,
    id: Uuid,
    input: UpdateRefundInput,
    actor: &AuditActor,
) -> Result<refunds::Model> {
    if !matches!(input.status.as_str(), "completed" | "failed") {
        return Err(Error::BadRequest(
            "status must be completed or failed".to_string(),
        ));
    }
    let note = text("note", input.note.as_deref(), 500)?;
    finish_refund(ctx, id, &input.status, None, note, actor).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gateway_refund_notice_records_what_is_left_once() {
        let id = Uuid::new_v4();
        // Refunded at the gateway: the whole order is recorded as completed.
        assert_eq!(
            plan_gateway_refund(10_000, 0, None, false),
            GatewayRefund::Create { amount_cents: 10_000, pending: false }
        );
        // The same notice again: nothing left, nothing recorded.
        assert_eq!(plan_gateway_refund(10_000, 10_000, None, false), GatewayRefund::Nothing);
        // A refund asked in the Admin that waited for the gateway is closed, not duplicated.
        assert_eq!(plan_gateway_refund(10_000, 10_000, Some(id), false), GatewayRefund::ClosePending(id));
        // A chargeback waits for the owner; a second notice does not add another.
        assert_eq!(
            plan_gateway_refund(10_000, 4_000, None, true),
            GatewayRefund::Create { amount_cents: 6_000, pending: true }
        );
        assert_eq!(plan_gateway_refund(10_000, 10_000, Some(id), true), GatewayRefund::Nothing);
    }

    #[test]
    fn closed_returns_stay_closed() {
        assert!(can_move("requested", "approved"));
        assert!(can_move("approved", "received"));
        assert!(!can_move("requested", "received"));
        for closed in ["received", "rejected", "canceled"] {
            assert!(!can_move(closed, "approved"));
        }
    }

    #[test]
    fn tracking_links_are_web_addresses() {
        assert!(link("u", Some("https://carrier.example/x")).is_ok());
        assert!(link("u", Some("javascript:alert(1)")).is_err());
        assert_eq!(link("u", Some("  ")).unwrap(), None);
    }
}
