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

/// Shared state carried by every route.
#[derive(Clone)]
pub struct ApiState {
    pub storage: Arc<Storage>,
    pub config: Arc<AppConfig>,
    pub verifier: Option<Arc<ServerVerifier>>,
    pub web_dir: String,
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

    let spa = ServeDir::new(world_web_dir)
        .fallback(ServeFile::new(std::path::Path::new(world_web_dir).join("index.html")));

    let state = Arc::new(ApiState {
        storage,
        config,
        verifier: None,
        web_dir: world_web_dir.to_string(),
    });

    Router::new()
        .merge(api)
        .fallback_service(spa)
        .layer(CorsLayer::permissive())
        .with_state(state)
}
