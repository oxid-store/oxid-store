use axum::extract::{Multipart, Path};
use loco_rs::prelude::*;
use serde_json::Value;

use crate::{
    plugins::{
        manager::{self, TogglePluginInput},
        versions,
    },
    services::auth::AuthAdmin,
};

async fn list(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let plugins = manager::list_plugins(&ctx).await?;
    format::json(plugins)
}

async fn package_from_multipart(mut multipart: Multipart) -> Result<Vec<u8>> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| Error::BadRequest(format!("invalid multipart payload: {e}")))?
    {
        if field.name() == Some("file") {
            let data = field
                .bytes()
                .await
                .map_err(|e| Error::BadRequest(format!("failed to read plugin package: {e}")))?;
            return Ok(data.to_vec());
        }
    }

    Err(Error::BadRequest(
        "multipart field 'file' (.zip or .oxid) is required".to_string(),
    ))
}

async fn inspect(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    multipart: Multipart,
) -> Result<Response> {
    let bytes = package_from_multipart(multipart).await?;
    format::json(manager::inspect_plugin_package(&ctx, bytes).await?)
}

async fn upload(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    multipart: Multipart,
) -> Result<Response> {
    let bytes = package_from_multipart(multipart).await?;
    format::json(manager::install_plugin_package(&ctx, bytes, &admin.audit_actor()).await?)
}

async fn detail(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
) -> Result<Response> {
    format::json(manager::get_plugin_detail(&ctx, &slug).await?)
}

async fn test(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Json(input): Json<Value>,
) -> Result<Response> {
    format::json(manager::test_plugin(&ctx, &slug, input).await?)
}

async fn list_versions(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
) -> Result<Response> {
    format::json(versions::list(&ctx, &slug).await?)
}

async fn activate_version(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path((slug, version)): Path<(String, String)>,
) -> Result<Response> {
    format::json(versions::activate(&ctx, &slug, &version, &admin.audit_actor()).await?)
}

async fn toggle(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Json(input): Json<TogglePluginInput>,
) -> Result<Response> {
    let updated =
        manager::toggle_plugin(&ctx, &slug, input.is_active, &admin.audit_actor()).await?;
    format::json(updated)
}

async fn update_config(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Json(config): Json<Value>,
) -> Result<Response> {
    let updated =
        manager::update_plugin_config(&ctx, &slug, config, &admin.audit_actor()).await?;
    format::json(updated)
}

async fn remove(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
) -> Result<Response> {
    manager::delete_plugin(&ctx, &slug, &admin.audit_actor()).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/plugins")
        .add("/", get(list))
        .add("/inspect", post(inspect))
        .add("/upload", post(upload))
        .add("/{slug}/toggle", patch(toggle))
        .add("/{slug}/config", put(update_config))
        .add("/{slug}", get(detail))
        .add("/{slug}", delete(remove))
        .add("/{slug}/test", post(test))
        .add("/{slug}/versions", get(list_versions))
        .add("/{slug}/versions/{version}/activate", post(activate_version))
}
