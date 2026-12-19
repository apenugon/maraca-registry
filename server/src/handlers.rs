//! HTTP handlers for the maraca-registry API.
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use crate::models::*;
use crate::storage::sha256_hex;
use crate::ApiState;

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

// ---------- health ----------

pub async fn health(
    State(state): State<S>,
) -> impl IntoResponse {
    let db = state.storage.db().await;
    let total_roots = db.seeds.iter().filter(|s| s.kind == "root").count() as u64;
    let total_code_seeds = db.seeds.iter().filter(|s| s.kind != "root").count() as u64;
    let verified_together_seeds = db
        .seeds
        .iter()
        .filter(|s| ClosureVerification::compute(s, &db.seeds).verified_together)
        .count() as u64;
    Json(serde_json::json!({
        "status": "ok",
        "total_seeds": db.seeds.len() as u64,
        "total_code_seeds": total_code_seeds,
        "total_roots": total_roots,
        "verified_seeds": db.seeds.iter().filter(|s| {
            s.versions.last()
                .map(|v| v.verification.proved).unwrap_or(false)
        }).count() as u64,
        "verified_together_seeds": verified_together_seeds,
        "total_downloads": db.total_downloads,
        "toolchains": db.toolchains.len() as u64,
    }))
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
) -> impl IntoResponse {
    let db = state.storage.db().await;
    let mut summaries: Vec<SeedSummary> = db
        .seeds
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
        .map(|s| SeedSummary::from_seed(s, &db.seeds))
        .collect();

    match query.sort.as_deref() {
        Some("downloads") => summaries.sort_by(|a, b| b.downloads.cmp(&a.downloads)),
        Some("updated") => summaries.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
        // default or "name"
        _ => summaries.sort_by(|a, b| a.name.cmp(&b.name)),
    }

    let total = summaries.len();
    Json(serde_json::json!({ "seeds": summaries, "total": total }))
}

// ---------- seed detail ----------

pub async fn seed_detail(
    State(state): State<S>,
    Path(name): Path<String>,
) -> Response {
    let db = state.storage.db().await;
    match db.seeds.iter().find(|s| s.name == name) {
        Some(seed) => (
            StatusCode::OK,
            Json(SeedDetail::from_seed(seed, &db.seeds)),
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
    let storage = state.storage.clone();
    // Find metadata and bump counters.
    let (sha, blob_path) = {
        let mut db = storage.db_mut().await;
        let Some(seed) = db.seeds.iter_mut().find(|s| s.name == name) else {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "seed not found", "name": name })),
            )
                .into_response();
        };
        let Some(ver) = seed.versions.iter_mut().find(|v| v.version == version) else {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "version not found", "name": name, "version": version })),
            )
                .into_response();
        };
        ver.downloads += 1;
        seed.downloads += 1;
        let sha = ver.tarball_sha256.clone();
        let path = storage.seed_blob_path(&name, &version);
        (sha, path)
    };
    { let mut db = storage.db_mut().await; db.total_downloads += 1; }
    if let Err(resp) = storage.save().await {
        return (StatusCode::INTERNAL_SERVER_ERROR, format!("save failed: {resp}"))
            .into_response();
    }

    let bytes = match storage.read_blob(&blob_path).await {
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
    headers: axum::http::HeaderMap,
    body: String,
) -> Response {
    let storage = state.storage.clone();
    if let Some(resp) = state.config.check_auth(&headers) {
        return resp;
    }
    let req: PublishRequest = match serde_json::from_str(&body) {
        Ok(r) => r,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("invalid JSON: {e}") })),
            )
                .into_response()
        }
    };

    if !valid_name(&req.name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "invalid seed name: must match [a-z0-9_-]+ and be 1..64 chars"
            })),
        )
            .into_response();
    }
    if req.version.is_empty() || req.version.len() > 64 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "invalid version" })),
        )
            .into_response();
    }

    let tarball = match base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        &req.tarball_base64,
    ) {
        Ok(b) => b,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("base64 decode failed: {e}") })),
            )
                .into_response()
        }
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

    let blob_path = storage.seed_blob_path(&req.name, &req.version);
    if let Err(e) = storage.write_blob(&blob_path, &tarball).await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("blob write failed: {e}") })),
        )
            .into_response();
    }

    let now = now_rfc3339();
    {
        let mut db = storage.db_mut().await;

        let new_version = SeedVersion {
            version: req.version.clone(),
            edition: req.edition.clone(),
            tarball_sha256: actual_sha.clone(),
            size_bytes: tarball.len() as u64,
            downloads: 0,
            published_at: now.clone(),
            dependencies: req.dependencies.clone(),
            verification: req.verification.clone(),
        };

        // Update or insert seed entry.
        match db.seeds.iter_mut().position(|s| s.name == req.name) {
            Some(idx) => {
                let old = &mut db.seeds[idx];
                old.kind = req.kind.clone();
                old.description = req.description.clone();
                old.license = req.license.clone();
                old.repository = req.repository.clone();
                old.keywords = req.keywords.clone();
                old.readme = req.readme.clone();
                old.updated_at = now.clone();
                match old.versions.iter_mut().find(|v| v.version == req.version) {
                    Some(existing) => {
                        let prev_downloads = existing.downloads;
                        *existing = new_version;
                        existing.downloads = prev_downloads;
                    }
                    None => old.versions.push(new_version),
                }
                old.versions.sort_by(|a, b| a.version.cmp(&b.version));
            }
            None => db.seeds.push(Seed {
                name: req.name.clone(),
                kind: req.kind.clone(),
                description: req.description.clone(),
                license: req.license.clone(),
                repository: req.repository.clone(),
                keywords: req.keywords.clone(),
                downloads: 0,
                readme: req.readme.clone(),
                reverse_dependencies: vec![],
                versions: vec![new_version],
                updated_at: now.clone(),
            }),
        }
    }

    if let Err(resp) = storage.save().await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("save failed: {resp}") })),
        )
            .into_response();
    }

    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "ok": true,
            "name": req.name,
            "version": req.version,
            "sha256": actual_sha,
        })),
    )
        .into_response()
}

// ---------- sparse index ----------

pub async fn sparse_index(
    State(state): State<S>,
    Path(rest): Path<String>,
) -> Response {
    let storage = state.storage.clone();
    // Cargo-compatible sparse index paths:
    //   /index/1/{name}, /index/2/{name}, /index/3/{p1}/{name}, /index/{p1}/{p2}/{name}
    let name = rest
        .trim_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
    if name.is_empty() {
        return (StatusCode::NOT_FOUND, "missing name").into_response();
    }

    let db = storage.db().await;
    let Some(seed) = db.seeds.iter().find(|s| s.name == name) else {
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

pub async fn list_toolchains(State(state): State<S>) -> impl IntoResponse {
    let db = state.storage.db().await;
    let mut toolchains: Vec<serde_json::Value> = db
        .toolchains
        .iter()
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
                "download_url": format!("/api/v1/toolchains/{}/{}", t.version, t.target),
                "download_url_full": format!(
                    "/api/v1/toolchains/{}/{}/download", t.version, t.target
                ),
            })
        })
        .collect();
    toolchains.sort_by(|a, b| {
        b["version"]
            .as_str()
            .cmp(&a["version"].as_str())
    });
    // Normalize download_url to the spec shape.
    for t in &mut toolchains {
        let url = format!(
            "/api/v1/toolchains/{}/{}",
            t["version"].as_str().unwrap_or(""),
            t["target"].as_str().unwrap_or("")
        );
        t["download_url"] = serde_json::Value::String(format!("{url}/download"));
        t.as_object_mut().map(|m| m.remove("download_url_full"));
    }
    Json(serde_json::json!({ "toolchains": toolchains }))
}

pub async fn publish_toolchain(
    State(state): State<S>,
    Path((version, target)): Path<(String, String)>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let storage = Arc::clone(&state.storage);
    if let Some(resp) = state.config.check_auth(&headers) {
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

    let blob_path = storage.toolchain_blob_path(&version, &target);
    if let Err(e) = storage.write_blob(&blob_path, &body).await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("blob write failed: {e}") })),
        )
            .into_response();
    }

    let now = now_rfc3339();
    {
        let mut db = storage.db_mut().await;
        match db
            .toolchains
            .iter_mut()
            .find(|t| t.version == version && t.target == target)
        {
            Some(existing) => {
                existing.rattle_sha256 = rattle_sha;
                existing.antt_sha256 = antt_sha;
                existing.archive_sha256 = actual_sha.clone();
                existing.size_bytes = body.len() as u64;
                existing.published_at = now;
            }
            None => db.toolchains.push(ToolchainRelease {
                version: version.clone(),
                target: target.clone(),
                rattle_sha256: rattle_sha,
                antt_sha256: antt_sha,
                archive_sha256: actual_sha.clone(),
                size_bytes: body.len() as u64,
                downloads: 0,
                published_at: now,
                download_url: format!("/api/v1/toolchains/{version}/{target}/download"),
            }),
        }
    }
    if let Err(resp) = storage.save().await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("save failed: {resp}") })),
        )
            .into_response();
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
    let storage = state.storage.clone();
    let (archive_sha, rattle_sha, blob_path) = {
        let mut db = storage.db_mut().await;
        let Some(t) = db
            .toolchains
            .iter_mut()
            .find(|t| t.version == version && t.target == target)
        else {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "toolchain not found",
                    "version": version,
                    "target": target,
                })),
            )
                .into_response();
        };
        t.downloads += 1;
        let a = t.archive_sha256.clone();
        let r = t.rattle_sha256.clone();
        let p = storage.toolchain_blob_path(&version, &target);
        (a, r, p)
    };
    { let mut db = storage.db_mut().await; db.total_downloads += 1; }
    if let Err(resp) = storage.save().await {
        return (StatusCode::INTERNAL_SERVER_ERROR, format!("save failed: {resp}"))
            .into_response();
    }
    let bytes = match storage.read_blob(&blob_path).await {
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