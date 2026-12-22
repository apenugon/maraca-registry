//! Live Bazel Central Registry (Bzlmod BCR) adapter for `maraca.dev`.
//!
//! Serves every verified Rattle seed in SQLite directly as a Bazel Central Registry
//! (`--registry=https://maraca.dev/bcr`), with zero manual PR lag and cryptographic
//! Subresource Integrity (`sha256-...`) hashes bound to the verified seed tarballs.
//!
//! Endpoints:
//! - `GET /bcr`                                          — Discovery & usage guide (JSON)
//! - `GET /bcr/bazel_registry.json`                      — Standard BCR descriptor
//! - `GET /bcr/modules/:name/metadata.json`              — Module versions & homepage
//! - `GET /bcr/modules/:name/:version/MODULE.bazel`      — Generated Bzlmod manifest
//! - `GET /bcr/modules/:name/:version/source.json`       — Archive URL + SRI integrity hash

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use base64::Engine;
use serde_json::json;

use crate::models::Seed;
use crate::ApiState;

type S = Arc<ApiState>;

/// Convert a 64-character hex SHA-256 digest into a Bazel BCR Subresource Integrity
/// (`sha256-<base64>`) string.
pub fn sha256_hex_to_sri(hex_digest: &str) -> Option<String> {
    let trimmed = hex_digest.trim();
    if trimmed.len() != 64 {
        return None;
    }
    let bytes = hex::decode(trimmed).ok()?;
    if bytes.len() != 32 {
        return None;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(format!("sha256-{b64}"))
}

/// Resolve a `maraca.toml` dependency requirement (e.g. `^0.1`, `>=0.2.0`, `=0.1.0`, `*`)
/// to a concrete published version suitable for `bazel_dep(name = ..., version = ...)`.
pub fn resolve_dep_version(dep_name: &str, version_req: &str, all_seeds: &[Seed]) -> String {
    let req = version_req.trim();
    let cleaned = req
        .trim_start_matches("^")
        .trim_start_matches(">=")
        .trim_start_matches("<=")
        .trim_start_matches('=')
        .trim_start_matches('~')
        .trim();

    if let Some(dep_seed) = all_seeds.iter().find(|s| s.name == dep_name) {
        if !cleaned.is_empty() && cleaned != "*" {
            // Exact match first
            if let Some(v) = dep_seed.versions.iter().rev().find(|v| v.version == cleaned) {
                return v.version.clone();
            }
            // Prefix match (e.g. "^0.1" -> latest "0.1.x")
            let prefix = format!("{cleaned}.");
            if let Some(v) = dep_seed
                .versions
                .iter()
                .rev()
                .find(|v| v.version.starts_with(&prefix))
            {
                return v.version.clone();
            }
        }
        if let Some(latest) = dep_seed.versions.last() {
            return latest.version.clone();
        }
    }

    if cleaned.is_empty() || cleaned == "*" {
        "0.1.0".to_string()
    } else if cleaned.matches('.').count() == 1 {
        format!("{cleaned}.0")
    } else {
        cleaned.to_string()
    }
}

/// `GET /bcr` — Discovery & quickstart JSON for the live `maraca.dev` Bazel Central Registry.
pub async fn bcr_overview(State(state): State<S>) -> Response {
    let seeds = state.storage.list_all_seeds().unwrap_or_default();
    let total_modules = seeds.len();
    let total_versions: usize = seeds.iter().map(|s| s.versions.len()).sum();

    let body = json!({
        "name": "maraca.dev Bazel Central Registry",
        "registry_url": "https://maraca.dev/bcr",
        "protocol": "bazel-bzlmod-bcr",
        "total_modules": total_modules,
        "total_versions": total_versions,
        "bazelrc": [
            "common --registry=https://maraca.dev/bcr",
            "common --registry=https://bcr.bazel.build"
        ],
        "example_module_bazel": "bazel_dep(name = \"tls13\", version = \"0.1.0\")",
        "endpoints": {
            "registry_descriptor": "https://maraca.dev/bcr/bazel_registry.json",
            "module_metadata": "https://maraca.dev/bcr/modules/<name>/metadata.json",
            "module_bazel": "https://maraca.dev/bcr/modules/<name>/<version>/MODULE.bazel",
            "source_json": "https://maraca.dev/bcr/modules/<name>/<version>/source.json"
        }
    });

    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "public, max-age=60")],
        Json(body),
    )
        .into_response()
}

/// `GET /bcr/bazel_registry.json` — Standard BCR root descriptor.
pub async fn bcr_registry_json() -> Response {
    let body = json!({
        "mirrors": [],
        "module_base_path": ""
    });
    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "public, max-age=300")],
        Json(body),
    )
        .into_response()
}

/// `GET /bcr/modules/:name/metadata.json` — Standard BCR per-module metadata.
pub async fn bcr_module_metadata(
    State(state): State<S>,
    Path(name): Path<String>,
) -> Response {
    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": format!("storage error: {e}") })),
            )
                .into_response();
        }
    };

    let Some(seed) = all_seeds.into_iter().find(|s| s.name == name) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("module `{name}` not found in maraca.dev BCR") })),
        )
            .into_response();
    };

    let versions: Vec<&str> = seed.versions.iter().map(|v| v.version.as_str()).collect();
    let repositories: Vec<String> = if seed.repository.trim().is_empty() {
        vec![format!("https://maraca.dev/seeds/{}", seed.name)]
    } else {
        vec![seed.repository.clone()]
    };

    let maintainers = if seed.owner.trim().is_empty() {
        json!([])
    } else {
        json!([{ "name": seed.owner }])
    };

    let body = json!({
        "homepage": format!("https://maraca.dev/seeds/{}", seed.name),
        "maintainers": maintainers,
        "repository": repositories,
        "versions": versions,
        "yanked_versions": {}
    });

    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "public, max-age=60")],
        Json(body),
    )
        .into_response()
}

/// `GET /bcr/modules/:name/:version/MODULE.bazel` — Dynamically generated Bzlmod manifest.
pub async fn bcr_module_bazel(
    State(state): State<S>,
    Path((name, version)): Path<(String, String)>,
) -> Response {
    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("# storage error: {e}\n"),
            )
                .into_response();
        }
    };

    let Some(seed) = all_seeds.iter().find(|s| s.name == name) else {
        return (
            StatusCode::NOT_FOUND,
            format!("# module `{name}` not found\n"),
        )
            .into_response();
    };
    let Some(sv) = seed.versions.iter().find(|v| v.version == version) else {
        return (
            StatusCode::NOT_FOUND,
            format!("# module `{name}` version `{version}` not found\n"),
        )
            .into_response();
    };

    let tier = if sv.verification.proof_tier.is_empty() {
        if sv.verification.proved {
            "verified"
        } else {
            "unproved"
        }
    } else {
        sv.verification.proof_tier.as_str()
    };

    let mut out = String::new();
    out.push_str(&format!(
        "# Generated live by maraca.dev Bazel Central Registry\n\
         # Package: https://maraca.dev/seeds/{}\n\
         # Proof tier: {} (axioms: {}, holes: {}, tests: {}, couplet ONE-LINER: {}/{})\n\n",
        seed.name,
        tier,
        sv.verification.axioms,
        sv.verification.proof_holes,
        sv.verification.tests_passed,
        sv.verification.couplet_one_liners,
        sv.verification.couplet_checked_fns,
    ));

    out.push_str(&format!(
        "module(\n    name = \"{}\",\n    version = \"{}\",\n    compatibility_level = 1,\n)\n",
        seed.name, sv.version
    ));

    let active_deps: Vec<_> = sv.dependencies.iter().filter(|d| !d.optional).collect();
    if !active_deps.is_empty() {
        out.push('\n');
        for dep in active_deps {
            let resolved = resolve_dep_version(&dep.name, &dep.version_req, &all_seeds);
            out.push_str(&format!(
                "bazel_dep(name = \"{}\", version = \"{}\")\n",
                dep.name, resolved
            ));
        }
    }

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        out,
    )
        .into_response()
}

/// `GET /bcr/modules/:name/:version/source.json` — Standard BCR archive source descriptor.
pub async fn bcr_source_json(
    State(state): State<S>,
    Path((name, version)): Path<(String, String)>,
) -> Response {
    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": format!("storage error: {e}") })),
            )
                .into_response();
        }
    };

    let Some(seed) = all_seeds.into_iter().find(|s| s.name == name) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("module `{name}` not found") })),
        )
            .into_response();
    };
    let Some(sv) = seed.versions.into_iter().find(|v| v.version == version) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("module `{name}` version `{version}` not found") })),
        )
            .into_response();
    };

    let integrity = sha256_hex_to_sri(&sv.tarball_sha256).unwrap_or_default();
    let body = json!({
        "type": "archive",
        "url": format!("https://maraca.dev/api/v1/seeds/{}/{}/download", seed.name, sv.version),
        "integrity": integrity,
        "strip_prefix": ""
    });

    (
        StatusCode::OK,
        [(header::CACHE_CONTROL, "public, max-age=300")],
        Json(body),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SeedVersion, Verification};

    #[test]
    fn sri_converts_known_sha256_vector() {
        // SHA-256("") = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
        let sri = sha256_hex_to_sri(
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        )
        .expect("valid sha256 hex");
        assert_eq!(sri, "sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU=");
        assert!(sha256_hex_to_sri("not-a-hash").is_none());
    }

    #[test]
    fn dep_version_resolution_picks_latest_matching() {
        let seeds = vec![Seed {
            name: "json".to_string(),
            kind: "lib".to_string(),
            description: String::new(),
            license: "MIT".to_string(),
            repository: String::new(),
            keywords: vec![],
            downloads: 0,
            readme: String::new(),
            reverse_dependencies: vec![],
            updated_at: String::new(),
            owner: String::new(),
            versions: vec![
                SeedVersion {
                    version: "0.1.0".to_string(),
                    edition: "2026".to_string(),
                    tarball_sha256: String::new(),
                    size_bytes: 0,
                    downloads: 0,
                    published_at: String::new(),
                    dependencies: vec![],
                    verification: Verification::default(),
                },
                SeedVersion {
                    version: "0.1.2".to_string(),
                    edition: "2026".to_string(),
                    tarball_sha256: String::new(),
                    size_bytes: 0,
                    downloads: 0,
                    published_at: String::new(),
                    dependencies: vec![],
                    verification: Verification::default(),
                },
                SeedVersion {
                    version: "0.3.0".to_string(),
                    edition: "2026".to_string(),
                    tarball_sha256: String::new(),
                    size_bytes: 0,
                    downloads: 0,
                    published_at: String::new(),
                    dependencies: vec![],
                    verification: Verification::default(),
                },
            ],
        }];

        assert_eq!(resolve_dep_version("json", "^0.1", &seeds), "0.1.2");
        assert_eq!(resolve_dep_version("json", "=0.1.0", &seeds), "0.1.0");
        assert_eq!(resolve_dep_version("json", "*", &seeds), "0.3.0");
        assert_eq!(resolve_dep_version("missing_pkg", "^0.4", &seeds), "0.4.0");
    }
}
