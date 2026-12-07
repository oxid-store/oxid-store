//! Leitura de dados da loja para plugins. O plugin nunca recebe SQL nem uma conexão: pede uma
//! visão pronta e o núcleo decide o que entra nela.

use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement};
use serde_json::{json, Value};

/// Recursos que um plugin pode pedir em `capabilities.read`.
pub const READ_RESOURCES: [&str; 1] = ["carts"];

pub const DEFAULT_IDLE_MINUTES: i64 = 60;
pub const MAX_IDLE_MINUTES: i64 = 60 * 24 * 30;
pub const DEFAULT_LIMIT: i64 = 50;
pub const MAX_LIMIT: i64 = 100;

const ABANDONED_CARTS_SQL: &str = r#"
WITH consent AS (
    SELECT DISTINCT ON (user_id) user_id, marketing
    FROM consent_records
    WHERE user_id IS NOT NULL
    ORDER BY user_id, created_at DESC
)
SELECT c.id::text AS cart_id,
       u.id::text AS customer_id,
       u.name AS customer_name,
       u.email AS customer_email,
       c.currency AS currency,
       to_char(GREATEST(c.updated_at, MAX(ci.updated_at)) AT TIME ZONE 'UTC',
               'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS last_activity_at,
       COALESCE(SUM(ci.quantity::bigint * ci.unit_price_cents), 0)::bigint AS subtotal_cents,
       json_agg(json_build_object(
           'sku', v.sku,
           'product', p.title,
           'variant', v.title,
           'quantity', ci.quantity,
           'unit_price_cents', ci.unit_price_cents
       ) ORDER BY ci.created_at) AS items
FROM carts c
JOIN users u ON u.id = c.customer_id
JOIN consent k ON k.user_id = u.id AND k.marketing
JOIN cart_items ci ON ci.cart_id = c.id
JOIN product_variants v ON v.id = ci.variant_id
JOIN products p ON p.id = v.product_id
WHERE u.is_active
  AND u.role = 'customer'
  AND u.email NOT LIKE '%@deleted.invalid'
GROUP BY c.id, u.id
HAVING GREATEST(c.updated_at, MAX(ci.updated_at)) < $1
ORDER BY GREATEST(c.updated_at, MAX(ci.updated_at)) DESC
LIMIT $2
"#;

/// Carrinhos parados há pelo menos `idle_minutes`, só de clientes cuja última escolha de cookies
/// aceitou marketing. Carrinho vazio, cliente sem conta e conta apagada não entram.
pub async fn abandoned_carts(
    db: &DatabaseConnection,
    idle_minutes: Option<i64>,
    limit: Option<i64>,
) -> Result<Vec<Value>> {
    let idle = idle_minutes.unwrap_or(DEFAULT_IDLE_MINUTES);
    if !(1..=MAX_IDLE_MINUTES).contains(&idle) {
        return Err(Error::BadRequest(format!(
            "idle_minutes must be between 1 and {MAX_IDLE_MINUTES}"
        )));
    }
    let limit = limit.unwrap_or(DEFAULT_LIMIT);
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(Error::BadRequest(format!("limit must be between 1 and {MAX_LIMIT}")));
    }
    let before = (Utc::now() - Duration::minutes(idle)).fixed_offset();
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            ABANDONED_CARTS_SQL,
            [before.into(), limit.into()],
        ))
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok(json!({
                "cart_id": row.try_get::<String>("", "cart_id")?,
                "customer": {
                    "id": row.try_get::<String>("", "customer_id")?,
                    "name": row.try_get::<String>("", "customer_name")?,
                    "email": row.try_get::<String>("", "customer_email")?,
                },
                "currency": row.try_get::<String>("", "currency")?,
                "last_activity_at": row.try_get::<String>("", "last_activity_at")?,
                "subtotal_cents": row.try_get::<i64>("", "subtotal_cents")?,
                "items": row.try_get::<Value>("", "items")?,
            }))
        })
        .collect()
}
