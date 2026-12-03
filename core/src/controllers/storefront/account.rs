use axum::extract::Path;
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    account::{self, AddressInput, ChangePasswordInput, UpdateProfileInput},
    auth::AuthUser,
};

async fn update_profile(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Json(input): Json<UpdateProfileInput>,
) -> Result<Response> {
    format::json(account::update_profile(&ctx, auth.user, input).await?)
}

async fn change_password(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Json(input): Json<ChangePasswordInput>,
) -> Result<Response> {
    format::json(account::change_password(&ctx, auth.user, input).await?)
}

async fn list_addresses(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(account::list_addresses(&ctx, auth.user.id).await?)
}

async fn create_address(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Json(input): Json<AddressInput>,
) -> Result<Response> {
    format::json(account::create_address(&ctx, auth.user.id, input).await?)
}

async fn update_address(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<AddressInput>,
) -> Result<Response> {
    format::json(account::update_address(&ctx, auth.user.id, id, input).await?)
}

async fn set_default_address(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    format::json(account::set_default_address(&ctx, auth.user.id, id).await?)
}

async fn delete_address(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    account::delete_address(&ctx, auth.user.id, id).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/storefront/account")
        .add("/profile", patch(update_profile))
        .add("/password", post(change_password))
        .add("/addresses", get(list_addresses))
        .add("/addresses", post(create_address))
        .add("/addresses/{id}", put(update_address))
        .add("/addresses/{id}", delete(delete_address))
        .add("/addresses/{id}/default", post(set_default_address))
}
