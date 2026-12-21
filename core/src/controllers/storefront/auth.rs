use axum::{
    extract::Query,
    http::{header, HeaderMap, StatusCode},
};
use loco_rs::prelude::*;

use crate::{
    models::users::PublicUser,
    services::{
        auth::{self, AuthUser, LoginInput, RegisterInput},
        customer_login::{self, RequestCodeInput, VerifyCodeInput},
        password_reset::{self, ForgotPasswordInput, ResetPasswordInput},
        rate_limit::{self, Peer},
        social_login::{self, CallbackParams, ExchangeInput},
    },
};

pub(crate) async fn register(
    State(ctx): State<AppContext>,
    Json(input): Json<RegisterInput>,
) -> Result<Response> {
    let response = auth::register_customer(&ctx, input).await?;
    format::json(response)
}

pub(crate) async fn login(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<LoginInput>,
) -> Result<Response> {
    let response = auth::login(&ctx, input, rate_limit::customer_ip(peer, &headers)).await?;
    format::json(response)
}

pub(crate) async fn request_code(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<RequestCodeInput>,
) -> Result<Response> {
    let answer = customer_login::request(&ctx, input, rate_limit::customer_ip(peer, &headers)).await?;
    format::json(answer)
}

pub(crate) async fn verify_code(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<VerifyCodeInput>,
) -> Result<Response> {
    let response = customer_login::verify(&ctx, input, rate_limit::customer_ip(peer, &headers)).await?;
    format::json(response)
}

pub(crate) async fn me(auth: AuthUser) -> Result<Response> {
    let user: PublicUser = auth.user.into();
    format::json(user)
}

pub(crate) async fn forgot_password(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<ForgotPasswordInput>,
) -> Result<Response> {
    password_reset::request(&ctx, input, rate_limit::customer_ip(peer, &headers)).await?;
    format::json(serde_json::json!({ "ok": true }))
}

pub(crate) async fn reset_password(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<ResetPasswordInput>,
) -> Result<Response> {
    password_reset::reset(&ctx, input, rate_limit::customer_ip(peer, &headers)).await?;
    format::json(serde_json::json!({ "ok": true }))
}

/// Query of `GET /storefront/auth/google/start`.
#[derive(serde::Deserialize, schemars::JsonSchema)]
pub struct GoogleStartQuery {
    /// Where the browser returns to afterwards: an address of the store, or of a front end the
    /// owner trusts (`CORS_ALLOW_ORIGINS`). Defaults to the store's own address.
    pub return_to: Option<String>,
    /// `1` answers with a redirect to Google instead of JSON.
    pub redirect: Option<String>,
    /// Required. A random value the theme makes in the browser (32 to 128 URL-safe characters),
    /// keeps in `sessionStorage` and sends again at `exchange`.
    pub binding: Option<String>,
}

pub(crate) async fn google_start(
    State(ctx): State<AppContext>,
    Query(query): Query<GoogleStartQuery>,
) -> Result<Response> {
    let started = social_login::start(&ctx, social_login::GOOGLE, query.return_to.as_deref(), query.binding.as_deref()).await?;
    if query.redirect.as_deref() == Some("1") {
        return redirect_to(&started.authorization_url);
    }
    format::json(started)
}

pub(crate) async fn google_callback(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Query(params): Query<CallbackParams>,
) -> Result<Response> {
    let target =
        social_login::callback(&ctx, social_login::GOOGLE, params, rate_limit::customer_ip(peer, &headers)).await?;
    redirect_to(&target)
}

pub(crate) async fn social_exchange(
    State(ctx): State<AppContext>,
    Peer(peer): Peer,
    headers: HeaderMap,
    Json(input): Json<ExchangeInput>,
) -> Result<Response> {
    let response = social_login::exchange(&ctx, input, rate_limit::customer_ip(peer, &headers)).await?;
    format::json(response)
}

/// A redirect that no cache keeps and that does not leak the address (it may hold a login code)
/// through the `Referer` header.
fn redirect_to(url: &str) -> Result<Response> {
    Ok(axum::response::Response::builder()
        .status(StatusCode::FOUND)
        .header(header::LOCATION, url)
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::REFERRER_POLICY, "no-referrer")
        .body(axum::body::Body::empty())
        .map_err(|e| Error::string(&format!("redirect failed: {e}")))?)
}
