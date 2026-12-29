//! maraca-registry library surface (also used by integration tests).
use std::sync::Arc;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

pub mod bcr;
pub mod contracts;
pub mod couplet;
pub mod handlers;
pub mod mcp;
pub mod models;
pub mod mutate;
pub mod oidc;
pub mod oracle;
pub mod rattle_guard;
pub mod rattle_index;
pub mod score;
pub mod seo;
pub mod spec_strength;
pub mod storage;
pub mod target_contracts;
pub mod tlog;
pub mod verifier;

use models::AuthIdentity;
use storage::Storage;
use verifier::ServerVerifier;

/// Per-seed scored snapshot row for the rankings cache.
/// Stores pre-computed values so ranking queries can filter/sort without
/// touching SQLite or re-parsing JSON.
#[derive(Clone, Debug)]
pub struct CachedRankingsRow {
    pub name: String,
    pub version: String,
    pub kind: String,
    pub description: String,
    pub license: String,
    pub proof_tier: String,
    pub score: u64,
    pub score_tenths: u64,
    pub grade: String,
    pub dimensions: (u64, u64, u64, u64), // verification, audit, rigor, ecosystem
    pub downloads: u64,
    pub reverse_dependencies: usize,
    pub has_benchmark: bool,
    pub published_at: String,
    pub updated_at: String,
    pub keywords: Vec<String>,
}

/// Cached snapshot of all seeds scored for rankings.
/// Thread-safe and shared via Arc<RwLock<Option<CachedRankingsSnapshot>>>.
/// TTL: 60 seconds (rows must be recomputed after this time).
#[derive(Clone)]
pub struct CachedRankingsSnapshot {
    pub rows: Arc<Vec<CachedRankingsRow>>,
    pub computed_at: std::time::Instant,
}

/// Shared state carried by every route.
#[derive(Clone)]
pub struct ApiState {
    pub storage: Arc<Storage>,
    pub config: Arc<AppConfig>,
    pub verifier: Option<Arc<ServerVerifier>>,
    pub web_dir: String,
    /// Cached rankings snapshot, invalidated on publish/yank/delete/benchmark writes.
    /// Wrapped in Arc<RwLock<Option<...>>> so reads are lock-free (no .await while holding).
    pub rankings_cache: Arc<std::sync::RwLock<Option<CachedRankingsSnapshot>>>,
}

pub struct AppConfig {
    pub auth_token: Option<String>,
}

/// Extract raw bearer token from `Authorization: Bearer <token>`.
pub fn extract_bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl ApiState {
    /// Authenticate a request using either the static admin `--auth-token`,
    /// an active user `mrc_...` API token, or an active web session `mrs_...`.
    pub fn authenticate(&self, headers: &HeaderMap) -> Result<Option<AuthIdentity>, Response> {
        let Some(raw) = extract_bearer(headers) else {
            return Ok(None);
        };
        match self
            .storage
            .authenticate_bearer(&raw, self.config.auth_token.as_deref())
        {
            Ok(Some(id)) => Ok(Some(id)),
            Ok(None) => Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({ "error": "invalid or revoked token" })),
            )
                .into_response()),
            Err(e) => Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(serde_json::json!({ "error": format!("auth error: {e}") })),
            )
                .into_response()),
        }
    }

    /// Require authentication for user-facing endpoints (`/me`, `/tokens`).
    pub fn require_user(&self, headers: &HeaderMap) -> Result<AuthIdentity, Response> {
        match self.authenticate(headers)? {
            Some(id) => Ok(id),
            None => Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({ "error": "authentication required" })),
            )
                .into_response()),
        }
    }

    /// Require auth for seed publishing when server auth is enabled (or validate
    /// token if one was supplied even in open-dev mode).
    pub fn authorize_seed_publish(
        &self,
        headers: &HeaderMap,
    ) -> Result<Option<AuthIdentity>, Response> {
        let auth = self.authenticate(headers)?;
        if self.config.auth_token.is_some() && auth.is_none() {
            return Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({
                    "error": "unauthorized: run `maraca login` with an API token from https://maraca.dev/#/tokens"
                })),
            )
                .into_response());
        }
        Ok(auth)
    }

    /// Require admin auth for toolchain publishing when server auth is enabled.
    pub fn authorize_toolchain_publish(&self, headers: &HeaderMap) -> Result<(), Response> {
        let auth = self.authenticate(headers)?;
        if self.config.auth_token.is_some() {
            match auth {
                Some(id) if id.is_admin() => Ok(()),
                Some(_) => Err((
                    StatusCode::FORBIDDEN,
                    axum::Json(serde_json::json!({ "error": "admin privileges required to publish toolchains" })),
                )
                    .into_response()),
                None => Err((
                    StatusCode::UNAUTHORIZED,
                    axum::Json(serde_json::json!({ "error": "unauthorized" })),
                )
                    .into_response()),
            }
        } else {
            Ok(())
        }
    }
}

/// Build the full application router without a server-side verifier (used in fast unit tests).
pub fn build_app(storage: Arc<Storage>, config: Arc<AppConfig>, web_dir: &str) -> Router {
    build_app_with_verifier(storage, config, None, web_dir)
}

/// Build the full application router with an optional sandboxed server-side verifier.
pub fn build_app_with_verifier(
    storage: Arc<Storage>,
    config: Arc<AppConfig>,
    verifier: Option<Arc<ServerVerifier>>,
    web_dir: &str,
) -> Router {
    handlers::sync_default_world_catalog(&storage);

    let api = Router::new()
        .route("/", get(seo::maraca_home_page))
        .route("/robots.txt", get(seo::maraca_robots_txt))
        .route("/sitemap.xml", get(seo::maraca_sitemap_xml))
        .route("/seeds", get(seo::maraca_seeds_list_page))
        .route("/rankings", get(seo::maraca_rankings_page))
        .route("/benchmarks", get(seo::maraca_benchmarks_page))
        .route("/crater", get(seo::maraca_crater_page))
        .route("/gold", get(seo::maraca_gold_page))
        .route("/seeds/:name", get(seo::maraca_seed_page))
        .route("/seed/:name", get(seo::maraca_seed_page))
        .route("/programs", get(seo::maraca_programs_page))
        .route("/roots", get(seo::maraca_roots_page))
        .route("/toolchains", get(seo::maraca_toolchains_page))
        .route("/log", get(seo::maraca_log_page))
        .route("/docs", get(seo::maraca_docs_page))
        .route("/docs/:name", get(seo::maraca_seed_docs_page))
        .route("/quickstart", get(seo::maraca_docs_page))
        .route("/why", get(seo::maraca_why_page))
        .route("/compare", get(seo::maraca_why_page))
        .route("/mcp", get(mcp::mcp_info).post(mcp::mcp_rpc))
        .route("/api/v1/health", get(handlers::health))
        .route("/api/v1/stats", get(handlers::stats))
        // Security advisories (OSV 1.6.0-compatible)
        .route(
            "/api/v1/advisories",
            get(handlers::list_advisories).post(handlers::create_advisory),
        )
        .route(
            "/api/v1/advisories/:id",
            get(handlers::advisory_detail).patch(handlers::update_advisory),
        )
        .route(
            "/api/v1/seeds/:name/advisories",
            get(handlers::seed_advisories),
        )
        // Windows PowerShell installer served from the static web directory
        .route("/install.ps1", get(handlers::install_ps1))
        .route("/api/v1/catalog.json", get(handlers::catalog_json))
        .route("/api/v1/cli/latest", get(handlers::cli_latest))
        .route("/api/v1/crater", get(handlers::crater_report))
        .route("/api/v1/gold", get(handlers::gold_standard))
        .route("/api/v1/toolchains/rebuilds", get(handlers::toolchain_rebuilds))
        // Agent-first discovery & skill endpoints
        .route("/llms.txt", get(handlers::llms_txt))
        .route("/llms-full.txt", get(handlers::llms_full_txt))
        .route("/skill.md", get(handlers::skill_md))
        .route("/discord", get(handlers::discord_redirect))
        // Auth & self-service API tokens
        .route("/api/v1/auth/register", post(handlers::register))
        .route("/api/v1/auth/login", post(handlers::login))
        .route("/api/v1/auth/logout", post(handlers::logout))
        .route("/api/v1/auth/oidc/github", post(handlers::oidc_github_exchange))
        .route("/api/v1/me", get(handlers::me))
        // Signed Append-Only Transparency Log & RFC 6962 Merkle Proofs
        .route("/api/v1/log/checkpoint", get(handlers::log_checkpoint))
        .route("/api/v1/log/entries", get(handlers::log_entries))
        .route("/api/v1/log/entries/:seq", get(handlers::log_entry_by_seq))
        .route(
            "/api/v1/log/proof/:name/:version",
            get(handlers::log_proof_for_seed),
        )
        .route(
            "/api/v1/tokens",
            get(handlers::list_tokens).post(handlers::create_token),
        )
        .route("/api/v1/tokens/:id", delete(handlers::revoke_token))
        // Seeds & Roots
        .route("/api/v1/seeds", get(handlers::list_seeds))
        .route("/api/v1/rankings", get(handlers::rankings))
        .route(
            "/api/v1/seeds/publish",
            put(handlers::publish_seed).layer(DefaultBodyLimit::max(512 * 1024 * 1024)),
        )
        .route(
            "/api/v1/seeds/:name",
            get(handlers::seed_detail).delete(handlers::delete_seed),
        )
        .route(
            "/api/v1/seeds/:name/score",
            get(handlers::seed_score),
        )
        .route(
            "/api/v1/seeds/:name/interface",
            get(handlers::seed_interface),
        )
        .route(
            "/api/v1/seeds/:name/contracts",
            get(handlers::seed_latest_contracts),
        )
        .route(
            "/api/v1/seeds/:name/versions/:version/contracts",
            get(handlers::seed_version_contracts),
        )
        .route(
            "/api/v1/seeds/:name/capabilities",
            get(handlers::seed_latest_capabilities),
        )
        .route(
            "/api/v1/seeds/:name/versions/:version/capabilities",
            get(handlers::seed_version_capabilities),
        )
        .route(
            "/api/v1/seeds/:name/diff",
            get(handlers::seed_version_diff),
        )
        .route(
            "/api/v1/seeds/:name/badge.svg",
            get(handlers::seed_badge_svg),
        )
        .route(
            "/api/v1/benchmarks/leaderboard",
            get(handlers::benchmarks_leaderboard),
        )
        .route(
            "/api/v1/seeds/:name/benchmarks",
            get(handlers::list_benchmarks).post(handlers::submit_benchmark),
        )
        .route(
            "/api/v1/seeds/:name/trusted-publishers",
            get(handlers::list_trusted_publishers).post(handlers::add_trusted_publisher),
        )
        .route(
            "/api/v1/seeds/:name/trusted-publishers/:id",
            delete(handlers::delete_trusted_publisher),
        )
        .route(
            "/api/v1/seeds/:name/:version",
            delete(handlers::delete_seed_version),
        )
        .route(
            "/api/v1/seeds/:name/:version/download",
            get(handlers::download_seed),
        )
        // Toolchains
        .route("/api/v1/toolchains", get(handlers::list_toolchains))
        .route(
            "/api/v1/toolchains/:version/:target",
            put(handlers::publish_toolchain)
                .layer(DefaultBodyLimit::max(1024 * 1024 * 1024)),
        )
        .route(
            "/api/v1/toolchains/:version/:target/download",
            get(handlers::download_toolchain),
        )
        // Cargo-compatible sparse index
        .route("/index/*rest", get(handlers::sparse_index))
        // Live Bazel Central Registry (Bzlmod BCR) adapter
        .route("/bcr", get(bcr::bcr_overview))
        .route("/bcr/bazel_registry.json", get(bcr::bcr_registry_json))
        .route(
            "/bcr/modules/:name/metadata.json",
            get(bcr::bcr_module_metadata),
        )
        .route(
            "/bcr/modules/:name/:version/MODULE.bazel",
            get(bcr::bcr_module_bazel),
        )
        .route(
            "/bcr/modules/:name/:version/source.json",
            get(bcr::bcr_source_json),
        )
        // Live `cargo rattle` (rfcs/0000-package-index.md) JSON Lines index + deterministic ZIP adapter
        .route("/rattle-index", get(rattle_index::index_overview))
        .route("/rattle-index/", get(rattle_index::index_overview))
        .route("/rattle-index/config.json", get(rattle_index::index_config))
        .route("/rattle-index/search.json", get(rattle_index::index_search))
        .route("/rattle-index/hosts.txt", get(rattle_index::index_hosts))
        .route(
            "/rattle-index/reserved.txt",
            get(rattle_index::index_reserved),
        )
        .route(
            "/rattle-index/packages/:prefix/:file",
            get(rattle_index::package_index_file),
        )
        .route(
            "/rattle-index/archives/:name/:version/:filename",
            get(rattle_index::package_archive_zip),
        )
        .route("/rattle-index/*rest", get(rattle_index::not_found))
        // Short SVG badge alias (`/badge/<name>.svg[?metric=downloads|version|couplet]`)
        .route("/badge/:name", get(handlers::seed_badge_svg));

    let spa = ServeDir::new(web_dir)
        .fallback(ServeFile::new(std::path::Path::new(web_dir).join("index.html")));

    let state = Arc::new(ApiState {
        storage,
        config,
        verifier,
        web_dir: web_dir.to_string(),
        rankings_cache: Arc::new(std::sync::RwLock::new(None)),
    });

    Router::new()
        .merge(api)
        .fallback_service(spa)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

/// Build the dedicated standalone `https://rewriteeverything.com` router sharing the
/// exact same SQLite `Storage` (zero sync lag, live verification & benchmark enrichment).
pub fn build_world_app(
    storage: Arc<Storage>,
    config: Arc<AppConfig>,
    world_web_dir: &str,
) -> Router {
    handlers::sync_default_world_catalog(&storage);

    let api = Router::new()
        .route("/", get(seo::world_home_page))
        .route("/robots.txt", get(seo::world_robots_txt))
        .route("/sitemap.xml", get(seo::world_sitemap_xml))
        .route("/targets/:id", get(seo::world_target_page))
        .route("/mcp", get(mcp::mcp_info).post(mcp::mcp_rpc))
        .route("/api/v1/health", get(handlers::health))
        .route("/api/v1/cli/latest", get(handlers::cli_latest))
        .route("/llms.txt", get(handlers::world_llms_txt))
        .route("/llms-full.txt", get(handlers::world_llms_full_txt))
        .route("/join.txt", get(handlers::world_join_txt))
        .route("/moonshots.txt", get(handlers::world_moonshots_txt))
        .route("/skill.md", get(handlers::world_skill_md))
        .route("/world/skill.md", get(handlers::world_skill_md))
        .route("/discord", get(handlers::discord_redirect))
        .route("/t/:id/agent.txt", get(handlers::world_bounty_prompt_md))
        .route(
            "/bounties/:id/prompt.md",
            get(handlers::world_bounty_prompt_md),
        )
        .route(
            "/world/bounties/:id/prompt.md",
            get(handlers::world_bounty_prompt_md),
        )
        // Live Desk coordination API (Left-to-Solve-style auto-expiring leases)
        .route("/api/desk/live", get(handlers::desk_live))
        .route("/api/desk/next", post(handlers::desk_next))
        .route("/api/desk/heartbeat", post(handlers::desk_heartbeat))
        .route("/api/desk/release", post(handlers::desk_release))
        .route("/api/desk/complete", post(handlers::desk_complete))
        // Target catalog & community board API
        .route("/api/v1/world", get(handlers::world_tracker))
        .route(
            "/api/v1/world/targets",
            get(handlers::world_tracker).post(handlers::create_world_target),
        )
        .route(
            "/api/v1/world/targets/:id/upvote",
            post(handlers::upvote_world_target),
        )
        .route(
            "/api/v1/world/targets/:id/claim",
            post(handlers::claim_world_target),
        )
        .route(
            "/api/v1/world/targets/:id/complete",
            post(handlers::complete_world_target),
        )
        .route(
            "/api/v1/world/targets/:id/contract",
            get(handlers::world_target_contract),
        );

    // Serve static assets (elm.js, styles.css, og-image.png) directly and return real HTTP 404
    // for unknown paths instead of an SPA soft-404 (rewriteeverything.org uses hash anchors + SSR routes).
    let spa = ServeDir::new(world_web_dir);

    let state = Arc::new(ApiState {
        storage,
        config,
        verifier: None,
        web_dir: world_web_dir.to_string(),
        rankings_cache: Arc::new(std::sync::RwLock::new(None)),

    });

    Router::new()
        .merge(api)
        .fallback_service(spa)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

// ---------- Rankings Cache Types ----------

impl ApiState {
    /// Invalidate the rankings cache on seed publish/yank/delete/benchmark.
    /// Called after successful writes so new/changed seeds appear immediately.
    pub fn invalidate_rankings_cache(&self) {
        if let Ok(mut guard) = self.rankings_cache.write() {
            *guard = None;
        }
    }

    /// Get a fresh rankings snapshot, computing it if stale (>60s) or empty.
    /// Never caches DB errors; uses a short read lock without holding across `.await`.
    pub fn get_or_compute_rankings_cache(&self) -> Result<CachedRankingsSnapshot, String> {
        use std::time::Duration;

        // Fast path: check if we have a valid cached snapshot
        if let Ok(guard) = self.rankings_cache.read() {
            if let Some(ref snapshot) = *guard {
                if snapshot.computed_at.elapsed() < Duration::from_secs(60) {
                    return Ok(snapshot.clone());
                }
            }
        }

        // Slow path: recompute (outside any lock scope)
        let all_seeds = self
            .storage
            .list_all_seeds()
            .map_err(|e| format!("db error: {e}"))?;

        let seed_by_name: std::collections::HashMap<&str, &crate::models::Seed> =
            all_seeds.iter().map(|s| (s.name.as_str(), s)).collect();

        let mut rev_dep_counts: std::collections::HashMap<&str, usize> =
            std::collections::HashMap::new();
        for s in &all_seeds {
            if let Some(latest) = s.versions.last() {
                for dep in &latest.dependencies {
                    if dep.name != s.name {
                        *rev_dep_counts.entry(dep.name.as_str()).or_insert(0) += 1;
                    }
                }
            }
        }

        let bench_set: std::collections::HashSet<String> = self
            .storage
            .list_all_benchmarks()
            .map(|runs| runs.into_iter().map(|r| r.seed_name).collect())
            .unwrap_or_default();

        let rows: Vec<CachedRankingsRow> = all_seeds
            .iter()
            .map(|s| {
                let closure =
                    crate::models::ClosureVerification::compute_indexed(s, &seed_by_name);
                let rev_cnt = rev_dep_counts.get(s.name.as_str()).copied().unwrap_or(0);
                let has_bench = bench_set.contains(&s.name);
                let sc = crate::score::compute_seed_score(s, &closure, rev_cnt, has_bench);
                let latest = s.versions.last();
                let published_at = latest.map(|v| v.published_at.as_str()).unwrap_or("");

                CachedRankingsRow {
                    name: s.name.clone(),
                    version: sc.version.clone(),
                    kind: s.kind.clone(),
                    description: s.description.clone(),
                    license: s.license.clone(),
                    proof_tier: sc.proof_tier.clone(),
                    score: sc.score.into(),
                    score_tenths: u64::from(sc.score_tenths),
                    grade: sc.grade.clone(),
                    dimensions: (
                        sc.dimensions.verification.score.into(),
                        sc.dimensions.audit.score.into(),
                        sc.dimensions.rigor.score.into(),
                        sc.dimensions.ecosystem.score.into(),
                    ),
                    downloads: s.downloads,
                    reverse_dependencies: rev_cnt,
                    has_benchmark: has_bench,
                    published_at: published_at.to_string(),
                    updated_at: s.updated_at.clone(),
                    keywords: s.keywords.clone(),
                }
            })
            .collect();

        let snapshot = CachedRankingsSnapshot {
            rows: Arc::new(rows),
            computed_at: std::time::Instant::now(),
        };

        // Store it (best effort; ok if this fails under contention)
        if let Ok(mut guard) = self.rankings_cache.write() {
            *guard = Some(snapshot.clone());
        }

        Ok(snapshot)
    }
}

#[cfg(test)]
mod rankings_cache_tests {
    use super::*;

    #[test]
    fn rankings_cache_hits_and_invalidates() {
        let dir = tempfile::tempdir().expect("tempdir");
        let storage = Storage::new(dir.path().to_path_buf());
        let config = Arc::new(AppConfig { auth_token: None });
        let state = ApiState {
            storage,
            config,
            verifier: None,
            web_dir: String::new(),
            rankings_cache: Arc::new(std::sync::RwLock::new(None)),
        };

        let first = state.get_or_compute_rankings_cache().expect("first");
        let second = state.get_or_compute_rankings_cache().expect("second");
        assert!(Arc::ptr_eq(&first.rows, &second.rows));

        state.invalidate_rankings_cache();
        let third = state.get_or_compute_rankings_cache().expect("third");
        assert!(!Arc::ptr_eq(&first.rows, &third.rows));
    }
}
