//! Atomic JSON storage plus blob management under the data directory.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::sync::RwLock;

use crate::models::Database;

pub struct Storage {
    data_dir: PathBuf,
    db: RwLock<Database>,
}

impl Storage {
    pub fn new(data_dir: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            data_dir,
            db: RwLock::new(Database::default()),
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn seed_blob_path(&self, name: &str, version: &str) -> PathBuf {
        self.data_dir
            .join("blobs/seeds")
            .join(format!("{name}-{version}.tar.gz"))
    }

    pub fn toolchain_blob_path(&self, version: &str, target: &str) -> PathBuf {
        self.data_dir
            .join("blobs/toolchains")
            .join(format!("rattle-{version}-{target}.tar.zst"))
    }

    /// Load db.json from disk if it exists (called once at startup).
    pub async fn load(&self) -> Result<()> {
        tokio::fs::create_dir_all(self.data_dir.join("blobs/seeds")).await?;
        tokio::fs::create_dir_all(self.data_dir.join("blobs/toolchains")).await?;
        let db_path = self.data_dir.join("db.json");
        if db_path.exists() {
            let bytes = tokio::fs::read(&db_path).await.context("reading db.json")?;
            let db: Database =
                serde_json::from_slice(&bytes).context("parsing db.json")?;
            let mut guard = self.db.write().await;
            *guard = db;
        }
        Ok(())
    }

    /// Write db.json atomically (temp file + rename) and return a clone.
    pub async fn save(&self) -> Result<Database> {
        let snapshot = {
            let guard = self.db.read().await;
            guard.clone()
        };
        let db_path = self.data_dir.join("db.json");
        let tmp_path = self.data_dir.join(format!("db.json.tmp.{}", std::process::id()));
        let bytes = serde_json::to_vec_pretty(&snapshot)?;
        tokio::fs::write(&tmp_path, &bytes).await?;
        tokio::fs::rename(&tmp_path, &db_path).await?;
        Ok(snapshot)
    }

    pub async fn write_blob(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let tmp = path.with_extension("tmp");
        tokio::fs::write(&tmp, bytes).await?;
        tokio::fs::rename(&tmp, path).await?;
        Ok(())
    }

    pub async fn read_blob(&self, path: &Path) -> Result<Vec<u8>> {
        Ok(tokio::fs::read(path).await?)
    }

    pub async fn db(&self) -> tokio::sync::RwLockReadGuard<'_, Database> {
        self.db.read().await
    }

    pub async fn db_mut(&self) -> tokio::sync::RwLockWriteGuard<'_, Database> {
        self.db.write().await
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}