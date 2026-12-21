use axum::{
    extract::Path,
    http::{header::USER_AGENT, HeaderMap},
};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::{
    models::users::PublicUser,
    services::{
        admin_login::{self, AdminLoginInput, Origin, VerifyCodeInput},
        auth::AuthAdmin,
        rate_limit::{self, Peer},
    },
};

fn origin(peer: Option<std::net::IpAddr>, headers: &HeaderMap) -> Origin {
    Origin {
        ip: rate_limit::customer_ip(peer, headers),
        user_agent: headers
            .get(USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown")
            .to_string(),
    }
}

pub(crate) async fn login(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<AdminLoginInput>,
) -> Result<Response> {
    format::json(admin_login::login(&ctx, input, origin(peer, &headers)).await?)
}

pub(crate) async fn verify(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<VerifyCodeInput>,
) -> Result<Response> {
    format::json(admin_login::verify(&ctx, input, origin(peer, &headers)).await?)
}

pub(crate) async fn me(admin: AuthAdmin) -> Result<Response> {
    let user: PublicUser = admin.user.into();
    format::json(user)
}

pub(crate) async fn security(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(admin_login::security_status(&ctx).await?)
}

pub(crate) async fn list_devices(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    format::json(admin_login::list_devices(&ctx, &admin.user).await?)
}

pub(crate) async fn revoke_device(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    admin_login::revoke_device(&ctx, &admin.user, id, &admin.audit_actor()).await?;
    format::json(serde_json::json!({ "ok": true }))
}
