use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header::AUTHORIZATION, request::Parts},
};
use chrono::Utc;
use loco_rs::{auth::jwt::JWT, hash, prelude::*};
use sea_orm::Set;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::{
    models::users::{self, PublicUser},
    services::account,
};

#[derive(Clone, Debug, Deserialize)]
pub struct RegisterInput {
    pub name: String,
    pub email: String,
    pub password: String,
    pub document: Option<String>,
    pub phone: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub user: PublicUser,
}

/// Gera o JWT assinado usando a configuração `auth.jwt` do Loco.rs.
pub fn issue_token(ctx: &AppContext, user: &users::Model) -> Result<(String, u64)> {
    let jwt_cfg = ctx.config.get_jwt_config()?;

    let mut extra_claims = Map::new();
    extra_claims.insert("role".to_string(), Value::String(user.role.clone()));
    extra_claims.insert("email".to_string(), Value::String(user.email.clone()));

    extra_claims.insert("ver".to_string(), Value::from(user.token_version));

    let token = JWT::new(&jwt_cfg.secret)
        .generate_token(jwt_cfg.expiration, user.id.to_string(), extra_claims)
        .map_err(|e| Error::string(&format!("failed to generate jwt: {e}")))?;

    Ok((token, jwt_cfg.expiration))
}

pub fn validate_password(password: &str) -> Result<()> {
    if password.len() < 8 {
        return Err(Error::BadRequest(
            "password must have at least 8 characters".to_string(),
        ));
    }
    Ok(())
}

/// Cria um usuário com qualquer role (`customer`, `operator`, `admin`).
pub async fn create_user_with_role(
    ctx: &AppContext,
    name: String,
    email: String,
    password: String,
    role: &str,
) -> Result<users::Model> {
    let normalized_email = email.trim().to_lowercase();
    let trimmed_name = name.trim().to_string();

    if trimmed_name.is_empty() {
        return Err(Error::BadRequest("name is required".to_string()));
    }
    if !normalized_email.contains('@') {
        return Err(Error::BadRequest("invalid email address".to_string()));
    }
    validate_password(&password)?;

    if users::find_by_email(&ctx.db, &normalized_email)
        .await?
        .is_some()
    {
        return Err(Error::BadRequest("email already registered".to_string()));
    }

    let password_hash = hash::hash_password(&password)?;
    let now = Utc::now().fixed_offset();

    let active_model = users::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(normalized_email),
        password_hash: Set(password_hash),
        name: Set(trimmed_name),
        document: Set(None),
        phone: Set(None),
        external_id: Set(None),
        role: Set(role.to_string()),
        is_active: Set(true),
        token_version: Set(0),
        created_at: Set(now),
        updated_at: Set(now),
    };

    let created = active_model.insert(&ctx.db).await?;
    Ok(created)
}

/// Registro público de cliente (`role = "customer"`).
pub async fn register_customer(ctx: &AppContext, input: RegisterInput) -> Result<AuthResponse> {
    let document = account::normalize_document(input.document.as_deref())?;
    let phone = account::normalize_phone(input.phone.as_deref())?;
    let mut user =
        create_user_with_role(ctx, input.name, input.email, input.password, "customer").await?;
    if document.is_some() || phone.is_some() {
        let mut active: users::ActiveModel = user.into();
        active.document = Set(document);
        active.phone = Set(phone);
        active.updated_at = Set(Utc::now().fixed_offset());
        user = active.update(&ctx.db).await?;
    }
    let (token, expires_in) = issue_token(ctx, &user)?;

    Ok(AuthResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in,
        user: user.into(),
    })
}

/// Login para Storefront (`require_admin = false`) ou Painel Admin (`require_admin = true`).
pub async fn login(
    ctx: &AppContext,
    input: LoginInput,
    require_admin: bool,
) -> Result<AuthResponse> {
    let user = users::find_by_email(&ctx.db, &input.email)
        .await?
        .ok_or_else(|| Error::Unauthorized("invalid credentials".to_string()))?;

    if !user.is_active {
        return Err(Error::Unauthorized("account is inactive".to_string()));
    }

    if !hash::verify_password(&input.password, &user.password_hash) {
        return Err(Error::Unauthorized("invalid credentials".to_string()));
    }

    if require_admin && !user.is_admin_panel_user() {
        return Err(Error::Unauthorized(
            "admin or operator role required".to_string(),
        ));
    }

    let (token, expires_in) = issue_token(ctx, &user)?;

    Ok(AuthResponse {
        token,
        token_type: "Bearer".to_string(),
        expires_in,
        user: user.into(),
    })
}

/// Extrai e valida o Bearer token do header `Authorization` e carrega o usuário ativo.
async fn extract_authenticated_user(parts: &Parts, ctx: &AppContext) -> Result<users::Model> {
    let auth_header = parts
        .headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| Error::Unauthorized("missing Authorization header".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| Error::Unauthorized("expected Bearer token".to_string()))?;

    let jwt_cfg = ctx.config.get_jwt_config()?;
    let token_data = JWT::new(&jwt_cfg.secret)
        .validate(token)
        .map_err(|_| Error::Unauthorized("invalid or expired token".to_string()))?;

    let user_id = Uuid::parse_str(&token_data.claims.pid)
        .map_err(|_| Error::Unauthorized("invalid token subject".to_string()))?;

    let user = users::find_by_id(&ctx.db, user_id)
        .await?
        .ok_or_else(|| Error::Unauthorized("user not found".to_string()))?;

    if !user.is_active {
        return Err(Error::Unauthorized("account is inactive".to_string()));
    }

    // Tokens emitidos antes da claim `ver` equivalem à versão 0.
    let token_version = token_data
        .claims
        .claims
        .get("ver")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if token_version != i64::from(user.token_version) {
        return Err(Error::Unauthorized("invalid or expired token".to_string()));
    }

    Ok(user)
}

/// Axum Extractor para qualquer usuário autenticado (Storefront / Customers).
/// Equivalente ao middleware `auth:sanctum` + `$request->user()` no Laravel.
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user: users::Model,
}

impl<S> FromRequestParts<S> for AuthUser
where
    AppContext: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> std::result::Result<Self, Self::Rejection> {
        let ctx = AppContext::from_ref(state);
        let user = extract_authenticated_user(parts, &ctx).await?;
        Ok(Self { user })
    }
}

/// Axum Extractor exclusivo para rotas do Painel Admin (`admin` ou `operator`).
#[derive(Clone, Debug)]
pub struct AuthAdmin {
    pub user: users::Model,
}

impl<S> FromRequestParts<S> for AuthAdmin
where
    AppContext: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> std::result::Result<Self, Self::Rejection> {
        let ctx = AppContext::from_ref(state);
        let user = extract_authenticated_user(parts, &ctx).await?;

        if !user.is_admin_panel_user() {
            return Err(Error::Unauthorized(
                "admin or operator role required".to_string(),
            ));
        }

        Ok(Self { user })
    }
}

/// Axum Extractor opcional: se não houver `Authorization`, retorna `None`;
/// se houver, valida o token normalmente. Útil para carrinho anônimo/logado.
#[derive(Clone, Debug)]
pub struct OptionalAuthUser(pub Option<users::Model>);

impl<S> FromRequestParts<S> for OptionalAuthUser
where
    AppContext: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> std::result::Result<Self, Self::Rejection> {
        if !parts.headers.contains_key(AUTHORIZATION) {
            return Ok(Self(None));
        }
        let ctx = AppContext::from_ref(state);
        let user = extract_authenticated_user(parts, &ctx).await?;
        Ok(Self(Some(user)))
    }
}
