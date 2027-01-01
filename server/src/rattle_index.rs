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

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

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
use crate::storage::Storage;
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

/// Exact field order required by `crate_index.py` `VERSION_KEYS` per RFC #723 + RFC #879:
/// `["t", "vers", "from", "url", "sha256", "size", "crates", "requires", "description", "license", "repository", "imported"]`
#[derive(Serialize)]
struct VersionRecord {
    t: &'static str,
    vers: String,
    from: String,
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
    /// RFC #879: strictly boolean `true` when mirrored/imported by someone other than
    /// the upstream repository owner, omitted once author-owned or claimed via OIDC.
    #[serde(skip_serializing_if = "Option::is_none")]
    imported: Option<bool>,
}

/// Returns `true` when a seed is an unclaimed mirror of a third-party repository
/// (RFC #879 `"imported": true`). Returns `false` for first-party `apenugon` seeds
/// and for any seed owned or claimed by its upstream maintainer.
fn is_imported_seed(seed: &Seed) -> bool {
    let is_mirror_owner = seed.owner.is_empty() || seed.owner == "maraca-official";
    if !is_mirror_owner {
        return false;
    }
    let repo = seed.repository.trim();
    if repo.is_empty() {
        return false;
    }
    let lower = repo.to_ascii_lowercase();
    !lower.starts_with("https://github.com/apenugon/")
        && !lower.starts_with("http://github.com/apenugon/")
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
    if matches!(name, "rattle" | "cargo" | "antt" | "access" | "alloc" | "core" | "global" | "heap" | "os" | "std") {
        return false;
    }
    // RFC 0000 (#972): flat index package names cannot have trailing underscores/dashes or
    // consecutive underscores (with `-` counting as `_`), reserving `__` for owners and `___` for crates.
    let norm = name.replace('-', "_");
    if norm.ends_with('_') || norm.contains("__") {
        return false;
    }
    !is_windows_reserved(name)
}

/// Derive the canonical RFC 0000 `from` address for a seed.
/// Per RFC #723: always use `maraca.dev/seeds/{name}` as the canonical form.
fn derive_from_address(seed_name: &str) -> String {
    format!("maraca.dev/seeds/{}", seed_name)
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

fn crate_name_for(pkg_name: &str) -> String {
    pkg_name.replace('-', "_")
}

/// RFC 0000 (#965, #972) crate name validation matching `crate_index.py::_crate_ok`:
/// `[a-z][a-z0-9_]*` (1..=64 chars), not a Windows device or one of the 7 core std
/// crates (when distinct from `pkg_name.replace('-', '_')`), and if it contains `___`
/// it must begin with `{own_crate}___` followed by a valid non-empty suffix.
fn is_valid_crate_name(crate_name: &str, pkg_name: &str) -> bool {
    if crate_name.is_empty() || crate_name.len() > 64 {
        return false;
    }
    let bytes = crate_name.as_bytes();
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
    {
        return false;
    }
    let own_crate = crate_name_for(pkg_name);
    if crate_name != own_crate {
        if is_windows_reserved(crate_name)
            || matches!(
                crate_name,
                "access" | "alloc" | "core" | "global" | "heap" | "os" | "std"
            )
        {
            return false;
        }
        if crate_name.contains("___") {
            let prefix = format!("{own_crate}___");
            let Some(tail) = crate_name.strip_prefix(&prefix) else {
                return false;
            };
            if tail.is_empty()
                || tail.starts_with('_')
                || tail.ends_with('_')
                || tail.contains("__")
            {
                return false;
            }
        }
    }
    true
}

/// Extract `crate_name = "..."` from `[package]`, `[seed]`, or `[build]` in `maraca.toml` / `Seed.toml`.
fn extract_crate_name_from_toml(text: &str) -> Option<String> {
    let mut in_sec = false;
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let sec = line.trim_matches(&['[', ']'][..]).trim();
            in_sec = matches!(sec, "package" | "seed" | "build");
            continue;
        }
        if !in_sec {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "crate_name" {
                let unquoted = v.trim().trim_matches('"').trim_matches('\'').trim();
                if !unquoted.is_empty() {
                    return Some(unquoted.to_string());
                }
            }
        }
    }
    None
}

fn resolve_crate_name_from_files(pkg_name: &str, files: &BTreeMap<String, Vec<u8>>) -> String {
    for manifest_name in ["maraca.toml", "Seed.toml"] {
        if let Some(bytes) = files.get(manifest_name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                if let Some(cn) = extract_crate_name_from_toml(text) {
                    if is_valid_crate_name(&cn, pkg_name) {
                        return cn;
                    }
                }
            }
        }
    }
    crate_name_for(pkg_name)
}

fn dep_crate_name_cache() -> &'static Mutex<HashMap<PathBuf, String>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Resolve the effective Rattle crate name for a published dependency `(dep_name, dep_ver)`
/// by reading `crate_name` from its stored tarball's `maraca.toml` / `Seed.toml` (cached by blob path).
fn resolve_dep_crate_name(storage: &Storage, dep_name: &str, dep_ver: &str) -> String {
    let blob_path = storage.seed_blob_path(dep_name, dep_ver);
    if let Ok(guard) = dep_crate_name_cache().lock() {
        if let Some(cached) = guard.get(&blob_path) {
            return cached.clone();
        }
    }
    let resolved = (|| -> Option<String> {
        let tar_gz = std::fs::read(&blob_path).ok()?;
        let prefix = format!("{dep_name}-{dep_ver}");
        let gz = GzDecoder::new(&tar_gz[..]);
        let mut archive = tar::Archive::new(gz);
        let mut seed_toml_fallback: Option<String> = None;
        for entry_res in archive.entries().ok()? {
            let mut entry = entry_res.ok()?;
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let raw_path = entry.path().ok()?.to_string_lossy().into_owned();
            let Some(rel) = clean_rel_path(&raw_path, &prefix) else {
                continue;
            };
            if rel == "maraca.toml" || rel == "Seed.toml" {
                let mut content = Vec::new();
                if entry.read_to_end(&mut content).is_ok() {
                    if let Ok(text) = std::str::from_utf8(&content) {
                        if let Some(cn) = extract_crate_name_from_toml(text) {
                            if is_valid_crate_name(&cn, dep_name) {
                                if rel == "maraca.toml" {
                                    return Some(cn);
                                }
                                seed_toml_fallback = Some(cn);
                            }
                        }
                    }
                }
            }
        }
        seed_toml_fallback
    })()
    .unwrap_or_else(|| crate_name_for(dep_name));

    if blob_path.exists() {
        if let Ok(mut guard) = dep_crate_name_cache().lock() {
            guard.insert(blob_path, resolved.clone());
        }
    }
    resolved
}

fn resolve_dep_crate_map(
    storage: &Storage,
    requires: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for (dep_name, dep_ver) in requires {
        map.insert(
            dep_name.clone(),
            resolve_dep_crate_name(storage, dep_name, dep_ver),
        );
    }
    map
}

fn synthesize_rattle_json(
    seed: &Seed,
    ver: &SeedVersion,
    all_seeds: &[Seed],
    self_crate_name: &str,
    dep_crate_names: &BTreeMap<String, String>,
) -> Vec<u8> {
    let requires = build_requires_map(ver, all_seeds);
    let mut deps = vec!["std".to_string()];
    for dep_name in requires.keys() {
        let dep_crate = dep_crate_names
            .get(dep_name)
            .cloned()
            .unwrap_or_else(|| crate_name_for(dep_name));
        if dep_crate != self_crate_name && !deps.contains(&dep_crate) {
            deps.push(dep_crate);
        }
    }
    let mut crates = BTreeMap::new();
    crates.insert(
        self_crate_name.to_string(),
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
/// - strips Bazel build files and synthesizes `Rattle.json` using `maraca.toml`'s `crate_name`
pub fn build_deterministic_zip(
    seed: &Seed,
    ver: &SeedVersion,
    tar_gz_bytes: &[u8],
    all_seeds: &[Seed],
) -> anyhow::Result<Vec<u8>> {
    let (zip_bytes, _) = build_deterministic_zip_with_crates(
        seed,
        ver,
        tar_gz_bytes,
        all_seeds,
        &BTreeMap::new(),
    )?;
    Ok(zip_bytes)
}

/// Same as [`build_deterministic_zip`], additionally resolving dependency crate names
/// from `dep_crate_names` (package name -> effective crate name) and returning the
/// package's own effective crate name so `VersionRecord.crates` matches `Rattle.json`.
pub fn build_deterministic_zip_with_crates(
    seed: &Seed,
    ver: &SeedVersion,
    tar_gz_bytes: &[u8],
    all_seeds: &[Seed],
    dep_crate_names: &BTreeMap<String, String>,
) -> anyhow::Result<(Vec<u8>, String)> {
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

    // Resolve effective crate name from maraca.toml / Seed.toml (`crate_name = "..."`)
    // and ensure `{prefix}/Rattle.json` is present and consistent with the index record.
    let effective_crate_name = resolve_crate_name_from_files(&seed.name, &files);
    let manifest_bytes =
        synthesize_rattle_json(seed, ver, all_seeds, &effective_crate_name, dep_crate_names);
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

    Ok((out, effective_crate_name))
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

const RESERVED_NAMES_BODY: &str = "rattle\ncargo\nantt\naccess\nalloc\ncore\nglobal\nheap\nos\nstd\n";

/// `GET /rattle-index/reserved.txt` — RFC 0000 reserved package names.
pub async fn index_reserved(headers: HeaderMap) -> Response {
    let etag = format!("\"{}\"", sha256_hex(RESERVED_NAMES_BODY.as_bytes()));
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
        RESERVED_NAMES_BODY,
    )
        .into_response()
}

#[derive(Serialize)]
struct SearchEntry {
    name: String,
    from: String,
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
            from: derive_from_address(&seed.name),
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
        "rfc_879_imported": true,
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
    let imported = if is_imported_seed(seed) {
        Some(true)
    } else {
        None
    };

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
        let dep_crate_names = resolve_dep_crate_map(&state.storage, &requires);
        let Ok((zip_bytes, effective_crate_name)) =
            build_deterministic_zip_with_crates(seed, ver, &tar_gz, &all_seeds, &dep_crate_names)
        else {
            continue;
        };
        let rec = VersionRecord {
            t: "version",
            vers: ver.version.clone(),
            from: derive_from_address(&seed.name),
            url: format!(
                "https://maraca.dev/rattle-index/archives/{}/{}/{}-{}.zip",
                seed.name, ver.version, seed.name, ver.version
            ),
            sha256: sha256_hex(&zip_bytes),
            size: zip_bytes.len(),
            crates: vec![effective_crate_name],
            requires,
            description: desc.clone(),
            license: license.clone(),
            repository: repo.clone(),
            imported,
        };
        // RFC 0000 (#978): published index records enforce <= 64 chars per crate name.
        if rec.crates.iter().any(|c| c.len() > 64) {
            continue;
        }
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

    let requires = build_requires_map(ver, &all_seeds);
    let dep_crate_names = resolve_dep_crate_map(&state.storage, &requires);
    let (zip_bytes, _) = match build_deterministic_zip_with_crates(
        seed,
        ver,
        &tar_gz,
        &all_seeds,
        &dep_crate_names,
    ) {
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Verification;
    use std::io::Write;

    fn make_seed(name: &str) -> Seed {
        Seed {
            name: name.to_string(),
            kind: "library".to_string(),
            description: format!("Test package {}", name),
            license: "Apache-2.0".to_string(),
            repository: format!("https://github.com/example/{}", name),
            keywords: vec![],
            downloads: 0,
            readme: String::new(),
            reverse_dependencies: vec![],
            versions: vec![SeedVersion {
                version: "1.0.0".to_string(),
                edition: "2021".to_string(),
                tarball_sha256: "abc123".to_string(),
                size_bytes: 1024,
                downloads: 0,
                published_at: "2025-01-01T00:00:00Z".to_string(),
                dependencies: vec![],
                verification: Verification::default(),
            }],
            updated_at: "2025-01-01T00:00:00Z".to_string(),
            owner: "test".to_string(),
        }
    }

    fn create_test_tarball(seed: &Seed) -> Vec<u8> {
        let prefix = format!("{}-{}", seed.name, seed.versions[0].version);
        let mut buf: Vec<u8> = Vec::new();

        {
            let mut builder = tar::Builder::new(&mut buf);

            // Add a README
            let readme = b"# Test Package\nThis is a test package.\n";
            let mut hdr = tar::Header::new_gnu();
            hdr.set_path(format!("{}/README.md", prefix)).unwrap();
            hdr.set_size(readme.len() as u64);
            hdr.set_mode(0o644);
            hdr.set_cksum();
            builder.append_data(&mut hdr, &format!("{}/README.md", prefix), &readme[..]).unwrap();

            // Add BUILD.bazel (should be stripped)
            let bazel = b"cc_library(name = \"main\")\n";
            let mut hdr = tar::Header::new_gnu();
            hdr.set_path(format!("{}/BUILD.bazel", prefix)).unwrap();
            hdr.set_size(bazel.len() as u64);
            hdr.set_mode(0o644);
            hdr.set_cksum();
            builder.append_data(&mut hdr, &format!("{}/BUILD.bazel", prefix), &bazel[..]).unwrap();

            // Add a source file
            let src = b"fn main() {}\n";
            let mut hdr = tar::Header::new_gnu();
            hdr.set_path(format!("{}/main.rs", prefix)).unwrap();
            hdr.set_size(src.len() as u64);
            hdr.set_mode(0o644);
            hdr.set_cksum();
            builder.append_data(&mut hdr, &format!("{}/main.rs", prefix), &src[..]).unwrap();

            builder.finish().unwrap();
        }

        // Gzip-compress the tarball
        let mut gz_encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz_encoder.write_all(&buf).unwrap();
        gz_encoder.finish().unwrap()
    }

    #[test]
    fn test_is_valid_index_name_accepts() {
        assert!(is_valid_index_name("bech32"));
        assert!(is_valid_index_name("aho_corasick"));
        assert!(is_valid_index_name("foo-bar"));
        assert!(is_valid_index_name("test"));
        assert!(is_valid_index_name("my_package"));
    }

    #[test]
    fn test_is_valid_index_name_rejects_length() {
        assert!(!is_valid_index_name("ab")); // too short (2 chars)
        assert!(!is_valid_index_name("am")); // 2 chars
        assert!(!is_valid_index_name("xz")); // 2 chars
    }

    #[test]
    fn test_is_valid_index_name_rejects_reserved() {
        assert!(!is_valid_index_name("rattle"));
        assert!(!is_valid_index_name("cargo"));
        assert!(!is_valid_index_name("antt"));
        assert!(!is_valid_index_name("access"));
        assert!(!is_valid_index_name("alloc"));
        assert!(!is_valid_index_name("core"));
        assert!(!is_valid_index_name("global"));
        assert!(!is_valid_index_name("heap"));
        assert!(!is_valid_index_name("os"));
        assert!(!is_valid_index_name("std"));
    }

    #[test]
    fn test_reserved_index_body_matches_spec() {
        // RFC 0000 V2 + rattle#706: reserved.txt holds 3 tool names + 7 core std crates,
        // each terminated with \n, no blank lines, and leaves optional library crates free.
        assert!(RESERVED_NAMES_BODY.ends_with('\n'), "reserved.txt must end with newline");
        let lines: Vec<&str> = RESERVED_NAMES_BODY.lines().collect();
        assert_eq!(lines.len(), 10, "reserved.txt must have exactly 10 entries");
        for &line in &lines {
            assert!(!line.is_empty(), "no blank lines allowed in reserved.txt");
            assert!(!is_valid_index_name(line), "reserved entry `{line}` must be rejected");
        }
        for required in ["rattle", "cargo", "antt", "access", "alloc", "core", "global", "heap", "os", "std"] {
            assert!(lines.contains(&required), "reserved.txt missing `{required}`");
        }
        for optional in ["arena", "bump", "gpu", "half"] {
            assert!(!lines.contains(&optional), "optional library crate `{optional}` must stay free");
        }
    }

    #[test]
    fn test_reserved_index_no_optional_crates() {
        // rattle#706 settled: arena, bump, gpu, half are FREE to use (not reserved)
        let reserved_names = ["rattle", "cargo", "antt", "access", "alloc", "core", "global", "heap", "os", "std"];
        let free_names = ["arena", "bump", "gpu", "half"];
        
        // Reserved names should be rejected
        for name in reserved_names {
            assert!(!is_valid_index_name(name), "reserved name {} should be invalid", name);
        }
        
        // Optional library crates should be accepted
        for name in free_names {
            assert!(is_valid_index_name(name), "free crate {} should be valid", name);
        }
    }

    #[test]
    fn test_is_valid_index_name_rejects_uppercase() {
        assert!(!is_valid_index_name("Test"));
        assert!(!is_valid_index_name("PACKAGE"));
        assert!(!is_valid_index_name("MyPackage"));
    }

    #[test]
    fn test_is_valid_index_name_rejects_leading_digit() {
        assert!(!is_valid_index_name("1package"));
        assert!(!is_valid_index_name("9lib"));
    }

    #[test]
    fn test_is_valid_index_name_rejects_windows_devices() {
        assert!(!is_valid_index_name("con"));
        assert!(!is_valid_index_name("nul"));
        assert!(!is_valid_index_name("com1"));
        assert!(!is_valid_index_name("lpt9"));
        assert!(!is_valid_index_name("aux"));
        assert!(!is_valid_index_name("prn"));
    }

    #[test]
    fn test_derive_from_address() {
        assert_eq!(derive_from_address("bech32"), "maraca.dev/seeds/bech32");
        assert_eq!(derive_from_address("aho_corasick"), "maraca.dev/seeds/aho_corasick");
        assert_eq!(derive_from_address("foo-bar"), "maraca.dev/seeds/foo-bar");
    }

    #[test]
    fn test_version_record_serialization_key_order() {
        let seed = make_seed("bech32");
        let ver = &seed.versions[0];
        let tar_gz = create_test_tarball(&seed);
        let all_seeds = vec![seed.clone()];

        let zip_bytes = build_deterministic_zip(&seed, ver, &tar_gz, &all_seeds).unwrap();
        let rec = VersionRecord {
            t: "version",
            vers: ver.version.clone(),
            from: derive_from_address(&seed.name),
            url: format!(
                "https://maraca.dev/rattle-index/archives/{}/{}/{}-{}.zip",
                seed.name, ver.version, seed.name, ver.version
            ),
            sha256: sha256_hex(&zip_bytes),
            size: zip_bytes.len(),
            crates: vec![seed.name.clone()],
            requires: BTreeMap::new(),
            description: Some("Test package".to_string()),
            license: "Apache-2.0".to_string(),
            repository: Some("https://github.com/example/bech32".to_string()),
            imported: None,
        };

        let json_str = serde_json::to_string(&rec).unwrap();
        // Verify RFC 0000 order by checking key positions in the JSON string
        let t_pos = json_str.find("\"t\"").unwrap();
        let vers_pos = json_str.find("\"vers\"").unwrap();
        let from_pos = json_str.find("\"from\"").unwrap();
        let url_pos = json_str.find("\"url\"").unwrap();
        let sha256_pos = json_str.find("\"sha256\"").unwrap();
        let size_pos = json_str.find("\"size\"").unwrap();
        let crates_pos = json_str.find("\"crates\"").unwrap();
        let requires_pos = json_str.find("\"requires\"").unwrap();
        let desc_pos = json_str.find("\"description\"").unwrap();
        let license_pos = json_str.find("\"license\"").unwrap();
        let repo_pos = json_str.find("\"repository\"").unwrap();

        assert!(t_pos < vers_pos, "t should come before vers");
        assert!(vers_pos < from_pos, "vers should come before from");
        assert!(from_pos < url_pos, "from should come before url");
        assert!(url_pos < sha256_pos, "url should come before sha256");
        assert!(sha256_pos < size_pos, "sha256 should come before size");
        assert!(size_pos < crates_pos, "size should come before crates");
        assert!(crates_pos < requires_pos, "crates should come before requires");
        assert!(requires_pos < desc_pos, "requires should come before description");
        assert!(desc_pos < license_pos, "description should come before license");
        assert!(license_pos < repo_pos, "license should come before repository");
    }

    #[test]
    fn test_version_record_from_field() {
        let seed = make_seed("bech32");
        let ver = &seed.versions[0];
        let tar_gz = create_test_tarball(&seed);
        let all_seeds = vec![seed.clone()];

        let zip_bytes = build_deterministic_zip(&seed, ver, &tar_gz, &all_seeds).unwrap();
        let rec = VersionRecord {
            t: "version",
            vers: ver.version.clone(),
            from: derive_from_address(&seed.name),
            url: format!(
                "https://maraca.dev/rattle-index/archives/{}/{}/{}-{}.zip",
                seed.name, ver.version, seed.name, ver.version
            ),
            sha256: sha256_hex(&zip_bytes),
            size: zip_bytes.len(),
            crates: vec![seed.name.clone()],
            requires: BTreeMap::new(),
            description: None,
            license: "Apache-2.0".to_string(),
            repository: None,
            imported: None,
        };

        let json_str = serde_json::to_string(&rec).unwrap();
        let json_val: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(json_val["from"].as_str().unwrap(), "maraca.dev/seeds/bech32");
    }

    #[test]
    fn test_is_valid_index_name_rfc972_separators() {
        assert!(is_valid_index_name("http_codec"));
        assert!(is_valid_index_name("rattle-tls-core"));
        assert!(!is_valid_index_name("acme__http"));
        assert!(!is_valid_index_name("http___codec"));
        assert!(!is_valid_index_name("http--codec"));
        assert!(!is_valid_index_name("http-_codec"));
        assert!(!is_valid_index_name("http_"));
        assert!(!is_valid_index_name("http-"));
    }

    #[test]
    fn test_search_entry_fields() {
        let seed = make_seed("bech32");
        let entry = SearchEntry {
            name: seed.name.clone(),
            from: derive_from_address(&seed.name),
            version: seed.versions[0].version.clone(),
            yanked: false,
            description: "Test package".to_string(),
        };

        let json_str = serde_json::to_string(&entry).unwrap();
        let json_val: serde_json::Value = serde_json::from_str(&json_str).unwrap();

        assert_eq!(json_val["name"].as_str().unwrap(), "bech32");
        assert_eq!(json_val["from"].as_str().unwrap(), "maraca.dev/seeds/bech32");
        assert_eq!(json_val["version"].as_str().unwrap(), "1.0.0");
        assert_eq!(json_val["yanked"].as_bool().unwrap(), false);
        assert_eq!(json_val["description"].as_str().unwrap(), "Test package");
    }

    #[test]
    fn test_search_entry_key_order() {
        let entry = SearchEntry {
            name: "test".to_string(),
            from: "maraca.dev/seeds/test".to_string(),
            version: "1.0.0".to_string(),
            yanked: false,
            description: "Test".to_string(),
        };

        let json_str = serde_json::to_string(&entry).unwrap();
        let json_val: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        let obj = json_val.as_object().unwrap();
        let keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();

        // Verify all expected fields present
        assert!(keys.contains(&"name"));
        assert!(keys.contains(&"from"));
        assert!(keys.contains(&"version"));
        assert!(keys.contains(&"yanked"));
        assert!(keys.contains(&"description"));
    }

    #[test]
    fn test_build_deterministic_zip_strips_bazel() {
        let seed = make_seed("bech32");
        let ver = &seed.versions[0];
        let tar_gz = create_test_tarball(&seed);
        let all_seeds = vec![seed.clone()];

        let zip_bytes = build_deterministic_zip(&seed, ver, &tar_gz, &all_seeds).unwrap();

        // Check if BUILD.bazel is NOT present, README.md and main.rs ARE present, Rattle.json is present
        let zip_str = String::from_utf8_lossy(&zip_bytes);
        assert!(!zip_str.contains("BUILD.bazel"));
        assert!(zip_str.contains("README.md"));
        assert!(zip_str.contains("main.rs"));
        assert!(zip_str.contains("Rattle.json"));
    }

    #[test]
    fn test_build_deterministic_zip_identical_bytes() {
        let seed = make_seed("bech32");
        let ver = &seed.versions[0];
        let tar_gz = create_test_tarball(&seed);
        let all_seeds = vec![seed.clone()];

        let zip1 = build_deterministic_zip(&seed, ver, &tar_gz, &all_seeds).unwrap();
        let zip2 = build_deterministic_zip(&seed, ver, &tar_gz, &all_seeds).unwrap();

        assert_eq!(zip1.len(), zip2.len());
        assert_eq!(zip1, zip2, "ZIP bytes should be deterministic");
    }

    #[test]
    fn test_clean_rel_path_strips_bazel() {
        assert_eq!(clean_rel_path("./bech32-1.0.0/BUILD.bazel", "bech32-1.0.0"), None);
        assert_eq!(clean_rel_path("./bech32-1.0.0/BUILD", "bech32-1.0.0"), None);
        assert_eq!(clean_rel_path("./bech32-1.0.0/rule.bzl", "bech32-1.0.0"), None);
        assert_eq!(clean_rel_path("./bech32-1.0.0/README.md", "bech32-1.0.0"), Some("README.md".to_string()));
        assert_eq!(clean_rel_path("./bech32-1.0.0/src/main.rs", "bech32-1.0.0"), Some("src/main.rs".to_string()));
    }

    #[test]
    fn test_hyphenated_package_normalizes_crate_names() {
        let mut seed = make_seed("foo-bar");
        seed.versions[0].dependencies.push(crate::models::Dependency {
            name: "baz-qux".to_string(),
            version_req: "^1.0".to_string(),
            optional: false,
        });
        let dep_seed = make_seed("baz-qux");
        let all_seeds = vec![seed.clone(), dep_seed];
        let raw = synthesize_rattle_json(
            &seed,
            &seed.versions[0],
            &all_seeds,
            &crate_name_for(&seed.name),
            &BTreeMap::new(),
        );
        let parsed: serde_json::Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(parsed["name"], "foo-bar");
        assert!(parsed["crates"]["foo_bar"].is_object());
        assert!(parsed["crates"].get("foo-bar").is_none());
        let deps: Vec<&str> = parsed["crates"]["foo_bar"]["deps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(deps.contains(&"baz_qux"));
        assert!(!deps.contains(&"baz-qux"));
        assert!(parsed["requires"]["baz-qux"].is_string());
    }

    #[test]
    fn test_custom_crate_name_from_maraca_toml_and_dep_crates() {
        let mut seed = make_seed("stateright_sr_protocol");
        seed.versions[0].dependencies.push(crate::models::Dependency {
            name: "stateright_sr_json".to_string(),
            version_req: "^1.0".to_string(),
            optional: false,
        });
        let dep_seed = make_seed("stateright_sr_json");
        let all_seeds = vec![seed.clone(), dep_seed];

        // Build tarball with maraca.toml declaring crate_name = "sr_protocol"
        let prefix = format!("{}-{}", seed.name, seed.versions[0].version);
        let mut tar_buf: Vec<u8> = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar_buf);
            let toml = b"[seed]\nname = \"stateright_sr_protocol\"\ncrate_name = \"sr_protocol\"\nversion = \"1.0.0\"\n";
            let mut hdr = tar::Header::new_gnu();
            hdr.set_size(toml.len() as u64);
            hdr.set_mode(0o644);
            hdr.set_cksum();
            builder
                .append_data(&mut hdr, format!("{prefix}/maraca.toml"), &toml[..])
                .unwrap();
            builder.finish().unwrap();
        }
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&tar_buf).unwrap();
        let tar_gz = gz.finish().unwrap();

        let mut dep_crates = BTreeMap::new();
        dep_crates.insert("stateright_sr_json".to_string(), "sr_json".to_string());

        let (zip_bytes, effective_crate) = build_deterministic_zip_with_crates(
            &seed,
            &seed.versions[0],
            &tar_gz,
            &all_seeds,
            &dep_crates,
        )
        .unwrap();
        assert_eq!(effective_crate, "sr_protocol");

        // Extract synthesized Rattle.json from ZIP (uncompressed or deflated) and inspect it.
        let mut reader = zip_extract_manifest(&zip_bytes).expect("Rattle.json in zip");
        let parsed: serde_json::Value = serde_json::from_slice(&reader).unwrap();
        assert_eq!(parsed["name"], "stateright_sr_protocol");
        assert!(parsed["crates"]["sr_protocol"].is_object());
        assert!(parsed["crates"].get("stateright_sr_protocol").is_none());
        let deps: Vec<&str> = parsed["crates"]["sr_protocol"]["deps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(deps, vec!["std", "sr_json"]);
        assert_eq!(parsed["requires"]["stateright_sr_json"], "1.0.0");

        // Invalid crate_names fall back safely to normalized package name.
        assert!(!is_valid_crate_name("core", "my_pkg"));
        assert!(!is_valid_crate_name("con", "my_pkg"));
        assert!(!is_valid_crate_name("BadName", "my_pkg"));
        assert!(!is_valid_crate_name("other___sub", "my_pkg"));
        assert!(is_valid_crate_name("my_pkg___sub", "my_pkg"));
        assert!(is_valid_crate_name("sr_protocol", "stateright_sr_protocol"));
        reader.clear();
    }

    fn zip_extract_manifest(zip_bytes: &[u8]) -> Option<Vec<u8>> {
        let mut pos = 0usize;
        while pos + 30 <= zip_bytes.len() && &zip_bytes[pos..pos + 4] == b"PK\x03\x04" {
            let method = u16::from_le_bytes([zip_bytes[pos + 8], zip_bytes[pos + 9]]);
            let csize = u32::from_le_bytes([
                zip_bytes[pos + 18],
                zip_bytes[pos + 19],
                zip_bytes[pos + 20],
                zip_bytes[pos + 21],
            ]) as usize;
            let nlen = u16::from_le_bytes([zip_bytes[pos + 26], zip_bytes[pos + 27]]) as usize;
            let elen = u16::from_le_bytes([zip_bytes[pos + 28], zip_bytes[pos + 29]]) as usize;
            let name_start = pos + 30;
            let data_start = name_start + nlen + elen;
            let name = std::str::from_utf8(&zip_bytes[name_start..name_start + nlen]).ok()?;
            let data = &zip_bytes[data_start..data_start + csize];
            if name.ends_with("/Rattle.json") {
                if method == 0 {
                    return Some(data.to_vec());
                } else if method == 8 {
                    let mut dec = flate2::read::DeflateDecoder::new(data);
                    let mut out = Vec::new();
                    dec.read_to_end(&mut out).ok()?;
                    return Some(out);
                }
            }
            pos = data_start + csize;
        }
        None
    }

    #[test]
    fn test_rfc_879_imported_flag_and_key_order() {
        let mut third_party_mirror = make_seed("ext_lib");
        third_party_mirror.owner = "maraca-official".to_string();
        third_party_mirror.repository = "https://github.com/someone/ext_lib".to_string();
        assert!(is_imported_seed(&third_party_mirror));

        let mut claimed = third_party_mirror.clone();
        claimed.owner = "someone".to_string();
        assert!(!is_imported_seed(&claimed));

        let mut first_party = make_seed("own_lib");
        first_party.owner = "maraca-official".to_string();
        first_party.repository = "https://github.com/apenugon/rattle-seeds".to_string();
        assert!(!is_imported_seed(&first_party));

        let mut no_repo = make_seed("local_lib");
        no_repo.owner = String::new();
        no_repo.repository = String::new();
        assert!(!is_imported_seed(&no_repo));

        let imported_rec = VersionRecord {
            t: "version",
            vers: "0.1.0".to_string(),
            from: "maraca.dev/seeds/ext_lib".to_string(),
            url: "https://maraca.dev/rattle-index/archives/ext_lib/0.1.0/ext_lib-0.1.0.zip".to_string(),
            sha256: "0".repeat(64),
            size: 123,
            crates: vec!["ext_lib".to_string()],
            requires: BTreeMap::new(),
            description: Some("External lib".to_string()),
            license: "Apache-2.0".to_string(),
            repository: Some("https://github.com/someone/ext_lib".to_string()),
            imported: Some(true),
        };
        let line = serde_json::to_string(&imported_rec).unwrap();
        assert!(line.ends_with(",\"imported\":true}"), "expected imported as final boolean key: {line}");

        let owned_rec = VersionRecord {
            imported: None,
            ..imported_rec
        };
        let owned_line = serde_json::to_string(&owned_rec).unwrap();
        assert!(!owned_line.contains("\"imported\""), "expected imported omitted for owned seed: {owned_line}");
    }
}