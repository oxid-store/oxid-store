use loco_rs::prelude::*;

use crate::{
    models::users::PublicUser,
    services::auth::{self, AuthAdmin, LoginInput},
};

async fn login(
    State(ctx): State<AppContext>,
    Json(input): Json<LoginInput>,
) -> Result<Response> {
    let response = auth::login(&ctx, input, true).await?;
    format::json(response)
}

async fn me(admin: AuthAdmin) -> Result<Response> {
    let user: PublicUser = admin.user.into();
    format::json(user)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/auth")
        .add("/login", post(login))
        .add("/me", get(me))
}
