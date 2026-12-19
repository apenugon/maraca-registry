//! HTTP handlers for the maraca-registry API (SQLite-backed).
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use crate::models::*;
use crate::storage::{sha256_hex, PublishOwnerError};
use crate::verifier::{inspect_seed_tarball, validate_publish_metadata};
use crate::{extract_bearer, ApiState};

/// Convenience: all handlers receive `State<Arc<ApiState>>`.
pub type S = Arc<ApiState>;

fn now_rfc3339() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn valid_username(u: &str) -> bool {
    let u = u.trim();
    u.len() >= 2
        && u.len() <= 32
        && u.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        && u.chars()
            .next()
            .map(|c| c.is_ascii_alphanumeric())
            .unwrap_or(false)
}

fn valid_email(e: &str) -> bool {
    let e = e.trim();
    if e.len() < 5 || e.len() > 254 || e.contains(' ') {
        return false;
    }
    match e.split_once('@') {
        Some((local, domain)) => !local.is_empty() && domain.contains('.') && domain.len() >= 3,
        None => false,
    }
}

fn err_json(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(serde_json::json!({ "error": msg.into() }))).into_response()
}

// ---------- health ----------

pub async fn health(State(state): State<S>) -> Response {
    let seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    };
    let toolchains = state.storage.list_toolchains().unwrap_or_default();
    let total_downloads = state.storage.total_downloads().unwrap_or(0);
    let total_users = state.storage.user_count().unwrap_or(0);

    let total_roots = seeds.iter().filter(|s| s.kind == "root").count() as u64;
    let total_code_seeds = seeds.iter().filter(|s| s.kind != "root").count() as u64;
    let verified_together_seeds = seeds
        .iter()
        .filter(|s| ClosureVerification::compute(s, &seeds).verified_together)
        .count() as u64;
    Json(serde_json::json!({
        "status": "ok",
        "storage": "sqlite",
        "total_seeds": seeds.len() as u64,
        "total_code_seeds": total_code_seeds,
        "total_roots": total_roots,
        "verified_seeds": seeds.iter().filter(|s| {
            s.versions.last()
                .map(|v| v.verification.proved).unwrap_or(false)
        }).count() as u64,
        "verified_together_seeds": verified_together_seeds,
        "total_downloads": total_downloads,
        "total_users": total_users,
        "toolchains": toolchains.len() as u64,
    }))
    .into_response()
}

// ---------- auth & accounts ----------

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

pub async fn register(State(state): State<S>, Json(req): Json<RegisterRequest>) -> Response {
    let username = req.username.trim().to_lowercase();
    let email = req.email.trim().to_lowercase();
    if !valid_username(&username) {
        return err_json(
            StatusCode::BAD_REQUEST,
            "invalid username: use 2-32 lowercase letters, digits, '-' or '_'",
        );
    }
    if username == "admin" || username == "maraca-official" || username == "root" {
        return err_json(StatusCode::BAD_REQUEST, "that username is reserved");
    }
    if !valid_email(&email) {
        return err_json(StatusCode::BAD_REQUEST, "please enter a valid email address");
    }
    if req.password.len() < 8 || req.password.len() > 256 {
        return err_json(
            StatusCode::BAD_REQUEST,
            "password must be at least 8 characters",
        );
    }

    match state.storage.register_user(&username, &email, &req.password) {
        Ok((user, session_token)) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "user": user,
                "session_token": session_token,
            })),
        )
            .into_response(),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("UNIQUE constraint failed") {
                err_json(
                    StatusCode::CONFLICT,
                    "username or email is already registered",
                )
            } else {
                err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("registration failed: {msg}"))
            }
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub identifier: String,
    pub password: String,
}

pub async fn login(State(state): State<S>, Json(req): Json<LoginRequest>) -> Response {
    if req.identifier.trim().is_empty() || req.password.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "username/email and password required");
    }
    match state.storage.login_user(&req.identifier, &req.password) {
        Ok(Some((user, session_token))) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "user": user,
                "session_token": session_token,
            })),
        )
            .into_response(),
        Ok(None) => err_json(StatusCode::UNAUTHORIZED, "invalid username/email or password"),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("login failed: {e}")),
    }
}

pub async fn logout(State(state): State<S>, headers: HeaderMap) -> Response {
    if let Some(raw) = extract_bearer(&headers) {
        let _ = state.storage.logout_session(&raw);
    }
    (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response()
}

pub async fn me(State(state): State<S>, headers: HeaderMap) -> Response {
    let auth = match state.require_user(&headers) {
        Ok(a) => a,
        Err(resp) => return resp,
    };
    match auth {
        AuthIdentity::StaticAdmin => {
            let seeds: Vec<String> = state
                .storage
                .list_all_seeds()
                .unwrap_or_default()
                .into_iter()
                .filter(|s| s.owner == "maraca-official")
                .map(|s| s.name)
                .collect();
            (
                StatusCode::OK,
                Json(UserProfile {
                    id: 0,
                    username: "admin".to_string(),
                    email: "admin@maraca.dev".to_string(),
                    is_admin: true,
                    created_at: String::new(),
                    seeds,
                    active_tokens: 0,
                }),
            )
                .into_response()
        }
        AuthIdentity::User { user_id, .. } => match state.storage.get_user_profile(user_id) {
            Ok(Some(profile)) => (StatusCode::OK, Json(profile)).into_response(),
            Ok(None) => err_json(StatusCode::UNAUTHORIZED, "user no longer exists"),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
        },
    }
}

// ---------- API tokens ----------

pub async fn list_tokens(State(state): State<S>, headers: HeaderMap) -> Response {
    let auth = match state.require_user(&headers) {
        Ok(a) => a,
        Err(resp) => return resp,
    };
    let Some(user_id) = auth.user_id() else {
        return (StatusCode::OK, Json(serde_json::json!({ "tokens": [] }))).into_response();
    };
    match state.storage.list_api_tokens(user_id) {
        Ok(tokens) => (StatusCode::OK, Json(serde_json::json!({ "tokens": tokens }))).into_response(),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateTokenRequest {
    pub name: String,
}

pub async fn create_token(
    State(state): State<S>,
    headers: HeaderMap,
    Json(req): Json<CreateTokenRequest>,
) -> Response {
    let auth = match state.require_user(&headers) {
        Ok(a) => a,
        Err(resp) => return resp,
    };
    let Some(user_id) = auth.user_id() else {
        return err_json(
            StatusCode::BAD_REQUEST,
            "register a user account to create scoped API tokens",
        );
    };
    let scope = if auth.is_admin() {
        "admin"
    } else {
        "publish-seeds"
    };
    match state.storage.create_api_token(user_id, &req.name, scope) {
        Ok(created) => (StatusCode::CREATED, Json(created)).into_response(),
        Err(e) => err_json(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

pub async fn revoke_token(
    State(state): State<S>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let auth = match state.require_user(&headers) {
        Ok(a) => a,
        Err(resp) => return resp,
    };
    let Some(user_id) = auth.user_id() else {
        return err_json(StatusCode::FORBIDDEN, "no user tokens to revoke");
    };
    match state.storage.revoke_api_token(user_id, id) {
        Ok(true) => (StatusCode::OK, Json(serde_json::json!({ "ok": true, "id": id }))).into_response(),
        Ok(false) => err_json(StatusCode::NOT_FOUND, "token not found or already revoked"),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    }
}

// ---------- seeds list ----------

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub keyword: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub verified: Option<bool>,
    #[serde(default)]
    pub sort: Option<String>,
}

pub async fn list_seeds(
    State(state): State<S>,
    Query(query): Query<SearchQuery>,
) -> Response {
    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    };
    let mut summaries: Vec<SeedSummary> = all_seeds
        .iter()
        .filter(|s| {
            if let Some(q) = &query.q {
                let q = q.trim().to_lowercase();
                if !q.is_empty() {
                    let hay = format!("{} {} {}", s.name, s.description, s.keywords.join(" "));
                    if !hay.to_lowercase().contains(&q) {
                        return false;
                    }
                }
            }
            if let Some(kw) = &query.keyword {
                let kw = kw.trim().to_lowercase();
                if !kw.is_empty() && !s.keywords.iter().any(|k| k.to_lowercase() == kw) {
                    return false;
                }
            }
            if let Some(kind) = &query.kind {
                let k = kind.trim().to_lowercase();
                match k.as_str() {
                    "" | "all" => {}
                    "seed" | "seeds" => {
                        if s.kind == "root" {
                            return false;
                        }
                    }
                    "root" | "roots" => {
                        if s.kind != "root" {
                            return false;
                        }
                    }
                    other => {
                        if s.kind != other {
                            return false;
                        }
                    }
                }
            }
            if query.verified == Some(true) {
                let proved = s
                    .versions
                    .last()
                    .map(|v| v.verification.proved)
                    .unwrap_or(false);
                if !proved {
                    return false;
                }
            }
            true
        })
        .map(|s| SeedSummary::from_seed(s, &all_seeds))
        .collect();

    match query.sort.as_deref() {
        Some("downloads") => summaries.sort_by(|a, b| b.downloads.cmp(&a.downloads)),
        Some("updated") => summaries.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
        _ => summaries.sort_by(|a, b| a.name.cmp(&b.name)),
    }

    let total = summaries.len();
    Json(serde_json::json!({ "seeds": summaries, "total": total })).into_response()
}

// ---------- seed detail ----------

pub async fn seed_detail(
    State(state): State<S>,
    Path(name): Path<String>,
) -> Response {
    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    };
    match all_seeds.iter().find(|s| s.name == name) {
        Some(seed) => (
            StatusCode::OK,
            Json(SeedDetail::from_seed(seed, &all_seeds)),
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "seed not found", "name": name })),
        )
            .into_response(),
    }
}

// ---------- seed download ----------

pub async fn download_seed(
    State(state): State<S>,
    Path((name, version)): Path<(String, String)>,
) -> Response {
    let sha = match state.storage.bump_seed_download(&name, &version) {
        Ok(Some(s)) => s,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "seed or version not found", "name": name, "version": version })),
            )
                .into_response();
        }
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    };

    let blob_path = state.storage.seed_blob_path(&name, &version);
    let bytes = match state.storage.read_blob(&blob_path).await {
        Ok(b) => b,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": format!("blob missing: {e}") })),
            )
                .into_response()
        }
    };

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/gzip".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}-{version}.tar.gz\""),
            ),
            (
                header::CACHE_CONTROL,
                "public, max-age=86400, immutable".to_string(),
            ),
            (header::HeaderName::from_static("x-seed-sha256"), sha),
        ],
        Body::from(bytes),
    )
        .into_response()
}

// ---------- publish ----------

#[derive(Debug, Deserialize)]
pub struct PublishRequest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub edition: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub readme: String,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub verification: Verification,
    pub tarball_base64: String,
    pub tarball_sha256: String,
}

pub async fn publish_seed(
    State(state): State<S>,
    headers: HeaderMap,
    body: String,
) -> Response {
    let auth = match state.authorize_seed_publish(&headers) {
        Ok(a) => a,
        Err(resp) => return resp,
    };

    let req: PublishRequest = match serde_json::from_str(&body) {
        Ok(r) => r,
        Err(e) => return err_json(StatusCode::BAD_REQUEST, format!("invalid JSON: {e}")),
    };

    if !valid_name(&req.name) {
        return err_json(
            StatusCode::BAD_REQUEST,
            "invalid seed name: must match [a-z0-9_-]+ and be 1..64 chars",
        );
    }
    if req.version.is_empty() || req.version.len() > 64 {
        return err_json(StatusCode::BAD_REQUEST, "invalid version");
    }

    let kind = if req.kind.trim().is_empty() {
        "lib".to_string()
    } else {
        req.kind.trim().to_lowercase()
    };
    if let Err(e) = validate_publish_metadata(&req.name, &kind, &req.description) {
        return err_json(StatusCode::BAD_REQUEST, e.message);
    }

    let tarball = match base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        &req.tarball_base64,
    ) {
        Ok(b) => b,
        Err(e) => return err_json(StatusCode::BAD_REQUEST, format!("base64 decode failed: {e}")),
    };

    let actual_sha = sha256_hex(&tarball);
    if !actual_sha.eq_ignore_ascii_case(&req.tarball_sha256) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "sha256 mismatch",
                "expected": req.tarball_sha256,
                "actual": actual_sha,
            })),
        )
            .into_response();
    }

    // Validate tarball safety (no path traversal/symlinks/bombs) and public exports.
    if let Err(e) = inspect_seed_tarball(&kind, &tarball) {
        return err_json(StatusCode::BAD_REQUEST, e.message);
    }

    // Sandboxed server-side proof verification when configured (never trusts client claims).
    let verification = if let Some(verifier) = &state.verifier {
        match verifier
            .verify_publish(
                &state.storage,
                &req.name,
                &req.version,
                &kind,
                &req.dependencies,
                &tarball,
            )
            .await
        {
            Ok(v) => v,
            Err(e) => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(serde_json::json!({
                        "error": e.message,
                        "details": e.details,
                    })),
                )
                    .into_response();
            }
        }
    } else {
        req.verification.clone()
    };

    let now = now_rfc3339();
    let new_version = SeedVersion {
        version: req.version.clone(),
        edition: req.edition.clone(),
        tarball_sha256: actual_sha.clone(),
        size_bytes: tarball.len() as u64,
        downloads: 0,
        published_at: now,
        dependencies: req.dependencies.clone(),
        verification,
    };

    match state.storage.publish_seed_version(
        &req.name,
        &kind,
        &req.description,
        &req.license,
        &req.repository,
        &req.keywords,
        &req.readme,
        &new_version,
        auth.as_ref(),
    ) {
        Ok(Ok(())) => {}
        Ok(Err(PublishOwnerError::OwnedByOther(owner))) => {
            return err_json(
                StatusCode::FORBIDDEN,
                format!("seed `{}` is owned by @{}", req.name, owner),
            );
        }
        Ok(Err(PublishOwnerError::AdminOnlySeed)) => {
            return err_json(
                StatusCode::FORBIDDEN,
                format!("seed `{}` is an official registry seed and can only be updated by an admin", req.name),
            );
        }
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    }

    let blob_path = state.storage.seed_blob_path(&req.name, &req.version);
    if let Err(e) = state.storage.write_blob(&blob_path, &tarball).await {
        return err_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("blob write failed: {e}"),
        );
    }

    let owner_label = auth
        .as_ref()
        .map(|a| a.username().to_string())
        .unwrap_or_else(|| "maraca-official".to_string());

    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "ok": true,
            "name": req.name,
            "version": req.version,
            "sha256": actual_sha,
            "owner": owner_label,
            "server_verified": state.verifier.is_some(),
        })),
    )
        .into_response()
}

// ---------- delete / yank ----------

pub async fn delete_seed(
    State(state): State<S>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    delete_seed_impl(state, headers, name, None).await
}

pub async fn delete_seed_version(
    State(state): State<S>,
    headers: HeaderMap,
    Path((name, version)): Path<(String, String)>,
) -> Response {
    delete_seed_impl(state, headers, name, Some(version)).await
}

async fn delete_seed_impl(
    state: S,
    headers: HeaderMap,
    name: String,
    version: Option<String>,
) -> Response {
    let auth = match state.require_user(&headers) {
        Ok(a) => a,
        Err(resp) => return resp,
    };
    let deleted_versions = match state
        .storage
        .delete_seed_or_version(&name, version.as_deref(), &auth)
    {
        Ok(Ok(Some(vers))) => vers,
        Ok(Ok(None)) => return err_json(StatusCode::NOT_FOUND, "seed or version not found"),
        Ok(Err(PublishOwnerError::OwnedByOther(owner))) => {
            return err_json(
                StatusCode::FORBIDDEN,
                format!("seed `{}` is owned by @{}", name, owner),
            );
        }
        Ok(Err(PublishOwnerError::AdminOnlySeed)) => {
            return err_json(
                StatusCode::FORBIDDEN,
                format!("seed `{}` is an official registry seed and can only be deleted by an admin", name),
            );
        }
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    };

    for v in &deleted_versions {
        let blob = state.storage.seed_blob_path(&name, v);
        let _ = tokio::fs::remove_file(&blob).await;
    }

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "ok": true,
            "name": name,
            "deleted_versions": deleted_versions,
        })),
    )
        .into_response()
}

// ---------- sparse index ----------

pub async fn sparse_index(
    State(state): State<S>,
    Path(rest): Path<String>,
) -> Response {
    let name = rest
        .trim_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
    if name.is_empty() {
        return (StatusCode::NOT_FOUND, "missing name").into_response();
    }

    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")).into_response(),
    };
    let Some(seed) = all_seeds.iter().find(|s| s.name == name) else {
        return (StatusCode::NOT_FOUND, "seed not found".to_string()).into_response();
    };

    let mut out = String::new();
    for v in &seed.versions {
        let deps: Vec<serde_json::Value> = v
            .dependencies
            .iter()
            .map(|d| {
                serde_json::json!({
                    "name": d.name,
                    "req": d.version_req,
                    "features": [],
                    "optional": d.optional,
                    "default_features": true,
                    "target": null,
                    "kind": null,
                })
            })
            .collect();
        let line = serde_json::json!({
            "name": seed.name,
            "vers": v.version,
            "deps": deps,
            "cksum": v.tarball_sha256,
            "features": {},
            "features1": {},
            "features2": {},
            "yanked": false,
            "pubtime": v.published_at,
            "proved": v.verification.proved,
            "axioms": v.verification.axioms,
        });
        out.push_str(&serde_json::to_string(&line).unwrap());
        out.push('\n');
    }

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain".to_string())],
        out,
    )
        .into_response()
}

// ---------- toolchains ----------

pub async fn list_toolchains(State(state): State<S>) -> Response {
    let tcs = match state.storage.list_toolchains() {
        Ok(t) => t,
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
    };
    let toolchains: Vec<serde_json::Value> = tcs
        .into_iter()
        .map(|t| {
            serde_json::json!({
                "version": t.version,
                "target": t.target,
                "rattle_sha256": t.rattle_sha256,
                "antt_sha256": t.antt_sha256,
                "archive_sha256": t.archive_sha256,
                "size_bytes": t.size_bytes,
                "downloads": t.downloads,
                "published_at": t.published_at,
                "download_url": format!("/api/v1/toolchains/{}/{}/download", t.version, t.target),
            })
        })
        .collect();
    Json(serde_json::json!({ "toolchains": toolchains })).into_response()
}

pub async fn publish_toolchain(
    State(state): State<S>,
    Path((version, target)): Path<(String, String)>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if let Err(resp) = state.authorize_toolchain_publish(&headers) {
        return resp;
    }
    let body = body.to_vec();
    let rattle_sha = headers
        .get("X-Rattle-Sha256")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let antt_sha = headers
        .get("X-Antt-Sha256")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let archive_sha_header = headers
        .get("X-Archive-Sha256")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let external_url = headers
        .get("X-External-Url")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim()
        .to_string();

    let actual_sha = sha256_hex(&body);
    if let Some(expected) = &archive_sha_header {
        if !expected.eq_ignore_ascii_case(&actual_sha) {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "archive sha256 mismatch",
                    "expected": expected,
                    "actual": actual_sha,
                })),
            )
                .into_response();
        }
    }

    let blob_path = state.storage.toolchain_blob_path(&version, &target);
    if let Err(e) = state.storage.write_blob(&blob_path, &body).await {
        return err_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("blob write failed: {e}"),
        );
    }

    let tc = ToolchainRelease {
        version: version.clone(),
        target: target.clone(),
        rattle_sha256: rattle_sha,
        antt_sha256: antt_sha,
        archive_sha256: actual_sha.clone(),
        size_bytes: body.len() as u64,
        downloads: 0,
        published_at: now_rfc3339(),
        download_url: format!("/api/v1/toolchains/{version}/{target}/download"),
        external_url,
    };
    if let Err(e) = state.storage.upsert_toolchain(&tc) {
        return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}"));
    }

    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "ok": true,
            "version": version,
            "target": target,
            "archive_sha256": actual_sha,
            "size_bytes": body.len(),
        })),
    )
        .into_response()
}

pub async fn download_toolchain(
    State(state): State<S>,
    Path((version, target)): Path<(String, String)>,
) -> Response {
    let (archive_sha, rattle_sha, external_url) =
        match state.storage.bump_toolchain_download(&version, &target) {
            Ok(Some(triple)) => triple,
            Ok(None) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({
                        "error": "toolchain not found",
                        "version": version,
                        "target": target,
                    })),
                )
                    .into_response();
            }
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")),
        };

    if !external_url.is_empty() {
        return (
            StatusCode::FOUND,
            [
                (header::LOCATION, external_url),
                (header::HeaderName::from_static("x-archive-sha256"), archive_sha),
                (header::HeaderName::from_static("x-rattle-sha256"), rattle_sha),
                (header::CACHE_CONTROL, "public, max-age=300".to_string()),
            ],
            Body::empty(),
        )
            .into_response();
    }

    let blob_path = state.storage.toolchain_blob_path(&version, &target);
    let bytes = match state.storage.read_blob(&blob_path).await {
        Ok(b) => b,
        Err(e) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": format!("blob missing: {e}") })),
            )
                .into_response()
        }
    };

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/zstd".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"rattle-{version}-{target}.tar.zst\""),
            ),
            (header::HeaderName::from_static("x-archive-sha256"), archive_sha),
            (header::HeaderName::from_static("x-rattle-sha256"), rattle_sha),
        ],
        Body::from(bytes),
    )
        .into_response()
}
