//! Files sold with digital products. They live under `storage/private/product-files/`, named by
//! their id, and are never served from a public folder: a buyer reaches them only through a signed
//! link. This module stores, lists and removes them.

use std::path::PathBuf;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::{
    models::{product_files, products},
    services::{
        audit::{self, AuditActor},
        storage,
    },
};

const SUBDIR: &str = "product-files";
const MAX_FILES_PER_PRODUCT: u64 = 20;
const DEFAULT_MAX_MB: u64 = 200;

#[derive(Clone, Debug, Serialize)]
pub struct ProductFileView {
    pub id: Uuid,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
}

impl From<product_files::Model> for ProductFileView {
    fn from(f: product_files::Model) -> Self {
        Self {
            id: f.id,
            file_name: f.file_name,
            content_type: f.content_type,
            size_bytes: f.size_bytes,
            sha256: f.sha256,
            created_at: f.created_at,
        }
    }
}

/// Largest file accepted, in bytes. `PRODUCT_FILE_MAX_MB` overrides the default of 200 MB.
pub fn max_bytes() -> u64 {
    std::env::var("PRODUCT_FILE_MAX_MB")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|mb| *mb > 0)
        .unwrap_or(DEFAULT_MAX_MB)
        * 1024
        * 1024
}

fn dir(ctx: &AppContext) -> PathBuf {
    storage::private_dir(ctx).join(SUBDIR)
}

/// Where the bytes of a file are kept. The name on disk is the id, never the original name.
pub fn path_of(ctx: &AppContext, id: Uuid) -> PathBuf {
    dir(ctx).join(id.to_string())
}

/// Keeps only the last path segment and drops control characters, so the name is safe to show
/// and to put in a `Content-Disposition` header.
pub fn clean_file_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '<' | '>' | ':' | '|' | '?' | '*'))
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.').trim();
    let name: String = trimmed.chars().take(255).collect();
    if name.is_empty() {
        "file".to_string()
    } else {
        name
    }
}

fn clean_content_type(raw: Option<&str>) -> String {
    let value = raw.unwrap_or("").trim().to_ascii_lowercase();
    let ok = !value.is_empty()
        && value.len() <= 120
        && value.contains('/')
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '+' | '-' | '_' | ';' | '=' | ' '));
    if ok {
        value
    } else {
        "application/octet-stream".to_string()
    }
}

/// A file being received: written to disk in pieces while its size and hash are counted, so a
/// large file never sits whole in memory.
pub struct TempUpload {
    path: PathBuf,
    file: tokio::fs::File,
    hasher: Sha256,
    size: u64,
    limit: u64,
    done: bool,
}

impl TempUpload {
    pub async fn create(ctx: &AppContext) -> Result<Self> {
        let folder = dir(ctx);
        tokio::fs::create_dir_all(&folder)
            .await
            .map_err(|e| Error::string(&format!("failed to create private folder: {e}")))?;
        let path = folder.join(format!("incoming-{}", Uuid::new_v4()));
        let file = tokio::fs::File::create(&path)
            .await
            .map_err(|e| Error::string(&format!("failed to create upload file: {e}")))?;
        Ok(Self { path, file, hasher: Sha256::new(), size: 0, limit: max_bytes(), done: false })
    }

    pub async fn write(&mut self, chunk: &[u8]) -> Result<()> {
        self.size += chunk.len() as u64;
        if self.size > self.limit {
            return Err(Error::BadRequest(format!(
                "file is larger than the limit of {} MB",
                self.limit / 1024 / 1024
            )));
        }
        self.hasher.update(chunk);
        self.file
            .write_all(chunk)
            .await
            .map_err(|e| Error::string(&format!("failed to write upload: {e}")))
    }
}

impl Drop for TempUpload {
    fn drop(&mut self) {
        // An upload that was refused or interrupted leaves nothing behind.
        if !self.done {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

pub async fn list(ctx: &AppContext, product_id: Uuid) -> Result<Vec<ProductFileView>> {
    Ok(product_files::Entity::find()
        .filter(product_files::Column::ProductId.eq(product_id))
        .order_by_asc(product_files::Column::CreatedAt)
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}

/// Finishes an upload: the product must be digital and under the file limit.
pub async fn attach(
    ctx: &AppContext,
    product_id: Uuid,
    mut upload: TempUpload,
    original_name: &str,
    content_type: Option<&str>,
    actor: &AuditActor,
) -> Result<ProductFileView> {
    let product = products::Entity::find_by_id(product_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    if product.product_type != "digital" {
        return Err(Error::BadRequest(
            "files can only be added to a digital product".to_string(),
        ));
    }
    if upload.size == 0 {
        return Err(Error::BadRequest("the file is empty".to_string()));
    }
    let count = product_files::Entity::find()
        .filter(product_files::Column::ProductId.eq(product_id))
        .count(&ctx.db)
        .await?;
    if count >= MAX_FILES_PER_PRODUCT {
        return Err(Error::BadRequest(format!(
            "a product can have at most {MAX_FILES_PER_PRODUCT} files"
        )));
    }

    upload
        .file
        .flush()
        .await
        .map_err(|e| Error::string(&format!("failed to finish upload: {e}")))?;
    let id = Uuid::new_v4();
    let size = upload.size;
    let sha256 = format!("{:x}", upload.hasher.clone().finalize());
    tokio::fs::rename(&upload.path, path_of(ctx, id))
        .await
        .map_err(|e| Error::string(&format!("failed to store file: {e}")))?;
    upload.done = true;

    let row = product_files::ActiveModel {
        id: Set(id),
        product_id: Set(product_id),
        file_name: Set(clean_file_name(original_name)),
        content_type: Set(clean_content_type(content_type)),
        size_bytes: Set(size as i64),
        sha256: Set(sha256),
        created_at: Set(Utc::now().fixed_offset()),
    };
    let saved = match row.insert(&ctx.db).await {
        Ok(saved) => saved,
        Err(err) => {
            let _ = tokio::fs::remove_file(path_of(ctx, id)).await;
            return Err(err.into());
        }
    };
    audit::record(
        &ctx.db,
        actor,
        "product_file.upload",
        "product",
        product_id.to_string(),
        serde_json::json!({ "file": saved.file_name, "size_bytes": saved.size_bytes }),
    )
    .await?;
    Ok(saved.into())
}

pub async fn delete(
    ctx: &AppContext,
    product_id: Uuid,
    file_id: Uuid,
    actor: &AuditActor,
) -> Result<()> {
    let file = product_files::Entity::find_by_id(file_id)
        .filter(product_files::Column::ProductId.eq(product_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;
    product_files::Entity::delete_by_id(file.id).exec(&ctx.db).await?;
    let _ = tokio::fs::remove_file(path_of(ctx, file.id)).await;
    audit::record(
        &ctx.db,
        actor,
        "product_file.delete",
        "product",
        product_id.to_string(),
        serde_json::json!({ "file": file.file_name }),
    )
    .await?;
    Ok(())
}

/// Removes the bytes of every file of a product, after the product itself was deleted.
pub async fn remove_bytes(ctx: &AppContext, file_ids: &[Uuid]) {
    for id in file_ids {
        let _ = tokio::fs::remove_file(path_of(ctx, *id)).await;
    }
}

pub async fn ids_of_product(ctx: &AppContext, product_id: Uuid) -> Result<Vec<Uuid>> {
    Ok(product_files::Entity::find()
        .filter(product_files::Column::ProductId.eq(product_id))
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|f| f.id)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_lose_paths_and_control_characters() {
        assert_eq!(clean_file_name("../../etc/passwd"), "passwd");
        assert_eq!(clean_file_name("C:\\temp\\book.pdf"), "book.pdf");
        assert_eq!(clean_file_name("a\r\nb\".pdf"), "ab.pdf");
        assert_eq!(clean_file_name("   "), "file");
        assert_eq!(clean_file_name(".htaccess"), "htaccess");
        assert_eq!(clean_file_name(&"x".repeat(400)).chars().count(), 255);
    }

    #[test]
    fn content_type_falls_back_when_odd() {
        assert_eq!(clean_content_type(Some("Application/PDF")), "application/pdf");
        assert_eq!(clean_content_type(Some("not a type")), "application/octet-stream");
        assert_eq!(clean_content_type(None), "application/octet-stream");
        assert_eq!(clean_content_type(Some("text/html\r\nX: y")), "application/octet-stream");
    }
}
