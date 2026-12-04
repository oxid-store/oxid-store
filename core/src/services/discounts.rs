use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    models::discounts,
    services::audit::{self, AuditActor},
};

const ALLOWED_TYPES: [&str; 3] = ["percentage", "fixed_amount", "free_shipping"];

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateDiscountInput {
    pub code: String,
    pub name: String,
    pub discount_type: String,
    pub value: i64,
    pub min_order_cents: Option<i64>,
    pub max_uses: Option<i32>,
    pub starts_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub ends_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub is_active: Option<bool>,
}

/// Atualização completa (PUT): `max_uses`, `starts_at` e `ends_at` nulos limpam o campo.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateDiscountInput {
    pub code: String,
    pub name: String,
    pub discount_type: String,
    pub value: i64,
    pub min_order_cents: Option<i64>,
    pub max_uses: Option<i32>,
    pub starts_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub ends_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub is_active: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ToggleDiscountInput {
    pub is_active: bool,
}

pub fn normalize_code(raw: &str) -> String {
    raw.trim().to_uppercase()
}

/// Valida elegibilidade do cupom e calcula o desconto em centavos (`i64`).
pub fn evaluate_discount(
    discount: &discounts::Model,
    subtotal_cents: i64,
    shipping_cents: i64,
) -> Result<i64> {
    if !discount.is_active {
        return Err(Error::BadRequest("coupon is inactive".to_string()));
    }

    let now = Utc::now().fixed_offset();
    if let Some(starts) = discount.starts_at {
        if now < starts {
            return Err(Error::BadRequest("coupon is not valid yet".to_string()));
        }
    }
    if let Some(ends) = discount.ends_at {
        if now > ends {
            return Err(Error::BadRequest("coupon has expired".to_string()));
        }
    }

    if let Some(max_uses) = discount.max_uses {
        if discount.uses_count >= max_uses {
            return Err(Error::BadRequest(
                "coupon usage limit reached".to_string(),
            ));
        }
    }

    if subtotal_cents < discount.min_order_cents {
        return Err(Error::BadRequest(format!(
            "minimum order amount not reached ({} cents required)",
            discount.min_order_cents
        )));
    }

    let amount = match discount.discount_type.as_str() {
        "percentage" => (subtotal_cents * discount.value) / 100,
        "fixed_amount" => discount.value.min(subtotal_cents),
        "free_shipping" => shipping_cents,
        _ => 0,
    };

    Ok(amount.max(0))
}

pub async fn list_discounts(ctx: &AppContext) -> Result<Vec<discounts::Model>> {
    let items = discounts::Entity::find()
        .order_by_desc(discounts::Column::CreatedAt)
        .all(&ctx.db)
        .await?;
    Ok(items)
}

pub async fn find_by_code(
    ctx: &AppContext,
    code: &str,
) -> Result<Option<discounts::Model>> {
    let normalized = normalize_code(code);
    let item = discounts::Entity::find()
        .filter(discounts::Column::Code.eq(normalized))
        .one(&ctx.db)
        .await?;
    Ok(item)
}

fn discount_snapshot(d: &discounts::Model) -> Value {
    json!({
        "code": d.code,
        "name": d.name,
        "discount_type": d.discount_type,
        "value": d.value,
        "min_order_cents": d.min_order_cents,
        "max_uses": d.max_uses,
        "starts_at": d.starts_at,
        "ends_at": d.ends_at,
        "is_active": d.is_active,
    })
}

pub async fn create_discount(
    ctx: &AppContext,
    input: CreateDiscountInput,
    actor: &AuditActor,
) -> Result<discounts::Model> {
    let code = normalize_code(&input.code);
    let name = input.name.trim().to_string();
    if code.is_empty() || name.is_empty() {
        return Err(Error::BadRequest("code and name are required".to_string()));
    }

    if !ALLOWED_TYPES.contains(&input.discount_type.as_str()) {
        return Err(Error::BadRequest(
            "invalid discount_type. Allowed: percentage, fixed_amount, free_shipping".to_string(),
        ));
    }

    if input.discount_type == "percentage" && !(1..=100).contains(&input.value) {
        return Err(Error::BadRequest(
            "percentage value must be between 1 and 100".to_string(),
        ));
    }
    if input.discount_type == "fixed_amount" && input.value <= 0 {
        return Err(Error::BadRequest(
            "fixed_amount value (in cents) must be greater than zero".to_string(),
        ));
    }

    if find_by_code(ctx, &code).await?.is_some() {
        return Err(Error::BadRequest(format!("coupon code '{code}' already exists")));
    }

    let now = Utc::now().fixed_offset();
    let created = discounts::ActiveModel {
        id: Set(Uuid::new_v4()),
        code: Set(code),
        name: Set(name),
        discount_type: Set(input.discount_type),
        value: Set(input.value),
        min_order_cents: Set(input.min_order_cents.unwrap_or(0).max(0)),
        max_uses: Set(input.max_uses),
        uses_count: Set(0),
        starts_at: Set(input.starts_at),
        ends_at: Set(input.ends_at),
        is_active: Set(input.is_active.unwrap_or(true)),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&ctx.db)
    .await?;

    let changes = audit::diff_objects(&json!({}), &discount_snapshot(&created));
    audit::record(
        &ctx.db,
        actor,
        "discount.create",
        "discount",
        created.id.to_string(),
        changes,
    )
    .await?;

    Ok(created)
}

pub async fn update_discount(
    ctx: &AppContext,
    id: Uuid,
    input: UpdateDiscountInput,
    actor: &AuditActor,
) -> Result<discounts::Model> {
    let existing = discounts::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let before_snap = discount_snapshot(&existing);

    let code = normalize_code(&input.code);
    let name = input.name.trim().to_string();
    if code.is_empty() || name.is_empty() {
        return Err(Error::BadRequest("code and name are required".to_string()));
    }
    if !ALLOWED_TYPES.contains(&input.discount_type.as_str()) {
        return Err(Error::BadRequest(
            "invalid discount_type. Allowed: percentage, fixed_amount, free_shipping".to_string(),
        ));
    }
    if input.discount_type == "percentage" && !(1..=100).contains(&input.value) {
        return Err(Error::BadRequest(
            "percentage value must be between 1 and 100".to_string(),
        ));
    }
    if input.discount_type == "fixed_amount" && input.value <= 0 {
        return Err(Error::BadRequest(
            "fixed_amount value (in cents) must be greater than zero".to_string(),
        ));
    }
    if let (Some(starts), Some(ends)) = (input.starts_at, input.ends_at) {
        if ends < starts {
            return Err(Error::BadRequest(
                "ends_at must be after starts_at".to_string(),
            ));
        }
    }
    if let Some(other) = find_by_code(ctx, &code).await? {
        if other.id != id {
            return Err(Error::BadRequest(format!("coupon code '{code}' already exists")));
        }
    }

    let is_active = input.is_active.unwrap_or(existing.is_active);
    let mut active: discounts::ActiveModel = existing.into();
    active.code = Set(code);
    active.name = Set(name);
    active.discount_type = Set(input.discount_type);
    active.value = Set(input.value);
    active.min_order_cents = Set(input.min_order_cents.unwrap_or(0).max(0));
    active.max_uses = Set(input.max_uses);
    active.starts_at = Set(input.starts_at);
    active.ends_at = Set(input.ends_at);
    active.is_active = Set(is_active);
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;

    let diff = audit::diff_objects(&before_snap, &discount_snapshot(&updated));
    if diff.as_object().is_some_and(|m| !m.is_empty()) {
        audit::record(
            &ctx.db,
            actor,
            "discount.update",
            "discount",
            id.to_string(),
            diff,
        )
        .await?;
    }

    Ok(updated)
}

pub async fn toggle_discount(
    ctx: &AppContext,
    id: Uuid,
    is_active: bool,
    actor: &AuditActor,
) -> Result<discounts::Model> {
    let existing = discounts::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let was_active = existing.is_active;
    let code = existing.code.clone();
    let mut active: discounts::ActiveModel = existing.into();
    active.is_active = Set(is_active);
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;

    if was_active != updated.is_active {
        audit::record(
            &ctx.db,
            actor,
            "discount.toggle",
            "discount",
            id.to_string(),
            json!({
                "code": code,
                "is_active": { "before": was_active, "after": updated.is_active },
            }),
        )
        .await?;
    }

    Ok(updated)
}

pub async fn delete_discount(ctx: &AppContext, id: Uuid, actor: &AuditActor) -> Result<()> {
    let existing = discounts::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    let before_snap = discount_snapshot(&existing);

    let res = discounts::Entity::delete_by_id(id).exec(&ctx.db).await?;
    if res.rows_affected == 0 {
        return Err(Error::NotFound);
    }

    let changes = audit::diff_objects(&before_snap, &json!({}));
    audit::record(
        &ctx.db,
        actor,
        "discount.delete",
        "discount",
        id.to_string(),
        changes,
    )
    .await?;

    Ok(())
}
