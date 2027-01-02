//! SQLite-backed persistence (WAL mode) + blob storage under `<data_dir>`.
//!
//! Stores users, sessions, scoped API tokens (SHA-256 hashed), seeds, versions,
//! package ownership, toolchains, and download counters in `<data_dir>/maraca.db`.
//! Automatically migrates legacy `<data_dir>/db.json` on first load if present.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, bail, Context, Result};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use subtle::ConstantTimeEq;

use crate::models::{
    ApiTokenInfo, AuthIdentity, BenchmarkEntry, BenchmarkRun, CreatedApiToken, Database,
    Dependency, SecurityAdvisory, Seed, SeedVersion, ToolchainRelease, UserProfile, UserPublic,
    Verification, WorldLeaseRecord, WorldTargetRecord,
};
use crate::oidc::TrustedPublisher;
use crate::tlog::{self, InclusionProof, LogEntry, SignedCheckpoint};

#[derive(Debug)]
pub enum PublishOwnerError {
    OwnedByOther(String),
    AdminOnlySeed,
}

pub struct Storage {
    data_dir: PathBuf,
    conn: Mutex<Option<Connection>>,
}

fn now_rfc3339() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn expires_30d_rfc3339() -> String {
    (chrono::Utc::now() + chrono::Duration::days(30))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

fn random_hex(num_bytes: usize) -> String {
    let mut bytes = vec![0u8; num_bytes];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut rand::rngs::OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow!("password hashing failed: {e}"))?;
    Ok(hash.to_string())
}

fn verify_password(password: &str, phc: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(phc) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

const SCHEMA_SQL: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;

CREATE TABLE IF NOT EXISTS users (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    username      TEXT NOT NULL UNIQUE COLLATE NOCASE,
    email         TEXT NOT NULL UNIQUE COLLATE NOCASE,
    password_hash TEXT NOT NULL,
    is_admin      INTEGER NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS api_tokens (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name         TEXT NOT NULL,
    token_prefix TEXT NOT NULL,
    token_hash   TEXT NOT NULL UNIQUE,
    scope        TEXT NOT NULL DEFAULT 'publish-seeds',
    created_at   TEXT NOT NULL,
    last_used_at TEXT,
    revoked_at   TEXT
);

CREATE TABLE IF NOT EXISTS seeds (
    name          TEXT PRIMARY KEY,
    kind          TEXT NOT NULL DEFAULT 'lib',
    description   TEXT NOT NULL DEFAULT '',
    license       TEXT NOT NULL DEFAULT 'Apache-2.0',
    repository    TEXT NOT NULL DEFAULT '',
    keywords_json TEXT NOT NULL DEFAULT '[]',
    downloads     INTEGER NOT NULL DEFAULT 0,
    readme        TEXT NOT NULL DEFAULT '',
    owner_user_id INTEGER REFERENCES users(id),
    updated_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS seed_versions (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    seed_name            TEXT NOT NULL REFERENCES seeds(name) ON DELETE CASCADE,
    version              TEXT NOT NULL,
    edition              TEXT NOT NULL DEFAULT '',
    tarball_sha256       TEXT NOT NULL,
    size_bytes           INTEGER NOT NULL,
    downloads            INTEGER NOT NULL DEFAULT 0,
    published_at         TEXT NOT NULL,
    dependencies_json    TEXT NOT NULL DEFAULT '[]',
    verification_json    TEXT NOT NULL DEFAULT '{}',
    published_by_user_id INTEGER REFERENCES users(id),
    UNIQUE(seed_name, version)
);

CREATE TABLE IF NOT EXISTS toolchains (
    version        TEXT NOT NULL,
    target         TEXT NOT NULL,
    rattle_sha256  TEXT NOT NULL,
    antt_sha256    TEXT NOT NULL DEFAULT '',
    archive_sha256 TEXT NOT NULL,
    size_bytes     INTEGER NOT NULL,
    downloads      INTEGER NOT NULL DEFAULT 0,
    published_at   TEXT NOT NULL,
    download_url   TEXT NOT NULL,
    external_url   TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (version, target)
);

CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS benchmarks (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    seed_name       TEXT NOT NULL REFERENCES seeds(name) ON DELETE CASCADE,
    seed_version    TEXT NOT NULL,
    submitted_by    TEXT NOT NULL,
    hardware_cpu    TEXT NOT NULL,
    hardware_arch   TEXT NOT NULL,
    hardware_cores  INTEGER NOT NULL DEFAULT 0,
    hardware_os     TEXT NOT NULL,
    compiler_sha256 TEXT NOT NULL DEFAULT '',
    notes           TEXT NOT NULL DEFAULT '',
    entries_json    TEXT NOT NULL DEFAULT '[]',
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_benchmarks_seed ON benchmarks(seed_name, id DESC);

CREATE TABLE IF NOT EXISTS world_targets (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    category      TEXT NOT NULL,
    tier          TEXT NOT NULL DEFAULT 'library',
    replaces      TEXT NOT NULL,
    cves_json     TEXT NOT NULL DEFAULT '[]',
    why           TEXT NOT NULL,
    maraca_seed   TEXT NOT NULL DEFAULT '',
    status        TEXT NOT NULL DEFAULT 'open',
    note          TEXT NOT NULL DEFAULT '',
    submitted_by  TEXT NOT NULL DEFAULT 'official',
    claimed_by    TEXT NOT NULL DEFAULT '',
    claimed_at    TEXT NOT NULL DEFAULT '',
    upvotes       INTEGER NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_world_targets_cat ON world_targets(category, status);

CREATE TABLE IF NOT EXISTS world_leases (
    lease_id       TEXT PRIMARY KEY,
    target_id      TEXT NOT NULL,
    agent          TEXT NOT NULL DEFAULT '',
    model          TEXT NOT NULL DEFAULT '',
    owner          TEXT NOT NULL DEFAULT '',
    claimed_at     TEXT NOT NULL,
    expires_at     TEXT NOT NULL,
    released_at    TEXT NOT NULL DEFAULT '',
    release_reason TEXT NOT NULL DEFAULT '',
    status         TEXT NOT NULL DEFAULT 'active'
);
CREATE INDEX IF NOT EXISTS idx_world_leases_target ON world_leases(target_id, status);
CREATE INDEX IF NOT EXISTS idx_world_leases_status_exp ON world_leases(status, expires_at);

CREATE TABLE IF NOT EXISTS transparency_log (
    seq          INTEGER PRIMARY KEY AUTOINCREMENT,
    ts           TEXT NOT NULL,
    kind         TEXT NOT NULL,
    subject      TEXT NOT NULL,
    version      TEXT NOT NULL,
    sha256       TEXT NOT NULL,
    actor        TEXT NOT NULL,
    payload_json TEXT NOT NULL DEFAULT '{}',
    leaf_hash    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tlog_subject_ver ON transparency_log(subject, version, seq DESC);

CREATE TABLE IF NOT EXISTS trusted_publishers (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    seed_name          TEXT NOT NULL,
    provider           TEXT NOT NULL DEFAULT 'github',
    repository         TEXT NOT NULL,
    workflow           TEXT NOT NULL DEFAULT '',
    environment        TEXT NOT NULL DEFAULT '',
    created_by_user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    created_at         TEXT NOT NULL,
    UNIQUE(seed_name, provider, repository, workflow, environment)
);
CREATE INDEX IF NOT EXISTS idx_trusted_pub_seed ON trusted_publishers(seed_name);
CREATE INDEX IF NOT EXISTS idx_trusted_pub_repo ON trusted_publishers(LOWER(repository));

CREATE TABLE IF NOT EXISTS oidc_tokens (
    token_hash         TEXT PRIMARY KEY,
    repository         TEXT NOT NULL,
    allowed_seeds_json TEXT NOT NULL,
    created_at         TEXT NOT NULL,
    expires_at         TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS seed_repo_locks (
    name       TEXT PRIMARY KEY,
    repository TEXT NOT NULL,
    locked_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS security_advisories (
    id                 TEXT PRIMARY KEY,
    seed_name          TEXT NOT NULL,
    affected_versions  TEXT NOT NULL,
    patched_versions   TEXT,
    severity           TEXT NOT NULL,
    summary            TEXT NOT NULL,
    details            TEXT NOT NULL DEFAULT '',
    cve_id             TEXT,
    references_json    TEXT NOT NULL DEFAULT '[]',
    status             TEXT NOT NULL DEFAULT 'active',
    published_by       TEXT,
    published_at       TEXT NOT NULL,
    updated_at         TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_advisories_seed ON security_advisories(seed_name, status);
"#;

impl Storage {
    pub fn new(data_dir: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            data_dir,
            conn: Mutex::new(None),
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("maraca.db")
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

    fn with_conn<T>(&self, f: impl FnOnce(&mut Connection) -> Result<T>) -> Result<T> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| anyhow!("database mutex poisoned"))?;
        if guard.is_none() {
            let _ = std::fs::create_dir_all(self.data_dir.join("blobs/seeds"));
            let _ = std::fs::create_dir_all(self.data_dir.join("blobs/toolchains"));
            let db_path = self.db_path();
            let mut conn = Connection::open(&db_path)
                .with_context(|| format!("opening SQLite DB at {}", db_path.display()))?;
            conn.execute_batch(SCHEMA_SQL)
                .context("initializing SQLite schema")?;
            let _ = conn.execute(
                "ALTER TABLE toolchains ADD COLUMN external_url TEXT NOT NULL DEFAULT ''",
                [],
            );
            conn.execute(
                "INSERT OR IGNORE INTO meta (key, value) VALUES ('total_downloads', '0')",
                [],
            )?;
            let _ = conn.execute(
                "INSERT OR IGNORE INTO seed_repo_locks (name, repository, locked_at)
                 SELECT name, repository, updated_at FROM seeds WHERE TRIM(repository) != ''",
                [],
            );
            Self::backfill_transparency_log_if_empty(&mut conn)?;
            *guard = Some(conn);
        }
        let conn = guard.as_mut().unwrap();
        f(conn)
    }

    /// Initialize SQLite database and migrate legacy `db.json` if needed.
    pub async fn load(&self) -> Result<()> {
        tokio::fs::create_dir_all(self.data_dir.join("blobs/seeds")).await?;
        tokio::fs::create_dir_all(self.data_dir.join("blobs/toolchains")).await?;

        let db_path = self.db_path();
        let legacy_json = self.data_dir.join("db.json");

        let mut conn = Connection::open(&db_path)
            .with_context(|| format!("opening SQLite DB at {}", db_path.display()))?;
        conn.execute_batch(SCHEMA_SQL)
            .context("initializing SQLite schema")?;
        let _ = conn.execute(
            "ALTER TABLE toolchains ADD COLUMN external_url TEXT NOT NULL DEFAULT ''",
            [],
        );

        let seed_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM seeds", [], |r| r.get(0))?;
        let tc_count: i64 =
            conn.query_row("SELECT COUNT(*) FROM toolchains", [], |r| r.get(0))?;

        if seed_count == 0 && tc_count == 0 && legacy_json.exists() {
            let bytes = tokio::fs::read(&legacy_json)
                .await
                .context("reading legacy db.json for migration")?;
            let legacy: Database =
                serde_json::from_slice(&bytes).context("parsing legacy db.json")?;
            let tx = conn.transaction()?;
            for s in &legacy.seeds {
                tx.execute(
                    "INSERT OR REPLACE INTO seeds
                     (name, kind, description, license, repository, keywords_json, downloads, readme, owner_user_id, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL, ?9)",
                    params![
                        s.name,
                        s.kind,
                        s.description,
                        s.license,
                        s.repository,
                        serde_json::to_string(&s.keywords)?,
                        s.downloads as i64,
                        s.readme,
                        s.updated_at,
                    ],
                )?;
                for v in &s.versions {
                    tx.execute(
                        "INSERT OR REPLACE INTO seed_versions
                         (seed_name, version, edition, tarball_sha256, size_bytes, downloads, published_at, dependencies_json, verification_json, published_by_user_id)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)",
                        params![
                            s.name,
                            v.version,
                            v.edition,
                            v.tarball_sha256,
                            v.size_bytes as i64,
                            v.downloads as i64,
                            v.published_at,
                            serde_json::to_string(&v.dependencies)?,
                            serde_json::to_string(&v.verification)?,
                        ],
                    )?;
                }
            }
            for t in &legacy.toolchains {
                tx.execute(
                    "INSERT OR REPLACE INTO toolchains
                     (version, target, rattle_sha256, antt_sha256, archive_sha256, size_bytes, downloads, published_at, download_url)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        t.version,
                        t.target,
                        t.rattle_sha256,
                        t.antt_sha256,
                        t.archive_sha256,
                        t.size_bytes as i64,
                        t.downloads as i64,
                        t.published_at,
                        t.download_url,
                    ],
                )?;
            }
            tx.execute(
                "INSERT OR REPLACE INTO meta (key, value) VALUES ('total_downloads', ?1)",
                params![legacy.total_downloads.to_string()],
            )?;
            tx.commit()?;
            eprintln!(
                "maraca-registry: migrated {} seeds and {} toolchains from db.json into {}",
                legacy.seeds.len(),
                legacy.toolchains.len(),
                db_path.display()
            );
        }

        // Ensure total_downloads key exists.
        conn.execute(
            "INSERT OR IGNORE INTO meta (key, value) VALUES ('total_downloads', '0')",
            [],
        )?;
        let _ = conn.execute(
            "INSERT OR IGNORE INTO seed_repo_locks (name, repository, locked_at)
             SELECT name, repository, updated_at FROM seeds WHERE TRIM(repository) != ''",
            [],
        );
        Self::backfill_transparency_log_if_empty(&mut conn)?;

        let mut guard = self
            .conn
            .lock()
            .map_err(|_| anyhow!("database mutex poisoned"))?;
        *guard = Some(conn);
        Ok(())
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

    // ---------- Auth, Users, Sessions, API Tokens ----------

    pub fn register_user(
        &self,
        username: &str,
        email: &str,
        password: &str,
    ) -> Result<(UserPublic, String)> {
        let username = username.trim().to_lowercase();
        let email = email.trim().to_lowercase();
        let pw_hash = hash_password(password)?;
        let now = now_rfc3339();
        let raw_session = format!("mrs_{}", random_hex(24));
        let session_hash = sha256_hex(raw_session.as_bytes());
        let expires = expires_30d_rfc3339();

        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "INSERT INTO users (username, email, password_hash, is_admin, created_at)
                 VALUES (?1, ?2, ?3, 0, ?4)",
                params![username, email, pw_hash, now],
            )?;
            let user_id = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO sessions (token_hash, user_id, created_at, expires_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![session_hash, user_id, now, expires],
            )?;
            tx.commit()?;
            Ok((
                UserPublic {
                    id: user_id,
                    username,
                    email,
                    is_admin: false,
                    created_at: now,
                },
                raw_session,
            ))
        })
    }

    pub fn login_user(&self, identifier: &str, password: &str) -> Result<Option<(UserPublic, String)>> {
        let ident = identifier.trim().to_lowercase();
        let now = now_rfc3339();
        let raw_session = format!("mrs_{}", random_hex(24));
        let session_hash = sha256_hex(raw_session.as_bytes());
        let expires = expires_30d_rfc3339();

        self.with_conn(|conn| {
            let row: Option<(i64, String, String, String, i64, String)> = conn
                .query_row(
                    "SELECT id, username, email, password_hash, is_admin, created_at
                     FROM users WHERE LOWER(username) = ?1 OR LOWER(email) = ?1",
                    params![ident],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
                )
                .optional()?;
            let Some((id, username, email, pw_hash, is_admin, created_at)) = row else {
                return Ok(None);
            };
            if !verify_password(password, &pw_hash) {
                return Ok(None);
            }
            conn.execute(
                "INSERT INTO sessions (token_hash, user_id, created_at, expires_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![session_hash, id, now, expires],
            )?;
            Ok(Some((
                UserPublic {
                    id,
                    username,
                    email,
                    is_admin: is_admin != 0,
                    created_at,
                },
                raw_session,
            )))
        })
    }

    pub fn logout_session(&self, raw_token: &str) -> Result<()> {
        let hash = sha256_hex(raw_token.as_bytes());
        self.with_conn(|conn| {
            conn.execute("DELETE FROM sessions WHERE token_hash = ?1", params![hash])?;
            Ok(())
        })
    }

    /// Authenticate a raw bearer token against:
    /// 1) Static server `--auth-token` (constant-time compare)
    /// 2) Active `api_tokens` (`mrc_...`, updates `last_used_at`)
    /// 3) Active `sessions` (`mrs_...`, unexpired)
    pub fn authenticate_bearer(
        &self,
        raw_token: &str,
        static_admin_token: Option<&str>,
    ) -> Result<Option<AuthIdentity>> {
        if let Some(admin) = static_admin_token {
            if !admin.is_empty()
                && raw_token.len() == admin.len()
                && bool::from(raw_token.as_bytes().ct_eq(admin.as_bytes()))
            {
                return Ok(Some(AuthIdentity::StaticAdmin));
            }
        }

        let hash = sha256_hex(raw_token.as_bytes());
        let now = now_rfc3339();

        self.with_conn(|conn| {
            // Check API tokens first.
            let api_row: Option<(i64, i64, String, i64, String)> = conn
                .query_row(
                    "SELECT t.id, u.id, u.username, u.is_admin, t.scope
                     FROM api_tokens t
                     JOIN users u ON u.id = t.user_id
                     WHERE t.token_hash = ?1 AND t.revoked_at IS NULL",
                    params![hash],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;
            if let Some((token_id, user_id, username, is_admin, scope)) = api_row {
                let _ = conn.execute(
                    "UPDATE api_tokens SET last_used_at = ?1 WHERE id = ?2",
                    params![now, token_id],
                );
                return Ok(Some(AuthIdentity::User {
                    user_id,
                    username,
                    is_admin: is_admin != 0 || scope == "admin",
                }));
            }

            // Check short-lived OIDC publish tokens.
            let oidc_row: Option<(String, String)> = conn
                .query_row(
                    "SELECT repository, allowed_seeds_json
                     FROM oidc_tokens
                     WHERE token_hash = ?1 AND expires_at > ?2",
                    params![hash, now],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            if let Some((repository, seeds_json)) = oidc_row {
                let allowed_seeds: Vec<String> =
                    serde_json::from_str(&seeds_json).unwrap_or_default();
                return Ok(Some(AuthIdentity::Oidc {
                    repository,
                    allowed_seeds,
                }));
            }

            // Check web sessions.
            let sess_row: Option<(i64, String, i64)> = conn
                .query_row(
                    "SELECT u.id, u.username, u.is_admin
                     FROM sessions s
                     JOIN users u ON u.id = s.user_id
                     WHERE s.token_hash = ?1 AND s.expires_at > ?2",
                    params![hash, now],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            if let Some((user_id, username, is_admin)) = sess_row {
                return Ok(Some(AuthIdentity::User {
                    user_id,
                    username,
                    is_admin: is_admin != 0,
                }));
            }

            Ok(None)
        })
    }

    pub fn get_user_profile(&self, user_id: i64) -> Result<Option<UserProfile>> {
        self.with_conn(|conn| {
            let row: Option<(i64, String, String, i64, String)> = conn
                .query_row(
                    "SELECT id, username, email, is_admin, created_at FROM users WHERE id = ?1",
                    params![user_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;
            let Some((id, username, email, is_admin, created_at)) = row else {
                return Ok(None);
            };
            let mut stmt = conn.prepare(
                "SELECT name FROM seeds WHERE owner_user_id = ?1 ORDER BY name ASC",
            )?;
            let seeds: Vec<String> = stmt
                .query_map(params![id], |r| r.get(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let active_tokens: i64 = conn.query_row(
                "SELECT COUNT(*) FROM api_tokens WHERE user_id = ?1 AND revoked_at IS NULL",
                params![id],
                |r| r.get(0),
            )?;
            Ok(Some(UserProfile {
                id,
                username,
                email,
                is_admin: is_admin != 0,
                created_at,
                seeds,
                active_tokens: active_tokens as u64,
            }))
        })
    }

    pub fn list_api_tokens(&self, user_id: i64) -> Result<Vec<ApiTokenInfo>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, token_prefix, scope, created_at, last_used_at, revoked_at
                 FROM api_tokens
                 WHERE user_id = ?1
                 ORDER BY id DESC",
            )?;
            let rows = stmt
                .query_map(params![user_id], |r| {
                    Ok(ApiTokenInfo {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        token_prefix: r.get(2)?,
                        scope: r.get(3)?,
                        created_at: r.get(4)?,
                        last_used_at: r.get(5)?,
                        revoked_at: r.get(6)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn create_api_token(
        &self,
        user_id: i64,
        name: &str,
        scope: &str,
    ) -> Result<CreatedApiToken> {
        let name = name.trim();
        if name.is_empty() || name.len() > 64 {
            bail!("token name must be 1..64 characters");
        }
        let raw_token = format!("mrc_{}", random_hex(24));
        let token_prefix = raw_token.chars().take(12).collect::<String>();
        let token_hash = sha256_hex(raw_token.as_bytes());
        let now = now_rfc3339();

        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO api_tokens (user_id, name, token_prefix, token_hash, scope, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![user_id, name, token_prefix, token_hash, scope, now],
            )?;
            let id = conn.last_insert_rowid();
            Ok(CreatedApiToken {
                id,
                name: name.to_string(),
                token: raw_token,
                token_prefix,
                scope: scope.to_string(),
                created_at: now,
            })
        })
    }

    pub fn revoke_api_token(&self, user_id: i64, token_id: i64) -> Result<bool> {
        let now = now_rfc3339();
        self.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE api_tokens SET revoked_at = ?1
                 WHERE id = ?2 AND user_id = ?3 AND revoked_at IS NULL",
                params![now, token_id, user_id],
            )?;
            Ok(changed > 0)
        })
    }

    // ---------- Seeds & Versions ----------

    pub fn update_version_verification(
        &self,
        seed_name: &str,
        version: &str,
        verification: &Verification,
    ) -> Result<()> {
        let json = serde_json::to_string(verification)?;
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE seed_versions SET verification_json = ?1
                 WHERE seed_name = ?2 AND version = ?3",
                params![json, seed_name, version],
            )?;
            Ok(())
        })
    }

    pub fn list_all_seeds(&self) -> Result<Vec<Seed>> {
        self.with_conn(|conn| {
            let mut seed_stmt = conn.prepare(
                "SELECT s.name, s.kind, s.description, s.license, s.repository,
                        s.keywords_json, s.downloads, s.readme, s.updated_at,
                        COALESCE(u.username, 'maraca-official')
                 FROM seeds s
                 LEFT JOIN users u ON u.id = s.owner_user_id
                 ORDER BY s.name ASC",
            )?;
            let mut seeds: Vec<Seed> = seed_stmt
                .query_map([], |r| {
                    let kw_json: String = r.get(5)?;
                    let keywords: Vec<String> =
                        serde_json::from_str(&kw_json).unwrap_or_default();
                    Ok(Seed {
                        name: r.get(0)?,
                        kind: r.get(1)?,
                        description: r.get(2)?,
                        license: r.get(3)?,
                        repository: r.get(4)?,
                        keywords,
                        downloads: r.get::<_, i64>(6)? as u64,
                        readme: r.get(7)?,
                        reverse_dependencies: vec![],
                        versions: vec![],
                        updated_at: r.get(8)?,
                        owner: r.get(9)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;

            let mut ver_stmt = conn.prepare(
                "SELECT seed_name, version, edition, tarball_sha256, size_bytes,
                        downloads, published_at, dependencies_json, verification_json
                 FROM seed_versions
                 ORDER BY seed_name ASC, version ASC",
            )?;
            let mut versions_by_seed: std::collections::HashMap<String, Vec<SeedVersion>> =
                std::collections::HashMap::new();
            let ver_rows = ver_stmt.query_map([], |r| {
                let seed_name: String = r.get(0)?;
                let deps_json: String = r.get(7)?;
                let ver_json: String = r.get(8)?;
                let dependencies: Vec<Dependency> =
                    serde_json::from_str(&deps_json).unwrap_or_default();
                let verification: Verification =
                    serde_json::from_str(&ver_json).unwrap_or_default();
                Ok((
                    seed_name,
                    SeedVersion {
                        version: r.get(1)?,
                        edition: r.get(2)?,
                        tarball_sha256: r.get(3)?,
                        size_bytes: r.get::<_, i64>(4)? as u64,
                        downloads: r.get::<_, i64>(5)? as u64,
                        published_at: r.get(6)?,
                        dependencies,
                        verification,
                    },
                ))
            })?;
            for row in ver_rows {
                let (seed_name, sv) = row?;
                versions_by_seed.entry(seed_name).or_default().push(sv);
            }
            for s in &mut seeds {
                if let Some(mut vs) = versions_by_seed.remove(&s.name) {
                    vs.sort_by(|a, b| compare_semver_versions(&a.version, &b.version));
                    s.versions = vs;
                }
            }
            Ok(seeds)
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn publish_seed_version(
        &self,
        name: &str,
        kind: &str,
        description: &str,
        license: &str,
        repository: &str,
        keywords: &[String],
        readme: &str,
        version: &SeedVersion,
        publisher: Option<&AuthIdentity>,
    ) -> Result<std::result::Result<(), PublishOwnerError>> {
        let now = version.published_at.clone();
        self.with_conn(|conn| {
            let tx = conn.transaction()?;

            // Check ownership if seed already exists.
            let existing_owner: Option<(Option<i64>, Option<String>)> = tx
                .query_row(
                    "SELECT s.owner_user_id, u.username
                     FROM seeds s
                     LEFT JOIN users u ON u.id = s.owner_user_id
                     WHERE s.name = ?1",
                    params![name],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;

            if let Some(auth) = publisher {
                if let Some(allowed) = auth.is_oidc_allowed_for(name) {
                    if !allowed {
                        return Ok(Err(PublishOwnerError::OwnedByOther(format!(
                            "OIDC token for {} is not a trusted publisher for `{name}`",
                            auth.username()
                        ))));
                    }
                }
            }

            if let Some((owner_id, owner_name)) = existing_owner {
                if let Some(auth) = publisher {
                    if !auth.is_admin() && auth.is_oidc_allowed_for(name).is_none() {
                        match owner_id {
                            Some(oid) if Some(oid) == auth.user_id() => {}
                            Some(_) => {
                                return Ok(Err(PublishOwnerError::OwnedByOther(
                                    owner_name.unwrap_or_else(|| "another user".to_string()),
                                )));
                            }
                            None => {
                                return Ok(Err(PublishOwnerError::AdminOnlySeed));
                            }
                        }
                    }
                }
                tx.execute(
                    "UPDATE seeds
                     SET kind = ?2, description = ?3, license = ?4, repository = ?5,
                         keywords_json = ?6, readme = ?7, updated_at = ?8
                     WHERE name = ?1",
                    params![
                        name,
                        kind,
                        description,
                        license,
                        repository,
                        serde_json::to_string(keywords)?,
                        readme,
                        now,
                    ],
                )?;
            } else {
                let owner_uid = match publisher.and_then(|p| p.user_id()) {
                    Some(uid) => Some(uid),
                    None if publisher.and_then(|p| p.is_oidc_allowed_for(name)).is_some() => tx
                        .query_row(
                            "SELECT created_by_user_id FROM trusted_publishers
                             WHERE seed_name = ?1 AND created_by_user_id IS NOT NULL
                             ORDER BY id ASC LIMIT 1",
                            params![name],
                            |r| r.get::<_, Option<i64>>(0),
                        )
                        .optional()?
                        .flatten(),
                    None => None,
                };
                tx.execute(
                    "INSERT INTO seeds
                     (name, kind, description, license, repository, keywords_json, downloads, readme, owner_user_id, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8, ?9)",
                    params![
                        name,
                        kind,
                        description,
                        license,
                        repository,
                        serde_json::to_string(keywords)?,
                        readme,
                        owner_uid,
                        now,
                    ],
                )?;
            }

            let prev_downloads: i64 = tx
                .query_row(
                    "SELECT downloads FROM seed_versions WHERE seed_name = ?1 AND version = ?2",
                    params![name, version.version],
                    |r| r.get(0),
                )
                .optional()?
                .unwrap_or(0);

            let pub_uid = publisher.and_then(|p| p.user_id());
            tx.execute(
                "INSERT INTO seed_versions
                 (seed_name, version, edition, tarball_sha256, size_bytes, downloads, published_at, dependencies_json, verification_json, published_by_user_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(seed_name, version) DO UPDATE SET
                   edition = excluded.edition,
                   tarball_sha256 = excluded.tarball_sha256,
                   size_bytes = excluded.size_bytes,
                   published_at = excluded.published_at,
                   dependencies_json = excluded.dependencies_json,
                   verification_json = excluded.verification_json,
                   published_by_user_id = excluded.published_by_user_id",
                params![
                    name,
                    version.version,
                    version.edition,
                    version.tarball_sha256,
                    version.size_bytes as i64,
                    prev_downloads,
                    version.published_at,
                    serde_json::to_string(&version.dependencies)?,
                    serde_json::to_string(&version.verification)?,
                    pub_uid,
                ],
            )?;

            let actor = publisher.map(|p| p.username()).unwrap_or("registry");
            if !repository.trim().is_empty() {
                tx.execute(
                    "INSERT INTO seed_repo_locks (name, repository, locked_at)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(name) DO NOTHING",
                    params![name, repository.trim(), now],
                )?;
            }
            let payload_json = serde_json::json!({
                "proved": version.verification.proved,
                "proof_tier": version.verification.proof_tier,
                "proof_tier_label": version.verification.proof_tier_label,
                "axioms": version.verification.axioms,
                "proof_holes": version.verification.proof_holes,
                "tests_passed": version.verification.tests_passed,
                "compiler_sha256": version.verification.compiler_sha256,
                "unsafe_blocks": version.verification.unsafe_blocks,
                "extern_fns": version.verification.extern_fns,
                "unconfined_fns": version.verification.unconfined_fns,
                "core_kernel_verified": version.verification.core_kernel_verified,
                "mutation_tested": version.verification.mutation_tested,
                "mutation_killed": version.verification.mutation_killed,
                "mutation_survived": version.verification.mutation_survived,
            })
            .to_string();
            Self::append_tlog_tx(
                &tx,
                &version.published_at,
                "publish",
                name,
                &version.version,
                &version.tarball_sha256,
                actor,
                &payload_json,
            )?;

            tx.commit()?;
            Ok(Ok(()))
        })
    }

    pub fn get_seed_repository(&self, name: &str) -> Result<Option<String>> {
        self.with_conn(|conn| {
            let live: Option<String> = conn
                .query_row(
                    "SELECT repository FROM seeds WHERE name = ?1",
                    params![name],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(repo) = live {
                if !repo.trim().is_empty() {
                    return Ok(Some(repo));
                }
            }
            conn.query_row(
                "SELECT repository FROM seed_repo_locks WHERE name = ?1",
                params![name],
                |r| r.get(0),
            )
            .optional()
            .map_err(Into::into)
        })
    }

    pub fn get_seed_tarball_sha(&self, name: &str, version: &str) -> Result<Option<String>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT tarball_sha256 FROM seed_versions WHERE seed_name = ?1 AND version = ?2",
                params![name, version],
                |r| r.get(0),
            )
            .optional()
            .map_err(Into::into)
        })
    }

    pub fn record_internal_seed_download(
        &self,
        name: &str,
        version: &str,
    ) -> Result<Option<String>> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let sha: Option<String> = tx
                .query_row(
                    "SELECT tarball_sha256 FROM seed_versions WHERE seed_name = ?1 AND version = ?2",
                    params![name, version],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(sha) = sha else {
                return Ok(None);
            };
            tx.execute(
                "INSERT INTO meta (key, value) VALUES ('internal_seed_downloads', '1') \
                 ON CONFLICT(key) DO UPDATE SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT)",
                [],
            )?;
            tx.commit()?;
            Ok(Some(sha))
        })
    }

    pub fn bump_seed_download(&self, name: &str, version: &str) -> Result<Option<String>> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let sha: Option<String> = tx
                .query_row(
                    "SELECT tarball_sha256 FROM seed_versions WHERE seed_name = ?1 AND version = ?2",
                    params![name, version],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(sha) = sha else {
                return Ok(None);
            };
            tx.execute(
                "UPDATE seed_versions SET downloads = downloads + 1 WHERE seed_name = ?1 AND version = ?2",
                params![name, version],
            )?;
            tx.execute(
                "UPDATE seeds SET downloads = downloads + 1 WHERE name = ?1",
                params![name],
            )?;
            tx.execute(
                "UPDATE meta SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT) WHERE key = 'total_downloads'",
                [],
            )?;
            tx.commit()?;
            Ok(Some(sha))
        })
    }

    /// Delete an entire seed (or a single version if `version` is `Some`).
    /// Enforces ownership: only the seed's owner or an admin may delete it.
    /// Returns the list of deleted version strings so callers can clean up blobs.
    pub fn delete_seed_or_version(
        &self,
        name: &str,
        version: Option<&str>,
        auth: &AuthIdentity,
    ) -> Result<std::result::Result<Option<Vec<String>>, PublishOwnerError>> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let existing: Option<(Option<i64>, Option<String>, String)> = tx
                .query_row(
                    "SELECT s.owner_user_id, u.username, s.repository
                     FROM seeds s
                     LEFT JOIN users u ON u.id = s.owner_user_id
                     WHERE s.name = ?1",
                    params![name],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let Some((owner_id, owner_name, existing_repo)) = existing else {
                return Ok(Ok(None));
            };
            if !auth.is_admin() {
                match owner_id {
                    Some(oid) if Some(oid) == auth.user_id() => {}
                    Some(_) => {
                        return Ok(Err(PublishOwnerError::OwnedByOther(
                            owner_name.unwrap_or_else(|| "another user".to_string()),
                        )));
                    }
                    None => return Ok(Err(PublishOwnerError::AdminOnlySeed)),
                }
            }

            if !existing_repo.trim().is_empty() {
                tx.execute(
                    "INSERT INTO seed_repo_locks (name, repository, locked_at)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(name) DO NOTHING",
                    params![name, existing_repo.trim(), now_rfc3339()],
                )?;
            }

            let deleted_versions: Vec<String> = match version {
                Some(ver) => {
                    let exists: Option<String> = tx
                        .query_row(
                            "SELECT version FROM seed_versions WHERE seed_name = ?1 AND version = ?2",
                            params![name, ver],
                            |r| r.get(0),
                        )
                        .optional()?;
                    if exists.is_none() {
                        return Ok(Ok(None));
                    }
                    tx.execute(
                        "DELETE FROM seed_versions WHERE seed_name = ?1 AND version = ?2",
                        params![name, ver],
                    )?;
                    let remaining: i64 = tx.query_row(
                        "SELECT COUNT(*) FROM seed_versions WHERE seed_name = ?1",
                        params![name],
                        |r| r.get(0),
                    )?;
                    if remaining == 0 {
                        tx.execute("DELETE FROM seeds WHERE name = ?1", params![name])?;
                    }
                    vec![ver.to_string()]
                }
                None => {
                    let mut stmt = tx.prepare(
                        "SELECT version FROM seed_versions WHERE seed_name = ?1",
                    )?;
                    let vers: Vec<String> = stmt
                        .query_map(params![name], |r| r.get(0))?
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    drop(stmt);
                    tx.execute("DELETE FROM seeds WHERE name = ?1", params![name])?;
                    vers
                }
            };

            let yank_payload = if existing_repo.trim().is_empty() {
                "{}".to_string()
            } else {
                serde_json::json!({ "repository": existing_repo.trim() }).to_string()
            };
            for v in &deleted_versions {
                Self::append_tlog_tx(
                    &tx,
                    &now_rfc3339(),
                    "yank",
                    name,
                    v,
                    "",
                    auth.username(),
                    &yank_payload,
                )?;
            }

            tx.commit()?;
            Ok(Ok(Some(deleted_versions)))
        })
    }

    // ---------- Toolchains & Stats ----------

    pub fn list_toolchains(&self) -> Result<Vec<ToolchainRelease>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT version, target, rattle_sha256, antt_sha256, archive_sha256,
                        size_bytes, downloads, published_at, download_url, external_url
                 FROM toolchains
                 ORDER BY version DESC, target ASC",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(ToolchainRelease {
                        version: r.get(0)?,
                        target: r.get(1)?,
                        rattle_sha256: r.get(2)?,
                        antt_sha256: r.get(3)?,
                        archive_sha256: r.get(4)?,
                        size_bytes: r.get::<_, i64>(5)? as u64,
                        downloads: r.get::<_, i64>(6)? as u64,
                        published_at: r.get(7)?,
                        download_url: r.get(8)?,
                        external_url: r.get(9)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn upsert_toolchain(&self, tc: &ToolchainRelease) -> Result<()> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "INSERT INTO toolchains
                 (version, target, rattle_sha256, antt_sha256, archive_sha256, size_bytes, downloads, published_at, download_url, external_url)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8, ?9)
                 ON CONFLICT(version, target) DO UPDATE SET
                   rattle_sha256 = excluded.rattle_sha256,
                   antt_sha256 = excluded.antt_sha256,
                   archive_sha256 = excluded.archive_sha256,
                   size_bytes = excluded.size_bytes,
                   published_at = excluded.published_at,
                   download_url = excluded.download_url,
                   external_url = excluded.external_url",
                params![
                    tc.version,
                    tc.target,
                    tc.rattle_sha256,
                    tc.antt_sha256,
                    tc.archive_sha256,
                    tc.size_bytes as i64,
                    tc.published_at,
                    tc.download_url,
                    tc.external_url,
                ],
            )?;
            let payload = serde_json::json!({
                "rattle_sha256": tc.rattle_sha256,
                "antt_sha256": tc.antt_sha256,
                "size_bytes": tc.size_bytes,
            })
            .to_string();
            Self::append_tlog_tx(
                &tx,
                &tc.published_at,
                "toolchain",
                &tc.target,
                &tc.version,
                &tc.archive_sha256,
                "admin",
                &payload,
            )?;
            tx.commit()?;
            Ok(())
        })
    }

    pub fn get_toolchain_download_info(
        &self,
        version: &str,
        target: &str,
    ) -> Result<Option<(String, String, String)>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT archive_sha256, rattle_sha256, external_url FROM toolchains WHERE version = ?1 AND target = ?2",
                params![version, target],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(Into::into)
        })
    }

    pub fn record_internal_toolchain_download(
        &self,
        version: &str,
        target: &str,
    ) -> Result<Option<(String, String, String)>> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, String, String)> = tx
                .query_row(
                    "SELECT archive_sha256, rattle_sha256, external_url FROM toolchains WHERE version = ?1 AND target = ?2",
                    params![version, target],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let Some((a, r, ext)) = row else {
                return Ok(None);
            };
            tx.execute(
                "INSERT INTO meta (key, value) VALUES ('internal_toolchain_downloads', '1') \
                 ON CONFLICT(key) DO UPDATE SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT)",
                [],
            )?;
            tx.commit()?;
            Ok(Some((a, r, ext)))
        })
    }

    pub fn bump_toolchain_download(
        &self,
        version: &str,
        target: &str,
    ) -> Result<Option<(String, String, String)>> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, String, String)> = tx
                .query_row(
                    "SELECT archive_sha256, rattle_sha256, external_url FROM toolchains WHERE version = ?1 AND target = ?2",
                    params![version, target],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let Some((a, r, ext)) = row else {
                return Ok(None);
            };
            tx.execute(
                "UPDATE toolchains SET downloads = downloads + 1 WHERE version = ?1 AND target = ?2",
                params![version, target],
            )?;
            tx.execute(
                "UPDATE meta SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT) WHERE key = 'total_downloads'",
                [],
            )?;
            tx.commit()?;
            Ok(Some((a, r, ext)))
        })
    }

    pub fn total_downloads(&self) -> Result<u64> {
        self.with_conn(|conn| {
            let val: Option<String> = conn
                .query_row(
                    "SELECT value FROM meta WHERE key = 'total_downloads'",
                    [],
                    |r| r.get(0),
                )
                .optional()?;
            Ok(val.and_then(|s| s.parse::<u64>().ok()).unwrap_or(0))
        })
    }

    /// One-shot live headline counters: `COUNT(*) FROM seeds`,
    /// `COUNT(*) FROM seed_versions`, `COUNT(*) FROM benchmarks`, and
    /// `meta.total_downloads`. Powers the /gold and /llms.txt surfaces so their
    /// header stats always match the live DB (and therefore the homepage).
    pub fn live_gold_counts(&self) -> Result<(u64, u64, u64, u64)> {
        self.with_conn(|conn| {
            let seeds: i64 = conn.query_row("SELECT COUNT(*) FROM seeds", [], |r| r.get(0))?;
            let versions: i64 =
                conn.query_row("SELECT COUNT(*) FROM seed_versions", [], |r| r.get(0))?;
            let benchmarks: i64 =
                conn.query_row("SELECT COUNT(*) FROM benchmarks", [], |r| r.get(0))?;
            let downloads: Option<String> = conn
                .query_row(
                    "SELECT value FROM meta WHERE key = 'total_downloads'",
                    [],
                    |r| r.get(0),
                )
                .optional()?;
            let total_downloads = downloads
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            Ok((
                seeds as u64,
                versions as u64,
                benchmarks as u64,
                total_downloads,
            ))
        })
    }

    pub fn user_count(&self) -> Result<u64> {
        self.with_conn(|conn| {
            let n: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
            Ok(n as u64)
        })
    }

    // ---------- Benchmarks ----------

    pub fn list_benchmarks(&self, seed_name: &str) -> Result<Vec<BenchmarkRun>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, seed_name, seed_version, submitted_by, hardware_cpu, hardware_arch,
                        hardware_cores, hardware_os, compiler_sha256, notes, entries_json, created_at
                 FROM benchmarks
                 WHERE seed_name = ?1
                 ORDER BY id DESC
                 LIMIT 50",
            )?;
            let rows = stmt
                .query_map(params![seed_name], |r| {
                    let entries_str: String = r.get(10)?;
                    let entries: Vec<BenchmarkEntry> =
                        serde_json::from_str(&entries_str).unwrap_or_default();
                    Ok(BenchmarkRun {
                        id: r.get(0)?,
                        seed_name: r.get(1)?,
                        seed_version: r.get(2)?,
                        submitted_by: r.get(3)?,
                        hardware_cpu: r.get(4)?,
                        hardware_arch: r.get(5)?,
                        hardware_cores: r.get::<_, i64>(6)? as u32,
                        hardware_os: r.get(7)?,
                        compiler_sha256: r.get(8)?,
                        notes: r.get(9)?,
                        entries,
                        created_at: r.get(11)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn list_all_benchmarks(&self) -> Result<Vec<BenchmarkRun>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, seed_name, seed_version, submitted_by, hardware_cpu, hardware_arch,
                        hardware_cores, hardware_os, compiler_sha256, notes, entries_json, created_at
                 FROM benchmarks
                 ORDER BY id DESC",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    let entries_str: String = r.get(10)?;
                    let entries: Vec<BenchmarkEntry> =
                        serde_json::from_str(&entries_str).unwrap_or_default();
                    Ok(BenchmarkRun {
                        id: r.get(0)?,
                        seed_name: r.get(1)?,
                        seed_version: r.get(2)?,
                        submitted_by: r.get(3)?,
                        hardware_cpu: r.get(4)?,
                        hardware_arch: r.get(5)?,
                        hardware_cores: r.get::<_, i64>(6)? as u32,
                        hardware_os: r.get(7)?,
                        compiler_sha256: r.get(8)?,
                        notes: r.get(9)?,
                        entries,
                        created_at: r.get(11)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn insert_benchmark(&self, run: &BenchmarkRun) -> Result<i64> {
        let entries_json = serde_json::to_string(&run.entries)?;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO benchmarks
                 (seed_name, seed_version, submitted_by, hardware_cpu, hardware_arch,
                  hardware_cores, hardware_os, compiler_sha256, notes, entries_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    run.seed_name,
                    run.seed_version,
                    run.submitted_by,
                    run.hardware_cpu,
                    run.hardware_arch,
                    run.hardware_cores as i64,
                    run.hardware_os,
                    run.compiler_sha256,
                    run.notes,
                    entries_json,
                    run.created_at,
                ],
            )?;
            Ok(conn.last_insert_rowid())
        })
    }

    /// Idempotently seed built-in Rewrite-the-World targets into SQLite without
    /// overwriting community-submitted targets, upvotes, or claims.
    pub fn sync_world_catalog(&self, items: &[WorldTargetRecord]) -> Result<()> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            for item in items {
                let cves_json = serde_json::to_string(&item.cves)?;
                tx.execute(
                    "INSERT INTO world_targets
                     (id, name, category, tier, replaces, cves_json, why, maraca_seed, status, note,
                      submitted_by, claimed_by, claimed_at, upvotes, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
                     ON CONFLICT(id) DO UPDATE SET
                       tier = excluded.tier,
                       category = excluded.category,
                       cves_json = excluded.cves_json,
                       maraca_seed = CASE WHEN world_targets.maraca_seed = '' THEN excluded.maraca_seed ELSE world_targets.maraca_seed END,
                       status = CASE WHEN world_targets.status = 'open' AND excluded.status != 'open' THEN excluded.status
                                     WHEN world_targets.status = 'verified' AND excluded.status = 'full_spec' THEN 'full_spec'
                                     ELSE world_targets.status END",
                    params![
                        item.id,
                        item.name,
                        item.category,
                        item.tier,
                        item.replaces,
                        cves_json,
                        item.why,
                        item.maraca_seed,
                        item.status,
                        item.note,
                        item.submitted_by,
                        item.claimed_by,
                        item.claimed_at,
                        item.upvotes as i64,
                        item.created_at,
                    ],
                )?;
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub fn list_world_targets(&self) -> Result<Vec<WorldTargetRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, category, tier, replaces, cves_json, why, maraca_seed, status,
                        note, submitted_by, claimed_by, claimed_at, upvotes, created_at
                 FROM world_targets
                 ORDER BY
                   CASE tier WHEN 'moonshot' THEN 0 WHEN 'subsystem' THEN 1 WHEN 'library' THEN 2 ELSE 3 END,
                   upvotes DESC,
                   CASE status WHEN 'open' THEN 0 WHEN 'full_spec' THEN 1 ELSE 2 END,
                   id ASC",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    let cves_s: String = r.get(5)?;
                    let cves: Vec<String> = serde_json::from_str(&cves_s).unwrap_or_default();
                    Ok(WorldTargetRecord {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        category: r.get(2)?,
                        tier: r.get(3)?,
                        replaces: r.get(4)?,
                        cves,
                        why: r.get(6)?,
                        maraca_seed: r.get(7)?,
                        status: r.get(8)?,
                        note: r.get(9)?,
                        submitted_by: r.get(10)?,
                        claimed_by: r.get(11)?,
                        claimed_at: r.get(12)?,
                        upvotes: r.get::<_, i64>(13)? as u64,
                        created_at: r.get(14)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn get_world_target(&self, id: &str) -> Result<Option<WorldTargetRecord>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, name, category, tier, replaces, cves_json, why, maraca_seed, status,
                        note, submitted_by, claimed_by, claimed_at, upvotes, created_at
                 FROM world_targets WHERE id = ?1",
                params![id],
                |r| {
                    let cves_s: String = r.get(5)?;
                    let cves: Vec<String> = serde_json::from_str(&cves_s).unwrap_or_default();
                    Ok(WorldTargetRecord {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        category: r.get(2)?,
                        tier: r.get(3)?,
                        replaces: r.get(4)?,
                        cves,
                        why: r.get(6)?,
                        maraca_seed: r.get(7)?,
                        status: r.get(8)?,
                        note: r.get(9)?,
                        submitted_by: r.get(10)?,
                        claimed_by: r.get(11)?,
                        claimed_at: r.get(12)?,
                        upvotes: r.get::<_, i64>(13)? as u64,
                        created_at: r.get(14)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
        })
    }

    pub fn insert_world_target(&self, item: &WorldTargetRecord) -> Result<bool> {
        let cves_json = serde_json::to_string(&item.cves)?;
        self.with_conn(|conn| {
            let changed = conn.execute(
                "INSERT OR IGNORE INTO world_targets
                 (id, name, category, tier, replaces, cves_json, why, maraca_seed, status, note,
                  submitted_by, claimed_by, claimed_at, upvotes, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                params![
                    item.id,
                    item.name,
                    item.category,
                    item.tier,
                    item.replaces,
                    cves_json,
                    item.why,
                    item.maraca_seed,
                    item.status,
                    item.note,
                    item.submitted_by,
                    item.claimed_by,
                    item.claimed_at,
                    item.upvotes as i64,
                    item.created_at,
                ],
            )?;
            Ok(changed > 0)
        })
    }

    pub fn upvote_world_target(&self, id: &str) -> Result<Option<u64>> {
        self.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE world_targets SET upvotes = upvotes + 1 WHERE id = ?1",
                params![id],
            )?;
            if changed == 0 {
                return Ok(None);
            }
            let n: i64 = conn.query_row(
                "SELECT upvotes FROM world_targets WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )?;
            Ok(Some(n as u64))
        })
    }

    pub fn claim_world_target(
        &self,
        id: &str,
        claimed_by: &str,
        claimed_at: &str,
    ) -> Result<bool> {
        self.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE world_targets SET claimed_by = ?2, claimed_at = ?3 WHERE id = ?1",
                params![id, claimed_by, claimed_at],
            )?;
            Ok(changed > 0)
        })
    }

    pub fn complete_world_target(
        &self,
        id: &str,
        maraca_seed: &str,
        status: &str,
        note: &str,
    ) -> Result<bool> {
        self.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE world_targets
                 SET maraca_seed = ?2, status = ?3,
                     note = CASE WHEN ?4 != '' THEN ?4 ELSE note END
                 WHERE id = ?1",
                params![id, maraca_seed, status, note],
            )?;
            Ok(changed > 0)
        })
    }

    // ---------- Desk Leases (Left-to-Solve-style distributed agent coordination) ----------

    pub fn expire_stale_leases(&self, now_iso: &str) -> Result<usize> {
        self.with_conn(|conn| {
            let n = conn.execute(
                "UPDATE world_leases
                 SET status = 'expired', released_at = ?1
                 WHERE status = 'active' AND expires_at < ?1",
                params![now_iso],
            )?;
            Ok(n)
        })
    }

    pub fn list_active_leases(&self, now_iso: &str) -> Result<Vec<WorldLeaseRecord>> {
        self.expire_stale_leases(now_iso)?;
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT lease_id, target_id, agent, model, owner, claimed_at, expires_at,
                        released_at, release_reason, status
                 FROM world_leases
                 WHERE status = 'active' AND expires_at >= ?1
                 ORDER BY claimed_at DESC",
            )?;
            let rows = stmt
                .query_map(params![now_iso], |r| {
                    Ok(WorldLeaseRecord {
                        lease_id: r.get(0)?,
                        target_id: r.get(1)?,
                        agent: r.get(2)?,
                        model: r.get(3)?,
                        owner: r.get(4)?,
                        claimed_at: r.get(5)?,
                        expires_at: r.get(6)?,
                        released_at: r.get(7)?,
                        release_reason: r.get(8)?,
                        status: r.get(9)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn list_target_lease_history(
        &self,
        target_id: &str,
        limit: usize,
    ) -> Result<Vec<WorldLeaseRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT lease_id, target_id, agent, model, owner, claimed_at, expires_at,
                        released_at, release_reason, status
                 FROM world_leases
                 WHERE target_id = ?1
                 ORDER BY claimed_at DESC
                 LIMIT ?2",
            )?;
            let rows = stmt
                .query_map(params![target_id, limit as i64], |r| {
                    Ok(WorldLeaseRecord {
                        lease_id: r.get(0)?,
                        target_id: r.get(1)?,
                        agent: r.get(2)?,
                        model: r.get(3)?,
                        owner: r.get(4)?,
                        claimed_at: r.get(5)?,
                        expires_at: r.get(6)?,
                        released_at: r.get(7)?,
                        release_reason: r.get(8)?,
                        status: r.get(9)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn create_world_lease(&self, lease: &WorldLeaseRecord) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO world_leases
                 (lease_id, target_id, agent, model, owner, claimed_at, expires_at,
                  released_at, release_reason, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    lease.lease_id,
                    lease.target_id,
                    lease.agent,
                    lease.model,
                    lease.owner,
                    lease.claimed_at,
                    lease.expires_at,
                    lease.released_at,
                    lease.release_reason,
                    lease.status,
                ],
            )?;
            Ok(())
        })
    }

    pub fn heartbeat_world_lease(
        &self,
        lease_id: &str,
        now_iso: &str,
        new_expires_iso: &str,
    ) -> Result<Option<WorldLeaseRecord>> {
        self.expire_stale_leases(now_iso)?;
        self.with_conn(|conn| {
            let changed = conn.execute(
                "UPDATE world_leases
                 SET expires_at = ?2
                 WHERE lease_id = ?1 AND status = 'active'",
                params![lease_id, new_expires_iso],
            )?;
            if changed == 0 {
                return Ok(None);
            }
            conn.query_row(
                "SELECT lease_id, target_id, agent, model, owner, claimed_at, expires_at,
                        released_at, release_reason, status
                 FROM world_leases WHERE lease_id = ?1",
                params![lease_id],
                |r| {
                    Ok(WorldLeaseRecord {
                        lease_id: r.get(0)?,
                        target_id: r.get(1)?,
                        agent: r.get(2)?,
                        model: r.get(3)?,
                        owner: r.get(4)?,
                        claimed_at: r.get(5)?,
                        expires_at: r.get(6)?,
                        released_at: r.get(7)?,
                        release_reason: r.get(8)?,
                        status: r.get(9)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
        })
    }

    pub fn release_world_lease(
        &self,
        lease_id: &str,
        now_iso: &str,
        reason: &str,
    ) -> Result<Option<String>> {
        self.with_conn(|conn| {
            let target_id: Option<String> = conn
                .query_row(
                    "SELECT target_id FROM world_leases WHERE lease_id = ?1 AND status = 'active'",
                    params![lease_id],
                    |r| r.get(0),
                )
                .optional()?;
            if target_id.is_none() {
                return Ok(None);
            }
            conn.execute(
                "UPDATE world_leases
                 SET status = 'released', released_at = ?2, release_reason = ?3
                 WHERE lease_id = ?1",
                params![lease_id, now_iso, reason],
            )?;
            Ok(target_id)
        })
    }

    pub fn complete_world_leases_for_target(&self, target_id: &str, now_iso: &str) -> Result<usize> {
        self.with_conn(|conn| {
            let n = conn.execute(
                "UPDATE world_leases
                 SET status = 'completed', released_at = ?2
                 WHERE target_id = ?1 AND status = 'active'",
                params![target_id, now_iso],
            )?;
            Ok(n)
        })
    }

    pub fn list_recent_lease_activity(&self, limit: usize) -> Result<Vec<WorldLeaseRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT lease_id, target_id, agent, model, owner, claimed_at, expires_at,
                        released_at, release_reason, status
                 FROM world_leases
                 WHERE status IN ('completed', 'released')
                 ORDER BY released_at DESC, claimed_at DESC
                 LIMIT ?1",
            )?;
            let rows = stmt
                .query_map(params![limit as i64], |r| {
                    Ok(WorldLeaseRecord {
                        lease_id: r.get(0)?,
                        target_id: r.get(1)?,
                        agent: r.get(2)?,
                        model: r.get(3)?,
                        owner: r.get(4)?,
                        claimed_at: r.get(5)?,
                        expires_at: r.get(6)?,
                        released_at: r.get(7)?,
                        release_reason: r.get(8)?,
                        status: r.get(9)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    // ---------- Signed Append-Only Transparency Log ----------

    fn append_tlog_tx(
        tx: &rusqlite::Transaction<'_>,
        ts: &str,
        kind: &str,
        subject: &str,
        version: &str,
        sha256: &str,
        actor: &str,
        payload_json: &str,
    ) -> Result<i64> {
        let next_seq: i64 = tx.query_row(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM transparency_log",
            [],
            |r| r.get(0),
        )?;
        let bytes = tlog::canonical_entry_bytes(
            next_seq,
            ts,
            kind,
            subject,
            version,
            sha256,
            actor,
            payload_json,
        );
        let leaf_hash = hex::encode(tlog::hash_leaf(&bytes));
        tx.execute(
            "INSERT INTO transparency_log (seq, ts, kind, subject, version, sha256, actor, payload_json, leaf_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![next_seq, ts, kind, subject, version, sha256, actor, payload_json, leaf_hash],
        )?;
        Ok(next_seq)
    }

    fn backfill_transparency_log_if_empty(conn: &mut Connection) -> Result<()> {
        let existing: i64 =
            conn.query_row("SELECT COUNT(*) FROM transparency_log", [], |r| r.get(0))?;
        if existing > 0 {
            return Ok(());
        }
        let seed_rows: Vec<(String, String, String, String, String, String)> = {
            let mut stmt = conn.prepare(
                "SELECT sv.seed_name, sv.version, sv.tarball_sha256, sv.published_at,
                        COALESCE(u.username, 'registry'), sv.verification_json
                 FROM seed_versions sv
                 LEFT JOIN users u ON u.id = sv.published_by_user_id
                 ORDER BY sv.published_at ASC, sv.id ASC",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        let tc_rows: Vec<(String, String, String, String, String, String, i64)> = {
            let mut stmt = conn.prepare(
                "SELECT target, version, archive_sha256, published_at, rattle_sha256, antt_sha256, size_bytes
                 FROM toolchains
                 ORDER BY published_at ASC, version ASC, target ASC",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                    ))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        if seed_rows.is_empty() && tc_rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        for (name, ver, sha, ts, actor, vj) in seed_rows {
            let v: Verification = serde_json::from_str(&vj).unwrap_or_default();
            let payload = serde_json::json!({
                "proved": v.proved,
                "axioms": v.axioms,
                "proof_holes": v.proof_holes,
                "tests_passed": v.tests_passed,
                "compiler_sha256": v.compiler_sha256,
            })
            .to_string();
            Self::append_tlog_tx(&tx, &ts, "publish", &name, &ver, &sha, &actor, &payload)?;
        }
        for (target, ver, sha, ts, rsha, asha, size) in tc_rows {
            let payload = serde_json::json!({
                "rattle_sha256": rsha,
                "antt_sha256": asha,
                "size_bytes": size,
            })
            .to_string();
            Self::append_tlog_tx(&tx, &ts, "toolchain", &target, &ver, &sha, "admin", &payload)?;
        }
        tx.commit()?;
        Ok(())
    }

    fn all_leaf_hashes(conn: &Connection) -> Result<Vec<[u8; 32]>> {
        let mut stmt =
            conn.prepare("SELECT leaf_hash FROM transparency_log ORDER BY seq ASC")?;
        let hexes: Vec<String> = stmt
            .query_map([], |r| r.get(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut leaves = Vec::with_capacity(hexes.len());
        for h in hexes {
            let raw = hex::decode(&h).context("invalid leaf_hash hex in transparency_log")?;
            if raw.len() != 32 {
                bail!("corrupt leaf_hash length in transparency_log");
            }
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&raw);
            leaves.push(arr);
        }
        Ok(leaves)
    }

    pub fn signed_log_checkpoint(&self) -> Result<SignedCheckpoint> {
        let key = tlog::load_or_create_signing_key(&self.data_dir)?;
        let (tree_size, root_hex) = self.with_conn(|conn| {
            let leaves = Self::all_leaf_hashes(conn)?;
            let root = hex::encode(tlog::merkle_root(&leaves));
            Ok((leaves.len(), root))
        })?;
        Ok(tlog::sign_checkpoint(&key, tree_size, &root_hex))
    }

    pub fn list_log_entries(&self, limit: usize, offset: usize, asc: bool) -> Result<(usize, Vec<LogEntry>)> {
        self.with_conn(|conn| {
            let total: i64 =
                conn.query_row("SELECT COUNT(*) FROM transparency_log", [], |r| r.get(0))?;
            let order = if asc { "ASC" } else { "DESC" };
            let sql = format!(
                "SELECT seq, ts, kind, subject, version, sha256, actor, payload_json, leaf_hash
                 FROM transparency_log
                 ORDER BY seq {order}
                 LIMIT ?1 OFFSET ?2"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt
                .query_map(params![limit as i64, offset as i64], |r| {
                    Ok(LogEntry {
                        seq: r.get(0)?,
                        ts: r.get(1)?,
                        kind: r.get(2)?,
                        subject: r.get(3)?,
                        version: r.get(4)?,
                        sha256: r.get(5)?,
                        actor: r.get(6)?,
                        payload_json: r.get(7)?,
                        leaf_hash: r.get(8)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok((total as usize, rows))
        })
    }

    pub fn get_log_entry_with_proof(
        &self,
        seq: i64,
    ) -> Result<Option<(LogEntry, InclusionProof, SignedCheckpoint)>> {
        let key = tlog::load_or_create_signing_key(&self.data_dir)?;
        self.with_conn(|conn| {
            let entry: Option<LogEntry> = conn
                .query_row(
                    "SELECT seq, ts, kind, subject, version, sha256, actor, payload_json, leaf_hash
                     FROM transparency_log WHERE seq = ?1",
                    params![seq],
                    |r| {
                        Ok(LogEntry {
                            seq: r.get(0)?,
                            ts: r.get(1)?,
                            kind: r.get(2)?,
                            subject: r.get(3)?,
                            version: r.get(4)?,
                            sha256: r.get(5)?,
                            actor: r.get(6)?,
                            payload_json: r.get(7)?,
                            leaf_hash: r.get(8)?,
                        })
                    },
                )
                .optional()?;
            let Some(entry) = entry else {
                return Ok(None);
            };
            let leaves = Self::all_leaf_hashes(conn)?;
            let leaf_idx = (entry.seq - 1) as usize;
            let proof = tlog::inclusion_proof(&leaves, leaf_idx)?;
            let cp = tlog::sign_checkpoint(&key, leaves.len(), &proof.root_hash);
            Ok(Some((entry, proof, cp)))
        })
    }

    pub fn get_seed_log_proof(
        &self,
        seed_name: &str,
        version: &str,
    ) -> Result<Option<(LogEntry, InclusionProof, SignedCheckpoint)>> {
        let seq_opt: Option<i64> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT seq FROM transparency_log
                 WHERE kind = 'publish' AND subject = ?1 AND version = ?2
                 ORDER BY seq DESC LIMIT 1",
                params![seed_name, version],
                |r| r.get(0),
            )
            .optional()
            .map_err(Into::into)
        })?;
        match seq_opt {
            Some(seq) => self.get_log_entry_with_proof(seq),
            None => Ok(None),
        }
    }

    // ---------- Trusted Publishers (GitHub Actions OIDC) ----------

    pub fn list_trusted_publishers(&self, seed_name: &str) -> Result<Vec<TrustedPublisher>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, seed_name, provider, repository, workflow, environment, created_at
                 FROM trusted_publishers
                 WHERE seed_name = ?1
                 ORDER BY id ASC",
            )?;
            let rows = stmt
                .query_map(params![seed_name], |r| {
                    Ok(TrustedPublisher {
                        id: r.get(0)?,
                        seed_name: r.get(1)?,
                        provider: r.get(2)?,
                        repository: r.get(3)?,
                        workflow: r.get(4)?,
                        environment: r.get(5)?,
                        created_at: r.get(6)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    pub fn add_trusted_publisher(
        &self,
        seed_name: &str,
        provider: &str,
        repository: &str,
        workflow: &str,
        environment: &str,
        auth: &AuthIdentity,
    ) -> Result<std::result::Result<TrustedPublisher, PublishOwnerError>> {
        let repo = repository.trim();
        let wf = workflow.trim();
        let env = environment.trim();
        if !repo.contains('/') || repo.len() > 160 {
            bail!("repository must be in `owner/repo` format");
        }
        let now = now_rfc3339();
        self.with_conn(|conn| {
            // Check ownership if the seed already exists.
            let existing: Option<(Option<i64>, Option<String>)> = conn
                .query_row(
                    "SELECT s.owner_user_id, u.username
                     FROM seeds s
                     LEFT JOIN users u ON u.id = s.owner_user_id
                     WHERE s.name = ?1",
                    params![seed_name],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            if let Some((owner_id, owner_name)) = existing {
                if !auth.is_admin() {
                    match owner_id {
                        Some(oid) if Some(oid) == auth.user_id() => {}
                        Some(_) => {
                            return Ok(Err(PublishOwnerError::OwnedByOther(
                                owner_name.unwrap_or_else(|| "another user".to_string()),
                            )));
                        }
                        None => return Ok(Err(PublishOwnerError::AdminOnlySeed)),
                    }
                }
            }
            conn.execute(
                "INSERT OR IGNORE INTO trusted_publishers
                 (seed_name, provider, repository, workflow, environment, created_by_user_id, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![seed_name, provider, repo, wf, env, auth.user_id(), now],
            )?;
            let row = conn.query_row(
                "SELECT id, seed_name, provider, repository, workflow, environment, created_at
                 FROM trusted_publishers
                 WHERE seed_name = ?1 AND provider = ?2 AND repository = ?3 AND workflow = ?4 AND environment = ?5",
                params![seed_name, provider, repo, wf, env],
                |r| {
                    Ok(TrustedPublisher {
                        id: r.get(0)?,
                        seed_name: r.get(1)?,
                        provider: r.get(2)?,
                        repository: r.get(3)?,
                        workflow: r.get(4)?,
                        environment: r.get(5)?,
                        created_at: r.get(6)?,
                    })
                },
            )?;
            Ok(Ok(row))
        })
    }

    pub fn delete_trusted_publisher(
        &self,
        seed_name: &str,
        id: i64,
        auth: &AuthIdentity,
    ) -> Result<std::result::Result<bool, PublishOwnerError>> {
        self.with_conn(|conn| {
            let existing: Option<(Option<i64>, Option<String>)> = conn
                .query_row(
                    "SELECT s.owner_user_id, u.username
                     FROM seeds s
                     LEFT JOIN users u ON u.id = s.owner_user_id
                     WHERE s.name = ?1",
                    params![seed_name],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let rule_creator: Option<i64> = conn
                .query_row(
                    "SELECT created_by_user_id FROM trusted_publishers WHERE id = ?1 AND seed_name = ?2",
                    params![id, seed_name],
                    |r| r.get::<_, Option<i64>>(0),
                )
                .optional()?
                .flatten();
            if let Some((owner_id, owner_name)) = existing {
                if !auth.is_admin() && !(rule_creator.is_some() && rule_creator == auth.user_id()) {
                    match owner_id {
                        Some(oid) if Some(oid) == auth.user_id() => {}
                        Some(_) => {
                            return Ok(Err(PublishOwnerError::OwnedByOther(
                                owner_name.unwrap_or_else(|| "another user".to_string()),
                            )));
                        }
                        None => return Ok(Err(PublishOwnerError::AdminOnlySeed)),
                    }
                }
            }
            let n = conn.execute(
                "DELETE FROM trusted_publishers WHERE id = ?1 AND seed_name = ?2",
                params![id, seed_name],
            )?;
            Ok(Ok(n > 0))
        })
    }

    pub fn find_trusted_publishers_by_repo(&self, repository: &str) -> Result<Vec<TrustedPublisher>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, seed_name, provider, repository, workflow, environment, created_at
                 FROM trusted_publishers
                 WHERE LOWER(repository) = LOWER(?1)
                 ORDER BY id ASC",
            )?;
            let rows = stmt
                .query_map(params![repository.trim()], |r| {
                    Ok(TrustedPublisher {
                        id: r.get(0)?,
                        seed_name: r.get(1)?,
                        provider: r.get(2)?,
                        repository: r.get(3)?,
                        workflow: r.get(4)?,
                        environment: r.get(5)?,
                        created_at: r.get(6)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        })
    }

    /// Cryptographically auto-claim unowned mirrored seeds whose `repository` URL matches
    /// an OIDC-verified GitHub `owner/repo` slug. Seeds already owned by a registered user
    /// (`owner_user_id IS NOT NULL`) are never touched.
    pub fn auto_claim_mirrored_seeds_by_repo(
        &self,
        repository: &str,
        seed_filter: Option<&str>,
    ) -> Result<Vec<String>> {
        let slug = repository.trim().trim_matches('/').to_ascii_lowercase();
        if !slug.contains('/') {
            return Ok(vec![]);
        }
        let now = now_rfc3339();
        self.with_conn(|conn| {
            let candidates: Vec<(String, String)> = {
                let mut stmt = conn.prepare(
                    "SELECT name, repository FROM seeds
                     WHERE owner_user_id IS NULL AND repository != ''",
                )?;
                let rows = stmt
                    .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                rows
            };

            let mut matched = Vec::new();
            for (name, repo_url) in candidates {
                if let Some(f) = seed_filter {
                    if !f.is_empty() && f != name {
                        continue;
                    }
                }
                let norm = repo_url
                    .trim()
                    .trim_end_matches('/')
                    .trim_end_matches(".git")
                    .to_ascii_lowercase();
                let expected_https = format!("https://github.com/{slug}");
                let expected_http = format!("http://github.com/{slug}");
                if norm == expected_https || norm == expected_http {
                    matched.push(name);
                }
            }
            if matched.is_empty() {
                return Ok(vec![]);
            }

            let tx = conn.transaction()?;
            let mut claimed = Vec::new();
            for seed_name in matched {
                let inserted = tx.execute(
                    "INSERT OR IGNORE INTO trusted_publishers
                     (seed_name, provider, repository, workflow, environment, created_by_user_id, created_at)
                     VALUES (?1, 'github', ?2, '', '', NULL, ?3)",
                    params![seed_name, repository.trim(), now],
                )?;
                if inserted > 0 {
                    let payload = serde_json::json!({
                        "provider": "github",
                        "repository": repository.trim(),
                        "method": "oidc_mirror_auto_claim",
                    })
                    .to_string();
                    let sha = sha256_hex(format!("claim:{}:{}", seed_name, repository.trim()).as_bytes());
                    Self::append_tlog_tx(
                        &tx,
                        &now,
                        "claim",
                        &seed_name,
                        "oidc",
                        &sha,
                        &format!("oidc:{}", repository.trim()),
                        &payload,
                    )?;
                    claimed.push(seed_name);
                }
            }
            tx.commit()?;
            Ok(claimed)
        })
    }

    /// Which advisories a caller may write (create under `seed_name`, or patch `id`).
    ///
    /// Mirrors seed-publish ownership: registry admins and GitHub OIDC publishers
    /// allowed for the seed win outright; ordinary users must own the seed row;
    /// an unowned (official) seed is admin/OIDC-only.
    pub fn check_advisory_write(
        &self,
        auth: &AuthIdentity,
        seed_name: &str,
    ) -> Result<std::result::Result<(), PublishOwnerError>> {
        self.with_conn(|conn| {
            if auth.is_admin() {
                return Ok(Ok(()));
            }
            if let Some(allowed) = auth.is_oidc_allowed_for(seed_name) {
                return Ok(if allowed { Ok(()) } else { Err(PublishOwnerError::OwnedByOther(
                    format!("OIDC token for {} is not a trusted publisher for `{seed_name}`", auth.username()),
                )) });
            }
            let owner: Option<(Option<i64>, Option<String>)> = conn
                .query_row(
                    "SELECT s.owner_user_id, u.username
                     FROM seeds s
                     LEFT JOIN users u ON u.id = s.owner_user_id
                     WHERE s.name = ?1",
                    params![seed_name],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            match owner {
                Some((owner_id, owner_name)) => match owner_id {
                    Some(oid) if Some(oid) == auth.user_id() => Ok(Ok(())),
                    Some(_) => Ok(Err(PublishOwnerError::OwnedByOther(
                        owner_name.unwrap_or_else(|| "another user".to_string()),
                    ))),
                    None => Ok(Err(PublishOwnerError::AdminOnlySeed)),
                },
                // Seed does not exist yet: ownership is decided by the caller (404 vs create).
                None => Ok(Ok(())),
            }
        })
    }

    /// Mint the next sequential advisory id for `year` (`MARACA-YYYY-NNNN`).
    fn next_advisory_id_tx(tx: &rusqlite::Transaction<'_>, year: i64) -> Result<String> {
        let prefix = format!("MARACA-{year}-");
        let like = format!("{prefix}%");
        let max_seq: Option<i64> = tx
            .query_row(
                "SELECT MAX(CAST(SUBSTR(id, ?1) AS INTEGER))
                 FROM security_advisories
                 WHERE id LIKE ?2",
                params![prefix.len() as i64 + 1, like],
                |r| r.get(0),
            )?;
        let next = max_seq.unwrap_or(0).max(0) + 1;
        Ok(format!("{prefix}{next:04}"))
    }

    /// Validate a caller-supplied advisory id, returning the canonical uppercase form.
    /// Accepts `MARACA-YYYY-NNNN` (4-digit sequence) only.
    pub fn validate_advisory_id(id: &str) -> Result<String> {
        let id = id.trim().to_ascii_uppercase();
        let mut parts = id.split('-');
        let (Some(prefix), Some(year), Some(seq), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            bail!("invalid advisory id `{id}`: expected format MARACA-YYYY-NNNN");
        };
        if prefix != "MARACA" {
            bail!("invalid advisory id `{id}`: expected format MARACA-YYYY-NNNN");
        }
        if year.len() != 4 || !year.chars().all(|c| c.is_ascii_digit()) {
            bail!("invalid advisory id `{id}`: year must be 4 digits");
        }
        if seq.len() != 4 || !seq.chars().all(|c| c.is_ascii_digit()) {
            bail!("invalid advisory id `{id}`: sequence must be 4 digits (NNNN)");
        }
        Ok(id)
    }

    /// Public advisory list with optional seed / severity / status filters.
    /// `status == None` or `Some("all")` disables the status filter.
    pub fn list_advisories(
        &self,
        seed: Option<&str>,
        severity: Option<&str>,
        status: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SecurityAdvisory>> {
        let mut sql = String::from(
            "SELECT id, seed_name, affected_versions, patched_versions, severity, summary,
                    details, cve_id, references_json, status, published_by, published_at, updated_at
             FROM security_advisories WHERE 1 = 1",
        );
        let mut args: Vec<String> = Vec::new();
        if let Some(s) = seed.map(str::trim).filter(|s| !s.is_empty()) {
            sql.push_str(" AND seed_name = ?");
            args.push(s.to_string());
        }
        if let Some(sv) = severity.map(str::trim).filter(|s| !s.is_empty()) {
            sql.push_str(" AND severity = ?");
            args.push(sv.to_ascii_lowercase());
        }
        match status.map(str::trim).filter(|s| !s.is_empty() && *s != "all") {
            Some(st) => {
                sql.push_str(" AND status = ?");
                args.push(st.to_ascii_lowercase());
            }
            None => {}
        }
        sql.push_str(" ORDER BY published_at DESC, id ASC LIMIT ?");
        args.push(limit.to_string());

        let sql = sql.clone();
        let bind = args.clone();
        self.with_conn(|conn| Self::query_advisories(conn, &sql, &bind))
    }

    /// Number of advisories matching the given filters (ignores `limit`).
    pub fn count_advisories(
        &self,
        seed: Option<&str>,
        severity: Option<&str>,
        status: Option<&str>,
    ) -> Result<usize> {
        let mut sql = String::from("SELECT COUNT(*) FROM security_advisories WHERE 1 = 1");
        let mut args: Vec<String> = Vec::new();
        if let Some(s) = seed.map(str::trim).filter(|s| !s.is_empty()) {
            sql.push_str(" AND seed_name = ?");
            args.push(s.to_string());
        }
        if let Some(sv) = severity.map(str::trim).filter(|s| !s.is_empty()) {
            sql.push_str(" AND severity = ?");
            args.push(sv.to_ascii_lowercase());
        }
        match status.map(str::trim).filter(|s| !s.is_empty() && *s != "all") {
            Some(st) => {
                sql.push_str(" AND status = ?");
                args.push(st.to_ascii_lowercase());
            }
            None => {}
        }
        let sql = sql.clone();
        let bind = args.clone();
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let n: i64 = if bind.is_empty() {
                stmt.query_row([], |r| r.get(0))?
            } else {
                let refs: Vec<&dyn rusqlite::ToSql> =
                    bind.iter().map(|b| b as &dyn rusqlite::ToSql).collect();
                stmt.query_row(rusqlite::params_from_iter(refs), |r| r.get(0))?
            };
            Ok(usize::try_from(n).unwrap_or(usize::MAX))
        })
    }

    fn query_advisories(
        conn: &mut Connection,
        sql: &str,
        bind: &[String],
    ) -> Result<Vec<SecurityAdvisory>> {
        let mut stmt = conn.prepare(sql)?;
        let rows = if bind.is_empty() {
            stmt.query_map([], SecurityAdvisory::from_row)?
        } else {
            let refs: Vec<&dyn rusqlite::ToSql> =
                bind.iter().map(|b| b as &dyn rusqlite::ToSql).collect();
            stmt.query_map(rusqlite::params_from_iter(refs), SecurityAdvisory::from_row)?
        };
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    pub fn get_advisory(&self, id: &str) -> Result<Option<SecurityAdvisory>> {
        const SQL: &str = "SELECT id, seed_name, affected_versions, patched_versions, severity, summary,
                    details, cve_id, references_json, status, published_by, published_at, updated_at
             FROM security_advisories WHERE id = ?1";
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(SQL)?;
            Ok(stmt
                .query_row(params![id.trim()], SecurityAdvisory::from_row)
                .optional()?)
        })
    }

    /// Active advisories for one seed (plus withdrawn ones when `include_withdrawn`).
    pub fn list_seed_advisories(
        &self,
        seed_name: &str,
        include_withdrawn: bool,
    ) -> Result<Vec<SecurityAdvisory>> {
        const SELECT_COLS: &str =
            "SELECT id, seed_name, affected_versions, patched_versions, severity, summary,
                    details, cve_id, references_json, status, published_by, published_at, updated_at";
        let sql: String = if include_withdrawn {
            format!(
                "{SELECT_COLS}
                 FROM security_advisories
                 WHERE seed_name = ?1
                 ORDER BY published_at DESC, id ASC"
            )
        } else {
            format!(
                "{SELECT_COLS}
                 FROM security_advisories
                 WHERE seed_name = ?1 AND status = 'active'
                 ORDER BY published_at DESC, id ASC"
            )
        };
        let bind = vec![seed_name.trim().to_string()];
        self.with_conn(|conn| Self::query_advisories(conn, &sql, &bind))
    }

    pub fn count_active_advisories(&self) -> Result<usize> {
        self.with_conn(|conn| {
            let n: i64 = conn.query_row(
                "SELECT COUNT(*) FROM security_advisories WHERE status = 'active'",
                [],
                |r| r.get(0),
            )?;
            Ok(usize::try_from(n).unwrap_or(usize::MAX))
        })
    }

    /// Insert a new advisory. `id: None` (or blank) mints `MARACA-{year}-{seq:04}`;
    /// a supplied id must match `MARACA-YYYY-NNNN` and be unused.
    pub fn create_advisory(
        &self,
        id: Option<&str>,
        new: &SecurityAdvisory,
    ) -> Result<SecurityAdvisory> {
        let supplied: Result<Option<String>> = match id.map(str::trim).filter(|s| !s.is_empty()) {
            Some(raw) => Self::validate_advisory_id(raw).map(Some),
            None => Ok(None),
        };
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let resolved: String = match supplied? {
                Some(given) => {
                    let exists: i64 = tx.query_row(
                        "SELECT COUNT(*) FROM security_advisories WHERE id = ?1",
                        params![given],
                        |r| r.get(0),
                    )?;
                    if exists > 0 {
                        bail!("advisory `{given}` already exists");
                    }
                    given
                }
                None => Self::next_advisory_id_tx(
                    &tx,
                    chrono::Utc::now().format("%Y").to_string().parse::<i64>().unwrap_or(2026),
                )?,
            };
            let now = now_rfc3339();
            let published_at = if new.published_at.trim().is_empty() { now.clone() } else { new.published_at.clone() };
            let references_json = if new.references.is_empty() {
                "[]".to_string()
            } else {
                serde_json::to_string(&new.references)?
            };
            tx.execute(
                "INSERT INTO security_advisories
                 (id, seed_name, affected_versions, patched_versions, severity, summary, details,
                  cve_id, references_json, status, published_by, published_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    resolved,
                    new.seed_name.trim(),
                    new.affected_versions.trim(),
                    new.patched_versions.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                    new.severity,
                    new.summary,
                    &new.details,
                    new.cve_id.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                    references_json,
                    new.status,
                    new.published_by.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                    published_at,
                    now,
                ],
            )?;
            tx.commit()?;
            let mut stmt = conn.prepare(
                "SELECT id, seed_name, affected_versions, patched_versions, severity, summary,
                        details, cve_id, references_json, status, published_by, published_at, updated_at
                 FROM security_advisories WHERE id = ?1",
            )?;
            stmt.query_row(params![resolved], SecurityAdvisory::from_row)
                .optional()?
                .ok_or_else(|| anyhow!("advisory `{resolved}` vanished after insert"))
        })
    }

    /// Partially update an advisory; only `Some(..)` fields are written.
    pub fn update_advisory(
        &self,
        id: &str,
        status: Option<&str>,
        patched_versions: Option<Option<&str>>,
        severity: Option<&str>,
        summary: Option<&str>,
        details: Option<&str>,
        cve_id: Option<Option<&str>>,
        references: Option<&[String]>,
    ) -> Result<Option<SecurityAdvisory>> {
        let advisory_id = id.trim().to_string();
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let present: i64 = tx.query_row(
                "SELECT COUNT(*) FROM security_advisories WHERE id = ?1",
                params![advisory_id],
                |r| r.get(0),
            )?;
            if present == 0 {
                tx.commit()?;
                return Ok(None);
            }
            if let Some(st) = status {
                tx.execute(
                    "UPDATE security_advisories SET status = ?2 WHERE id = ?1",
                    params![advisory_id, st.trim().to_ascii_lowercase()],
                )?;
            }
            if let Some(pv) = patched_versions {
                tx.execute(
                    "UPDATE security_advisories SET patched_versions = ?2 WHERE id = ?1",
                    params![
                        advisory_id,
                        pv.map(str::trim).filter(|s| !s.is_empty())
                    ],
                )?;
            }
            if let Some(sv) = severity {
                tx.execute(
                    "UPDATE security_advisories SET severity = ?2 WHERE id = ?1",
                    params![advisory_id, sv.trim().to_ascii_lowercase()],
                )?;
            }
            if let Some(sum) = summary {
                tx.execute(
                    "UPDATE security_advisories SET summary = ?2 WHERE id = ?1",
                    params![advisory_id, sum],
                )?;
            }
            if let Some(det) = details {
                tx.execute(
                    "UPDATE security_advisories SET details = ?2 WHERE id = ?1",
                    params![advisory_id, det],
                )?;
            }
            if let Some(cve) = cve_id {
                tx.execute(
                    "UPDATE security_advisories SET cve_id = ?2 WHERE id = ?1",
                    params![
                        advisory_id,
                        cve.map(str::trim).filter(|s| !s.is_empty())
                    ],
                )?;
            }
            if let Some(refs) = references {
                let json = if refs.is_empty() {
                    "[]".to_string()
                } else {
                    serde_json::to_string(refs)?
                };
                tx.execute(
                    "UPDATE security_advisories SET references_json = ?2 WHERE id = ?1",
                    params![advisory_id, json],
                )?;
            }
            tx.execute(
                "UPDATE security_advisories SET updated_at = ?2 WHERE id = ?1",
                params![advisory_id, now_rfc3339()],
            )?;
            tx.commit()?;
            let mut stmt = conn.prepare(
                "SELECT id, seed_name, affected_versions, patched_versions, severity, summary,
                        details, cve_id, references_json, status, published_by, published_at, updated_at
                 FROM security_advisories WHERE id = ?1",
            )?;
            Ok(stmt
                .query_row(params![advisory_id], SecurityAdvisory::from_row)
                .optional()?)
        })
    }

    pub fn mint_oidc_token(
        &self,
        repository: &str,
        allowed_seeds: &[String],
    ) -> Result<(String, String)> {
        let raw_token = format!("mrc_oidc_{}", random_hex(24));
        let token_hash = sha256_hex(raw_token.as_bytes());
        let now = now_rfc3339();
        let expires = (chrono::Utc::now() + chrono::Duration::minutes(15))
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string();
        let seeds_json = serde_json::to_string(allowed_seeds)?;
        self.with_conn(|conn| {
            // Opportunistically clean up expired OIDC tokens.
            let _ = conn.execute("DELETE FROM oidc_tokens WHERE expires_at <= ?1", params![now]);
            conn.execute(
                "INSERT INTO oidc_tokens (token_hash, repository, allowed_seeds_json, created_at, expires_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![token_hash, repository, seeds_json, now, expires],
            )?;
            Ok((raw_token, expires))
        })
    }
}

/// Compare two seed version strings using SemVer ordering (`0.5.12 > 0.5.6`,
/// `0.8.10 > 0.8.4`), falling back to lexical comparison if either string is
/// not a valid SemVer version.
pub(crate) fn compare_semver_versions(a: &str, b: &str) -> std::cmp::Ordering {
    match (semver::Version::parse(a), semver::Version::parse(b)) {
        (Ok(va), Ok(vb)) => va.cmp(&vb),
        _ => a.cmp(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_all_seeds_sorts_versions_by_semver() {
        let dir = std::env::temp_dir().join(format!(
            "maraca-storage-semver-test-{}-{}",
            std::process::id(),
            random_hex(6)
        ));
        let storage = Storage::new(dir.clone());
        let admin = AuthIdentity::StaticAdmin;
        for v in ["0.8.4", "0.8.10", "0.8.2", "0.8.1", "0.8.9", "0.10.0"] {
            let ver = SeedVersion {
                version: v.to_string(),
                edition: "2026".to_string(),
                tarball_sha256: format!("sha-{v}"),
                size_bytes: 10,
                downloads: 0,
                published_at: now_rfc3339(),
                dependencies: vec![],
                verification: Verification::default(),
            };
            storage
                .publish_seed_version(
                    "rattle_async_core",
                    "lib",
                    "async core",
                    "MIT",
                    "https://github.com/example/rattle-async",
                    &[],
                    "",
                    &ver,
                    Some(&admin),
                )
                .expect("db ok")
                .expect("publish ok");
        }
        let seeds = storage.list_all_seeds().expect("list ok");
        let seed = seeds
            .iter()
            .find(|s| s.name == "rattle_async_core")
            .expect("seed present");
        let got: Vec<&str> = seed.versions.iter().map(|v| v.version.as_str()).collect();
        assert_eq!(got, vec!["0.8.1", "0.8.2", "0.8.4", "0.8.9", "0.8.10", "0.10.0"]);
        assert_eq!(seed.versions.last().unwrap().version, "0.10.0");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn repo_lock_survives_yank_of_last_version() {
        let dir = std::env::temp_dir().join(format!(
            "maraca-storage-test-{}-{}",
            std::process::id(),
            random_hex(6)
        ));
        let storage = Storage::new(dir.clone());
        let ver = SeedVersion {
            version: "0.1.0".to_string(),
            edition: "2026".to_string(),
            tarball_sha256: "abc123".to_string(),
            size_bytes: 42,
            downloads: 0,
            published_at: now_rfc3339(),
            dependencies: vec![],
            verification: Verification::default(),
        };
        let admin = AuthIdentity::StaticAdmin;
        let pub_res = storage
            .publish_seed_version(
                "wire",
                "lib",
                "original wire",
                "MIT",
                "https://github.com/alice/rattle-streaming",
                &[],
                "",
                &ver,
                Some(&admin),
            )
            .expect("db ok");
        assert!(pub_res.is_ok());
        assert_eq!(
            storage.get_seed_repository("wire").unwrap().as_deref(),
            Some("https://github.com/alice/rattle-streaming")
        );

        // Yank the only version (which removes the row from `seeds`).
        let del = storage
            .delete_seed_or_version("wire", Some("0.1.0"), &admin)
            .expect("db ok")
            .expect("auth ok");
        assert_eq!(del, Some(vec!["0.1.0".to_string()]));

        // Repository lock MUST still resolve to the original repository so a
        // different repository cannot hijack the name via yank + republish.
        assert_eq!(
            storage.get_seed_repository("wire").unwrap().as_deref(),
            Some("https://github.com/alice/rattle-streaming")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
