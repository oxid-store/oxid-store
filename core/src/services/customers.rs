use std::collections::HashMap;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    models::{orders, users},
    services::checkout::{self, ListOrdersFilter, OrderDetail},
};

#[derive(Clone, Debug, Deserialize)]
pub struct ListCustomersFilter {
    pub search: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ToggleCustomerInput {
    pub is_active: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct CustomerSummary {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub is_active: bool,
    pub orders_count: u64,
    pub total_spent_cents: i64,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedCustomers {
    pub items: Vec<CustomerSummary>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct CustomerDetail {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub is_active: bool,
    pub orders_count: u64,
    pub total_spent_cents: i64,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub orders: Vec<OrderDetail>,
}

pub async fn list_customers(
    ctx: &AppContext,
    filter: ListCustomersFilter,
) -> Result<PaginatedCustomers> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(25).clamp(1, 100);

    let mut query = users::Entity::find()
        .filter(users::Column::Role.eq("customer"))
        .order_by_desc(users::Column::CreatedAt);

    if let Some(search) = filter.search {
        let term = search.trim();
        if !term.is_empty() {
            let pattern = format!("%{term}%");
            query = query.filter(
                Condition::any()
                    .add(users::Column::Name.like(pattern.clone()))
                    .add(users::Column::Email.like(pattern)),
            );
        }
    }

    let paginator = query.paginate(&ctx.db, per_page);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;

    if rows.is_empty() {
        return Ok(PaginatedCustomers {
            items: vec![],
            page,
            per_page,
            total,
        });
    }

    let customer_ids: Vec<Uuid> = rows.iter().map(|u| u.id).collect();
    let customer_orders = orders::Entity::find()
        .filter(orders::Column::CustomerId.is_in(customer_ids))
        .all(&ctx.db)
        .await?;

    // Agrega contagem e total gasto (pedidos pagos/processados/enviados/entregues) em lote
    let mut stats_map: HashMap<Uuid, (u64, i64)> = HashMap::new();
    for o in customer_orders {
        if let Some(cid) = o.customer_id {
            let entry = stats_map.entry(cid).or_insert((0, 0));
            entry.0 += 1;
            if matches!(
                o.status.as_str(),
                "paid" | "processing" | "shipped" | "delivered"
            ) {
                entry.1 += o.total_cents;
            }
        }
    }

    let items = rows
        .into_iter()
        .map(|u| {
            let (orders_count, total_spent_cents) = stats_map.get(&u.id).copied().unwrap_or((0, 0));
            CustomerSummary {
                id: u.id,
                name: u.name,
                email: u.email,
                is_active: u.is_active,
                orders_count,
                total_spent_cents,
                created_at: u.created_at,
            }
        })
        .collect();

    Ok(PaginatedCustomers {
        items,
        page,
        per_page,
        total,
    })
}

pub async fn get_customer_detail(ctx: &AppContext, id: Uuid) -> Result<CustomerDetail> {
    let user = users::Entity::find_by_id(id)
        .filter(users::Column::Role.eq("customer"))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let paginated_orders = checkout::list_orders(
        ctx,
        Some(user.id),
        ListOrdersFilter {
            status: None,
            page: Some(1),
            per_page: Some(50),
        },
    )
    .await?;

    let orders_count = paginated_orders.total;
    let total_spent_cents = paginated_orders
        .items
        .iter()
        .filter(|o| {
            matches!(
                o.status.as_str(),
                "paid" | "processing" | "shipped" | "delivered"
            )
        })
        .map(|o| o.total_cents)
        .sum();

    Ok(CustomerDetail {
        id: user.id,
        name: user.name,
        email: user.email,
        is_active: user.is_active,
        orders_count,
        total_spent_cents,
        created_at: user.created_at,
        orders: paginated_orders.items,
    })
}

pub async fn toggle_customer(
    ctx: &AppContext,
    id: Uuid,
    is_active: bool,
) -> Result<CustomerSummary> {
    let user = users::Entity::find_by_id(id)
        .filter(users::Column::Role.eq("customer"))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut active: users::ActiveModel = user.into();
    active.is_active = Set(is_active);
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;

    let detail = get_customer_detail(ctx, updated.id).await?;
    Ok(CustomerSummary {
        id: detail.id,
        name: detail.name,
        email: detail.email,
        is_active: detail.is_active,
        orders_count: detail.orders_count,
        total_spent_cents: detail.total_spent_cents,
        created_at: detail.created_at,
    })
}
