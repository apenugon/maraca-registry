//! Per-version machine-readable Contracts Document API.
//!
//! Extracts a shared `TarballInspection` from a seed's `.tar.gz` blob once,
//! then feeds it into both `handlers::seed_interface` and the two new
//! `GET /api/v1/seeds/:name/versions/:version/contracts`
//! `GET /api/v1/seeds/:name/contracts` endpoints (and the hosted MCP
//! `get_contracts` tool) so that the tarball is only parsed once per request.
//!
//! The `ContractsDocument` builder is the single source of truth for the
//! `"maraca-contracts-v1"` JSON shape consumed by external tooling and by the
//! `get_contracts` MCP tool.

use std::collections::BTreeSet;
use std::io::Read;
use std::sync::Arc;

use crate::models::{Seed, SeedVersion};
use crate::spec_strength;
use serde::{Deserialize, Serialize};

/// Extensions considered "foreign" (non-Rattle) source files that indicate
/// native / assembly components living alongside `.rt` sources.
const FOREIGN_SOURCE_EXTS: &[&str] = &[".c", ".h", ".cc", ".cpp", ".cxx", ".s", ".S"];

/// One parsed Rattle source file inside a seed tarball.
#[derive(Debug, Clone)]
pub struct RattleSourceFile {
    pub path: String,
    pub source: String,
}

/// One parsed AnTT specification file inside a seed tarball.
#[derive(Debug, Clone)]
pub struct AnttSpecFile {
    pub path: String,
    pub source: String,
}

/// Result of a single tarball inspection.
#[derive(Debug, Clone, Default)]
pub struct TarballInspection {
    /// Rattle source files under `src/` ending in `.rt` or `.rs`.
    pub rattle_sources: Vec<RattleSourceFile>,
    /// AnTT spec files (`specs/*.antt` or, for `root`, `src/*.antt`).
    pub antt_specs: Vec<AnttSpecFile>,
    /// Foreign (non-Rattle) source file paths found anywhere in the archive.
    pub foreign_files: Vec<String>,
    /// `#![total]` appears at top-level in at least one Rattle source.
    pub crate_total: bool,
    /// `unsafe { ... }` / `unsafe fn` / `pub unsafe fn` appears in Rattle source.
    pub has_unsafe: bool,
    /// Count of `pub fn` declarations annotated with `#[unconfined]`.
    pub unconfined_fn_count: usize,
    /// Count of `pub unsafe fn` (or `pub fn` preceded by `unsafe`) declarations.
    pub unsafe_fn_count: usize,
    /// Count of `pub fn` declarations preceded by an `extern "..."` marker
    /// or that reference `extern fn` in the same declaration.
    pub extern_fn_count: usize,
    /// Count of `pub fn` declarations that carry a `requires` or `ensures`
    /// clause (either `requires ...` or `requires { ... }` form).
    pub contracted_pub_fn_count: usize,
    /// Count of `pub fn` declarations whose body starts on the same line or
    /// whose declaration ends at a `{`. Used by `summary.total_fn_count` when
    /// `#[total]` is present.
    pub total_fn_count: usize,
    /// Count of `pub fn` declarations that are annotated `#[total]` OR the
    /// crate is annotated `#![total]`.
    pub never_panics_fn_count: usize,
}

/// Walk the tarball once, collecting Rattle source, AnTT spec, and foreign file
/// metadata used by both `seed_interface` and `contracts` builders.
pub fn inspect_tarball(kind: &str, tarball: &[u8]) -> TarballInspection {
    let mut out = TarballInspection::default();
    const MAX_SPEC_BYTES: usize = 64 * 1024;
    let mut total_spec_bytes: usize = 0;

    let gz = flate2::read::GzDecoder::new(std::io::Cursor::new(tarball));
    let mut archive = tar::Archive::new(gz);
    let Ok(entries) = archive.entries() else {
        return out;
    };
    let mut foreign_seen: BTreeSet<String> = BTreeSet::new();

    for entry_res in entries {
        let Ok(entry) = entry_res else { continue };
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let Ok(path) = entry.path() else { continue };
        let path_str = path.to_string_lossy().trim_start_matches("./").to_string();

        // Foreign (non-Rattle) source file detection.
        if FOREIGN_SOURCE_EXTS
            .iter()
            .any(|ext| path_str.ends_with(ext))
        {
            if foreign_seen.insert(path_str.clone()) {
                out.foreign_files.push(path_str.clone());
            }
        }

        if path_str.starts_with("src/")
            && (path_str.ends_with(".rt") || path_str.ends_with(".rs"))
        {
            let mut text = String::new();
            if entry.take(512 * 1024).read_to_string(&mut text).is_ok() {
                if text.lines().any(|l| l.trim() == "#![total]") {
                    out.crate_total = true;
                }
                if text.lines().any(|l| {
                    let t = l.trim_start();
                    !t.starts_with("//")
                        && (t.contains("unsafe {")
                            || t.starts_with("unsafe fn ")
                            || t.starts_with("pub unsafe fn "))
                }) {
                    out.has_unsafe = true;
                }

                let decls = spec_strength::extract_pub_fn_decls(&text);
                for (_fn_name, decl) in &decls {
                    if decl.contains("pub fn ") {
                        if out.crate_total || decl.contains("#[total]") {
                            out.total_fn_count += 1;
                        }
                        if out.crate_total
                            || decl.contains("#[total]")
                            || decl.contains("#[never_panics]")
                        {
                            out.never_panics_fn_count += 1;
                        }
                        if decl.contains("#[unconfined]") {
                            out.unconfined_fn_count += 1;
                        }
                        if decl.contains("unsafe fn ") || decl.contains("pub unsafe fn ") {
                            out.unsafe_fn_count += 1;
                        }
                        if decl.contains("extern \"") || decl.contains("extern fn") {
                            out.extern_fn_count += 1;
                        }
                        if decl.contains("requires ")
                            || decl.contains("requires{")
                            || decl.contains("ensures ")
                            || decl.contains("ensures{")
                        {
                            out.contracted_pub_fn_count += 1;
                        }
                    }
                }

                out.rattle_sources.push(RattleSourceFile {
                    path: path_str,
                    source: text,
                });
            }
        } else if (path_str.starts_with("specs/")
            || (kind == "root" && path_str.starts_with("src/")))
            && path_str.ends_with(".antt")
            && total_spec_bytes < MAX_SPEC_BYTES
        {
            let mut text = String::new();
            let budget = (MAX_SPEC_BYTES - total_spec_bytes) as u64;
            if entry.take(budget).read_to_string(&mut text).is_ok() {
                total_spec_bytes += text.len();
                out.antt_specs.push(AnttSpecFile {
                    path: path_str,
                    source: text,
                });
                if kind == "root" && total_spec_bytes >= MAX_SPEC_BYTES {
                    break;
                }
            }
        }
    }

    out
}

/// Fully-built `"maraca-contracts-v1"` JSON document for one seed version.
///
/// The layout is stable — see the DoD JSON shape in the task description.
pub fn build_contracts_document(
    seed: &Seed,
    ver: &SeedVersion,
    inspection: &TarballInspection,
) -> serde_json::Value {
    let spec_texts: Vec<String> = inspection
        .antt_specs
        .iter()
        .map(|s| s.source.clone())
        .collect();
    let shape_only_specs = spec_strength::collect_shape_only_specs(&spec_texts);

    let mut pub_fn_count: usize = 0;
    let mut full_spec_fn_count: usize = 0;
    let mut bounds_only_fn_count: usize = 0;
    let mut vacuous_fn_count: usize = 0;
    let mut never_panics_fn_count: usize = 0;
    let mut total_fn_count: usize = 0;
    let mut unconfined_fn_count: usize = 0;
    let mut unsafe_fn_count: usize = 0;
    let mut extern_fn_count: usize = 0;
    let mut functions: Vec<serde_json::Value> = Vec::new();

    for src in &inspection.rattle_sources {
        for (fn_name, decl) in spec_strength::extract_pub_fn_decls(&src.source) {
            pub_fn_count += 1;
            let report = spec_strength::grade_pub_fn_decl(
                &src.path,
                &fn_name,
                &decl,
                &shape_only_specs,
            );
            match report.strength {
                spec_strength::ContractStrength::FullSpec => full_spec_fn_count += 1,
                spec_strength::ContractStrength::BoundsOnly => bounds_only_fn_count += 1,
                spec_strength::ContractStrength::Vacuous => vacuous_fn_count += 1,
                spec_strength::ContractStrength::None => {}
            }
            if inspection.crate_total || decl.contains("#[total]") {
                total_fn_count += 1;
            }
            if inspection.crate_total
                || decl.contains("#[total]")
                || decl.contains("#[never_panics]")
            {
                never_panics_fn_count += 1;
            }
            let is_unconfined = decl.contains("#[unconfined]");
            if is_unconfined {
                unconfined_fn_count += 1;
            }
            let is_unsafe = decl.contains("unsafe fn ") || decl.contains("pub unsafe fn ");
            if is_unsafe {
                unsafe_fn_count += 1;
            }
            let is_extern = decl.contains("extern \"") || decl.contains("extern fn");
            if is_extern {
                extern_fn_count += 1;
            }

            let requires = spec_strength::extract_contract_clauses(&decl, "requires");
            let ensures = spec_strength::extract_contract_clauses(&decl, "ensures");

            functions.push(serde_json::json!({
                "name": fn_name,
                "file": src.path,
                "declaration": decl,
                "total": inspection.crate_total || decl.contains("#[total]"),
                "never_panics": inspection.crate_total
                    || decl.contains("#[total]")
                    || decl.contains("#[never_panics]"),
                "unconfined": is_unconfined,
                "unsafe_fn": is_unsafe,
                "requires": requires,
                "ensures": ensures,
                "strength": report.strength.as_str(),
                "reason": report.reason,
            }));
        }
    }

    // AnTT spec theorems/items (public declarations from `.antt` files, matching `seed_interface`).
    let mut spec_theorems: Vec<serde_json::Value> = Vec::new();
    for spec in &inspection.antt_specs {
        for item in extract_antt_public_items(&spec.source) {
            if spec_theorems.len() < 200 {
                spec_theorems.push(serde_json::json!({
                    "file": spec.path,
                    "declaration": item,
                }));
            }
        }
    }

    let status = if !ver.verification.proved {
        "unverified"
    } else if functions.is_empty() && spec_theorems.is_empty() {
        "no_contracts"
    } else {
        "verified"
    };

    serde_json::json!({
        "schema": "maraca-contracts-v1",
        "seed": seed.name,
        "version": ver.version,
        "kind": seed.kind,
        "yanked": false,
        "tarball_sha256": ver.tarball_sha256,
        "published_at": ver.published_at,
        "status": status,
        "verification": {
            "proved": ver.verification.proved,
            "proof_tier": ver.verification.proof_tier,
            "axioms": ver.verification.axioms,
            "proof_holes": ver.verification.proof_holes,
            "unproved_modules": ver.verification.unproved_modules,
            "compiler_sha256": ver.verification.compiler_sha256,
            "couplet_one_liners": ver.verification.couplet_one_liners,
            "couplet_couplets": ver.verification.couplet_couplets,
            "couplet_impossible": ver.verification.couplet_impossible,
            "mutation_tested": ver.verification.mutation_tested,
            "mutation_survived": ver.verification.mutation_survived,
        },
        "capabilities": {
            "unconfined_fn_count": unconfined_fn_count,
            "unsafe_fn_count": unsafe_fn_count,
            "extern_fn_count": extern_fn_count,
            "foreign_files": inspection.foreign_files,
        },
        "summary": {
            "pub_fn_count": pub_fn_count,
            "total_fn_count": total_fn_count,
            "never_panics_fn_count": never_panics_fn_count,
            "contracted_fn_count": inspection.contracted_pub_fn_count,
            "full_spec_fn_count": full_spec_fn_count,
            "bounds_only_fn_count": bounds_only_fn_count,
            "vacuous_fn_count": vacuous_fn_count,
            "spec_files_count": inspection.antt_specs.len(),
        },
        "functions": functions,
        "spec_theorems": spec_theorems,
    })
}

/// Convenience for MCP: build the contracts document for a seed by name,
/// optionally pinning to a specific version. Returns the JSON `Value`.
///
/// Errors:
/// - `"seed '<name>' not found"` — seed does not exist.
/// - `"seed '<name>' has no published versions"` — seed exists but zero versions.
/// - `"seed '<name>' has no version '<v>'"` — explicit version does not exist.
pub async fn build_contracts_for_seed(
    storage: &Arc<crate::storage::Storage>,
    seed_name: &str,
    version: Option<&str>,
) -> Result<serde_json::Value, String> {
    let all_seeds = storage
        .list_all_seeds()
        .map_err(|e| format!("db error: {e}"))?;
    let seed = all_seeds
        .iter()
        .find(|s| s.name == seed_name)
        .ok_or_else(|| format!("seed `{seed_name}` not found"))?;
    let ver = match version {
        Some(wanted) => seed
            .versions
            .iter()
            .find(|v| v.version == wanted)
            .ok_or_else(|| format!("seed `{seed_name}` has no version `{}`", version.unwrap()))?,
        None => seed
            .versions
            .last()
            .ok_or_else(|| format!("seed `{seed_name}` has no published versions"))?,
    };
    let blob_path = storage.seed_blob_path(&seed.name, &ver.version);
    let tarball = storage
        .read_blob(&blob_path)
        .await
        .map_err(|e| format!("reading tarball: {e}"))?;
    let inspection = inspect_tarball(&seed.kind, &tarball);
    Ok(build_contracts_document(seed, ver, &inspection))
}

/// Per-version machine-readable Capabilities Document.
///
/// Captures the IO/capability surface of one seed version: unconfined functions,
/// unsafe blocks, extern/FFI functions, and foreign source files, plus a
/// transitive dependency capability rollup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilitiesDocument {
    pub schema: String,
    pub seed: String,
    pub version: String,
    /// "clean" (zero capabilities), "has_capabilities" (at least one present),
    /// or "unavailable" (tarball missing).
    pub status: String,
    pub is_pure_confined: bool,
    pub unconfined_fns: usize,
    pub unsafe_blocks: usize,
    pub extern_fns: usize,
    pub foreign_files: Vec<String>,
    pub unconfined_fn_names: Vec<String>,
    pub transitive_dependencies: Vec<TransitiveDependency>,
    pub transitive_pure_confined: bool,
}

/// One transitive dependency entry in the capabilities document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitiveDependency {
    pub seed: String,
    pub version: String,
    pub is_pure_confined: bool,
    pub unconfined_fns: usize,
    pub unsafe_blocks: usize,
    pub extern_fns: usize,
    pub foreign_file_count: usize,
    /// Present if the dependency was found in the registry; absent if external.
    pub status: Option<String>,
}

/// Extract `#[unconfined]` function names from a source file (excluding comments).
fn extract_unconfined_fn_names(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        // Skip comment-only lines
        if line.starts_with("//") || line.is_empty() {
            i += 1;
            continue;
        }
        // Look for #[unconfined] attribute (not in a comment)
        if line.contains("#[unconfined]") {
            // The function should be on the next non-comment line
            let mut j = i + 1;
            while j < lines.len() {
                let next = lines[j].trim();
                if next.starts_with("//") || next.is_empty() {
                    j += 1;
                    continue;
                }
                // Look for pub fn or fn declaration
                if next.contains("pub fn ") || next.contains("fn ") {
                    // Extract function name
                    if let Some(idx) = next.find("fn ") {
                        let rest = &next[idx + 3..];
                        let name_end = rest
                            .find('(')
                            .unwrap_or_else(|| rest.find('<').unwrap_or(rest.len()));
                        let fn_name = rest[..name_end].trim().to_string();
                        if !fn_name.is_empty() {
                            names.push(fn_name);
                        }
                    }
                    break;
                }
                j += 1;
            }
        }
        i += 1;
    }
    names
}

/// Build the `"maraca-capabilities-v1"` JSON document for one seed version.
pub async fn build_capabilities_document(
    storage: &Arc<crate::storage::Storage>,
    seed: &crate::models::Seed,
    ver: &crate::models::SeedVersion,
    inspection: &TarballInspection,
) -> Result<serde_json::Value, String> {
    // Extract unconfined function names from all Rattle sources
    let mut all_unconfined_names = Vec::new();
    for src in &inspection.rattle_sources {
        let names = extract_unconfined_fn_names(&src.source);
        all_unconfined_names.extend(names);
    }

    let unconfined_count = inspection.unconfined_fn_count;
    let unsafe_count = inspection.unsafe_fn_count;
    let extern_count = inspection.extern_fn_count;
    let foreign_files = inspection.foreign_files.clone();

    let is_pure_confined = unconfined_count == 0
        && unsafe_count == 0
        && extern_count == 0
        && foreign_files.is_empty();

    let status = if is_pure_confined {
        "clean"
    } else if unconfined_count > 0 || unsafe_count > 0 || extern_count > 0 || !foreign_files.is_empty() {
        "has_capabilities"
    } else {
        "unavailable"
    };

    // Resolve full transitive dependency closure via BFS (cycle-safe).
    let all_seeds = storage
        .list_all_seeds()
        .map_err(|e| format!("db error: {e}"))?;

    let mut transitive_deps: Vec<TransitiveDependency> = Vec::new();
    let mut transitive_pure = is_pure_confined;
    let mut visited: std::collections::HashSet<String> = std::collections::HashSet::new();
    visited.insert(seed.name.clone());
    let mut queue: std::collections::VecDeque<(String, String)> = ver
        .dependencies
        .iter()
        .map(|d| (d.name.clone(), d.version_req.clone()))
        .collect();

    while let Some((dep_name, dep_req)) = queue.pop_front() {
        if !visited.insert(dep_name.clone()) {
            continue;
        }
        if let Some(dep_seed) = all_seeds.iter().find(|s| s.name == dep_name) {
            if let Some(dep_ver) = dep_seed.versions.last() {
                for next in &dep_ver.dependencies {
                    if !visited.contains(&next.name) {
                        queue.push_back((next.name.clone(), next.version_req.clone()));
                    }
                }
                let dep_blob_path = storage.seed_blob_path(&dep_seed.name, &dep_ver.version);
                match storage.read_blob(&dep_blob_path).await {
                    Ok(dep_tarball) => {
                        let dep_inspection = inspect_tarball(&dep_seed.kind, &dep_tarball);
                        let dep_pure = dep_inspection.unconfined_fn_count == 0
                            && dep_inspection.unsafe_fn_count == 0
                            && dep_inspection.extern_fn_count == 0
                            && dep_inspection.foreign_files.is_empty();
                        if !dep_pure {
                            transitive_pure = false;
                        }
                        transitive_deps.push(TransitiveDependency {
                            seed: dep_seed.name.clone(),
                            version: dep_ver.version.clone(),
                            is_pure_confined: dep_pure,
                            unconfined_fns: dep_inspection.unconfined_fn_count,
                            unsafe_blocks: dep_inspection.unsafe_fn_count,
                            extern_fns: dep_inspection.extern_fn_count,
                            foreign_file_count: dep_inspection.foreign_files.len(),
                            status: Some(if dep_pure { "clean" } else { "has_capabilities" }.to_string()),
                        });
                    }
                    Err(_) => {
                        transitive_pure = false;
                        transitive_deps.push(TransitiveDependency {
                            seed: dep_seed.name.clone(),
                            version: dep_ver.version.clone(),
                            is_pure_confined: false,
                            unconfined_fns: 0,
                            unsafe_blocks: 0,
                            extern_fns: 0,
                            foreign_file_count: 0,
                            status: Some("unavailable".to_string()),
                        });
                    }
                }
            }
        } else {
            // External dependency (not in registry)
            transitive_deps.push(TransitiveDependency {
                seed: dep_name,
                version: dep_req,
                is_pure_confined: false,
                unconfined_fns: 0,
                unsafe_blocks: 0,
                extern_fns: 0,
                foreign_file_count: 0,
                status: Some("external".to_string()),
            });
            transitive_pure = false;
        }
    }

    Ok(serde_json::json!({
        "schema": "maraca-capabilities-v1",
        "seed": seed.name,
        "version": ver.version,
        "status": status,
        "is_pure_confined": is_pure_confined,
        "capabilities": {
            "unconfined_fns": unconfined_count,
            "unsafe_blocks": unsafe_count,
            "extern_fns": extern_count,
            "foreign_files": foreign_files,
            "unconfined_fn_names": all_unconfined_names,
        },
        "transitive_dependencies": transitive_deps,
        "transitive_pure_confined": transitive_pure,
    }))
}

/// Convenience for MCP: build the capabilities document for a seed by name,
/// optionally pinning to a specific version. Returns the JSON `Value`.
pub async fn build_capabilities_for_seed(
    storage: &Arc<crate::storage::Storage>,
    seed_name: &str,
    version: Option<&str>,
) -> Result<serde_json::Value, String> {
    let all_seeds = storage
        .list_all_seeds()
        .map_err(|e| format!("db error: {e}"))?;
    let seed = all_seeds
        .iter()
        .find(|s| s.name == seed_name)
        .ok_or_else(|| format!("seed `{seed_name}` not found"))?;
    let ver = match version {
        Some(wanted) => seed
            .versions
            .iter()
            .find(|v| v.version == wanted)
            .ok_or_else(|| format!("seed `{seed_name}` has no version `{}`", version.unwrap()))?,
        None => seed
            .versions
            .last()
            .ok_or_else(|| format!("seed `{seed_name}` has no published versions"))?,
    };
    let blob_path = storage.seed_blob_path(&seed.name, &ver.version);
    let tarball = storage
        .read_blob(&blob_path)
        .await
        .map_err(|e| format!("reading tarball: {e}"))?;
    let inspection = inspect_tarball(&seed.kind, &tarball);
    build_capabilities_document(storage, seed, ver, &inspection).await
}

/// Resolve the latest published version for a seed. Returns `None` when the
/// seed does not exist or has no versions.
pub fn latest_version<'a>(seed: &'a Seed) -> Option<&'a SeedVersion> {
    seed.versions.last()
}

/// Extract top-level public items (`pub ...`, `abbrev pub ...`, excluding
/// `pub from`/`pub mod`/`pub use`) from an `.antt` file with up to 2 preceding
/// `--` doc comment lines.
pub fn extract_antt_public_items(src: &str) -> Vec<String> {
    let lines: Vec<&str> = src.lines().collect();
    let mut items: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let t = lines[i].trim_start();
        if t.starts_with("--") || t.is_empty() {
            i += 1;
            continue;
        }
        let is_pub_decl = t.starts_with("abbrev pub ")
            || (t.starts_with("pub ")
                && !t.starts_with("pub from ")
                && !t.starts_with("pub mod ")
                && !t.starts_with("pub use "));
        if !is_pub_decl {
            i += 1;
            continue;
        }
        let mut block = String::new();
        if i > 0 && lines[i - 1].trim_start().starts_with("--") {
            if i > 1 && lines[i - 2].trim_start().starts_with("--") {
                block.push_str(lines[i - 2]);
                block.push('\n');
            }
            block.push_str(lines[i - 1]);
            block.push('\n');
        }
        block.push_str(lines[i]);
        i += 1;
        while i < lines.len() {
            let next = lines[i];
            let nt = next.trim();
            if nt.is_empty() {
                break;
            }
            if !next.starts_with(' ') && !next.starts_with('\t') {
                break;
            }
            block.push('\n');
            block.push_str(next);
            i += 1;
        }
        items.push(block);
    }
    items
}
