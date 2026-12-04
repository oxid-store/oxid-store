use loco_rs::prelude::*;

use crate::{
    models::users::PublicUser,
    services::auth::{self, AuthAdmin, LoginInput},
};

pub(crate) async fn login(
    State(ctx): State<AppContext>,
    Json(input): Json<LoginInput>,
) -> Result<Response> {
    let response = auth::login(&ctx, input, true).await?;
    format::json(response)
}

pub(crate) async fn me(admin: AuthAdmin) -> Result<Response> {
    let user: PublicUser = admin.user.into();
    format::json(user)
}
