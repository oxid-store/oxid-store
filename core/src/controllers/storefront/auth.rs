use loco_rs::prelude::*;

use crate::{
    models::users::PublicUser,
    services::auth::{self, AuthUser, LoginInput, RegisterInput},
};

async fn register(
    State(ctx): State<AppContext>,
    Json(input): Json<RegisterInput>,
) -> Result<Response> {
    let response = auth::register_customer(&ctx, input).await?;
    format::json(response)
}

async fn login(
    State(ctx): State<AppContext>,
    Json(input): Json<LoginInput>,
) -> Result<Response> {
    let response = auth::login(&ctx, input, false).await?;
    format::json(response)
}

async fn me(auth: AuthUser) -> Result<Response> {
    let user: PublicUser = auth.user.into();
    format::json(user)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/storefront/auth")
        .add("/register", post(register))
        .add("/login", post(login))
        .add("/me", get(me))
}
