use axum::http::HeaderMap;
use loco_rs::prelude::*;

use crate::{
    models::users::PublicUser,
    services::{
        audit,
        auth::{self, AuthUser, LoginInput, RegisterInput},
        customer_login::{self, RequestCodeInput, VerifyCodeInput},
        password_reset::{self, ForgotPasswordInput, ResetPasswordInput},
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
    Json(input): Json<LoginInput>,
) -> Result<Response> {
    let response = auth::login(&ctx, input).await?;
    format::json(response)
}

pub(crate) async fn request_code(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(input): Json<RequestCodeInput>,
) -> Result<Response> {
    let answer = customer_login::request(&ctx, input, audit::extract_ip(&headers)).await?;
    format::json(answer)
}

pub(crate) async fn verify_code(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(input): Json<VerifyCodeInput>,
) -> Result<Response> {
    let response = customer_login::verify(&ctx, input, audit::extract_ip(&headers)).await?;
    format::json(response)
}

pub(crate) async fn me(auth: AuthUser) -> Result<Response> {
    let user: PublicUser = auth.user.into();
    format::json(user)
}

pub(crate) async fn forgot_password(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(input): Json<ForgotPasswordInput>,
) -> Result<Response> {
    password_reset::request(&ctx, input, audit::extract_ip(&headers)).await?;
    format::json(serde_json::json!({ "ok": true }))
}

pub(crate) async fn reset_password(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(input): Json<ResetPasswordInput>,
) -> Result<Response> {
    password_reset::reset(&ctx, input, audit::extract_ip(&headers)).await?;
    format::json(serde_json::json!({ "ok": true }))
}
