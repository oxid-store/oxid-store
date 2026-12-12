use loco_rs::prelude::*;

use crate::services::{
    auth::AuthAdminOnly,
    social_login::{self, UpdateSocialLoginInput},
};

pub(crate) async fn get_settings(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(provider): Path<String>,
) -> Result<Response> {
    format::json(social_login::get_view(&ctx, &provider).await?)
}

pub(crate) async fn update_settings(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(provider): Path<String>,
    Json(input): Json<UpdateSocialLoginInput>,
) -> Result<Response> {
    format::json(social_login::update(&ctx, &provider, input, &admin.audit_actor()).await?)
}
