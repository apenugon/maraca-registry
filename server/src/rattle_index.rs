//! Live `cargo rattle` / RFC `0000-package-index.md` adapter for `maraca.dev`.
//!
//! Serves verified Rattle seeds directly in the append-only JSON Lines package-index
//! format validated by `rattle-foundation/rattle`'s `.github/scripts/crate_index.py`
//! (rules V1–V6), paired with deterministic `.zip` archives that synthesize a valid
//! `Rattle.json` manifest when a seed only ships `maraca.toml` and strip Bazel build
//! files (`BUILD.bazel`, `MODULE.bazel`, `*.bzl`) disallowed by rule V5.
//!
//! Endpoints:
//! - `GET /rattle-index`                                        — Discovery JSON
//! - `GET /rattle-index/config.json`                            — RFC 0000 schema metadata (`{"schema":1}`)
//! - `GET /rattle-index/search.json`                            — `cargo-rattle search` catalog JSON array (ETag + 304)
//! - `GET /rattle-index/hosts.txt`                              — Allowed archive hosts
//! - `GET /rattle-index/reserved.txt`                           — Reserved crate names
//! - `GET /rattle-index/packages/:prefix/:file`                 — Canonical JSON Lines package file (ETag + 304)
//! - `GET /rattle-index/archives/:name/:version/:filename`      — Deterministic `.zip` archive

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use flate2::read::GzDecoder;
use flate2::write::DeflateEncoder;
use flate2::{Compression, Crc};
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::bcr::resolve_dep_version;
use crate::models::{Seed, SeedVersion};
use crate::ApiState;

type S = Arc<ApiState>;

const DEFAULT_OWNER_GITHUB_ID: u64 = 854422;
const DEFAULT_OWNER_GITHUB_LOGIN: &str = "apenugon";

#[derive(Serialize)]
struct GithubOwner {
    id: u64,
    login: String,
}

#[derive(Serialize)]
struct OwnersRecord {
    t: &'static str,
    github: Vec<GithubOwner>,
}

/// Exact field order required by `crate_index.py` `VERSION_KEYS`:
/// `["t", "vers", "url", "sha256", "size", "crates", "requires", "rattle", "description", "license", "repository"]`
#[derive(Serialize)]
struct VersionRecord {
    t: &'static str,
    vers: String,
    url: String,
    sha256: String,
    size: usize,
    crates: Vec<String>,
    requires: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    license: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    repository: Option<String>,
}

#[derive(Serialize)]
struct RattleCrateEntry {
    path: String,
    deps: Vec<String>,
}

#[derive(Serialize)]
struct RattleJsonManifest {
    name: String,
    version: String,
    crates: BTreeMap<String, RattleCrateEntry>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    requires: BTreeMap<String, String>,
}

fn is_bazel_disallowed(part: &str) -> bool {
    let lower = part.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "build"
            | "build.bazel"
            | "module.bazel"
            | "repo.bazel"
            | "workspace"
            | "workspace.bazel"
    ) || lower.ends_with(".bzl")
}

fn is_windows_reserved(part: &str) -> bool {
    if part.starts_with(' ')
        || part.ends_with(' ')
        || part.ends_with('.')
        || part
            .chars()
            .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
    {
        return true;
    }
    let stem = part.split('.').next().unwrap_or("").trim_end_matches(' ');
    let lower = stem.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "con" | "prn" | "aux" | "nul" | "conin$" | "conout$"
    ) {
        return true;
    }
    if lower.len() == 4 && (lower.starts_with("com") || lower.starts_with("lpt")) {
        return lower.as_bytes()[3].is_ascii_digit();
    }
    false
}

fn clean_rel_path(raw: &str, name_vers_prefix: &str) -> Option<String> {
    let trimmed = raw.trim_start_matches("./").trim_start_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for p in trimmed.split('/') {
        if p.is_empty() || p == "." {
            continue;
        }
        if p == ".." {
            return None;
        }
        if p.len() > 64 || !p.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
            return None;
        }
        if p.contains('\\') || is_windows_reserved(p) || is_bazel_disallowed(p) {
            return None;
        }
        parts.push(p);
    }
    if parts.is_empty() {
        return None;
    }
    // Strip a leading `<name>-<vers>` directory if the source tarball already had one.
    if parts[0] == name_vers_prefix {
        parts.remove(0);
    }
    if parts.is_empty() || parts.len().saturating_sub(1) > 16 {
        return None;
    }
    let rel = parts.join("/");
    let full_len = name_vers_prefix.len() + 1 + rel.len();
    if full_len > 200 {
        return None;
    }
    Some(rel)
}

fn sanitize_description(raw: &str) -> Option<String> {
    let mut out = String::with_capacity(raw.len().min(280));
    let mut prev_space = true;
    for ch in raw.chars() {
        let mapped = if ch.is_ascii_graphic() {
            ch
        } else if ch.is_whitespace() {
            ' '
        } else {
            continue;
        };
        if mapped == ' ' {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(mapped);
            prev_space = false;
        }
        if out.len() >= 280 {
            break;
        }
    }
    let trimmed = out.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn sanitize_license(raw: &str) -> String {
    let t = raw.trim();
    if !t.is_empty()
        && t.len() <= 128
        && t.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'+' | b' ' | b'(' | b')'))
    {
        t.to_string()
    } else {
        "Apache-2.0".to_string()
    }
}

fn sanitize_https_url(raw: &str) -> Option<String> {
    let t = raw.trim().trim_end_matches('/');
    let rest = t.strip_prefix("https://")?;
    if rest.is_empty() || t.len() > 1024 || t.contains('?') || t.contains('#') || t.contains(' ') {
        return None;
    }
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
    {
        return None;
    }
    if !path.bytes().all(|b| {
        b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~' | b'%')
    }) {
        return None;
    }
    Some(format!("https://{host}{path}"))
}

fn is_valid_index_name(name: &str) -> bool {
    if !(3..=64).contains(&name.len()) {
        return false;
    }
    let bytes = name.as_bytes();
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_' || *b == b'-')
    {
        return false;
    }
    if matches!(name, "rattle" | "cargo" | "antt" | "std" | "core" | "alloc") {
        return false;
    }
    !is_windows_reserved(name)
}

fn build_requires_map(ver: &SeedVersion, all_seeds: &[Seed]) -> BTreeMap<String, String> {
    let mut requires = BTreeMap::new();
    for dep in &ver.dependencies {
        if dep.optional || !is_valid_index_name(&dep.name) {
            continue;
        }
        let resolved = resolve_dep_version(&dep.name, &dep.version_req, all_seeds);
        requires.insert(dep.name.clone(), resolved);
    }
    requires
}

fn synthesize_rattle_json(
    seed: &Seed,
    ver: &SeedVersion,
    all_seeds: &[Seed],
) -> Vec<u8> {
    let requires = build_requires_map(ver, all_seeds);
    let mut deps = vec!["std".to_string()];
    for dep_name in requires.keys() {
        deps.push(dep_name.clone());
    }
    let mut crates = BTreeMap::new();
    crates.insert(
        seed.name.clone(),
        RattleCrateEntry {
            path: ".".to_string(),
            deps,
        },
    );
    let manifest = RattleJsonManifest {
        name: seed.name.clone(),
        version: ver.version.clone(),
        crates,
        requires,
    };
    let mut s = serde_json::to_string_pretty(&manifest).unwrap_or_else(|_| "{}".to_string());
    s.push('\n');
    s.into_bytes()
}

/// Build a canonical, deterministic ZIP 2.0 archive (passing `crate_index.py` V5 & V6):
/// - single prefix `{name}-{version}/`
/// - sorted entries, case-insensitive deduplicated, no file/dir conflicts
/// - zero Zip64, zero extra fields, zero archive/entry comments, fixed DOS timestamp
/// - strips Bazel build files and synthesizes `Rattle.json` if absent
pub fn build_deterministic_zip(
    seed: &Seed,
    ver: &SeedVersion,
    tar_gz_bytes: &[u8],
    all_seeds: &[Seed],
) -> anyhow::Result<Vec<u8>> {
    let prefix = format!("{}-{}", seed.name, ver.version);
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut seen_folded: BTreeSet<String> = BTreeSet::new();

    let gz = GzDecoder::new(tar_gz_bytes);
    let mut archive = tar::Archive::new(gz);
    for entry_res in archive.entries()? {
        let mut entry = entry_res?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let raw_path = entry.path()?.to_string_lossy().into_owned();
        let Some(rel) = clean_rel_path(&raw_path, &prefix) else {
            continue;
        };
        let folded = rel.to_ascii_lowercase();
        if !seen_folded.insert(folded) {
            continue;
        }
        let mut content = Vec::new();
        entry.read_to_end(&mut content)?;
        files.insert(rel, content);
    }

    // Ensure `{prefix}/Rattle.json` is present and consistent with the index record.
    let manifest_bytes = synthesize_rattle_json(seed, ver, all_seeds);
    files.insert("Rattle.json".to_string(), manifest_bytes);

    // Prevent file-vs-directory conflicts (e.g., if both `a` and `a/b` existed).
    let all_keys: Vec<String> = files.keys().cloned().collect();
    let mut conflict_keys = Vec::new();
    for k in &all_keys {
        let dir_prefix = format!("{}/", k.to_ascii_lowercase());
        if all_keys
            .iter()
            .any(|other| other.to_ascii_lowercase().starts_with(&dir_prefix))
        {
            conflict_keys.push(k.clone());
        }
    }
    for k in conflict_keys {
        files.remove(&k);
    }

    let mut out: Vec<u8> = Vec::with_capacity(tar_gz_bytes.len() * 2 + 1024);
    struct CentralMeta {
        name_bytes: Vec<u8>,
        crc: u32,
        csize: u32,
        usize_bytes: u32,
        local_offset: u32,
        method: u16,
    }
    let mut central: Vec<CentralMeta> = Vec::with_capacity(files.len());

    const DOS_TIME: u16 = 0;
    const DOS_DATE: u16 = 0x0021; // 1980-01-01
    const VERSION_MADE_BY: u16 = (3 << 8) | 20; // Unix, ZIP 2.0
    const VERSION_NEEDED: u16 = 20;
    const UNIX_REG_FILE_ATTR: u32 = 0o100644 << 16;

    for (rel, data) in files {
        let full_name = format!("{prefix}/{rel}");
        let name_bytes = full_name.into_bytes();

        let mut hasher = Crc::new();
        hasher.update(&data);
        let crc = hasher.sum();

        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(&data)?;
        let deflated = enc.finish()?;

        let (method, payload): (u16, &[u8]) = if deflated.len() < data.len() {
            (8, &deflated)
        } else {
            (0, &data)
        };

        let local_offset = u32::try_from(out.len())?;
        let csize = u32::try_from(payload.len())?;
        let usize_bytes = u32::try_from(data.len())?;
        let name_len = u16::try_from(name_bytes.len())?;

        // Local file header (30 bytes + name)
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&VERSION_NEEDED.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&csize.to_le_bytes());
        out.extend_from_slice(&usize_bytes.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(&name_bytes);
        out.extend_from_slice(payload);

        central.push(CentralMeta {
            name_bytes,
            crc,
            csize,
            usize_bytes,
            local_offset,
            method,
        });
    }

    let cd_offset = u32::try_from(out.len())?;
    for m in &central {
        let name_len = u16::try_from(m.name_bytes.len())?;
        out.extend_from_slice(b"PK\x01\x02");
        out.extend_from_slice(&VERSION_MADE_BY.to_le_bytes());
        out.extend_from_slice(&VERSION_NEEDED.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&m.method.to_le_bytes());
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&m.crc.to_le_bytes());
        out.extend_from_slice(&m.csize.to_le_bytes());
        out.extend_from_slice(&m.usize_bytes.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(&0u16.to_le_bytes()); // comment len
        out.extend_from_slice(&0u16.to_le_bytes()); // disk start
        out.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        out.extend_from_slice(&UNIX_REG_FILE_ATTR.to_le_bytes());
        out.extend_from_slice(&m.local_offset.to_le_bytes());
        out.extend_from_slice(&m.name_bytes);
    }
    let cd_size = u32::try_from(out.len())? - cd_offset;
    let total_entries = u16::try_from(central.len())?;

    // End of central directory record (22 bytes)
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes()); // disk
    out.extend_from_slice(&0u16.to_le_bytes()); // cd disk
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len

    Ok(out)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

fn is_valid_semver3(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    parts.iter().all(|p| {
        !p.is_empty()
            && p.len() <= 9
            && p.bytes().all(|b| b.is_ascii_digit())
            && !(p.len() > 1 && p.starts_with('0'))
    })
}

fn expected_prefix(name: &str) -> String {
    name.chars().take(2).collect()
}

/// Check if `If-None-Match` matches a strong quoted ETag (handles `*`, weak `W/`, and comma-separated lists).
fn etag_matches(headers: &HeaderMap, etag: &str) -> bool {
    let Some(val) = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let target = etag.trim_start_matches("W/");
    val.split(',').any(|part| {
        let p = part.trim();
        p == "*" || p == etag || p.trim_start_matches("W/") == target
    })
}

/// Catch-all 404 for unknown paths under `/rattle-index/*` so CLI tools receive
/// HTTP 404 rather than the SPA HTML.
pub async fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "not found\n",
    )
        .into_response()
}

/// `GET /rattle-index/config.json` — RFC 0000 schema version (`{"schema":1}`).
pub async fn index_config(headers: HeaderMap) -> Response {
    const BODY: &str = "{\"schema\":1}\n";
    let etag = format!("\"{}\"", sha256_hex(BODY.as_bytes()));
    if etag_matches(&headers, &etag) {
        return (
            StatusCode::NOT_MODIFIED,
            [
                (header::ETAG, etag),
                (header::CACHE_CONTROL, "public, max-age=300".to_string()),
            ],
        )
            .into_response();
    }
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8".to_string()),
            (header::ETAG, etag),
            (header::CACHE_CONTROL, "public, max-age=300".to_string()),
        ],
        BODY,
    )
        .into_response()
}

/// `GET /rattle-index/hosts.txt` — RFC 0000 allowed download host list.
pub async fn index_hosts(headers: HeaderMap) -> Response {
    const BODY: &str = "maraca.dev\n";
    let etag = format!("\"{}\"", sha256_hex(BODY.as_bytes()));
    if etag_matches(&headers, &etag) {
        return (
            StatusCode::NOT_MODIFIED,
            [
                (header::ETAG, etag),
                (header::CACHE_CONTROL, "public, max-age=300".to_string()),
            ],
        )
            .into_response();
    }
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8".to_string()),
            (header::ETAG, etag),
            (header::CACHE_CONTROL, "public, max-age=300".to_string()),
        ],
        BODY,
    )
        .into_response()
}

/// `GET /rattle-index/reserved.txt` — RFC 0000 reserved package names.
pub async fn index_reserved(headers: HeaderMap) -> Response {
    const BODY: &str = "rattle\ncargo\nantt\nstd\ncore\nalloc\n";
    let etag = format!("\"{}\"", sha256_hex(BODY.as_bytes()));
    if etag_matches(&headers, &etag) {
        return (
            StatusCode::NOT_MODIFIED,
            [
                (header::ETAG, etag),
                (header::CACHE_CONTROL, "public, max-age=300".to_string()),
            ],
        )
            .into_response();
    }
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8".to_string()),
            (header::ETAG, etag),
            (header::CACHE_CONTROL, "public, max-age=300".to_string()),
        ],
        BODY,
    )
        .into_response()
}

#[derive(Serialize)]
struct SearchEntry {
    name: String,
    version: String,
    yanked: bool,
    description: String,
}

fn parse_semver3(v: &str) -> Option<(u64, u64, u64)> {
    if !is_valid_semver3(v) {
        return None;
    }
    let mut it = v.split('.');
    let major = it.next()?.parse().ok()?;
    let minor = it.next()?.parse().ok()?;
    let patch = it.next()?.parse().ok()?;
    Some((major, minor, patch))
}

/// `GET /rattle-index/search.json` — Catalog array consumed by `cargo-rattle search`.
///
/// Each object has the four required fields: `name`, `version` (newest non-yanked),
/// `yanked`, and `description`. Supports strong SHA-256 `ETag` / `304 Not Modified`.
pub async fn index_search(State(state): State<S>, headers: HeaderMap) -> Response {
    let mut all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("db error: {e}\n"),
            )
                .into_response();
        }
    };
    all_seeds.sort_by(|a, b| a.name.cmp(&b.name));

    let mut entries: Vec<SearchEntry> = Vec::with_capacity(all_seeds.len());
    for seed in &all_seeds {
        if seed.kind == "root" || !is_valid_index_name(&seed.name) {
            continue;
        }
        let newest = seed
            .versions
            .iter()
            .filter_map(|v| {
                let key = parse_semver3(&v.version)?;
                if build_requires_map(v, &all_seeds).len() > 32 {
                    return None;
                }
                let blob = state.storage.seed_blob_path(&seed.name, &v.version);
                if blob.exists() {
                    Some((key, v.version.as_str()))
                } else {
                    None
                }
            })
            .max_by_key(|(k, _)| *k);

        let Some((_, ver)) = newest else {
            continue;
        };
        entries.push(SearchEntry {
            name: seed.name.clone(),
            version: ver.to_string(),
            yanked: false,
            description: sanitize_description(&seed.description).unwrap_or_default(),
        });
    }

    let body = match serde_json::to_string(&entries) {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("json error: {e}\n"),
            )
                .into_response();
        }
    };

    let etag = format!("\"{}\"", sha256_hex(body.as_bytes()));
    if etag_matches(&headers, &etag) {
        return (
            StatusCode::NOT_MODIFIED,
            [
                (header::ETAG, etag),
                (header::CACHE_CONTROL, "public, max-age=60".to_string()),
            ],
        )
            .into_response();
    }

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8".to_string()),
            (header::ETAG, etag),
            (header::CACHE_CONTROL, "public, max-age=60".to_string()),
        ],
        body,
    )
        .into_response()
}

/// `GET /rattle-index` — Discovery metadata for `cargo rattle` / RFC 0000 clients.
pub async fn index_overview(State(state): State<S>) -> Response {
    let seeds = state.storage.list_all_seeds().unwrap_or_default();
    let lib_count = seeds.iter().filter(|s| s.kind != "root").count();
    Json(json!({
        "format": "rattle-package-index-v1",
        "schema": 1,
        "rfc": "0000-package-index.md",
        "host": "maraca.dev",
        "packages_served": lib_count,
        "config_url": "https://maraca.dev/rattle-index/config.json",
        "search_url": "https://maraca.dev/rattle-index/search.json",
        "hosts_url": "https://maraca.dev/rattle-index/hosts.txt",
        "reserved_url": "https://maraca.dev/rattle-index/reserved.txt",
        "etag_304": true,
        "package_url_template": "https://maraca.dev/rattle-index/packages/{first_two_chars}/{name}.json",
        "archive_url_template": "https://maraca.dev/rattle-index/archives/{name}/{version}/{name}-{version}.zip",
        "pilot_packages": [
            "https://maraca.dev/rattle-index/packages/sh/sha256.json",
            "https://maraca.dev/rattle-index/packages/hm/hmac.json",
            "https://maraca.dev/rattle-index/packages/ba/base64.json",
            "https://maraca.dev/rattle-index/packages/he/hex.json",
            "https://maraca.dev/rattle-index/packages/js/json.json",
            "https://maraca.dev/rattle-index/packages/me/merm_core.json"
        ],
        "notes": "Canonical append-only JSON Lines records paired with deterministic ZIP 2.0 archives containing synthesized Rattle.json manifests and zero Bazel files (V1-V6 compliant, sparse ETag/304 support)."
    }))
    .into_response()
}

/// `GET /rattle-index/packages/:prefix/:file` — Canonical JSON Lines package file.
pub async fn package_index_file(
    State(state): State<S>,
    headers: HeaderMap,
    Path((prefix, file)): Path<(String, String)>,
) -> Response {
    let Some(name) = file.strip_suffix(".json") else {
        return (StatusCode::NOT_FOUND, "not found\n").into_response();
    };
    if !is_valid_index_name(name) || prefix != expected_prefix(name) {
        return (StatusCode::NOT_FOUND, "not found\n").into_response();
    }

    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("db error: {e}\n"),
            )
                .into_response();
        }
    };
    let Some(seed) = all_seeds
        .iter()
        .find(|s| s.name == name && s.kind != "root")
    else {
        return (StatusCode::NOT_FOUND, "package not found\n").into_response();
    };

    let mut out = String::new();
    let owners = OwnersRecord {
        t: "owners",
        github: vec![GithubOwner {
            id: DEFAULT_OWNER_GITHUB_ID,
            login: DEFAULT_OWNER_GITHUB_LOGIN.to_string(),
        }],
    };
    if let Ok(line) = serde_json::to_string(&owners) {
        out.push_str(&line);
        out.push('\n');
    }

    let desc = sanitize_description(&seed.description);
    let license = sanitize_license(&seed.license);
    let repo = sanitize_https_url(&seed.repository);

    let mut seen_vers: BTreeSet<String> = BTreeSet::new();
    let mut emitted_any = false;
    for ver in &seed.versions {
        if !is_valid_semver3(&ver.version) || !seen_vers.insert(ver.version.clone()) {
            continue;
        }
        let requires = build_requires_map(ver, &all_seeds);
        if requires.len() > 32 {
            continue;
        }
        let blob_path = state.storage.seed_blob_path(&seed.name, &ver.version);
        let Ok(tar_gz) = std::fs::read(&blob_path) else {
            continue;
        };
        let Ok(zip_bytes) = build_deterministic_zip(seed, ver, &tar_gz, &all_seeds) else {
            continue;
        };
        let rec = VersionRecord {
            t: "version",
            vers: ver.version.clone(),
            url: format!(
                "https://maraca.dev/rattle-index/archives/{}/{}/{}-{}.zip",
                seed.name, ver.version, seed.name, ver.version
            ),
            sha256: sha256_hex(&zip_bytes),
            size: zip_bytes.len(),
            crates: vec![seed.name.clone()],
            requires,
            description: desc.clone(),
            license: license.clone(),
            repository: repo.clone(),
        };
        if let Ok(line) = serde_json::to_string(&rec) {
            out.push_str(&line);
            out.push('\n');
            emitted_any = true;
        }
    }

    if !emitted_any {
        return (StatusCode::NOT_FOUND, "no compatible versions\n").into_response();
    }

    let etag = format!("\"{}\"", sha256_hex(out.as_bytes()));
    if etag_matches(&headers, &etag) {
        return (
            StatusCode::NOT_MODIFIED,
            [
                (header::ETAG, etag),
                (header::CACHE_CONTROL, "public, max-age=60".to_string()),
            ],
        )
            .into_response();
    }

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/x-ndjson; charset=utf-8".to_string()),
            (header::ETAG, etag),
            (header::CACHE_CONTROL, "public, max-age=60".to_string()),
        ],
        out,
    )
        .into_response()
}

/// `GET /rattle-index/archives/:name/:version/:filename` — Deterministic ZIP archive.
pub async fn package_archive_zip(
    State(state): State<S>,
    headers: HeaderMap,
    Path((name, version, filename)): Path<(String, String, String)>,
) -> Response {
    let expected_name = format!("{name}-{version}.zip");
    if filename != expected_name {
        return (StatusCode::NOT_FOUND, "archive not found\n").into_response();
    }

    let all_seeds = match state.storage.list_all_seeds() {
        Ok(s) => s,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("db error: {e}\n"),
            )
                .into_response();
        }
    };
    let Some(seed) = all_seeds
        .iter()
        .find(|s| s.name == name && s.kind != "root")
    else {
        return (StatusCode::NOT_FOUND, "package not found\n").into_response();
    };
    let Some(ver) = seed.versions.iter().find(|v| v.version == version) else {
        return (StatusCode::NOT_FOUND, "version not found\n").into_response();
    };

    let blob_path = state.storage.seed_blob_path(&seed.name, &ver.version);
    let Ok(tar_gz) = std::fs::read(&blob_path) else {
        return (StatusCode::NOT_FOUND, "archive blob missing\n").into_response();
    };

    let zip_bytes = match build_deterministic_zip(seed, ver, &tar_gz, &all_seeds) {
        Ok(z) => z,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("zip repack error: {e}\n"),
            )
                .into_response();
        }
    };

    // Count archive downloads using the same privacy-preserving counter (no IP/UA tracking),
    // skipping internal health/audit requests carrying `X-Maraca-Internal`.
    if headers.contains_key("x-maraca-internal") {
        let _ = state
            .storage
            .record_internal_seed_download(&seed.name, &ver.version);
    } else {
        let _ = state.storage.bump_seed_download(&seed.name, &ver.version);
    }

    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/zip"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        zip_bytes,
    )
        .into_response()
}
