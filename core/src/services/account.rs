//! Autoatendimento do cliente autenticado: perfil, senha e endereços.

use chrono::Utc;
use loco_rs::{hash, prelude::*};
use sea_orm::{
    ColumnTrait, DatabaseTransaction, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set, TransactionTrait,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    models::{
        customer_addresses::{self as addresses, Column},
        users::{self, PublicUser},
    },
    services::auth::{self, AuthResponse},
};

const MAX_ADDRESSES: u64 = 20;

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateProfileInput {
    pub name: String,
    pub document: Option<String>,
    pub phone: Option<String>,
}

/// Normaliza identificador fiscal genérico (CPF, CNPJ, VAT, TIN, etc.) sem impor regras de país:
/// remove separadores comuns (`.`, `-`, `/`, `_`, espaços) e converte letras ASCII para maiúsculas.
pub fn normalize_document(raw: Option<&str>) -> Result<Option<String>> {
    let Some(val) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let cleaned: String = val
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '.' | '-' | '/' | '_'))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if cleaned.is_empty() {
        return Ok(None);
    }
    if cleaned.chars().count() > 64 {
        return Err(Error::BadRequest(
            "document must have at most 64 characters".to_string(),
        ));
    }
    if !cleaned.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(Error::BadRequest(
            "document must contain only letters and digits".to_string(),
        ));
    }
    Ok(Some(cleaned))
}

pub fn normalize_phone(raw: Option<&str>) -> Result<Option<String>> {
    optional("phone", raw, 32)
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct AddressInput {
    pub label: Option<String>,
    pub recipient_name: String,
    pub phone: Option<String>,
    pub zip: String,
    pub street: String,
    pub number: Option<String>,
    pub complement: Option<String>,
    pub neighborhood: Option<String>,
    pub city: String,
    pub state: String,
    #[serde(default)]
    pub is_default: bool,
}

fn required(field: &str, value: &str, max: usize) -> Result<String> {
    optional(field, Some(value), max)?
        .ok_or_else(|| Error::BadRequest(format!("{field} is required")))
}

fn optional(field: &str, value: Option<&str>, max: usize) -> Result<Option<String>> {
    let value = value.map(str::trim).filter(|v| !v.is_empty());
    if value.is_some_and(|v| v.chars().count() > max) {
        return Err(Error::BadRequest(format!(
            "{field} must have at most {max} characters"
        )));
    }
    Ok(value.map(str::to_string))
}

impl AddressInput {
    fn normalized(self) -> Result<Self> {
        Ok(Self {
            label: optional("label", self.label.as_deref(), 60)?,
            recipient_name: required("recipient_name", &self.recipient_name, 150)?,
            phone: optional("phone", self.phone.as_deref(), 32)?,
            zip: required("zip", &self.zip, 20)?,
            street: required("street", &self.street, 200)?,
            number: optional("number", self.number.as_deref(), 30)?,
            complement: optional("complement", self.complement.as_deref(), 120)?,
            neighborhood: optional("neighborhood", self.neighborhood.as_deref(), 120)?,
            city: required("city", &self.city, 120)?,
            state: required("state", &self.state, 60)?,
            is_default: self.is_default,
        })
    }

    fn apply(self, model: &mut addresses::ActiveModel) {
        model.label = Set(self.label);
        model.recipient_name = Set(self.recipient_name);
        model.phone = Set(self.phone);
        model.zip = Set(self.zip);
        model.street = Set(self.street);
        model.number = Set(self.number);
        model.complement = Set(self.complement);
        model.neighborhood = Set(self.neighborhood);
        model.city = Set(self.city);
        model.state = Set(self.state);
        model.updated_at = Set(Utc::now().fixed_offset());
    }
}

pub async fn update_profile(
    ctx: &AppContext,
    user: users::Model,
    input: UpdateProfileInput,
) -> Result<PublicUser> {
    let name = required("name", &input.name, 150)?;
    let mut active: users::ActiveModel = user.into();
    active.name = Set(name);
    if let Some(doc) = input.document {
        active.document = Set(normalize_document(Some(&doc))?);
    }
    if let Some(phone) = input.phone {
        active.phone = Set(normalize_phone(Some(&phone))?);
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    Ok(active.update(&ctx.db).await?.into())
}

/// Troca a senha, invalida os tokens anteriores e devolve um token novo.
pub async fn change_password(
    ctx: &AppContext,
    user: users::Model,
    input: ChangePasswordInput,
) -> Result<AuthResponse> {
    // 400 em vez de 401: o cliente continua autenticado.
    if !hash::verify_password(&input.current_password, &user.password_hash) {
        return Err(Error::BadRequest("current password is incorrect".to_string()));
    }
    auth::validate_password(&input.new_password)?;

    let next_version = user.token_version.wrapping_add(1);
    let mut active: users::ActiveModel = user.into();
    active.password_hash = Set(hash::hash_password(&input.new_password)?);
    active.token_version = Set(next_version);
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;

    let (token, expires_in) = auth::issue_token(ctx, &updated)?;
    Ok(AuthResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in,
        user: updated.into(),
    })
}

pub async fn list_addresses(ctx: &AppContext, customer_id: Uuid) -> Result<Vec<addresses::Model>> {
    Ok(addresses::Entity::find()
        .filter(Column::CustomerId.eq(customer_id))
        .order_by_desc(Column::IsDefault)
        .order_by_desc(Column::CreatedAt)
        .all(&ctx.db)
        .await?)
}

/// Trava a linha do cliente para serializar mudanças no endereço padrão.
async fn begin_for_customer(ctx: &AppContext, customer_id: Uuid) -> Result<DatabaseTransaction> {
    let txn = ctx.db.begin().await?;
    users::Entity::find_by_id(customer_id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    Ok(txn)
}

async fn find_owned(
    txn: &DatabaseTransaction,
    customer_id: Uuid,
    id: Uuid,
) -> Result<addresses::Model> {
    addresses::Entity::find_by_id(id)
        .filter(Column::CustomerId.eq(customer_id))
        .one(txn)
        .await?
        .ok_or_else(|| Error::NotFound)
}

async fn clear_default(txn: &DatabaseTransaction, customer_id: Uuid) -> Result<()> {
    addresses::Entity::update_many()
        .col_expr(Column::IsDefault, sea_orm::sea_query::Expr::value(false))
        .filter(Column::CustomerId.eq(customer_id))
        .exec(txn)
        .await?;
    Ok(())
}

pub async fn create_address(
    ctx: &AppContext,
    customer_id: Uuid,
    input: AddressInput,
) -> Result<addresses::Model> {
    let input = input.normalized()?;
    let txn = begin_for_customer(ctx, customer_id).await?;

    let count = addresses::Entity::find()
        .filter(Column::CustomerId.eq(customer_id))
        .count(&txn)
        .await?;
    if count >= MAX_ADDRESSES {
        return Err(Error::BadRequest(format!(
            "address limit reached ({MAX_ADDRESSES})"
        )));
    }

    // O primeiro endereço é sempre o padrão.
    let is_default = input.is_default || count == 0;
    if is_default {
        clear_default(&txn, customer_id).await?;
    }

    let mut model = addresses::ActiveModel {
        id: Set(Uuid::new_v4()),
        customer_id: Set(customer_id),
        is_default: Set(is_default),
        created_at: Set(Utc::now().fixed_offset()),
        ..Default::default()
    };
    input.apply(&mut model);
    let created = model.insert(&txn).await?;
    txn.commit().await?;
    Ok(created)
}

/// Substitui os dados do endereço. `is_default: false` não remove o padrão atual:
/// para trocar, marque outro endereço.
pub async fn update_address(
    ctx: &AppContext,
    customer_id: Uuid,
    id: Uuid,
    input: AddressInput,
) -> Result<addresses::Model> {
    let input = input.normalized()?;
    let txn = begin_for_customer(ctx, customer_id).await?;
    let current = find_owned(&txn, customer_id, id).await?;

    let is_default = input.is_default || current.is_default;
    if is_default {
        clear_default(&txn, customer_id).await?;
    }

    let mut model: addresses::ActiveModel = current.into();
    // `Set` força a escrita: `clear_default` alterou a linha depois da leitura.
    model.is_default = Set(is_default);
    input.apply(&mut model);
    let updated = model.update(&txn).await?;
    txn.commit().await?;
    Ok(updated)
}

pub async fn set_default_address(
    ctx: &AppContext,
    customer_id: Uuid,
    id: Uuid,
) -> Result<addresses::Model> {
    let txn = begin_for_customer(ctx, customer_id).await?;
    let current = find_owned(&txn, customer_id, id).await?;
    clear_default(&txn, customer_id).await?;

    let mut model: addresses::ActiveModel = current.into();
    model.is_default = Set(true);
    model.updated_at = Set(Utc::now().fixed_offset());
    let updated = model.update(&txn).await?;
    txn.commit().await?;
    Ok(updated)
}

pub async fn delete_address(ctx: &AppContext, customer_id: Uuid, id: Uuid) -> Result<()> {
    let txn = begin_for_customer(ctx, customer_id).await?;
    let current = find_owned(&txn, customer_id, id).await?;
    let was_default = current.is_default;
    addresses::Entity::delete_by_id(current.id).exec(&txn).await?;

    if was_default {
        let next = addresses::Entity::find()
            .filter(Column::CustomerId.eq(customer_id))
            .order_by_desc(Column::CreatedAt)
            .one(&txn)
            .await?;
        if let Some(next) = next {
            let mut model: addresses::ActiveModel = next.into();
            model.is_default = Set(true);
            model.update(&txn).await?;
        }
    }

    txn.commit().await?;
    Ok(())
}
