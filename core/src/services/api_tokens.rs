use chrono::Utc;
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::models::api_tokens;

pub const ALL_SCOPES: [&str; 9] = [
    "catalog",
    "orders",
    "customers",
    "discounts",
    "plugins",
    "webhooks",
    "after_sales",
    "system",
    "reviews",
];

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateApiTokenInput {
    pub name: String,
    pub scopes: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApiTokenView {
    pub id: Uuid,
    pub name: String,
    pub token_prefix: String,
    pub scopes: Vec<String>,
    pub last_used_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CreatedApiToken {
    pub token: String,
    pub meta: ApiTokenView,
}

fn sha256_hex(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    let bytes = hasher.finalize();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn generate_raw_token() -> String {
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("oxid_mcp_{hex}")
}

fn to_view(m: api_tokens::Model) -> ApiTokenView {
    let scopes: Vec<String> = serde_json::from_value(m.scopes).unwrap_or_default();
    ApiTokenView {
        id: m.id,
        name: m.name,
        token_prefix: m.token_prefix,
        scopes,
        last_used_at: m.last_used_at,
        created_at: m.created_at,
    }
}

pub async fn list_tokens(ctx: &AppContext) -> Result<Vec<ApiTokenView>> {
    let rows = api_tokens::Entity::find()
        .order_by_desc(api_tokens::Column::CreatedAt)
        .all(&ctx.db)
        .await?;
    Ok(rows.into_iter().map(to_view).collect())
}

pub async fn create_token(
    ctx: &AppContext,
    input: CreateApiTokenInput,
) -> Result<CreatedApiToken> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(Error::BadRequest("name is required".to_string()));
    }

    let scopes: Vec<String> = match input.scopes {
        Some(list) if !list.is_empty() => {
            for s in &list {
                if !ALL_SCOPES.contains(&s.as_str()) {
                    return Err(Error::BadRequest(format!("invalid scope '{s}'")));
                }
            }
            list
        }
        _ => ALL_SCOPES.iter().map(|s| (*s).to_string()).collect(),
    };

    let raw_token = generate_raw_token();
    let token_prefix = raw_token.chars().take(16).collect::<String>();
    let token_hash = sha256_hex(&raw_token);
    let scopes_json = serde_json::to_value(&scopes)
        .map_err(|e| Error::string(&format!("scopes serialize error: {e}")))?;

    let created = api_tokens::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(name),
        token_prefix: Set(token_prefix),
        token_hash: Set(token_hash),
        scopes: Set(scopes_json),
        last_used_at: Set(None),
        created_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&ctx.db)
    .await?;

    Ok(CreatedApiToken {
        token: raw_token,
        meta: to_view(created),
    })
}

pub async fn revoke_token(ctx: &AppContext, id: Uuid) -> Result<()> {
    let res = api_tokens::Entity::delete_by_id(id).exec(&ctx.db).await?;
    if res.rows_affected == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

/// Valida um Bearer token `oxid_mcp_...`, atualiza `last_used_at` e retorna seus escopos.
pub async fn verify_mcp_token(ctx: &AppContext, raw_token: &str) -> Result<ApiTokenView> {
    let hash = sha256_hex(raw_token.trim());
    let model = api_tokens::Entity::find()
        .filter(api_tokens::Column::TokenHash.eq(hash))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::Unauthorized("invalid MCP API token".to_string()))?;

    let mut active: api_tokens::ActiveModel = model.into();
    active.last_used_at = Set(Some(Utc::now().fixed_offset()));
    let updated = active.update(&ctx.db).await?;

    Ok(to_view(updated))
}
