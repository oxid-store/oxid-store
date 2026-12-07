use loco_rs::prelude::*;

use crate::services::{
    auth::{AuthAdmin, AuthAdminOnly},
    store_settings::{self, UpdateStoreSettingsInput},
    updater,
};

pub(crate) async fn check_update(_admin: AuthAdmin) -> Result<Response> {
    let result = updater::check_for_updates().await?;
    format::json(result)
}

pub(crate) async fn trigger_update(_admin: AuthAdminOnly) -> Result<Response> {
    let result = updater::trigger_auto_update().await?;
    format::json(result)
}

pub(crate) async fn get_store_settings(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let settings = store_settings::get_settings(&ctx).await?;
    format::json(settings)
}

pub(crate) async fn update_store_settings(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Json(input): Json<UpdateStoreSettingsInput>,
) -> Result<Response> {
    let updated = store_settings::update_settings(&ctx, input, &admin.audit_actor()).await?;
    format::json(updated)
}
