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
/// Compute a machine-readable Version Diff Document (`maraca-version-diff-v1`) for two published
/// versions of a seed: capability surface, contract changes (weakened/strengthened), dependency
/// diff, and metadata/verification status changes.
///
/// Errors:
/// - `"reading tarball for <version>: <err>"` — blob read failed
/// - `"building capabilities for <version>: <err>"` — capabilities doc build failed
pub async fn build_version_diff_document(
    storage: &Arc<crate::storage::Storage>,
    seed: &crate::models::Seed,
    from_ver: &crate::models::SeedVersion,
    to_ver: &crate::models::SeedVersion,
) -> Result<serde_json::Value, String> {
    // Read and inspect both tarballs
    let from_blob_path = storage.seed_blob_path(&seed.name, &from_ver.version);
    let from_tarball = storage
        .read_blob(&from_blob_path)
        .await
        .map_err(|e| format!("reading tarball for {}: {e}", from_ver.version))?;
    let from_inspection = inspect_tarball(&seed.kind, &from_tarball);
    let from_contracts = build_contracts_document(seed, from_ver, &from_inspection);
    let from_caps = build_capabilities_document(storage, seed, from_ver, &from_inspection)
        .await
        .map_err(|e| format!("building capabilities for {}: {e}", from_ver.version))?;

    let to_blob_path = storage.seed_blob_path(&seed.name, &to_ver.version);
    let to_tarball = storage
        .read_blob(&to_blob_path)
        .await
        .map_err(|e| format!("reading tarball for {}: {e}", to_ver.version))?;
    let to_inspection = inspect_tarball(&seed.kind, &to_tarball);
    let to_contracts = build_contracts_document(seed, to_ver, &to_inspection);
    let to_caps = build_capabilities_document(storage, seed, to_ver, &to_inspection)
        .await
        .map_err(|e| format!("building capabilities for {}: {e}", to_ver.version))?;

    // Capability diff
    let from_pure = from_caps["is_pure_confined"].as_bool().unwrap_or(false);
    let to_pure = to_caps["is_pure_confined"].as_bool().unwrap_or(false);
    let from_trans_pure = from_caps["transitive_pure_confined"].as_bool().unwrap_or(false);
    let to_trans_pure = to_caps["transitive_pure_confined"].as_bool().unwrap_or(false);

    let from_unconf = from_caps["capabilities"]["unconfined_fns"].as_i64().unwrap_or(0);
    let to_unconf = to_caps["capabilities"]["unconfined_fns"].as_i64().unwrap_or(0);
    let from_unsafe = from_caps["capabilities"]["unsafe_blocks"].as_i64().unwrap_or(0);
    let to_unsafe = to_caps["capabilities"]["unsafe_blocks"].as_i64().unwrap_or(0);
    let from_extern = from_caps["capabilities"]["extern_fns"].as_i64().unwrap_or(0);
    let to_extern = to_caps["capabilities"]["extern_fns"].as_i64().unwrap_or(0);
    let from_foreign = from_caps["capabilities"]["foreign_files"]
        .as_array()
        .map(|a| a.len() as i64)
        .unwrap_or(0);
    let to_foreign = to_caps["capabilities"]["foreign_files"]
        .as_array()
        .map(|a| a.len() as i64)
        .unwrap_or(0);

    // Added/removed unconfined fns
    let from_unconf_names: Vec<String> = from_caps["capabilities"]["unconfined_fn_names"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).map(String::from).collect())
        .unwrap_or_default();
    let to_unconf_names: Vec<String> = to_caps["capabilities"]["unconfined_fn_names"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).map(String::from).collect())
        .unwrap_or_default();

    let added_unconf: Vec<String> = to_unconf_names
        .iter()
        .filter(|n| !from_unconf_names.contains(n))
        .cloned()
        .collect();
    let removed_unconf: Vec<String> = from_unconf_names
        .iter()
        .filter(|n| !to_unconf_names.contains(n))
        .cloned()
        .collect();

    let mut added_unconf_sorted = added_unconf.clone();
    added_unconf_sorted.sort();
    let mut removed_unconf_sorted = removed_unconf.clone();
    removed_unconf_sorted.sort();

    // Capability escalation
    let capability_escalated = !added_unconf.is_empty()
        || (to_unsafe > from_unsafe)
        || (to_extern > from_extern)
        || (to_foreign > from_foreign)
        || (from_pure && !to_pure);

    // Transitive capability escalation
    let transitive_capability_escalated = (from_trans_pure && !to_trans_pure) || {
        // Check if any dep in to has capabilities not in from
        let from_trans_deps = from_caps["transitive_dependencies"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let to_trans_deps = to_caps["transitive_dependencies"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let mut escalated = false;
        for to_dep in &to_trans_deps {
            let dep_name = to_dep["seed"].as_str().unwrap_or("");
            let dep_pure = to_dep["is_pure_confined"].as_bool().unwrap_or(false);
            let was_in_from = from_trans_deps.iter().any(|d| d["seed"].as_str() == Some(dep_name));
            if was_in_from {
                // Was in from, check if it became impure
                if let Some(from_dep) =
                    from_trans_deps.iter().find(|d| d["seed"].as_str() == Some(dep_name))
                {
                    let from_dep_pure = from_dep["is_pure_confined"].as_bool().unwrap_or(false);
                    if from_dep_pure && !dep_pure {
                        escalated = true;
                        break;
                    }
                }
            } else {
                // New dependency that isn't pure
                if !dep_pure {
                    escalated = true;
                    break;
                }
            }
        }
        escalated
    };

    let capability_diff = serde_json::json!({
        "capability_escalated": capability_escalated,
        "transitive_capability_escalated": transitive_capability_escalated,
        "from_pure_confined": from_pure,
        "to_pure_confined": to_pure,
        "from_transitive_pure_confined": from_trans_pure,
        "to_transitive_pure_confined": to_trans_pure,
        "added_unconfined_fns": added_unconf_sorted,
        "removed_unconfined_fns": removed_unconf_sorted,
        "unconfined_delta": to_unconf - from_unconf,
        "unsafe_delta": to_unsafe - from_unsafe,
        "extern_delta": to_extern - from_extern,
        "foreign_files_delta": to_foreign - from_foreign,
    });

    // Contract diff
    let from_functions = from_contracts["functions"].as_array().cloned().unwrap_or_default();
    let to_functions = to_contracts["functions"].as_array().cloned().unwrap_or_default();

    let from_fn_map: std::collections::HashMap<String, &serde_json::Value> = from_functions
        .iter()
        .filter_map(|f| {
            let name = f["name"].as_str()?;
            Some((name.to_string(), f))
        })
        .collect();

    let to_fn_map: std::collections::HashMap<String, &serde_json::Value> = to_functions
        .iter()
        .filter_map(|f| {
            let name = f["name"].as_str()?;
            Some((name.to_string(), f))
        })
        .collect();

    // Added functions (in to but not in from)
    let mut added_fns: Vec<String> = to_fn_map
        .keys()
        .filter(|name| !from_fn_map.contains_key(*name))
        .cloned()
        .collect();
    added_fns.sort();

    // Removed functions (in from but not in to)
    let mut removed_fns: Vec<String> = from_fn_map
        .keys()
        .filter(|name| !to_fn_map.contains_key(*name))
        .cloned()
        .collect();
    removed_fns.sort();

    // Contract strength rank: 0=None, 1=Vacuous, 2=BoundsOnly, 3=FullSpec
    fn strength_rank(s: &str) -> u8 {
        match s {
            "none" => 0,
            "vacuous" => 1,
            "bounds_only" => 2,
            "full_spec" => 3,
            _ => 0,
        }
    }

    let mut weakened_fns: Vec<serde_json::Value> = Vec::new();
    let mut strengthened_fns: Vec<serde_json::Value> = Vec::new();
    let mut unchanged_count: usize = 0;

    let mut common_names: Vec<&String> = from_fn_map
        .keys()
        .filter(|name| to_fn_map.contains_key(name.as_str()))
        .collect();
    common_names.sort();

    for name in common_names {
        let from_fn = from_fn_map[name];
        let to_fn = to_fn_map[name];

        let from_ensures_vec: Vec<&str> = from_fn["ensures"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();
        let to_ensures_vec: Vec<&str> = to_fn["ensures"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();
        let from_requires_vec: Vec<&str> = from_fn["requires"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();
        let to_requires_vec: Vec<&str> = to_fn["requires"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();

        let from_ensures = from_ensures_vec.len();
        let to_ensures = to_ensures_vec.len();
        let from_requires = from_requires_vec.len();
        let to_requires = to_requires_vec.len();
        let from_total = from_fn["total"].as_bool().unwrap_or(false);
        let to_total = to_fn["total"].as_bool().unwrap_or(false);
        let from_unconf = from_fn["unconfined"].as_bool().unwrap_or(false);
        let to_unconf = to_fn["unconfined"].as_bool().unwrap_or(false);
        let from_strength = from_fn["strength"].as_str().unwrap_or("none");
        let to_strength = to_fn["strength"].as_str().unwrap_or("none");

        let from_rank = strength_rank(from_strength);
        let to_rank = strength_rank(to_strength);

        let mut weak_reasons: Vec<String> = Vec::new();
        let mut strong_reasons: Vec<String> = Vec::new();

        // Ensures dropped or removed
        if to_ensures < from_ensures {
            weak_reasons.push(format!(
                "ensures count dropped: {} -> {}",
                from_ensures, to_ensures
            ));
        } else if from_ensures_vec.iter().any(|c| !to_ensures_vec.contains(c)) {
            weak_reasons.push("removed or changed ensures clause".to_string());
        }

        // Requires added
        if to_requires > from_requires {
            weak_reasons.push(format!(
                "requires count increased: {} -> {}",
                from_requires, to_requires
            ));
        } else if to_requires_vec.iter().any(|c| !from_requires_vec.contains(c)) {
            weak_reasons.push("added or changed requires clause".to_string());
        }

        // Total dropped
        if from_total && !to_total {
            weak_reasons.push("is_total changed from true to false".to_string());
        }

        // Unconfined gained
        if !from_unconf && to_unconf {
            weak_reasons.push("is_unconfined changed from false to true".to_string());
        }

        // Strength worsened
        if to_rank < from_rank {
            weak_reasons.push(format!(
                "strength grade worsened: {} -> {}",
                from_strength, to_strength
            ));
        }

        // Strengthening signals
        if to_ensures > from_ensures {
            strong_reasons.push(format!(
                "ensures count increased: {} -> {}",
                from_ensures, to_ensures
            ));
        }

        if to_requires < from_requires {
            strong_reasons.push(format!(
                "requires count decreased: {} -> {}",
                from_requires, to_requires
            ));
        }

        if !from_total && to_total {
            strong_reasons.push("gained is_total".to_string());
        }

        if from_unconf && !to_unconf {
            strong_reasons.push("dropped is_unconfined".to_string());
        }

        if to_rank > from_rank {
            strong_reasons.push(format!(
                "strength grade improved: {} -> {}",
                from_strength, to_strength
            ));
        }

        if !weak_reasons.is_empty() {
            weakened_fns.push(serde_json::json!({
                "name": name,
                "reasons": weak_reasons
            }));
        } else if !strong_reasons.is_empty() {
            strengthened_fns.push(serde_json::json!({
                "name": name,
                "reasons": strong_reasons
            }));
        } else {
            unchanged_count += 1;
        }
    }

    let contracts_weakened = !weakened_fns.is_empty() || !removed_fns.is_empty();

    let contract_diff = serde_json::json!({
        "contracts_weakened": contracts_weakened,
        "added_functions": added_fns,
        "removed_functions": removed_fns,
        "weakened_functions": weakened_fns,
        "strengthened_functions": strengthened_fns,
        "unchanged_functions": unchanged_count,
    });

    // Dependency diff
    let from_deps = from_ver
        .dependencies
        .iter()
        .map(|d| (d.name.clone(), d.version_req.clone()))
        .collect::<std::collections::HashMap<_, _>>();
    let to_deps = to_ver
        .dependencies
        .iter()
        .map(|d| (d.name.clone(), d.version_req.clone()))
        .collect::<std::collections::HashMap<_, _>>();

    let mut added_deps: Vec<serde_json::Value> = Vec::new();
    let mut removed_deps: Vec<serde_json::Value> = Vec::new();
    let mut changed_deps: Vec<serde_json::Value> = Vec::new();

    for (name, req) in &to_deps {
        if let Some(from_req) = from_deps.get(name) {
            if from_req != req {
                changed_deps.push(serde_json::json!({
                    "name": name,
                    "from_req": from_req,
                    "to_req": req
                }));
            }
        } else {
            added_deps.push(serde_json::json!({
                "name": name,
                "version_req": req
            }));
        }
    }

    for (name, req) in &from_deps {
        if !to_deps.contains_key(name) {
            removed_deps.push(serde_json::json!({
                "name": name,
                "version_req": req
            }));
        }
    }

    added_deps.sort_by_key(|d| d["name"].as_str().unwrap_or("").to_string());
    removed_deps.sort_by_key(|d| d["name"].as_str().unwrap_or("").to_string());
    changed_deps.sort_by_key(|d| d["name"].as_str().unwrap_or("").to_string());

    let dependency_diff = serde_json::json!({
        "added": added_deps,
        "removed": removed_deps,
        "changed": changed_deps,
    });

    // Metadata diff
    fn couplet_status_label(v: &crate::models::Verification) -> &'static str {
        if v.couplet_version.is_empty() || v.couplet_checked_fns == 0 {
            "unchecked"
        } else if v.couplet_impossible > 0 {
            "contradiction"
        } else if v.couplet_couplets > 0 {
            "loose"
        } else if v.couplet_draft > 0 {
            "not_settled"
        } else {
            "unique"
        }
    }

    fn rattle_guard_status_label(v: &crate::models::Verification) -> &'static str {
        if v.rattle_guard_version.is_empty() {
            "unchecked"
        } else if v.rattle_guard_blocking > 0 {
            "blocking"
        } else {
            "clean"
        }
    }

    let from_verified = from_ver.verification.proved;
    let to_verified = to_ver.verification.proved;
    let verification_regressed = from_verified && !to_verified;

    let from_couplet = couplet_status_label(&from_ver.verification);
    let to_couplet = couplet_status_label(&to_ver.verification);
    let from_guard = rattle_guard_status_label(&from_ver.verification);
    let to_guard = rattle_guard_status_label(&to_ver.verification);
    let from_license = &seed.license;
    let to_license = &seed.license;
    let license_changed = from_license != to_license;
    let size_bytes_delta = to_ver.size_bytes as i64 - from_ver.size_bytes as i64;

    let metadata_diff = serde_json::json!({
        "from_verification_status": if from_verified { "verified" } else { "unverified" },
        "to_verification_status": if to_verified { "verified" } else { "unverified" },
        "verification_regressed": verification_regressed,
        "from_couplet_status": from_couplet,
        "to_couplet_status": to_couplet,
        "from_rattle_guard_status": from_guard,
        "to_rattle_guard_status": to_guard,
        "from_license": from_license,
        "to_license": to_license,
        "license_changed": license_changed,
        "size_bytes_delta": size_bytes_delta,
    });

    // Compute overall upgrade safety
    let upgrade_safe = !capability_escalated
        && !transitive_capability_escalated
        && !contracts_weakened
        && !verification_regressed;

    // Collect risk reasons
    let mut risk_reasons: Vec<String> = Vec::new();
    if capability_escalated {
        risk_reasons.push("capability escalated".to_string());
    }
    if transitive_capability_escalated {
        risk_reasons.push("transitive capability escalated".to_string());
    }
    if contracts_weakened {
        risk_reasons.push("contracts weakened".to_string());
    }
    if verification_regressed {
        risk_reasons.push("verification regressed".to_string());
    }

    Ok(serde_json::json!({
        "schema": "maraca-version-diff-v1",
        "seed": seed.name,
        "from_version": from_ver.version,
        "to_version": to_ver.version,
        "upgrade_safe": upgrade_safe,
        "risk_reasons": risk_reasons,
        "capability_diff": capability_diff,
        "contract_diff": contract_diff,
        "dependency_diff": dependency_diff,
        "metadata_diff": metadata_diff,
    }))
}

/// Resolve optional from/to versions and compute a version diff. If a version is omitted,
/// default to the latest (for to) or the immediately preceding version (for from).
///
/// Errors:
/// - `"seed `<name>` not found"` — seed doesn't exist
/// - `"seed `<name>` has fewer than 2 published versions; at least two versions are needed to diff (use explicit from/to)"` — < 2 versions and at least one of from/to is None
/// - `"seed `<name>` has no version `<v>`"` — explicit version doesn't exist
pub async fn build_version_diff_for_seed(
    storage: &Arc<crate::storage::Storage>,
    seed_name: &str,
    from: Option<&str>,
    to: Option<&str>,
) -> Result<serde_json::Value, String> {
    let all_seeds = storage
        .list_all_seeds()
        .map_err(|e| format!("db error: {e}"))?;
    let seed = all_seeds
        .iter()
        .find(|s| s.name == seed_name)
        .ok_or_else(|| format!("seed `{seed_name}` not found"))?;

    if seed.versions.is_empty() {
        return Err(format!("seed `{seed_name}` has no published versions"));
    }

    // Resolve from_ver
    let from_ver = if let Some(from_str) = from {
        seed.versions
            .iter()
            .find(|v| v.version == from_str)
            .ok_or_else(|| format!("seed `{seed_name}` has no version `{}`", from_str))?
    } else if seed.versions.len() < 2 {
        // Need at least 2 versions if from is omitted
        return Err(format!(
            "seed `{seed_name}` has fewer than 2 published versions; at least two versions are needed to diff (use explicit from/to)"
        ));
    } else {
        // Default to the version immediately preceding `to` (or the first if to is latest)
        if let Some(to_str) = to {
            let to_idx = seed
                .versions
                .iter()
                .position(|v| v.version == to_str)
                .ok_or_else(|| format!("seed `{seed_name}` has no version `{}`", to_str))?;
            if to_idx == 0 {
                return Err(format!(
                    "version `{}` is the first version; specify an earlier `from` version",
                    to_str
                ));
            }
            &seed.versions[to_idx - 1]
        } else {
            // Both from and to are omitted; use versions[len-2] and versions[len-1]
            &seed.versions[seed.versions.len() - 2]
        }
    };

    // Resolve to_ver
    let to_ver = if let Some(to_str) = to {
        seed.versions
            .iter()
            .find(|v| v.version == to_str)
            .ok_or_else(|| format!("seed `{seed_name}` has no version `{}`", to_str))?
    } else {
        // Default to latest
        seed.versions.last().unwrap()
    };

    build_version_diff_document(storage, seed, from_ver, to_ver).await
}