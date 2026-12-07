//! Histórico de versões de cada plugin. A versão ativa continua em `{slug}/plugin.wasm`;
//! cada versão instalada tem uma cópia em `{slug}/versions/{versão}/`.

use std::path::PathBuf;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    models::{plugin_versions, plugins},
    plugins::{
        crypto, data_migration,
        manager::{self, PluginView},
        manifest::PluginManifest,
    },
    services::{
        audit::{self, AuditActor},
        versioning::{self, KEEP_VERSIONS},
    },
};

#[derive(Clone, Debug, Serialize)]
pub struct VersionView {
    pub version: String,
    pub sha256: String,
    pub installed_at: chrono::DateTime<chrono::FixedOffset>,
    pub is_current: bool,
    pub incompatible: Option<String>,
}

/// Identidade do conteúdo, independente de datas dentro do ZIP.
pub fn content_hash(manifest: &PluginManifest, wasm: &[u8]) -> Result<String> {
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(&serde_json::to_value(manifest)?)?);
    hasher.update(wasm);
    Ok(format!("{:x}", hasher.finalize()))
}

fn version_dir(ctx: &AppContext, slug: &str, version: &str) -> PathBuf {
    manager::plugins_base_path(ctx)
        .join(slug)
        .join("versions")
        .join(version)
}

fn io_error(what: &str, e: std::io::Error) -> Error {
    Error::string(&format!("failed to {what}: {e}"))
}

pub async fn find(ctx: &AppContext, plugin_id: Uuid, version: &str) -> Result<Option<plugin_versions::Model>> {
    Ok(plugin_versions::Entity::find()
        .filter(plugin_versions::Column::PluginId.eq(plugin_id))
        .filter(plugin_versions::Column::Version.eq(version))
        .one(&ctx.db)
        .await?)
}

/// Lê o `plugin.wasm` guardado de uma versão do histórico.
pub async fn load_wasm(ctx: &AppContext, slug: &str, version: &str) -> Result<Vec<u8>> {
    tokio::fs::read(version_dir(ctx, slug, version).join("plugin.wasm"))
        .await
        .map_err(|e| io_error("read stored plugin.wasm", e))
}

/// Tira uma versão do histórico (linha e arquivos), por exemplo uma que falhou ao migrar.
pub async fn forget(ctx: &AppContext, plugin_id: Uuid, slug: &str, version: &str) -> Result<()> {
    if let Some(row) = find(ctx, plugin_id, version).await? {
        plugin_versions::Entity::delete_by_id(row.id).exec(&ctx.db).await?;
    }
    let _ = tokio::fs::remove_dir_all(version_dir(ctx, slug, version)).await;
    Ok(())
}

/// Guarda a versão no histórico. Não altera uma versão já registrada.
pub async fn record(
    ctx: &AppContext,
    plugin: &plugins::Model,
    manifest: &PluginManifest,
    wasm: &[u8],
) -> Result<()> {
    versioning::parse("version", &manifest.version)?;
    if find(ctx, plugin.id, &manifest.version).await?.is_some() {
        return Ok(());
    }
    let dir = version_dir(ctx, &plugin.slug, &manifest.version);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| io_error("create version dir", e))?;
    tokio::fs::write(dir.join("plugin.wasm"), wasm)
        .await
        .map_err(|e| io_error("store plugin.wasm", e))?;

    plugin_versions::ActiveModel {
        id: Set(Uuid::new_v4()),
        plugin_id: Set(plugin.id),
        version: Set(manifest.version.clone()),
        sha256: Set(content_hash(manifest, wasm)?),
        manifest: Set(serde_json::to_value(manifest)?),
        config_encrypted: Set(plugin.config_encrypted.clone()),
        installed_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&ctx.db)
    .await?;
    Ok(())
}

/// Registra a versão atual de plugins instalados antes do histórico existir.
/// Versões que não são SemVer ficam de fora: não há caminho seguro para elas.
pub async fn ensure_current(ctx: &AppContext, plugin: &plugins::Model) -> Result<()> {
    if versioning::parse("version", &plugin.version).is_err()
        || find(ctx, plugin.id, &plugin.version).await?.is_some()
    {
        return Ok(());
    }
    let manifest = manager::parse_manifest(plugin.manifest.clone())?;
    let path = manager::plugins_base_path(ctx).join(&plugin.slug).join("plugin.wasm");
    let wasm = tokio::fs::read(path)
        .await
        .map_err(|e| io_error("read plugin.wasm", e))?;
    record(ctx, plugin, &manifest, &wasm).await
}

/// Salva a configuração em uso na versão que está saindo.
pub async fn snapshot_config(ctx: &AppContext, plugin: &plugins::Model) -> Result<()> {
    if let Some(row) = find(ctx, plugin.id, &plugin.version).await? {
        let mut active: plugin_versions::ActiveModel = row.into();
        active.config_encrypted = Set(plugin.config_encrypted.clone());
        active.update(&ctx.db).await?;
    }
    Ok(())
}

pub async fn prune(ctx: &AppContext, plugin: &plugins::Model) -> Result<()> {
    let old = plugin_versions::Entity::find()
        .filter(plugin_versions::Column::PluginId.eq(plugin.id))
        .filter(plugin_versions::Column::Version.ne(&plugin.version))
        .order_by_desc(plugin_versions::Column::InstalledAt)
        .all(&ctx.db)
        .await?;
    // A atual não entra na conta.
    for row in old.into_iter().skip(KEEP_VERSIONS - 1) {
        let _ = tokio::fs::remove_dir_all(version_dir(ctx, &plugin.slug, &row.version)).await;
        plugin_versions::Entity::delete_by_id(row.id).exec(&ctx.db).await?;
    }
    Ok(())
}

pub async fn list(ctx: &AppContext, slug: &str) -> Result<Vec<VersionView>> {
    let plugin = manager::find_plugin(ctx, slug).await?;
    ensure_current(ctx, &plugin).await?;
    let rows = plugin_versions::Entity::find()
        .filter(plugin_versions::Column::PluginId.eq(plugin.id))
        .order_by_desc(plugin_versions::Column::InstalledAt)
        .all(&ctx.db)
        .await?;
    rows.into_iter()
        .map(|row| {
            let manifest = manager::parse_manifest(row.manifest)?;
            Ok(VersionView {
                is_current: row.version == plugin.version,
                incompatible: versioning::incompatibility(manifest.min_oxidstore_version.as_deref()),
                version: row.version,
                sha256: row.sha256,
                installed_at: row.installed_at,
            })
        })
        .collect()
}

/// Volta (ou avança) para uma versão do histórico, com as mesmas travas de uma instalação.
pub async fn activate(
    ctx: &AppContext,
    slug: &str,
    version: &str,
    restore_data: bool,
    actor: &AuditActor,
) -> Result<PluginView> {
    let plugin = manager::find_plugin(ctx, slug).await?;
    if plugin.version == version {
        return Err(Error::BadRequest(format!("version {version} is already installed")));
    }
    ensure_current(ctx, &plugin).await?;
    let row = find(ctx, plugin.id, version).await?.ok_or_else(|| Error::NotFound)?;
    let next = manager::parse_manifest(row.manifest.clone())?;
    if let Some(reason) = versioning::incompatibility(next.min_oxidstore_version.as_deref()) {
        return Err(Error::BadRequest(reason));
    }
    let wasm = tokio::fs::read(version_dir(ctx, slug, &row.version).join("plugin.wasm"))
        .await
        .map_err(|e| io_error("read stored plugin.wasm", e))?;
    if content_hash(&next, &wasm)? != row.sha256 {
        return Err(Error::BadRequest(format!("stored files of version {version} were modified")));
    }

    let current = manager::parse_manifest(plugin.manifest.clone())?;
    let current_config = crypto::decrypt_config(&plugin.config_encrypted)?;
    let snapshot: Value = crypto::decrypt_config(&row.config_encrypted)?;
    let config = current.carry_config(&current_config, &next, Some(&snapshot));

    let prev_version = plugin.version.clone();
    let prev_active = plugin.is_active;

    snapshot_config(ctx, &plugin).await?;
    let view = data_migration::apply_with_data(ctx, Some(plugin), &next, &wasm, config, restore_data, actor).await?;

    let diff = audit::diff_objects(
        &json!({ "version": prev_version, "is_active": prev_active }),
        &json!({ "version": view.version, "is_active": view.is_active }),
    );
    audit::record(
        &ctx.db,
        actor,
        "plugin.rollback",
        "plugin",
        view.slug.clone(),
        diff,
    )
    .await?;

    Ok(view)
}
