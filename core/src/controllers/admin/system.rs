use loco_rs::prelude::*;

use crate::services::{auth::AuthAdmin, updater};

async fn check_update(_admin: AuthAdmin) -> Result<Response> {
    let result = updater::check_for_updates().await?;
    format::json(result)
}

async fn trigger_update(_admin: AuthAdmin) -> Result<Response> {
    let result = updater::trigger_auto_update().await?;
    format::json(result)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/system")
        .add("/update-check", get(check_update))
        .add("/update-trigger", post(trigger_update))
}
