use axum::extract::{Multipart, Path};
use loco_rs::prelude::*;
use serde_json::Value;

use crate::{
    plugins::manager::{self, TogglePluginInput},
    services::auth::AuthAdmin,
};

async fn list(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let plugins = manager::list_plugins(&ctx).await?;
    format::json(plugins)
}

async fn upload(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    mut multipart: Multipart,
) -> Result<Response> {
    let mut package_bytes: Option<Vec<u8>> = None;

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
            package_bytes = Some(data.to_vec());
            break;
        }
    }

    let bytes = package_bytes.ok_or_else(|| {
        Error::BadRequest("multipart field 'file' (.zip or .oxid) is required".to_string())
    })?;

    let installed = manager::install_plugin_package(&ctx, bytes).await?;
    format::json(installed)
}

async fn toggle(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Json(input): Json<TogglePluginInput>,
) -> Result<Response> {
    let updated = manager::toggle_plugin(&ctx, &slug, input.is_active).await?;
    format::json(updated)
}

async fn update_config(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
    Json(config): Json<Value>,
) -> Result<Response> {
    let updated = manager::update_plugin_config(&ctx, &slug, config).await?;
    format::json(updated)
}

async fn remove(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(slug): Path<String>,
) -> Result<Response> {
    manager::delete_plugin(&ctx, &slug).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/plugins")
        .add("/", get(list))
        .add("/upload", post(upload))
        .add("/{slug}/toggle", patch(toggle))
        .add("/{slug}/config", put(update_config))
        .add("/{slug}", delete(remove))
}
