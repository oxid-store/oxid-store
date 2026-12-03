use loco_rs::prelude::*;

use crate::services::{
    auth::AuthAdmin,
    store_settings::{self, UpdateStoreSettingsInput},
    updater,
};

async fn check_update(_admin: AuthAdmin) -> Result<Response> {
    let result = updater::check_for_updates().await?;
    format::json(result)
}

async fn trigger_update(_admin: AuthAdmin) -> Result<Response> {
    let result = updater::trigger_auto_update().await?;
    format::json(result)
}

async fn get_store_settings(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let settings = store_settings::get_settings(&ctx).await?;
    format::json(settings)
}

async fn update_store_settings(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<UpdateStoreSettingsInput>,
) -> Result<Response> {
    let updated = store_settings::update_settings(&ctx, input, &admin.audit_actor()).await?;
    format::json(updated)
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/api/v1/admin/system/update-check", get(check_update))
        .add("/api/v1/admin/system/update-trigger", post(trigger_update))
        .add("/api/v1/admin/settings", get(get_store_settings))
        .add("/api/v1/admin/settings", put(update_store_settings))
}
