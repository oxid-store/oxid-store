//! Quem pode entrar no Admin: o dono (`admin`) e a equipe do dia a dia (`operator`).

use chrono::Utc;
use loco_rs::{hash, prelude::*};
use sea_orm::{
    ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::{
    models::users::{self, PublicUser},
    services::{
        audit::{self, AuditActor},
        auth,
    },
};

const ROLES: [&str; 2] = ["admin", "operator"];

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NewMemberInput {
    pub name: String,
    pub email: String,
    /// `admin` or `operator`.
    pub role: String,
    /// Initial password; the member can change it after signing in.
    pub password: String,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct UpdateMemberInput {
    pub name: Option<String>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
    pub password: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct OwnPasswordInput {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Serialize)]
pub struct Session {
    pub token: String,
    pub expires_in: u64,
}

fn valid_role(role: &str) -> Result<&str> {
    ROLES
        .iter()
        .find(|r| **r == role)
        .copied()
        .ok_or_else(|| Error::BadRequest("role must be 'admin' or 'operator'".to_string()))
}

fn valid_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 150 {
        return Err(Error::BadRequest(
            "name must have 1 to 150 characters".to_string(),
        ));
    }
    Ok(name.to_string())
}

pub async fn list(ctx: &AppContext) -> Result<Vec<PublicUser>> {
    Ok(users::Entity::find()
        .filter(users::Column::Role.is_in(ROLES))
        .order_by_asc(users::Column::Name)
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}

pub async fn add(
    ctx: &AppContext,
    input: NewMemberInput,
    actor: &AuditActor,
) -> Result<PublicUser> {
    let role = valid_role(&input.role)?;
    let name = valid_name(&input.name)?;
    // Um e-mail de cliente não vira acesso ao Admin: a senha continuaria nas mãos do cliente.
    let created = auth::create_user_with_role(ctx, name, input.email, input.password, role).await?;
    audit::record(
        &ctx.db,
        actor,
        "team.create",
        "user",
        created.id.to_string(),
        json!({ "email": created.email, "role": created.role }),
    )
    .await?;
    Ok(created.into())
}

/// Altera outro membro. Papel, bloqueio e senha encerram as sessões dele.
pub async fn update(
    ctx: &AppContext,
    me: &users::Model,
    id: Uuid,
    input: UpdateMemberInput,
    actor: &AuditActor,
) -> Result<PublicUser> {
    if id == me.id
        && (input.role.is_some() || input.is_active.is_some() || input.password.is_some())
    {
        return Err(Error::BadRequest(
            "ask another admin to change your role or access; change your own password under My account"
                .to_string(),
        ));
    }
    if let Some(password) = &input.password {
        auth::validate_password(password)?;
    }

    let txn = ctx.db.begin().await?;
    // Trava os donos, para dois deles não rebaixarem um ao outro ao mesmo tempo.
    let owners = users::Entity::find()
        .filter(users::Column::Role.eq("admin"))
        .order_by_asc(users::Column::Id)
        .lock_exclusive()
        .all(&txn)
        .await?;
    if !owners.iter().any(|o| o.id == me.id && o.is_active) {
        return Err(Error::BadRequest("your admin access changed".to_string()));
    }
    let member = users::Entity::find_by_id(id)
        .filter(users::Column::Role.is_in(ROLES))
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let before = json!({ "name": member.name, "role": member.role, "is_active": member.is_active });
    let version = member.token_version;
    let mut revoke = false;
    let mut active: users::ActiveModel = member.clone().into();
    if let Some(name) = &input.name {
        active.name = Set(valid_name(name)?);
    }
    if let Some(role) = &input.role {
        let role = valid_role(role)?;
        revoke |= role != member.role;
        active.role = Set(role.to_string());
    }
    if let Some(is_active) = input.is_active {
        revoke |= is_active != member.is_active;
        active.is_active = Set(is_active);
    }
    if let Some(password) = &input.password {
        revoke = true;
        active.password_hash = Set(hash::hash_password(password)?);
    }
    if revoke {
        active.token_version = Set(version.wrapping_add(1));
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    let saved = active.update(&txn).await?;
    let after = json!({ "name": saved.name, "role": saved.role, "is_active": saved.is_active });
    let mut diff = audit::diff_objects(&before, &after);
    if input.password.is_some() {
        diff["credentials_reset"] = json!(true);
    }
    audit::record(&txn, actor, "team.update", "user", id.to_string(), diff).await?;
    txn.commit().await?;
    Ok(saved.into())
}

/// Troca a própria senha no Admin; as outras sessões e dispositivos caem.
pub async fn change_own_password(
    ctx: &AppContext,
    user: users::Model,
    input: OwnPasswordInput,
    actor: &AuditActor,
) -> Result<Session> {
    // 400 em vez de 401: quem pede continua autenticado.
    if !hash::verify_password(&input.current_password, &user.password_hash) {
        return Err(Error::BadRequest(
            "current password is incorrect".to_string(),
        ));
    }
    auth::validate_password(&input.new_password)?;
    let id = user.id;
    let version = user.token_version.wrapping_add(1);
    let mut active: users::ActiveModel = user.into();
    active.password_hash = Set(hash::hash_password(&input.new_password)?);
    active.token_version = Set(version);
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;
    audit::record(
        &ctx.db,
        actor,
        "team.own_password",
        "user",
        id.to_string(),
        json!({}),
    )
    .await?;
    let (token, expires_in) = auth::issue_admin_token(ctx, &updated)?;
    Ok(Session { token, expires_in })
}
