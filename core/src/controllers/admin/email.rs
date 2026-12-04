use loco_rs::prelude::*;
use serde::Deserialize;

use crate::services::{
    auth::AuthAdminOnly,
    email_texts::{self, Language},
    mail::{self, UpdateEmailSettingsInput},
    store_settings,
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct TestEmailInput {
    pub to: String,
}

pub(crate) async fn get_settings(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    format::json(mail::get_settings(&ctx).await?)
}

pub(crate) async fn update_settings(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Json(input): Json<UpdateEmailSettingsInput>,
) -> Result<Response> {
    format::json(mail::update_settings(&ctx, input, &admin.audit_actor()).await?)
}

pub(crate) async fn send_test(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Json(input): Json<TestEmailInput>,
) -> Result<Response> {
    let store = store_settings::get_settings(&ctx).await?;
    let email = email_texts::test_message(
        Language::from_locale(&store.default_locale),
        &store.store_name,
        input.to.trim(),
    );
    mail::send(&ctx, &email).await?;
    format::json(serde_json::json!({ "sent": true }))
}
