//! Sign-in to the Admin: password, then a code on devices that are not remembered.
//!
//! `ADMIN_LOGIN_CODE` decides when the code is asked:
//! - `auto` (default): when e-mail delivery is configured, and always outside production;
//! - `on`: always;
//! - `off`: never.

use chrono::{Duration, Utc};
use loco_rs::{hash, prelude::*};
use rand::{Rng, RngCore};
use sea_orm::{
    sea_query::{Expr, ExprTrait},
    ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    models::{
        admin_login_challenges as challenges, trusted_devices as devices,
        users::{self},
    },
    services::{
        audit::{self, AuditActor},
        auth::{self, AuthResponse, LoginInput},
        email_texts::{self, Language},
        mail, rate_limit, store_settings,
    },
};

const CODE_MINUTES: i64 = 10;
const MAX_CODE_ATTEMPTS: i32 = 5;
const DEVICE_DAYS: i64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CodeMode {
    Auto,
    On,
    Off,
}

pub fn code_mode() -> CodeMode {
    match std::env::var("ADMIN_LOGIN_CODE")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "on" => CodeMode::On,
        "off" => CodeMode::Off,
        _ => CodeMode::Auto,
    }
}

fn code_required(mode: CodeMode, mail_configured: bool, production: bool) -> bool {
    match mode {
        CodeMode::On => true,
        CodeMode::Off => false,
        CodeMode::Auto => mail_configured || !production,
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct SecurityStatus {
    pub code_mode: CodeMode,
    pub code_required: bool,
    pub email_configured: bool,
    pub code_in_log: bool,
    pub production: bool,
}

pub async fn security_status(ctx: &AppContext) -> Result<SecurityStatus> {
    let email_configured = mail::is_configured(ctx).await?;
    let production = matches!(
        ctx.environment,
        loco_rs::environment::Environment::Production
    );
    Ok(SecurityStatus {
        code_mode: code_mode(),
        code_required: code_required(code_mode(), email_configured, production),
        email_configured,
        code_in_log: mail::secrets_in_log(ctx),
        production,
    })
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct AdminLoginInput {
    pub email: String,
    pub password: String,
    pub device_token: Option<String>,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct VerifyCodeInput {
    pub challenge_id: Uuid,
    pub code: String,
    #[serde(default)]
    pub remember_device: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct AdminSession {
    #[serde(flatten)]
    pub auth: AuthResponse,
    /// Present when the device was just remembered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_token: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct VerificationRequired {
    pub verification_required: bool,
    pub challenge_id: Uuid,
    pub expires_in: i64,
    pub email_sent: bool,
    pub code_in_log: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum LoginOutcome {
    SignedIn(AdminSession),
    Verify(VerificationRequired),
}

/// Where the request came from.
#[derive(Clone, Debug)]
pub struct Origin {
    pub ip: Option<String>,
    pub user_agent: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DeviceView {
    pub id: Uuid,
    pub label: String,
    pub ip: Option<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub last_used_at: chrono::DateTime<chrono::FixedOffset>,
    pub expires_at: chrono::DateTime<chrono::FixedOffset>,
}

pub fn sha256_hex(raw: &str) -> String {
    Sha256::digest(raw.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn new_code() -> String {
    format!("{:06}", rand::thread_rng().gen_range(0..1_000_000))
}

fn session(
    ctx: &AppContext,
    user: users::Model,
    device_token: Option<String>,
) -> Result<AdminSession> {
    let (token, expires_in) = auth::issue_admin_token(ctx, &user)?;
    Ok(AdminSession {
        auth: AuthResponse {
            token,
            token_type: "Bearer".to_string(),
            expires_in,
            user: user.into(),
        },
        device_token,
    })
}

async fn is_trusted(
    ctx: &AppContext,
    user: &users::Model,
    token: &str,
    origin: &Origin,
) -> Result<bool> {
    let now = Utc::now().fixed_offset();
    let Some(device) = devices::Entity::find()
        .filter(devices::Column::TokenHash.eq(sha256_hex(token)))
        .filter(devices::Column::UserId.eq(user.id))
        // A new password raises `token_version` and forgets every device.
        .filter(devices::Column::TokenVersion.eq(user.token_version))
        .filter(devices::Column::ExpiresAt.gt(now))
        .one(&ctx.db)
        .await?
    else {
        return Ok(false);
    };
    let mut active: devices::ActiveModel = device.into();
    active.last_used_at = Set(now);
    active.ip = Set(origin.ip.clone());
    active.update(&ctx.db).await?;
    Ok(true)
}

pub async fn login(
    ctx: &AppContext,
    input: AdminLoginInput,
    origin: Origin,
) -> Result<LoginOutcome> {
    let user = auth::verify_credentials(
        ctx,
        &LoginInput {
            email: input.email,
            password: input.password,
        },
        origin.ip.clone(),
    )
    .await?;
    if !user.is_admin_panel_user() {
        return Err(Error::Unauthorized(
            "admin or operator role required".to_string(),
        ));
    }

    let status = security_status(ctx).await?;
    let trusted = match input.device_token.as_deref() {
        Some(token) if status.code_required => is_trusted(ctx, &user, token, &origin).await?,
        _ => false,
    };
    if !status.code_required || trusted {
        return Ok(LoginOutcome::SignedIn(session(ctx, user, None)?));
    }

    // Each new code allows more guesses, so the codes themselves are limited.
    let key = user.id.to_string();
    if rate_limit::is_blocked(rate_limit::LOGIN_CODE, &key) {
        return Err(rate_limit::too_many_requests());
    }
    rate_limit::record(rate_limit::LOGIN_CODE, &key);

    let code = new_code();
    let now = Utc::now().fixed_offset();
    challenges::Entity::update_many()
        .col_expr(challenges::Column::ConsumedAt, Expr::value(Some(now)))
        .filter(challenges::Column::UserId.eq(user.id))
        .filter(challenges::Column::ConsumedAt.is_null())
        .exec(&ctx.db)
        .await?;
    let challenge = challenges::ActiveModel {
        id: Set(Uuid::new_v4()),
        user_id: Set(user.id),
        code_hash: Set(hash::hash_password(&code)?),
        attempts: Set(0),
        expires_at: Set((Utc::now() + Duration::minutes(CODE_MINUTES)).fixed_offset()),
        consumed_at: Set(None),
        created_at: Set(now),
    }
    .insert(&ctx.db)
    .await?;

    let mut email_sent = false;
    if status.email_configured {
        let store = store_settings::get_settings(ctx).await?;
        let email = email_texts::sign_in_code(
            Language::from_locale(&store.default_locale),
            &store.store_name,
            &user.email,
            &code,
        );
        match mail::send(ctx, &email).await {
            Ok(()) => email_sent = true,
            Err(error) => tracing::error!(error = %error, "could not send the admin sign-in code"),
        }
    }
    if status.code_in_log {
        tracing::warn!(email = %user.email, "admin sign-in code: {code}");
    }

    audit::record(
        &ctx.db,
        &AuditActor::admin(&user, origin.ip),
        "auth.code_issued",
        "user",
        user.id.to_string(),
        json!({ "email_sent": email_sent, "written_to_log": status.code_in_log }),
    )
    .await?;

    Ok(LoginOutcome::Verify(VerificationRequired {
        verification_required: true,
        challenge_id: challenge.id,
        expires_in: CODE_MINUTES * 60,
        email_sent,
        code_in_log: status.code_in_log,
    }))
}

pub async fn verify(
    ctx: &AppContext,
    input: VerifyCodeInput,
    origin: Origin,
) -> Result<AdminSession> {
    let expired = || Error::BadRequest("the code expired, sign in again".to_string());
    let now = Utc::now().fixed_offset();

    // The attempt is counted before the code is checked, so parallel guesses cannot skip it.
    let counted = challenges::Entity::update_many()
        .col_expr(
            challenges::Column::Attempts,
            Expr::col(challenges::Column::Attempts).add(1),
        )
        .filter(challenges::Column::Id.eq(input.challenge_id))
        .filter(challenges::Column::ConsumedAt.is_null())
        .filter(challenges::Column::ExpiresAt.gt(now))
        .filter(challenges::Column::Attempts.lt(MAX_CODE_ATTEMPTS))
        .exec(&ctx.db)
        .await?;
    if counted.rows_affected != 1 {
        return Err(expired());
    }
    let challenge = challenges::Entity::find_by_id(input.challenge_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(expired)?;
    let user = users::find_by_id(&ctx.db, challenge.user_id)
        .await?
        .filter(|u| u.is_active && u.is_admin_panel_user())
        .ok_or_else(expired)?;
    if !hash::verify_password(input.code.trim(), &challenge.code_hash) {
        return Err(Error::BadRequest("wrong code".to_string()));
    }

    let consumed = challenges::Entity::update_many()
        .col_expr(challenges::Column::ConsumedAt, Expr::value(Some(now)))
        .filter(challenges::Column::Id.eq(challenge.id))
        .filter(challenges::Column::ConsumedAt.is_null())
        .exec(&ctx.db)
        .await?;
    if consumed.rows_affected != 1 {
        return Err(expired());
    }

    let actor = AuditActor::admin(&user, origin.ip.clone());
    audit::record(
        &ctx.db,
        &actor,
        "auth.code_verified",
        "user",
        user.id.to_string(),
        json!({}),
    )
    .await?;

    let mut device_token = None;
    if input.remember_device {
        let token = random_token();
        let label: String = origin.user_agent.chars().take(200).collect();
        let device = devices::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(user.id),
            token_hash: Set(sha256_hex(&token)),
            token_version: Set(user.token_version),
            label: Set(label.clone()),
            ip: Set(origin.ip),
            expires_at: Set((Utc::now() + Duration::days(DEVICE_DAYS)).fixed_offset()),
            last_used_at: Set(now),
            created_at: Set(now),
        }
        .insert(&ctx.db)
        .await?;
        audit::record(
            &ctx.db,
            &actor,
            "auth.device_trusted",
            "trusted_device",
            device.id.to_string(),
            json!({ "label": label }),
        )
        .await?;
        device_token = Some(token);
    }

    session(ctx, user, device_token)
}

pub async fn list_devices(ctx: &AppContext, user: &users::Model) -> Result<Vec<DeviceView>> {
    Ok(devices::Entity::find()
        .filter(devices::Column::UserId.eq(user.id))
        .filter(devices::Column::TokenVersion.eq(user.token_version))
        .filter(devices::Column::ExpiresAt.gt(Utc::now().fixed_offset()))
        .order_by_desc(devices::Column::LastUsedAt)
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|d| DeviceView {
            id: d.id,
            label: d.label,
            ip: d.ip,
            created_at: d.created_at,
            last_used_at: d.last_used_at,
            expires_at: d.expires_at,
        })
        .collect())
}

pub async fn revoke_device(
    ctx: &AppContext,
    user: &users::Model,
    id: Uuid,
    actor: &AuditActor,
) -> Result<()> {
    let removed = devices::Entity::delete_many()
        .filter(devices::Column::Id.eq(id))
        .filter(devices::Column::UserId.eq(user.id))
        .exec(&ctx.db)
        .await?;
    if removed.rows_affected == 0 {
        return Err(Error::NotFound);
    }
    audit::record(
        &ctx.db,
        actor,
        "auth.device_revoked",
        "trusted_device",
        id.to_string(),
        json!({}),
    )
    .await?;
    Ok(())
}

/// For the server command: a new code for the sign-in that is waiting, when e-mail is down.
pub async fn issue_recovery_code(ctx: &AppContext, email: &str) -> Result<String> {
    let user = users::find_by_email(&ctx.db, email)
        .await?
        .filter(|u| u.is_active && u.is_admin_panel_user())
        .ok_or_else(|| Error::BadRequest("no active admin with this e-mail".to_string()))?;
    let challenge = challenges::Entity::find()
        .filter(challenges::Column::UserId.eq(user.id))
        .filter(challenges::Column::ConsumedAt.is_null())
        .order_by_desc(challenges::Column::CreatedAt)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| {
            Error::BadRequest(
                "no sign-in is waiting: enter e-mail and password in the Admin first".to_string(),
            )
        })?;

    let code = new_code();
    let mut active: challenges::ActiveModel = challenge.into();
    active.code_hash = Set(hash::hash_password(&code)?);
    active.attempts = Set(0);
    active.expires_at = Set((Utc::now() + Duration::minutes(CODE_MINUTES)).fixed_offset());
    active.update(&ctx.db).await?;

    audit::record(
        &ctx.db,
        &AuditActor::admin(&user, None),
        "auth.code_issued",
        "user",
        user.id.to_string(),
        json!({ "server_command": true }),
    )
    .await?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_mode_asks_for_the_code_only_when_it_can_be_delivered_in_production() {
        assert!(!code_required(CodeMode::Auto, false, true));
        assert!(code_required(CodeMode::Auto, true, true));
        assert!(code_required(CodeMode::Auto, false, false));
        assert!(code_required(CodeMode::On, false, true));
        assert!(!code_required(CodeMode::Off, true, true));
    }

    #[test]
    fn codes_have_six_digits() {
        for _ in 0..50 {
            let code = new_code();
            assert!(code.len() == 6 && code.chars().all(|c| c.is_ascii_digit()));
        }
    }
}
