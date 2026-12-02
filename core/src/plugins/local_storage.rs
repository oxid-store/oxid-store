use std::path::PathBuf;

use async_trait::async_trait;
use loco_rs::{Error, Result};
use serde_json::Value;

use crate::plugins::traits::{StorageProvider, StoredObject};

/// Provider nativo que armazena mídia no volume Docker `/data/storage` e expõe em `/media/{key}`.
pub struct LocalStorageProvider {
    pub base_path: PathBuf,
}

#[async_trait]
impl StorageProvider for LocalStorageProvider {
    fn slug(&self) -> &'static str {
        "local-storage"
    }

    async fn upload(
        &self,
        key: String,
        _content_type: String,
        bytes: Vec<u8>,
        _config: Value,
    ) -> Result<StoredObject> {
        let clean_key = key.trim_start_matches('/').to_string();
        let full_path = self.base_path.join(&clean_key);

        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| Error::string(&format!("failed to create storage dir: {e}")))?;
        }

        tokio::fs::write(&full_path, &bytes)
            .await
            .map_err(|e| Error::string(&format!("failed to write local media file: {e}")))?;

        Ok(StoredObject {
            url: format!("/media/{clean_key}"),
            key: clean_key,
        })
    }

    async fn delete(&self, key: String, _config: Value) -> Result<()> {
        let clean_key = key.trim_start_matches('/');
        let full_path = self.base_path.join(clean_key);
        let _ = tokio::fs::remove_file(full_path).await;
        Ok(())
    }
}
