//! "Forgot my password" for customers and admins.

use chrono::{Duration, Utc};
use loco_rs::{hash, prelude::*};
use sea_orm::{sea_query::Expr, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    models::{
        password_resets as resets,
        users::{self},
    },
    services::{
        admin_login::{random_token, sha256_hex},
        audit::{self, AuditActor},
        auth,
        email_texts::{self, Language},
        mail, rate_limit, store_settings,
    },
};

const LINK_MINUTES: i64 = 60;

#[derive(Clone, Debug, Deserialize)]
pub struct ForgotPasswordInput {
    pub email: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ResetPasswordInput {
    pub token: String,
    pub password: String,
}

/// Public address of the store, from `APP_HOST`. Never taken from the request.
fn store_url(ctx: &AppContext) -> String {
    let host = ctx.config.server.host.trim_end_matches('/');
    if host == "http://localhost" {
        format!("{host}:{}", ctx.config.server.port)
    } else {
        host.to_string()
    }
}

/// Always succeeds from the caller's point of view: it must not tell whether the e-mail exists.
pub async fn request(
    ctx: &AppContext,
    input: ForgotPasswordInput,
    ip: Option<String>,
) -> Result<()> {
    let email = input.email.trim().to_lowercase();
    if rate_limit::is_blocked(rate_limit::RESET_EMAIL, &email) {
        return Ok(());
    }
    rate_limit::record(rate_limit::RESET_EMAIL, &email);

    let Some(user) = users::find_by_email(&ctx.db, &email)
        .await?
        .filter(|u| u.is_active)
    else {
        return Ok(());
    };
    let deliver = mail::is_configured(ctx).await?;
    let log = mail::secrets_in_log(ctx);
    if !deliver && !log {
        tracing::warn!("password reset asked for, but e-mail delivery is not configured");
        return Ok(());
    }

    let token = random_token();
    let now = Utc::now().fixed_offset();
    resets::Entity::update_many()
        .col_expr(resets::Column::UsedAt, Expr::value(Some(now)))
        .filter(resets::Column::UserId.eq(user.id))
        .filter(resets::Column::UsedAt.is_null())
        .exec(&ctx.db)
        .await?;
    resets::ActiveModel {
        id: Set(Uuid::new_v4()),
        user_id: Set(user.id),
        token_hash: Set(sha256_hex(&token)),
        expires_at: Set((Utc::now() + Duration::minutes(LINK_MINUTES)).fixed_offset()),
        used_at: Set(None),
        created_at: Set(now),
    }
    .insert(&ctx.db)
    .await?;

    let path = if user.is_admin_panel_user() {
        "/admin/reset-password"
    } else {
        "/account/reset-password"
    };
    let link = format!("{}{path}?token={token}", store_url(ctx));
    if deliver {
        let store = store_settings::get_settings(ctx).await?;
        mail::enqueue(
            &ctx.db,
            email_texts::password_reset(
                Language::from_locale(&store.default_locale),
                &store.store_name,
                &user.email,
                &link,
            ),
        )
        .await?;
    }
    if log {
        tracing::warn!(email = %user.email, "password reset link: {link}");
    }
    audit::record(
        &ctx.db,
        &AuditActor::customer(&user, ip),
        "auth.password_reset_requested",
        "user",
        user.id.to_string(),
        json!({ "email_queued": deliver }),
    )
    .await?;
    Ok(())
}

pub async fn reset(ctx: &AppContext, input: ResetPasswordInput, ip: Option<String>) -> Result<()> {
    let invalid = || Error::BadRequest("this link is invalid or expired".to_string());
    auth::validate_password(&input.password)?;
    let hashed = sha256_hex(input.token.trim());
    let now = Utc::now().fixed_offset();

    let used = resets::Entity::update_many()
        .col_expr(resets::Column::UsedAt, Expr::value(Some(now)))
        .filter(resets::Column::TokenHash.eq(&hashed))
        .filter(resets::Column::UsedAt.is_null())
        .filter(resets::Column::ExpiresAt.gt(now))
        .exec(&ctx.db)
        .await?;
    if used.rows_affected != 1 {
        return Err(invalid());
    }
    let row = resets::Entity::find()
        .filter(resets::Column::TokenHash.eq(&hashed))
        .one(&ctx.db)
        .await?
        .ok_or_else(invalid)?;
    let user = users::find_by_id(&ctx.db, row.user_id)
        .await?
        .filter(|u| u.is_active)
        .ok_or_else(invalid)?;

    // A higher `token_version` ends every session and forgets every remembered device.
    let next_version = user.token_version.wrapping_add(1);
    let actor = AuditActor::customer(&user, ip);
    let id = user.id;
    let mut active: users::ActiveModel = user.into();
    active.password_hash = Set(hash::hash_password(&input.password)?);
    active.token_version = Set(next_version);
    active.updated_at = Set(now);
    active.update(&ctx.db).await?;

    audit::record(
        &ctx.db,
        &actor,
        "auth.password_reset",
        "user",
        id.to_string(),
        json!({}),
    )
    .await?;
    Ok(())
}
