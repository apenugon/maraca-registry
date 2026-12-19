//! maraca-registry library surface (also used by integration tests).
use std::sync::Arc;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

pub mod handlers;
pub mod models;
pub mod storage;

use storage::Storage;

/// Shared state carried by every route.
#[derive(Clone)]
pub struct ApiState {
    pub storage: Arc<Storage>,
    pub config: Arc<AppConfig>,
}

pub struct AppConfig {
    pub auth_token: Option<String>,
}

impl AppConfig {
    /// Returns Some(response) when the request should be rejected.
    pub fn check_auth(&self, headers: &HeaderMap) -> Option<Response> {
        let Some(token) = &self.auth_token else {
            return None; // auth disabled
        };
        let provided = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(|v| v.to_string());
        match provided {
            Some(p) if p == *token => None,
            _ => Some((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({ "error": "unauthorized" })),
            )
                .into_response()),
        }
    }
}

/// Build the full application router (API + sparse index + SPA fallback).
pub fn build_app(storage: Arc<Storage>, config: Arc<AppConfig>, web_dir: &str) -> Router {
    let api = Router::new()
        .route("/api/v1/health", get(handlers::health))
        .route("/api/v1/seeds", get(handlers::list_seeds))
        .route(
            "/api/v1/seeds/publish",
            put(handlers::publish_seed).layer(DefaultBodyLimit::max(512 * 1024 * 1024)),
        )
        .route("/api/v1/seeds/:name", get(handlers::seed_detail))
        .route(
            "/api/v1/seeds/:name/:version/download",
            get(handlers::download_seed),
        )
        .route("/api/v1/toolchains", get(handlers::list_toolchains))
        .route(
            "/api/v1/toolchains/:version/:target",
            put(handlers::publish_toolchain)
                .layer(DefaultBodyLimit::max(512 * 1024 * 1024)),
        )
        .route(
            "/api/v1/toolchains/:version/:target/download",
            get(handlers::download_toolchain),
        )
        // Cargo-compatible sparse index: /index/1/:name, /index/2/:name, /index/3/:p1/:name, /index/:p1/:p2/:name
        .route("/index/*rest", get(handlers::sparse_index));

    let spa = ServeDir::new(web_dir)
        .fallback(ServeFile::new(std::path::Path::new(web_dir).join("index.html")));

    Router::new()
        .merge(api)
        .fallback_service(spa)
        .layer(CorsLayer::permissive())
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(DefaultBodyLimit::max(512 * 1024 * 1024))
        .with_state(Arc::new(ApiState { storage, config }))
}