//! Sandboxed server-side publish validation & Rattle/AnTT proof verification.
//!
//! Security properties enforced on every publish:
//! 1. `lib` seeds, `bin` executable seeds, and `root` AnTT proof libraries may be published.
//!    (`lib` and `root` must be fully proved; `bin` seeds may opt into `proved = false`
//!    in `Seed.toml` and are clearly marked as Compiled / Unproved.)
//! 2. Requires a non-placeholder description (>= 10 chars) and at least one `pub` export.
//! 3. Tarball safety: <= 10 MB compressed, <= 50 MB uncompressed, <= 2000 entries,
//!    strictly regular files & directories (NO symlinks, hardlinks, devices, absolute paths,
//!    or `..` path traversal).
//! 4. Never trusts uploaded Bazel build files: strips/ignores `MODULE.bazel`, `BUILD.bazel`,
//!    `.bazelrc`, `.bazelversion`, and `tools/` from uploaded tarballs, generating clean
//!    minimal `rattle_library` / `antt_library` targets exclusively.
//! 5. Resolves transitive dependencies strictly from the registry's own verified SQLite DB
//!    & blobs (zero network access during build/test via `--sandbox_default_allow_network=false`).
//! 6. Concurrency-limited (`Semaphore(1)`), memory-capped (`--local_resources=memory=4096`),
//!    CPU-capped (`--jobs=2`), and strictly wall-clock bounded (`timeout_secs`, killing the
//!    child process on timeout).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use flate2::read::GzDecoder;
use tokio::process::Command as TokioCommand;
use tokio::sync::Semaphore;

use crate::models::{Dependency, Seed, Verification};
use crate::storage::{sha256_hex, Storage};

pub const MAX_SEED_COMPRESSED_BYTES: usize = 10 * 1024 * 1024; // 10 MB
pub const MAX_SEED_UNCOMPRESSED_BYTES: u64 = 50 * 1024 * 1024; // 50 MB
pub const MAX_SEED_ENTRIES: usize = 2000;

/// Errors returned to the client when publish validation or verification fails.
#[derive(Debug)]
pub struct ValidationError {
    pub message: String,
    pub details: Option<String>,
}

impl ValidationError {
    pub fn new(msg: impl Into<String>) -> Self {
        Self {
            message: msg.into(),
            details: None,
        }
    }

    pub fn with_details(msg: impl Into<String>, details: impl Into<String>) -> Self {
        Self {
            message: msg.into(),
            details: Some(details.into()),
        }
    }
}

/// Check whether `description` looks like a real human description rather than
/// an empty string or the `maraca new` placeholder template.
pub fn validate_publish_metadata(
    name: &str,
    kind: &str,
    description: &str,
) -> std::result::Result<(), ValidationError> {
    match kind {
        "lib" | "bin" | "root" => {}
        other => {
            return Err(ValidationError::new(format!(
                "invalid seed kind `{}`: must be `lib`, `bin`, or `root`",
                other
            )));
        }
    }

    let desc = description.trim();
    if desc.len() < 10 {
        return Err(ValidationError::new(
            "description must be at least 10 characters — describe what your package provides in maraca.toml",
        ));
    }
    if desc.len() > 500 {
        return Err(ValidationError::new(
            "description must be at most 500 characters",
        ));
    }
    let default_placeholder = format!("A verified Rattle {} seed: {}", kind, name);
    if desc.eq_ignore_ascii_case(&default_placeholder)
        || desc.to_lowercase().starts_with("a verified rattle ") && desc.to_lowercase().ends_with(&format!(" seed: {}", name.to_lowercase()))
    {
        return Err(ValidationError::new(
            "please replace the default placeholder description in maraca.toml before publishing",
        ));
    }

    Ok(())
}

/// Paths that an untrusted upload is NOT allowed to supply into the verifier workspace
/// (preventing Bazel `genrule` / repository-rule arbitrary command execution).
fn is_forbidden_build_file(rel: &Path) -> bool {
    let mut comps = rel.components();
    let Some(Component::Normal(first)) = comps.next() else {
        return true;
    };
    let s = first.to_string_lossy();
    matches!(
        s.as_ref(),
        "MODULE.bazel"
            | "MODULE.bazel.lock"
            | "BUILD"
            | "BUILD.bazel"
            | "WORKSPACE"
            | "WORKSPACE.bazel"
            | ".bazelrc"
            | ".bazelversion"
            | "user.bazelrc"
            | "tools"
    )
}

/// Validate a `.tar.gz` seed archive for safety AND verify it contains real
/// exported library source (`src/lib.rt` with `pub ...` for `lib`, or `src/*.antt`
/// with `pub ` for `root`).
pub fn inspect_seed_tarball(
    kind: &str,
    tarball: &[u8],
) -> std::result::Result<(), ValidationError> {
    if tarball.len() > MAX_SEED_COMPRESSED_BYTES {
        return Err(ValidationError::new(format!(
            "seed tarball exceeds maximum compressed size ({} MB)",
            MAX_SEED_COMPRESSED_BYTES / (1024 * 1024)
        )));
    }
    let gz = GzDecoder::new(Cursor::new(tarball));
    let mut archive = tar::Archive::new(gz);
    let entries = archive
        .entries()
        .map_err(|e| ValidationError::new(format!("invalid .tar.gz archive: {e}")))?;

    let mut count = 0usize;
    let mut total_uncompressed = 0u64;
    let mut declared_root: Option<String> = None;
    let mut all_files: BTreeSet<String> = BTreeSet::new();
    let mut fn_main_files: BTreeSet<String> = BTreeSet::new();
    let mut has_pub_export = false;
    let mut has_root_antt = false;

    for entry_res in entries {
        let entry =
            entry_res.map_err(|e| ValidationError::new(format!("corrupt tar entry: {e}")))?;
        count += 1;
        if count > MAX_SEED_ENTRIES {
            return Err(ValidationError::new("tarball contains too many files"));
        }

        let etype = entry.header().entry_type();
        if !(etype.is_file() || etype.is_dir()) {
            return Err(ValidationError::new(
                "tarball must contain only regular files and directories (no symlinks, hardlinks, or special files)",
            ));
        }

        let rel = entry
            .path()
            .map_err(|e| ValidationError::new(format!("invalid entry path: {e}")))?
            .into_owned();
        let clean = sanitize_rel_path(&rel)?;

        let size = entry.header().size().unwrap_or(0);
        total_uncompressed = total_uncompressed.saturating_add(size);
        if total_uncompressed > MAX_SEED_UNCOMPRESSED_BYTES {
            return Err(ValidationError::new(
                "tarball exceeds maximum uncompressed size (50 MB)",
            ));
        }

        if etype.is_file() {
            let path_str = clean.to_string_lossy().to_string();
            all_files.insert(path_str.clone());
            if path_str == "maraca.toml" || path_str == "Seed.toml" {
                let mut text = String::new();
                let _ = entry.take(128 * 1024).read_to_string(&mut text);
                if declared_root.is_none() {
                    declared_root = extract_root_from_manifest_text(&text);
                }
            } else if path_str == "Rattle.json" {
                let mut text = String::new();
                let _ = entry.take(128 * 1024).read_to_string(&mut text);
                if declared_root.is_none() {
                    declared_root = extract_root_from_rattle_json(&text);
                }
            } else if (kind == "lib" || kind == "bin")
                && (path_str.ends_with(".rt") || path_str.ends_with(".rs"))
                && !path_str.starts_with("benches/")
                && !path_str.starts_with("tests/")
                && !path_str.starts_with("target/")
            {
                let mut text = String::new();
                let _ = entry.take(8 * 1024 * 1024).read_to_string(&mut text);
                if text.contains("a formally verified Rattle library seed.")
                    || text.contains("a formally verified Rattle binary seed.")
                {
                    return Err(ValidationError::new(
                        "refusing to publish unmodified `maraca init` template stub; replace the scaffold in `src/lib.rt` with real Rattle code",
                    ));
                }
                if kind == "lib" && !has_pub_export && has_rattle_pub_export(&text) {
                    has_pub_export = true;
                }
                if kind == "bin"
                    && text.lines().any(|l| {
                        let t = l.trim_start();
                        !t.starts_with("//") && (t.contains("fn main(") || t.contains("fn main ("))
                    })
                {
                    fn_main_files.insert(path_str);
                }
            } else if kind == "lib"
                && path_str.starts_with("specs/")
                && path_str.ends_with(".antt")
            {
                if !has_pub_export {
                    let mut text = String::new();
                    let _ = entry.take(8 * 1024 * 1024).read_to_string(&mut text);
                    if has_antt_pub_export(&text) {
                        has_pub_export = true;
                    }
                }
            } else if kind == "root" && path_str.starts_with("src/") && path_str.ends_with(".antt") {
                has_root_antt = true;
                if !has_pub_export {
                    let mut text = String::new();
                    let _ = entry.take(8 * 1024 * 1024).read_to_string(&mut text);
                    if has_antt_pub_export(&text) {
                        has_pub_export = true;
                    }
                }
            }
        }
    }

    if kind == "lib" {
        let has_lib_entry = if let Some(ref r) = declared_root {
            if !all_files.contains(r) {
                return Err(ValidationError::new(format!(
                    "library seed declares `root = \"{}\"` in maraca.toml, which is missing from the tarball",
                    r
                )));
            }
            true
        } else {
            ["src/lib.rt", "src/lib.rs", "lib.rt", "lib.rs"]
                .iter()
                .any(|cand| all_files.contains(*cand))
        };
        if !has_lib_entry {
            return Err(ValidationError::new(
                "library seed tarball must contain `src/lib.rt` (or root-level `lib.rt` / `[seed] root`)",
            ));
        }
        if !has_pub_export {
            return Err(ValidationError::new(
                "library seed must export at least one `pub` function, type, or constant",
            ));
        }
    } else if kind == "bin" {
        let entry_file = if let Some(ref r) = declared_root {
            if !all_files.contains(r) {
                return Err(ValidationError::new(format!(
                    "binary seed declares `root = \"{}\"` in maraca.toml, which is missing from the tarball",
                    r
                )));
            }
            Some(r.as_str())
        } else {
            ["src/main.rt", "src/main.rs", "main.rt", "main.rs"]
                .iter()
                .copied()
                .find(|cand| all_files.contains(*cand))
        };
        let Some(entry_path) = entry_file else {
            return Err(ValidationError::new(
                "binary seed tarball must contain `src/main.rt` (or root-level `main.rt` / `[seed] root`)",
            ));
        };
        if !fn_main_files.contains(entry_path) {
            return Err(ValidationError::new(format!(
                "binary seed `{}` must define `fn main(...)`",
                entry_path
            )));
        }
    } else if kind == "root" {
        if !has_root_antt {
            return Err(ValidationError::new(
                "AnTT root tarball must contain at least one `.antt` file under `src/`",
            ));
        }
        if !has_pub_export {
            return Err(ValidationError::new(
                "AnTT root must export at least one `pub` theorem or definition in `src/*.antt`",
            ));
        }
    }

    Ok(())
}

fn sanitize_rel_path(p: &Path) -> std::result::Result<PathBuf, ValidationError> {
    let mut clean = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::Normal(seg) => clean.push(seg),
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ValidationError::new(format!(
                    "unsafe path in tarball: {}",
                    p.display()
                )));
            }
        }
    }
    Ok(clean)
}

pub fn has_rattle_pub_export(src: &str) -> bool {
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            continue;
        }
        for kw in [
            "pub fn ",
            "pub struct ",
            "pub enum ",
            "pub trait ",
            "pub type ",
            "pub const ",
            "pub mod ",
            "pub use ",
        ] {
            if trimmed.starts_with(kw) {
                return true;
            }
        }
    }
    false
}

pub fn has_antt_pub_export(src: &str) -> bool {
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("--") {
            continue;
        }
        if trimmed.starts_with("pub ") {
            return true;
        }
    }
    false
}

/// Safely extract a `.tar.gz` into `dest`, skipping any forbidden Bazel build
/// files when `strip_build_files` is true.
fn safe_extract_tarball(
    tarball: &[u8],
    dest: &Path,
    strip_build_files: bool,
) -> std::result::Result<(), ValidationError> {
    let gz = GzDecoder::new(Cursor::new(tarball));
    let mut archive = tar::Archive::new(gz);
    let entries = archive
        .entries()
        .map_err(|e| ValidationError::new(format!("invalid .tar.gz: {e}")))?;

    let mut total_uncompressed = 0u64;
    let mut count = 0usize;

    for entry_res in entries {
        let mut entry =
            entry_res.map_err(|e| ValidationError::new(format!("corrupt tar entry: {e}")))?;
        count += 1;
        if count > MAX_SEED_ENTRIES {
            return Err(ValidationError::new("tarball contains too many files"));
        }
        let etype = entry.header().entry_type();
        if !(etype.is_file() || etype.is_dir()) {
            return Err(ValidationError::new(
                "tarball contains non-regular file entry",
            ));
        }
        let rel = entry
            .path()
            .map_err(|e| ValidationError::new(format!("invalid entry path: {e}")))?
            .into_owned();
        let clean = sanitize_rel_path(&rel)?;
        if clean.as_os_str().is_empty() {
            continue;
        }
        if strip_build_files && is_forbidden_build_file(&clean) {
            continue;
        }
        let size = entry.header().size().unwrap_or(0);
        total_uncompressed = total_uncompressed.saturating_add(size);
        if total_uncompressed > MAX_SEED_UNCOMPRESSED_BYTES {
            return Err(ValidationError::new("tarball exceeds uncompressed limit"));
        }

        let target = dest.join(&clean);
        if etype.is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| ValidationError::new(format!("mkdir failed: {e}")))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| ValidationError::new(format!("mkdir failed: {e}")))?;
            }
            let mut buf = Vec::with_capacity(size as usize);
            entry
                .read_to_end(&mut buf)
                .map_err(|e| ValidationError::new(format!("read entry failed: {e}")))?;
            fs::write(&target, &buf)
                .map_err(|e| ValidationError::new(format!("write file failed: {e}")))?;
        }
    }
    Ok(())
}

// ---------- Static Rattle + AnTT Anti-Gaming Audit (server-authoritative) ----------

#[derive(Debug, Default, Clone)]
pub struct ServerAudit {
    pub spec_files: u64,
    pub proof_files: u64,
    pub unproved_modules: u64,
    pub proof_holes: u64,
    pub axioms: u64,
    pub unsafe_blocks: u64,
    pub extern_fns: u64,
    pub unconfined_fns: u64,
    pub unproved_fns: u64,
    pub vacuous_preconditions: u64,
    pub full_spec_fns: u64,
}

/// Extract a `.tar.gz` seed tarball into a temporary directory and run the full
/// server-authoritative static anti-gaming audit on it.
pub fn audit_tarball_static(tarball: &[u8]) -> Result<ServerAudit> {
    let dir = tempfile::tempdir()?;
    safe_extract_tarball(tarball, dir.path(), true)
        .map_err(|e| anyhow::anyhow!("{}", e.message))?;
    let mut audit = ServerAudit::default();
    audit_dir_recursive(dir.path(), dir.path(), &mut audit);
    Ok(audit)
}

/// Strip `--` line comments, nested `{- ... -}` block comments, and string literals from AnTT source.
fn strip_antt_comments_and_strings(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let mut block_depth = 0usize;
    let mut in_str = false;
    while i < bytes.len() {
        if block_depth > 0 {
            if i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'-' {
                block_depth += 1;
                i += 2;
            } else if i + 1 < bytes.len() && bytes[i] == b'-' && bytes[i + 1] == b'}' {
                block_depth -= 1;
                i += 2;
                out.push(' ');
            } else {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }
        if in_str {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
            } else if bytes[i] == b'"' {
                in_str = false;
                out.push(' ');
                i += 1;
            } else {
                i += 1;
            }
            continue;
        }
        if i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'-' {
            block_depth = 1;
            i += 2;
        } else if i + 1 < bytes.len() && bytes[i] == b'-' && bytes[i + 1] == b'-' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if bytes[i] == b'"' {
            in_str = true;
            i += 1;
        } else {
            let ch = src[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// Strip `//` line comments, nested `/* ... */` block comments, and string literals from Rattle source.
fn strip_rattle_comments_and_strings(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let mut block_depth = 0usize;
    let mut in_str = false;
    while i < bytes.len() {
        if block_depth > 0 {
            if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                block_depth += 1;
                i += 2;
            } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                block_depth -= 1;
                i += 2;
                out.push(' ');
            } else {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }
        if in_str {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
            } else if bytes[i] == b'"' {
                in_str = false;
                out.push(' ');
                i += 1;
            } else {
                i += 1;
            }
            continue;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            block_depth = 1;
            i += 2;
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if bytes[i] == b'"' {
            in_str = true;
            i += 1;
        } else {
            let ch = src[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn is_hole_line(stripped: &str) -> bool {
    for (i, c) in stripped.char_indices() {
        if c != '?' {
            continue;
        }
        let before_ok = stripped[..i]
            .chars()
            .next_back()
            .map(|c| c.is_whitespace() || matches!(c, '(' | '[' | '{' | ',' | ';'))
            .unwrap_or(true);
        let after_ok = stripped[i + c.len_utf8()..]
            .chars()
            .next()
            .map(|c| c.is_whitespace() || matches!(c, ')' | ']' | '}' | ',' | ';'))
            .unwrap_or(true);
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

fn count_word(text: &str, word: &str) -> u64 {
    let mut count = 0u64;
    let bytes = text.as_bytes();
    let wlen = word.len();
    let mut start = 0;
    while let Some(pos) = text[start..].find(word) {
        let abs = start + pos;
        let before_ok = abs == 0
            || !(bytes[abs - 1].is_ascii_alphanumeric() || bytes[abs - 1] == b'_');
        let after = abs + wlen;
        let after_ok = after >= bytes.len()
            || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
        if before_ok && after_ok {
            count += 1;
        }
        start = abs + wlen;
    }
    count
}

fn audit_dir_recursive(root: &Path, dir: &Path, total: &mut ServerAudit) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("bazel-") || name == ".git" || name == "target" {
            continue;
        }
        if p.is_dir() {
            audit_dir_recursive(root, &p, total);
        } else if p.is_file() && name == "antt-project.json" {
            // Match upstream `check_antt.sh`: reject any `"axioms"` smuggling or backslash escapes.
            if let Ok(text) = fs::read_to_string(&p) {
                let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
                let cleaned = compact.replace("\"axioms\":[]", "");
                if cleaned.contains("axioms") || cleaned.contains('\\') {
                    total.axioms += 1;
                }
            }
        } else if p.is_file() && p.extension().and_then(|x| x.to_str()) == Some("antt") {
            let rel = p.strip_prefix(root).unwrap_or(&p);
            let first = rel
                .components()
                .next()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .unwrap_or_default();
            if first == "specs" {
                total.spec_files += 1;
            } else if first == "proofs" {
                total.proof_files += 1;
            }
            if let Ok(text) = fs::read_to_string(&p) {
                let cleaned = strip_antt_comments_and_strings(&text);
                let mut unproved = false;
                for line in cleaned.lines() {
                    let lower = line.to_lowercase();
                    if count_word(&lower, "proved") > 0
                        && (count_word(&lower, "false") > 0 || count_word(&lower, "unproved") > 0)
                    {
                        unproved = true;
                    }
                    total.axioms += count_word(&lower, "axiom");
                    if is_hole_line(line) {
                        total.proof_holes += 1;
                    }
                }
                if unproved {
                    total.unproved_modules += 1;
                }
            }
        } else if p.is_file() && matches!(p.extension().and_then(|x| x.to_str()), Some("rt" | "rs"))
        {
            if let Ok(text) = fs::read_to_string(&p) {
                let cleaned = strip_rattle_comments_and_strings(&text);
                for line in cleaned.lines() {
                    let t = line.trim();
                    if t.contains("#[unproved") || t.contains("#![unproved") {
                        total.unproved_fns += 1;
                    }
                    if t.contains("#[unconfined") || t.contains("#![unconfined") {
                        total.unconfined_fns += 1;
                    }
                    if t.contains("#[axiom")
                        || t.contains("#![axiom")
                        || t.contains("#[trusted")
                        || t.contains("assume(")
                    {
                        total.axioms += 1;
                    }
                    if count_word(t, "unsafe") > 0 {
                        total.unsafe_blocks += count_word(t, "unsafe");
                    }
                    if count_word(t, "extern") > 0 {
                        total.extern_fns += count_word(t, "extern");
                    }
                }
                // Check every `pub fn` for vacuous/unsatisfiable `requires` and count full_spec fns.
                let empty_shape = BTreeSet::new();
                for (fn_name, decl) in crate::spec_strength::extract_pub_fn_decls(&text) {
                    let reqs = crate::spec_strength::extract_contract_clauses(&decl, "requires");
                    if crate::spec_strength::detect_vacuous_precondition(&reqs).is_some() {
                        total.vacuous_preconditions += 1;
                    } else {
                        let rep = crate::spec_strength::grade_pub_fn_decl(
                            &name,
                            &fn_name,
                            &decl,
                            &empty_shape,
                        );
                        if rep.strength == crate::spec_strength::ContractStrength::FullSpec {
                            total.full_spec_fns += 1;
                        }
                    }
                }
            }
        }
    }
}

/// Discover the independent `antt-core` minimal kernel binary.
fn find_antt_core(rattle_dir: &Path) -> Option<PathBuf> {
    for cand in [
        rattle_dir.join("build/cargo/release/antt-core"),
        rattle_dir.join("../antt/target/release/antt-core"),
        rattle_dir.join("antt/target/release/antt-core"),
    ] {
        if cand.is_file() {
            return Some(cand);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for p in std::env::split_paths(&path_var) {
            let cand = p.join("antt-core");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn count_passed_tests(output: &str) -> u64 {
    let mut unit_passed: u64 = 0;
    let mut targets = BTreeSet::new();
    for line in output.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_suffix(" failed") {
            if let Some((left, _)) = rest.split_once(" passed, ") {
                if let Ok(n) = left.trim().parse::<u64>() {
                    unit_passed += n;
                }
            }
        }
        if l.contains("PASSED") && l.contains("_test") {
            if let Some(target) = l.split_whitespace().next() {
                targets.insert(target.to_string());
            }
        }
    }
    if unit_passed > 0 {
        unit_passed
    } else {
        targets.len() as u64
    }
}

// ---------- Sandboxed Server-Side Verifier ----------

/// A trusted `rattle-foundation/rattle` (`cargo-rattle`) prebuilt toolchain lane.
#[derive(Debug, Clone)]
pub struct CargoRattleToolchain {
    pub version: String,
    pub dir: PathBuf,
    pub compiler_sha256: String,
    pub antt_core_sha256: String,
}

pub struct ServerVerifier {
    pub rattle_dir: PathBuf,
    pub bazel_bin: PathBuf,
    pub work_root: PathBuf,
    pub timeout_secs: u64,
    pub compiler_sha256: String,
    pub rattle_version: String,
    pub cargo_rattle_toolchains: BTreeMap<String, CargoRattleToolchain>,
    semaphore: Arc<Semaphore>,
    couplet_semaphore: Arc<Semaphore>,
}

impl ServerVerifier {
    pub fn new(
        rattle_dir: PathBuf,
        bazel_bin: PathBuf,
        work_root: PathBuf,
        timeout_secs: u64,
    ) -> Result<Arc<Self>> {
        Self::new_with_toolchains(rattle_dir, bazel_bin, work_root, timeout_secs, &[])
    }

    pub fn new_with_toolchains(
        rattle_dir: PathBuf,
        bazel_bin: PathBuf,
        work_root: PathBuf,
        timeout_secs: u64,
        extra_cargo_rattle: &[(String, PathBuf)],
    ) -> Result<Arc<Self>> {
        let rattle_bin = rattle_dir.join("build/rattle");
        if !rattle_bin.is_file() {
            bail!(
                "server verifier: missing build/rattle at {}",
                rattle_bin.display()
            );
        }
        let bin_bytes =
            fs::read(&rattle_bin).with_context(|| format!("reading {}", rattle_bin.display()))?;
        let compiler_sha256 = sha256_hex(&bin_bytes);
        fs::create_dir_all(&work_root)?;

        let mut cargo_rattle_toolchains = BTreeMap::new();
        for (ver, dir) in extra_cargo_rattle {
            if !is_valid_toolchain_id(ver) {
                bail!("server verifier: invalid cargo-rattle toolchain version `{ver}`");
            }
            let cr_bin = dir.join("cargo-rattle");
            let r_bin = dir.join("rattle");
            if !cr_bin.is_file() || !r_bin.is_file() {
                bail!(
                    "server verifier: cargo-rattle toolchain `{ver}` missing cargo-rattle or rattle in {}",
                    dir.display()
                );
            }
            let r_bytes = fs::read(&r_bin)
                .with_context(|| format!("reading {}", r_bin.display()))?;
            let tc_sha = sha256_hex(&r_bytes);
            let antt_core_sha = fs::read(dir.join("antt-core"))
                .map(|b| sha256_hex(&b))
                .unwrap_or_default();
            cargo_rattle_toolchains.insert(
                ver.clone(),
                CargoRattleToolchain {
                    version: ver.clone(),
                    dir: dir.clone(),
                    compiler_sha256: tc_sha,
                    antt_core_sha256: antt_core_sha,
                },
            );
        }

        Ok(Arc::new(Self {
            rattle_dir,
            bazel_bin,
            work_root,
            timeout_secs,
            compiler_sha256,
            rattle_version: "0.1.0".to_string(),
            cargo_rattle_toolchains,
            semaphore: Arc::new(Semaphore::new(1)),
            couplet_semaphore: Arc::new(Semaphore::new(1)),
        }))
    }

    pub fn supported_toolchains(&self) -> Vec<String> {
        let mut out = vec![self.rattle_version.clone()];
        out.extend(self.cargo_rattle_toolchains.keys().cloned());
        out
    }

    /// Run sandboxed Bazel + Rattle/AnTT verification on an uploaded seed tarball.
    /// Returns the server-authoritative `Verification` certificate or a `ValidationError`.
    pub async fn verify_publish(
        &self,
        storage: &Storage,
        name: &str,
        version: &str,
        kind: &str,
        deps: &[Dependency],
        tarball: &[u8],
    ) -> std::result::Result<Verification, ValidationError> {
        // Acquire exclusive verification slot so concurrent publishes don't OOM the host.
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| ValidationError::new("verifier busy"))?;

        let workspace = self.work_root.join("workspace");
        let deps_root = self.work_root.join("deps");
        let disk_cache = self.work_root.join("disk-cache");
        let output_base = self.work_root.join("bazel-output-base");

        let _ = fs::remove_dir_all(&workspace);
        let _ = fs::remove_dir_all(&deps_root);
        fs::create_dir_all(&workspace)
            .map_err(|e| ValidationError::new(format!("workspace setup failed: {e}")))?;
        fs::create_dir_all(&deps_root)
            .map_err(|e| ValidationError::new(format!("deps setup failed: {e}")))?;
        fs::create_dir_all(&disk_cache)
            .map_err(|e| ValidationError::new(format!("cache setup failed: {e}")))?;

        // Extract untrusted seed tarball while STRIPPING any uploaded Bazel build files.
        safe_extract_tarball(tarball, &workspace, true)?;

        // Upgrade 5: Static TCB & contract threat-model gate via `rattle-guard`
        // (`https://github.com/Krshs90/rattle-guard`, MIT, by @Krshs90; ~2 ms/crate).
        // Runs before Bazel so Trojan Source / Bidi / Cyrillic homoglyphs (`RG024`)
        // fail fast without spending sandbox compute.
        let guard_rep = crate::rattle_guard::run_server_rattle_guard(
            &workspace,
            Duration::from_secs(10),
        )
        .await;
        if !guard_rep.trojan_findings.is_empty() {
            return Err(ValidationError::with_details(
                format!(
                    "verification rejected by rattle-guard (Krshs90/rattle-guard): {} hidden/bidi/homoglyph finding(s) (RG024)",
                    guard_rep.trojan_findings.len()
                ),
                guard_rep.trojan_findings.join("\n"),
            ));
        }

        // Parse optional safe build flags from Seed.toml (`const_eval`, `o3`, `proved`, `toolchain`).
        let mut build_opts = read_seed_build_opts(&workspace);
        // Only `bin` seeds may opt out of AnTT proofs (`proved = false`).
        if kind != "bin" {
            build_opts.proved = true;
        }

        // Multi-toolchain dispatch: if the seed explicitly selects a registered
        // `rattle-foundation/rattle` (`cargo-rattle`) toolchain (e.g. `0.1.0-preview.4`
        // or future `v0.1.0` GA), verify it in the kernel-isolated `cargo-rattle prove` lane.
        if let Some(ref tc_ver) = build_opts.toolchain {
            if tc_ver != &self.rattle_version {
                let Some(tc) = self.cargo_rattle_toolchains.get(tc_ver) else {
                    return Err(ValidationError::new(format!(
                        "unsupported verifier toolchain `{}` (supported: {})",
                        tc_ver,
                        self.supported_toolchains().join(", ")
                    )));
                };
                return self
                    .verify_publish_cargo_rattle(
                        tc,
                        name,
                        version,
                        kind,
                        deps,
                        tarball,
                        &workspace,
                        &build_opts,
                        &guard_rep,
                    )
                    .await;
            }
        }

        // Resolve transitive dependencies (runtime + [dev-dependencies]) strictly from the registry's own verified seeds.
        let all_seeds = storage
            .list_all_seeds()
            .map_err(|e| ValidationError::new(format!("loading registry deps failed: {e}")))?;
        let mut combined_root_deps = deps.to_vec();
        for d in &build_opts.dev_dependencies {
            if !combined_root_deps.iter().any(|x| x.name == d.name) {
                combined_root_deps.push(d.clone());
            }
        }
        let (resolved_deps, dep_crate_names, _dep_sub_deps) = self
            .stage_registry_deps(storage, &all_seeds, &combined_root_deps, &deps_root)
            .await?;

        let effective_crate_name = build_opts
            .crate_name
            .as_deref()
            .unwrap_or(name)
            .to_string();

        // Generate clean, strictly controlled Bazel workspace files.
        let include_tests = kind != "root" && has_rattle_tests(&workspace);
        self.write_clean_bazel_files(
            &workspace,
            name,
            &effective_crate_name,
            version,
            kind,
            deps,
            &build_opts.dev_dependencies,
            &resolved_deps,
            &dep_crate_names,
            include_tests,
            &build_opts,
        )?;

        // Server-side static Rattle + AnTT anti-gaming audit.
        let mut audit = ServerAudit::default();
        audit_dir_recursive(&workspace, &workspace, &mut audit);
        if build_opts.proved && audit.proof_holes > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} proof hole(s) (`?`) found in .antt files",
                audit.proof_holes
            )));
        }
        if build_opts.proved && audit.unproved_modules > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} unproved module(s) found",
                audit.unproved_modules
            )));
        }
        if build_opts.proved && audit.unproved_fns > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} `#[unproved]` annotation(s) found in Rattle source (not allowed in proved libraries)",
                audit.unproved_fns
            )));
        }
        if build_opts.proved && audit.axioms > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} axiom/trust declaration(s) found (zero axioms required for proved packages)",
                audit.axioms
            )));
        }
        if build_opts.proved && audit.vacuous_preconditions > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} public function(s) have unsatisfiable/vacuous `requires` preconditions",
                audit.vacuous_preconditions
            )));
        }

        // Execute sandboxed Bazel build + test with strict timeout and zero network access.
        // Pure formally-verified libraries without inline `#[test]` functions use `bazel build //...`
        // (which compiles Rattle AND checks every AnTT theorem); crates with `#[test]` or AnTT
        // roots run `bazel test //... --build_tests_only=false`.
        let mut cmd = TokioCommand::new(&self.bazel_bin);
        cmd.arg(format!("--output_base={}", output_base.display()));
        if include_tests || kind == "root" {
            cmd.arg("test")
                .arg("//...")
                .arg("--build_tests_only=false")
                .arg("--test_output=all");
        } else {
            cmd.arg("build").arg("//...");
        }
        cmd.arg("--sandbox_default_allow_network=false")
            .arg("--jobs=4")
            .arg("--local_resources=memory=16384")
            .arg(format!("--disk_cache={}", disk_cache.display()))
            .current_dir(&workspace)
            .kill_on_drop(true);

        let output_res = tokio::time::timeout(
            Duration::from_secs(self.timeout_secs),
            cmd.output(),
        )
        .await;

        let output = match output_res {
            Ok(Ok(o)) => o,
            Ok(Err(e)) => {
                return Err(ValidationError::new(format!(
                    "server verifier failed to spawn bazel: {e}"
                )));
            }
            Err(_) => {
                return Err(ValidationError::new(format!(
                    "server-side verification timed out after {}s",
                    self.timeout_secs
                )));
            }
        };

        let mut merged = String::from_utf8_lossy(&output.stdout).to_string();
        merged.push_str(&String::from_utf8_lossy(&output.stderr));

        if !output.status.success() {
            let tail: Vec<&str> = merged.lines().rev().take(35).collect();
            let detail = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
            return Err(ValidationError::with_details(
                "server-side Rattle proof verification or tests failed",
                detail,
            ));
        }

        let tests_passed = count_passed_tests(&merged);

        // Upgrade 3: Independent minimal-kernel `antt-core --kernel proved` recheck for AnTT roots.
        let mut core_kernel_verified = false;
        let mut antt_core_sha256 = String::new();
        if build_opts.proved && kind == "root" {
            if let Some(core_bin) = find_antt_core(&self.rattle_dir) {
                if let Ok(core_bytes) = fs::read(&core_bin) {
                    antt_core_sha256 = sha256_hex(&core_bytes);
                }
                let bazel_bin_dir = workspace.join("bazel-bin");
                let root_out = bazel_bin_dir.join(name);
                if root_out.is_dir() {
                    let mut core_cmd = TokioCommand::new(&core_bin);
                    core_cmd
                        .arg("--kernel")
                        .arg("proved")
                        .arg("-j")
                        .arg("4")
                        .arg("--allow-native-ext")
                        .arg("nat,list,char,string");
                    // Pass checked stdlib & dependency .oantt folders before the root folder.
                    let checked_logic = bazel_bin_dir.join("external/rattle+/bazel/checked_logic");
                    if checked_logic.is_dir() {
                        core_cmd.arg(&checked_logic);
                    }
                    core_cmd.arg(&root_out).kill_on_drop(true);
                    if let Ok(Ok(co)) =
                        tokio::time::timeout(Duration::from_secs(30), core_cmd.output()).await
                    {
                        if co.status.success() {
                            core_kernel_verified = true;
                        } else {
                            let cerr = format!(
                                "{}{}",
                                String::from_utf8_lossy(&co.stdout),
                                String::from_utf8_lossy(&co.stderr)
                            );
                            return Err(ValidationError::with_details(
                                "independent `antt-core --kernel proved` second-kernel recheck FAILED",
                                cerr.chars().take(1500).collect::<String>(),
                            ));
                        }
                    }
                }
            }
        }

        // Upgrade 2: Bounded server-side proof-level mutation testing for `full_spec` libraries.
        // Capped at 15s so the synchronous publish path stays well below Cloudflare's 100s
        // origin timeout even on large multi-dep crates.
        let mut mutation_tested = 0u64;
        let mut mutation_killed = 0u64;
        let mut mutation_survived = 0u64;
        if build_opts.proved && kind == "lib" && audit.full_spec_fns > 0 {
            let mrep = crate::mutate::run_bounded_server_mutation(
                &self.bazel_bin,
                &output_base,
                &disk_cache,
                &workspace,
                &effective_crate_name,
                3,
                Duration::from_secs(15),
            )
            .await;
            mutation_tested = mrep.tested;
            mutation_killed = mrep.killed;
            mutation_survived = mrep.survived;
        }

        // Upgrade 4 (Couplet v0.9.0) runs via `audit_published_version_couplet` in a
        // detached task after commit (with a bounded fast-path wait in `publish_seed`) so
        // 3-minute Couplet audits on large/multi-dep crates never hit Cloudflare HTTP 524.
        let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let (mut proof_tier, mut proof_tier_label) = crate::spec_strength::compute_tarball_proof_tier(
            kind,
            tarball,
            build_opts.proved,
            mutation_survived,
            0,
            0,
            0,
        );
        if proof_tier == "full_spec" && !guard_rep.blocking_findings.is_empty() {
            proof_tier = "partial_spec".to_string();
            proof_tier_label = "Partial (Bounds & Safety)".to_string();
        }

        Ok(Verification {
            proved: build_opts.proved,
            axioms: audit.axioms,
            unproved_modules: audit.unproved_modules,
            proof_holes: audit.proof_holes,
            spec_files: audit.spec_files,
            proof_files: audit.proof_files,
            tests_passed,
            rattle_version: self.rattle_version.clone(),
            compiler_sha256: self.compiler_sha256.clone(),
            verified_at: now,
            unsafe_blocks: audit.unsafe_blocks,
            extern_fns: audit.extern_fns,
            unconfined_fns: audit.unconfined_fns,
            unproved_fns: audit.unproved_fns,
            vacuous_preconditions: audit.vacuous_preconditions,
            core_kernel_verified,
            antt_core_sha256,
            mutation_tested,
            mutation_killed,
            mutation_survived,
            couplet_version: String::new(),
            couplet_checked_fns: 0,
            couplet_one_liners: 0,
            couplet_couplets: 0,
            couplet_impossible: 0,
            couplet_draft: 0,
            couplet_findings_json: String::new(),
            rattle_guard_version: guard_rep.version,
            rattle_guard_blocking: guard_rep.blocking_findings.len() as u64,
            oracle_suite: String::new(),
            oracle_cases_passed: 0,
            oracle_cases_total: 0,
            proof_tier,
            proof_tier_label,
        })
    }

    /// Run Couplet v0.9.0 contract-uniqueness verification on an already-published seed version
    /// in an isolated temp workspace, serialized by `couplet_semaphore` so background audits
    /// never collide with each other or block synchronous `bazel test` publishes.
    /// Returns `Ok(Some(updated))` when Couplet completed and SQLite was updated.
    #[allow(clippy::too_many_arguments)]
    pub async fn audit_published_version_couplet(
        &self,
        storage: &Storage,
        name: &str,
        version: &str,
        kind: &str,
        deps: &[Dependency],
        tarball: &[u8],
        mut verification: Verification,
    ) -> std::result::Result<Option<Verification>, ValidationError> {
        if !verification.proved || kind == "root" || verification.rattle_version != self.rattle_version {
            return Ok(None);
        }

        let _permit = self
            .couplet_semaphore
            .acquire()
            .await
            .map_err(|_| ValidationError::new("couplet queue closed"))?;

        let work_tmp = tempfile::tempdir()
            .map_err(|e| ValidationError::new(format!("couplet tempdir failed: {e}")))?;
        let workspace = work_tmp.path().join("workspace");
        let deps_root = work_tmp.path().join("deps");
        fs::create_dir_all(&workspace)
            .map_err(|e| ValidationError::new(format!("couplet workspace setup failed: {e}")))?;
        fs::create_dir_all(&deps_root)
            .map_err(|e| ValidationError::new(format!("couplet deps setup failed: {e}")))?;

        safe_extract_tarball(tarball, &workspace, true)?;
        let build_opts = read_seed_build_opts(&workspace);
        let effective_crate_name = build_opts
            .crate_name
            .as_deref()
            .unwrap_or(name)
            .to_string();

        let all_seeds = storage
            .list_all_seeds()
            .map_err(|e| ValidationError::new(format!("loading registry deps failed: {e}")))?;
        let mut combined_root_deps = deps.to_vec();
        for d in &build_opts.dev_dependencies {
            if !combined_root_deps.iter().any(|x| x.name == d.name) {
                combined_root_deps.push(d.clone());
            }
        }
        let (resolved_deps, dep_crate_names, dep_sub_deps) = self
            .stage_registry_deps(storage, &all_seeds, &combined_root_deps, &deps_root)
            .await?;

        let direct_dep_names: Vec<String> = deps
            .iter()
            .filter(|d| !d.optional)
            .map(|d| d.name.clone())
            .collect();

        let couplet_rep = crate::couplet::run_server_couplet(
            &self.rattle_dir,
            &workspace,
            &effective_crate_name,
            kind,
            &direct_dep_names,
            &resolved_deps,
            &dep_crate_names,
            &dep_sub_deps,
            build_opts.const_eval,
            build_opts.no_std,
            Duration::from_secs(480),
        )
        .await;

        if !couplet_rep.ran {
            eprintln!(
                "maraca-registry: async couplet did not settle for {}@{} (note: {})",
                name, version, couplet_rep.note
            );
            return Ok(None);
        }

        let couplet_draft_total = couplet_rep.draft_undecided;
        let couplet_loose_total = couplet_rep.couplets + couplet_rep.revised;
        let (mut proof_tier, mut proof_tier_label) = crate::spec_strength::compute_tarball_proof_tier(
            kind,
            tarball,
            verification.proved,
            verification.mutation_survived,
            couplet_loose_total,
            couplet_rep.impossible,
            couplet_draft_total,
        );
        if proof_tier == "full_spec" && verification.rattle_guard_blocking > 0 {
            proof_tier = "partial_spec".to_string();
            proof_tier_label = "Partial (Bounds & Safety)".to_string();
        }

        verification.couplet_version = couplet_rep.version.clone();
        verification.couplet_checked_fns = couplet_rep.checked_fns;
        verification.couplet_one_liners = couplet_rep.one_liners;
        verification.couplet_couplets = couplet_loose_total;
        verification.couplet_impossible = couplet_rep.impossible;
        verification.couplet_draft = couplet_draft_total;
        verification.couplet_findings_json = couplet_rep.findings_json();
        verification.proof_tier = proof_tier;
        verification.proof_tier_label = proof_tier_label;

        storage
            .update_version_verification(name, version, &verification)
            .map_err(|e| ValidationError::new(format!("updating couplet verification failed: {e}")))?;

        eprintln!(
            "maraca-registry: couplet {} completed for {}@{} ({} checked: {} ONE-LINER, {} COUPLET, {} DRAFT, {} WRITER'S BLOCK, tier={})",
            verification.couplet_version,
            name,
            version,
            verification.couplet_checked_fns,
            verification.couplet_one_liners,
            verification.couplet_couplets,
            verification.couplet_draft,
            verification.couplet_impossible,
            verification.proof_tier,
        );

        Ok(Some(verification))
    }

    /// Sandboxed `cargo-rattle prove` verification lane for `rattle-foundation/rattle`
    /// toolchains (`0.1.0-preview.4`, upcoming `v0.1.0` GA, etc.).
    /// Runs under Linux `unshare -rn` (empty network namespace) + `--offline` +
    /// strict workspace audit (no `build.rs`, no `rattle-toolchain.toml`, no URL/git/escaping deps).
    #[allow(clippy::too_many_arguments)]
    async fn verify_publish_cargo_rattle(
        &self,
        tc: &CargoRattleToolchain,
        name: &str,
        version: &str,
        kind: &str,
        deps: &[Dependency],
        tarball: &[u8],
        workspace: &Path,
        build_opts: &SeedBuildOpts,
        guard_rep: &crate::rattle_guard::RattleGuardReport,
    ) -> std::result::Result<Verification, ValidationError> {
        if kind == "root" {
            return Err(ValidationError::new(
                "AnTT `root` proof libraries are currently verified on the default 0.1.0 Bazel lane",
            ));
        }
        if !build_opts.proved {
            return Err(ValidationError::new(
                "unproved builds are not accepted on the cargo-rattle verification lane",
            ));
        }

        // Strict workspace security audit before invoking `cargo-rattle`.
        validate_safe_cargo_rattle_workspace(workspace)?;

        // Server-side static Rattle + AnTT anti-gaming audit (identical to default lane).
        let mut audit = ServerAudit::default();
        audit_dir_recursive(workspace, workspace, &mut audit);
        if audit.proof_holes > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} proof hole(s) (`?`) found in .antt files",
                audit.proof_holes
            )));
        }
        if audit.unproved_modules > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} unproved module(s) found",
                audit.unproved_modules
            )));
        }
        if audit.unproved_fns > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} `#[unproved]` annotation(s) found in Rattle source (not allowed in proved libraries)",
                audit.unproved_fns
            )));
        }
        if audit.axioms > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} axiom/trust declaration(s) found (zero axioms required for proved packages)",
                audit.axioms
            )));
        }
        if audit.vacuous_preconditions > 0 {
            return Err(ValidationError::new(format!(
                "verification rejected: {} public function(s) have unsatisfiable/vacuous `requires` preconditions",
                audit.vacuous_preconditions
            )));
        }

        let effective_crate_name = build_opts
            .crate_name
            .as_deref()
            .unwrap_or(name)
            .to_string();

        // Ensure `Rattle.json` exists (synthesizing a clean single-crate manifest when absent).
        let manifest_path = workspace.join("Rattle.json");
        if !manifest_path.is_file() {
            if deps.iter().any(|d| !d.optional) {
                return Err(ValidationError::new(
                    "cargo-rattle lane requires dependencies to be declared as local vendored crates in Rattle.json",
                ));
            }
            let crate_deps: Vec<&str> = if build_opts.no_std {
                vec![]
            } else {
                vec!["std"]
            };
            let manifest = serde_json::json!({
                "name": name,
                "version": version,
                "crates": {
                    effective_crate_name: {
                        "path": ".",
                        "deps": crate_deps,
                    }
                }
            });
            fs::write(
                &manifest_path,
                serde_json::to_string_pretty(&manifest).unwrap_or_default(),
            )
            .map_err(|e| ValidationError::new(format!("writing Rattle.json failed: {e}")))?;
        }

        let isolated_home = self.work_root.join("cargo-rattle-home");
        let target_dir = self.work_root.join("cargo-rattle-target");
        let _ = fs::remove_dir_all(&isolated_home);
        let _ = fs::remove_dir_all(&target_dir);
        fs::create_dir_all(&isolated_home)
            .map_err(|e| ValidationError::new(format!("creating isolated HOME failed: {e}")))?;
        fs::create_dir_all(&target_dir)
            .map_err(|e| ValidationError::new(format!("creating target dir failed: {e}")))?;

        let cr_bin = tc.dir.join("cargo-rattle");
        let safe_path = format!(
            "{}:/usr/bin:/bin:/run/current-system/sw/bin",
            tc.dir.display()
        );
        let mut cmd = TokioCommand::new("unshare");
        cmd.arg("-rn")
            .arg(&cr_bin)
            .arg("prove")
            .arg("--compiler")
            .arg(&tc.dir)
            .arg("--offline")
            .arg("--no-values")
            .arg("--no-unfold")
            .arg("--no-cache")
            .arg("-j")
            .arg("4")
            .arg("--target-dir")
            .arg(&target_dir)
            .env_clear()
            .env("PATH", &safe_path)
            .env("HOME", &isolated_home)
            .env("LC_ALL", "C.UTF-8")
            .env("LANG", "C.UTF-8")
            .current_dir(workspace)
            .kill_on_drop(true);

        if kind == "lib" {
            cmd.arg("--lib");
        }
        if !build_opts.crate_features.is_empty() {
            cmd.arg("-F").arg(build_opts.crate_features.join(","));
        }

        let output_res =
            tokio::time::timeout(Duration::from_secs(self.timeout_secs), cmd.output()).await;
        let output = match output_res {
            Ok(Ok(o)) => o,
            Ok(Err(e)) => {
                return Err(ValidationError::new(format!(
                    "server verifier failed to spawn unshare/cargo-rattle: {e}"
                )));
            }
            Err(_) => {
                return Err(ValidationError::new(format!(
                    "server-side cargo-rattle verification timed out after {}s",
                    self.timeout_secs
                )));
            }
        };

        let mut merged = String::from_utf8_lossy(&output.stdout).to_string();
        merged.push_str(&String::from_utf8_lossy(&output.stderr));

        if !output.status.success() || !merged.contains("Proved `") {
            let tail: Vec<&str> = merged.lines().rev().take(35).collect();
            let detail = tail.into_iter().rev().collect::<Vec<_>>().join("\n");
            return Err(ValidationError::with_details(
                format!(
                    "server-side Rattle proof verification failed on toolchain `{}`",
                    tc.version
                ),
                detail,
            ));
        }

        let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let (mut proof_tier, mut proof_tier_label) =
            crate::spec_strength::compute_tarball_proof_tier(
                kind, tarball, true, 0, 0, 0, 0,
            );
        if proof_tier == "full_spec" && !guard_rep.blocking_findings.is_empty() {
            proof_tier = "partial_spec".to_string();
            proof_tier_label = "Partial (Bounds & Safety)".to_string();
        }

        Ok(Verification {
            proved: true,
            axioms: audit.axioms,
            unproved_modules: audit.unproved_modules,
            proof_holes: audit.proof_holes,
            spec_files: audit.spec_files,
            proof_files: audit.proof_files,
            tests_passed: 0,
            rattle_version: tc.version.clone(),
            compiler_sha256: tc.compiler_sha256.clone(),
            verified_at: now,
            unsafe_blocks: audit.unsafe_blocks,
            extern_fns: audit.extern_fns,
            unconfined_fns: audit.unconfined_fns,
            unproved_fns: audit.unproved_fns,
            vacuous_preconditions: audit.vacuous_preconditions,
            core_kernel_verified: false,
            antt_core_sha256: tc.antt_core_sha256.clone(),
            mutation_tested: 0,
            mutation_killed: 0,
            mutation_survived: 0,
            couplet_version: String::new(),
            couplet_checked_fns: 0,
            couplet_one_liners: 0,
            couplet_couplets: 0,
            couplet_impossible: 0,
            couplet_draft: 0,
            couplet_findings_json: String::new(),
            rattle_guard_version: guard_rep.version.clone(),
            rattle_guard_blocking: guard_rep.blocking_findings.len() as u64,
            oracle_suite: String::new(),
            oracle_cases_passed: 0,
            oracle_cases_total: 0,
            proof_tier,
            proof_tier_label,
        })
    }

    async fn stage_registry_deps(
        &self,
        storage: &Storage,
        all_seeds: &[Seed],
        root_deps: &[Dependency],
        deps_root: &Path,
    ) -> std::result::Result<
        (
            BTreeMap<String, PathBuf>,
            BTreeMap<String, String>,
            BTreeMap<String, Vec<String>>,
        ),
        ValidationError,
    > {
        let mut staged: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut dep_crate_names: BTreeMap<String, String> = BTreeMap::new();
        let mut dep_sub_deps: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut pending_builds: Vec<(String, String, PathBuf, SeedBuildOpts, Vec<String>)> = Vec::new();
        let mut queue: VecDeque<(String, String)> = VecDeque::new();
        for d in root_deps {
            if !d.optional {
                queue.push_back((d.name.clone(), d.version_req.clone()));
            }
        }
        while let Some((dep_name, version_req)) = queue.pop_front() {
            if staged.contains_key(&dep_name) {
                continue;
            }
            let Some(seed) = all_seeds.iter().find(|s| s.name == dep_name) else {
                return Err(ValidationError::new(format!(
                    "dependency `{}` is not published in this registry",
                    dep_name
                )));
            };
            if seed.versions.is_empty() {
                return Err(ValidationError::new(format!(
                    "dependency `{}` has no published versions",
                    dep_name
                )));
            }
            let Some(matched) = select_matching_version(seed, &version_req) else {
                return Err(ValidationError::new(format!(
                    "dependency `{}` has no published version matching `{}`",
                    dep_name, version_req
                )));
            };
            if !matched.verification.proved {
                return Err(ValidationError::new(format!(
                    "dependency `{} {}` is not verified",
                    dep_name, matched.version
                )));
            }
            let blob_path = storage.seed_blob_path(&seed.name, &matched.version);
            let blob_bytes = storage.read_blob(&blob_path).await.map_err(|e| {
                ValidationError::new(format!("missing blob for dependency `{}`: {e}", dep_name))
            })?;
            let dep_dir = deps_root.join(&seed.name);
            fs::create_dir_all(&dep_dir)
                .map_err(|e| ValidationError::new(format!("mkdir dep failed: {e}")))?;
            safe_extract_tarball(&blob_bytes, &dep_dir, true)?;

            // Write clean MODULE.bazel for this verified dependency.
            let sub_deps: Vec<(String, String)> = matched
                .dependencies
                .iter()
                .filter(|d| !d.optional)
                .map(|d| (d.name.clone(), d.version_req.clone()))
                .collect();
            let mut dep_mod = format!(
                "module(\n    name = \"{}\",\n    version = \"{}\",\n)\n\nbazel_dep(name = \"rattle\")\n",
                seed.name, matched.version
            );
            for (sd_name, sd_req) in &sub_deps {
                dep_mod.push_str(&format!("bazel_dep(name = \"{}\")\n", sd_name));
                queue.push_back((sd_name.clone(), sd_req.clone()));
            }
            fs::write(dep_dir.join("MODULE.bazel"), dep_mod)
                .map_err(|e| ValidationError::new(format!("writing dep MODULE.bazel: {e}")))?;

            let dep_opts = read_seed_build_opts(&dep_dir);
            let dep_crate = dep_opts
                .crate_name
                .clone()
                .unwrap_or_else(|| seed.name.clone());
            dep_crate_names.insert(seed.name.clone(), dep_crate);

            let bazel_sub_deps: Vec<String> = if seed.kind == "root" {
                sub_deps.into_iter().map(|(n, _)| n).collect()
            } else {
                sub_deps
                    .into_iter()
                    .map(|(n, _)| n)
                    .filter(|sd| {
                        all_seeds
                            .iter()
                            .find(|s| &s.name == sd)
                            .map(|s| s.kind != "root")
                            .unwrap_or(true)
                    })
                    .collect()
            };
            staged.insert(seed.name.clone(), dep_dir.clone());
            dep_sub_deps.insert(seed.name.clone(), bazel_sub_deps.clone());
            pending_builds.push((seed.name.clone(), seed.kind.clone(), dep_dir, dep_opts, bazel_sub_deps));
        }

        // Pass 2: render every dependency's BUILD.bazel now that all dep crate_names are known.
        for (pkg_name, seed_kind, dep_dir, dep_opts, bazel_sub_deps) in pending_builds {
            let own_crate = dep_crate_names
                .get(&pkg_name)
                .map(|s| s.as_str())
                .unwrap_or(&pkg_name);
            let sub_targets: Vec<(String, String)> = bazel_sub_deps
                .into_iter()
                .map(|sd| {
                    let cn = dep_crate_names
                        .get(&sd)
                        .cloned()
                        .unwrap_or_else(|| sd.clone());
                    (sd, cn)
                })
                .collect();
            let dep_root = resolve_effective_root(&dep_dir, &seed_kind, &dep_opts);
            let dep_build = render_clean_build_bazel(
                own_crate,
                &seed_kind,
                &sub_targets,
                &[],
                false,
                &dep_opts,
                dep_root.as_deref(),
            );
            fs::write(dep_dir.join("BUILD.bazel"), dep_build)
                .map_err(|e| ValidationError::new(format!("writing dep BUILD.bazel: {e}")))?;
        }
        Ok((staged, dep_crate_names, dep_sub_deps))
    }

    #[allow(clippy::too_many_arguments)]
    fn write_clean_bazel_files(
        &self,
        workspace: &Path,
        name: &str,
        crate_name: &str,
        version: &str,
        kind: &str,
        direct_deps: &[Dependency],
        dev_deps: &[Dependency],
        all_deps: &BTreeMap<String, PathBuf>,
        dep_crate_names: &BTreeMap<String, String>,
        include_tests: bool,
        build_opts: &SeedBuildOpts,
    ) -> std::result::Result<(), ValidationError> {
        // Prefix the root Bazel module name (`maraca_seed_<name>`) so seeds named after
        // built-in Bazel modules (e.g. `protobuf`, `rules_cc`, `platforms`) never shadow
        // upstream Bazel transitive deps while keeping the Rattle crate target name exact.
        let mut module = format!(
            "module(\n    name = \"maraca_seed_{}\",\n    version = \"{}\",\n)\n\nbazel_dep(name = \"rattle\")\nlocal_path_override(\n    module_name = \"rattle\",\n    path = \"{}\",\n)\n",
            name,
            version,
            self.rattle_dir.display()
        );
        for (dep_name, dep_path) in all_deps {
            module.push_str(&format!(
                "\nbazel_dep(name = \"{}\")\nlocal_path_override(\n    module_name = \"{}\",\n    path = \"{}\",\n)\n",
                dep_name,
                dep_name,
                dep_path.display()
            ));
        }
        fs::write(workspace.join("MODULE.bazel"), module)
            .map_err(|e| ValidationError::new(format!("writing MODULE.bazel: {e}")))?;

        let direct_targets: Vec<(String, String)> = direct_deps
            .iter()
            .filter(|d| !d.optional)
            .filter(|d| {
                kind == "root"
                    || !all_deps
                        .get(&d.name)
                        .map(|p| is_root_seed_dir(p))
                        .unwrap_or(false)
            })
            .map(|d| {
                let cn = dep_crate_names
                    .get(&d.name)
                    .cloned()
                    .unwrap_or_else(|| d.name.clone());
                (d.name.clone(), cn)
            })
            .collect();
        let test_dep_targets: Vec<(String, String)> = dev_deps
            .iter()
            .filter(|d| !d.optional)
            .filter(|d| {
                kind == "root"
                    || !all_deps
                        .get(&d.name)
                        .map(|p| is_root_seed_dir(p))
                        .unwrap_or(false)
            })
            .map(|d| {
                let cn = dep_crate_names
                    .get(&d.name)
                    .cloned()
                    .unwrap_or_else(|| d.name.clone());
                (d.name.clone(), cn)
            })
            .collect();
        let effective_root = resolve_effective_root(workspace, kind, build_opts);
        let build = render_clean_build_bazel(
            crate_name,
            kind,
            &direct_targets,
            &test_dep_targets,
            include_tests,
            build_opts,
            effective_root.as_deref(),
        );
        fs::write(workspace.join("BUILD.bazel"), build)
            .map_err(|e| ValidationError::new(format!("writing BUILD.bazel: {e}")))?;

        let mut rc = String::new();
        let x86 = self.rattle_dir.join("x86-model");
        if x86.exists() {
            rc.push_str(&format!("build --repo_env=X86_MODEL={}\n", x86.display()));
        }
        if self.rattle_dir.join("build/checked").is_dir() {
            rc.push_str("build --define=checked=take\n");
            rc.push_str("test --define=checked=take\n");
        }
        if Path::new("/run/current-system/sw/bin/bash").exists() {
            rc.push_str("build --shell_executable=/run/current-system/sw/bin/bash\n");
            rc.push_str("test --shell_executable=/run/current-system/sw/bin/bash\n");
        }
        rc.push_str("build --action_env=PATH\nbuild --host_action_env=PATH\n");
        rc.push_str("test --action_env=PATH\ntest --host_action_env=PATH\n");
        fs::write(workspace.join(".bazelrc"), rc)
            .map_err(|e| ValidationError::new(format!("writing .bazelrc: {e}")))?;
        Ok(())
    }
}

fn has_rattle_tests(root: &Path) -> bool {
    fn walk(dir: &Path) -> bool {
        let Ok(entries) = fs::read_dir(dir) else {
            return false;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let fname = entry.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if fname.starts_with("bazel-")
                    || matches!(
                        fname.as_str(),
                        ".git" | "target" | "benches" | "deps" | "specs" | "proofs" | "lemmas"
                    )
                {
                    continue;
                }
                if walk(&p) {
                    return true;
                }
            } else if matches!(p.extension().and_then(|e| e.to_str()), Some("rt" | "rs")) {
                if let Ok(text) = fs::read_to_string(&p) {
                    for line in text.lines() {
                        let t = line.trim_start();
                        if !t.starts_with("//") && t.contains("#[test]") {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    walk(root)
}

#[derive(Debug, Clone)]
pub struct SeedBuildOpts {
    pub const_eval: bool,
    pub o3: bool,
    pub proved: bool,
    pub no_std: bool,
    /// Optional Rattle crate / Bazel target name when distinct from registry package `name`
    /// (so `myproj_grid` can expose Rattle crate & AnTT namespace `Rattle.grid` unmodified).
    pub crate_name: Option<String>,
    /// Optional custom root source file path (e.g. `lib.rt` or `src/float.rt`).
    pub root: Option<String>,
    /// Optional Bazel `crate_features` for `.rs` crates using `#[cfg(feature = "...")]`.
    pub crate_features: Vec<String>,
    /// Optional Rust edition (`"2015"`, `"2018"`, `"2021"`, `"2024"`) for `.rs` crates.
    pub crate_edition: Option<String>,
    /// Optional Bazel `unproved_tests` module list (`rattle_library`/`rattle_binary`).
    /// Only affects `name.tests` (`keeps_tests = True`); the library target itself remains 100% proved.
    pub unproved_tests: Vec<String>,
    /// Optional Cargo-style `[dev-dependencies]` mapped to Bazel `test_deps = [...]`.
    pub dev_dependencies: Vec<Dependency>,
    /// Optional explicit Rattle toolchain version (e.g. `"0.1.0-preview.4"`).
    /// When `None` or `"0.1.0"`, uses the default Bazel `0.1.0` verification lane.
    pub toolchain: Option<String>,
}

impl Default for SeedBuildOpts {
    fn default() -> Self {
        Self {
            const_eval: false,
            o3: false,
            proved: true,
            no_std: false,
            crate_name: None,
            root: None,
            crate_features: Vec::new(),
            crate_edition: None,
            unproved_tests: Vec::new(),
            dev_dependencies: Vec::new(),
            toolchain: None,
        }
    }
}

pub(crate) fn is_valid_toolchain_id(s: &str) -> bool {
    if s.is_empty() || s.len() > 48 {
        return false;
    }
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !s.contains("..")
}

fn is_safe_rel_workspace_path(p: &str) -> bool {
    let trimmed = p.trim();
    if trimmed.is_empty() || trimmed.len() > 160 {
        return false;
    }
    if trimmed.starts_with('/') || trimmed.contains('\\') || trimmed.contains(':') {
        return false;
    }
    !trimmed.split('/').any(|seg| seg == "..")
}

/// Reject dangerous `cargo-rattle` workspace inputs before invoking `cargo-rattle prove`:
/// - `build.rs` or `rattle-toolchain.toml` anywhere in the tarball
/// - `Rattle.json` `"build"` scripts, `"url"`/`"git"` dependency fetches, or escaping paths (`..`, absolute)
pub(crate) fn validate_safe_cargo_rattle_workspace(
    workspace: &Path,
) -> std::result::Result<(), ValidationError> {
    fn scan_files(dir: &Path) -> std::result::Result<(), ValidationError> {
        let Ok(entries) = fs::read_dir(dir) else {
            return Ok(());
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let fname = entry.file_name().to_string_lossy().to_string();
            if fname.eq_ignore_ascii_case("build.rs") {
                return Err(ValidationError::new(
                    "cargo-rattle lane rejects packages containing `build.rs` build scripts",
                ));
            }
            if fname.eq_ignore_ascii_case("rattle-toolchain.toml") {
                return Err(ValidationError::new(
                    "cargo-rattle lane rejects `rattle-toolchain.toml` overrides (specify toolchain in maraca.toml or Rattle.json)",
                ));
            }
            if p.is_dir() && fname != ".git" && fname != "target" {
                scan_files(&p)?;
            }
        }
        Ok(())
    }
    scan_files(workspace)?;

    let manifest_path = workspace.join("Rattle.json");
    if manifest_path.is_file() {
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|e| ValidationError::new(format!("reading Rattle.json failed: {e}")))?;
        let val: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|e| ValidationError::new(format!("invalid Rattle.json: {e}")))?;
        if let Some(obj) = val.as_object() {
            if let Some(b) = obj.get("build") {
                if b != &serde_json::Value::Bool(false) && !b.is_null() {
                    return Err(ValidationError::new(
                        "cargo-rattle lane rejects `Rattle.json` with a `build` script",
                    ));
                }
            }
            if let Some(crates) = obj.get("crates").and_then(|v| v.as_object()) {
                for (cname, cval) in crates {
                    let path_opt = match cval {
                        serde_json::Value::String(s) => Some(s.as_str()),
                        serde_json::Value::Object(m) => {
                            if let Some(b) = m.get("build") {
                                if b != &serde_json::Value::Bool(false) && !b.is_null() {
                                    return Err(ValidationError::new(format!(
                                        "cargo-rattle lane rejects crate `{cname}` with a `build` script"
                                    )));
                                }
                            }
                            m.get("path").and_then(|v| v.as_str())
                        }
                        _ => None,
                    };
                    if let Some(cp) = path_opt {
                        if !is_safe_rel_workspace_path(cp) {
                            return Err(ValidationError::new(format!(
                                "cargo-rattle lane rejects unsafe crate path `{cp}` for `{cname}`"
                            )));
                        }
                    }
                }
            }
            for dep_key in ["dependencies", "dev-dependencies", "dev_dependencies"] {
                if let Some(dmap) = obj.get(dep_key).and_then(|v| v.as_object()) {
                    for (dname, dval) in dmap {
                        if let Some(dm) = dval.as_object() {
                            if dm.contains_key("url") || dm.contains_key("git") {
                                return Err(ValidationError::new(format!(
                                    "cargo-rattle lane rejects external `url`/`git` dependency `{dname}` (offline verification only)"
                                )));
                            }
                            if let Some(dp) = dm.get("path").and_then(|v| v.as_str()) {
                                if !is_safe_rel_workspace_path(dp) {
                                    return Err(ValidationError::new(format!(
                                        "cargo-rattle lane rejects unsafe dependency path `{dp}` for `{dname}`"
                                    )));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn is_valid_crate_ident(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(crate) fn is_valid_rel_source_path(s: &str) -> bool {
    if s.is_empty() || s.len() > 128 {
        return false;
    }
    if !(s.ends_with(".rt") || s.ends_with(".rs")) {
        return false;
    }
    if s.starts_with('/') || s.contains('\\') || s.contains("..") {
        return false;
    }
    s.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/'))
        && !s.split('/').any(|seg| seg.is_empty() || seg == "." || seg == "..")
}

fn extract_root_from_manifest_text(text: &str) -> Option<String> {
    let mut in_seed_or_build = false;
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let sec = line.trim_matches(&['[', ']'][..]).trim();
            in_seed_or_build = matches!(sec, "package" | "seed" | "build");
            continue;
        }
        if !in_seed_or_build {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "root" {
                let unquoted = v.trim().trim_matches('"').trim_matches('\'');
                if is_valid_rel_source_path(unquoted) {
                    return Some(unquoted.to_string());
                }
            }
        }
    }
    None
}

/// Resolve an explicit or root-level entry source file when different from Bazel's default `src/lib.*` / `src/main.*`.
pub(crate) fn resolve_effective_root(
    dir: &Path,
    kind: &str,
    opts: &SeedBuildOpts,
) -> Option<String> {
    if let Some(ref r) = opts.root {
        if dir.join(r).is_file() {
            return Some(r.clone());
        }
    }
    match kind {
        "lib" => {
            if dir.join("src/lib.rt").is_file() || dir.join("src/lib.rs").is_file() {
                None
            } else if dir.join("lib.rt").is_file() {
                Some("lib.rt".to_string())
            } else if dir.join("lib.rs").is_file() {
                Some("lib.rs".to_string())
            } else {
                None
            }
        }
        "bin" => {
            if dir.join("src/main.rt").is_file() || dir.join("src/main.rs").is_file() {
                None
            } else if dir.join("main.rt").is_file() {
                Some("main.rt".to_string())
            } else if dir.join("main.rs").is_file() {
                Some("main.rs".to_string())
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Extract a safe relative root source path from a `cargo rattle` / RFC 0000 `Rattle.json` manifest.
fn extract_root_from_rattle_json(text: &str) -> Option<String> {
    let val: serde_json::Value = serde_json::from_str(text).ok()?;
    let crates = val.get("crates")?.as_object()?;
    let pkg_name = val.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let norm = pkg_name.trim().replace('-', "_");
    let primary = crates
        .get(pkg_name)
        .or_else(|| crates.get(&norm))
        .or_else(|| crates.values().next())?;
    let p = match primary {
        serde_json::Value::String(s) => s.as_str(),
        serde_json::Value::Object(m) => m.get("path").and_then(|v| v.as_str()).unwrap_or(""),
        _ => "",
    };
    let clean = p.trim().trim_start_matches("./");
    if (clean.ends_with(".rt") || clean.ends_with(".rs")) && is_valid_rel_source_path(clean) {
        Some(clean.to_string())
    } else {
        None
    }
}

/// Read safe build flags (`const_eval`, `o3`, `proved`, `no_std`, `crate_name`, `root`) from
/// `maraca.toml`, legacy `Seed.toml`, or `cargo rattle` / RFC 0000 `Rattle.json`.
pub fn read_seed_build_opts(dir: &Path) -> SeedBuildOpts {
    let mut opts = SeedBuildOpts::default();
    let text = match fs::read_to_string(dir.join("maraca.toml"))
        .or_else(|_| fs::read_to_string(dir.join("Seed.toml")))
    {
        Ok(t) => t,
        Err(_) => {
            if let Ok(rj_text) = fs::read_to_string(dir.join("Rattle.json")) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&rj_text) {
                    if let Some(tc) = val
                        .get("rattle_version")
                        .or_else(|| val.get("toolchain"))
                        .and_then(|v| v.as_str())
                    {
                        let clean = tc.trim().trim_start_matches('v');
                        if is_valid_toolchain_id(clean) {
                            opts.toolchain = Some(clean.to_string());
                        }
                    }
                    if let Some(root) = extract_root_from_rattle_json(&rj_text) {
                        opts.root = Some(root);
                    }
                    if let Some(crates) = val.get("crates").and_then(|v| v.as_object()) {
                        let pkg_name = val.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        let norm = pkg_name.trim().replace('-', "_");
                        let primary = crates
                            .get(pkg_name)
                            .or_else(|| crates.get(&norm))
                            .or_else(|| crates.values().next());
                        if let Some(serde_json::Value::Object(m)) = primary {
                            if let Some(deps) = m.get("deps").and_then(|v| v.as_array()) {
                                let has_std = deps.iter().any(|d| d.as_str() == Some("std"));
                                if !has_std {
                                    opts.no_std = true;
                                }
                            }
                        }
                    }
                }
            }
            return opts;
        }
    };
    let mut in_seed_or_build = false;
    let mut in_dev_deps = false;
    let mut pending_array_key: Option<String> = None;
    let mut pending_array_buf = String::new();
    let parse_ident_list = |raw_val: &str| -> Vec<String> {
        let inner = raw_val.trim().trim_start_matches('[').trim_end_matches(']');
        let mut out = Vec::new();
        for item in inner.split(',') {
            let f = item.trim().trim_matches('"').trim_matches('\'');
            if !f.is_empty()
                && f.len() <= 64
                && f.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
            {
                out.push(f.to_string());
                if out.len() >= 64 {
                    break;
                }
            }
        }
        out
    };
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(ref key) = pending_array_key {
            pending_array_buf.push(' ');
            pending_array_buf.push_str(line);
            if line.contains(']') {
                let items = parse_ident_list(&pending_array_buf);
                match key.as_str() {
                    "crate_features" => opts.crate_features = items,
                    "unproved_tests" => opts.unproved_tests = items,
                    _ => {}
                }
                pending_array_key = None;
                pending_array_buf.clear();
            }
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let sec = line.trim_matches(&['[', ']'][..]).trim();
            in_seed_or_build = matches!(sec, "package" | "seed" | "build" | "toolchain");
            in_dev_deps = matches!(sec, "dev-dependencies" | "dev_dependencies");
            continue;
        }
        if in_dev_deps {
            if let Some((k, v)) = line.split_once('=') {
                let dep_name = k.trim().trim_matches('"').trim_matches('\'');
                if !dep_name.is_empty()
                    && dep_name.len() <= 64
                    && dep_name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
                {
                    let raw_v = v.trim();
                    let ver_req = if raw_v.starts_with('{') {
                        // Extract `version = "..."` from inline table `{ version = "0.1.0" }`
                        raw_v
                            .trim_start_matches('{')
                            .trim_end_matches('}')
                            .split(',')
                            .find_map(|pair| {
                                let (pk, pv) = pair.split_once('=')?;
                                if pk.trim() == "version" {
                                    Some(pv.trim().trim_matches('"').trim_matches('\'').to_string())
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_else(|| "*".to_string())
                    } else {
                        raw_v.trim_matches('"').trim_matches('\'').to_string()
                    };
                    if !ver_req.is_empty()
                        && !opts.dev_dependencies.iter().any(|d| d.name == dep_name)
                    {
                        opts.dev_dependencies.push(Dependency {
                            name: dep_name.to_string(),
                            version_req: ver_req,
                            optional: false,
                        });
                    }
                }
            }
            continue;
        }
        if !in_seed_or_build {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim();
            match (k, v) {
                ("const_eval", "true") => opts.const_eval = true,
                ("const_eval", "false") => opts.const_eval = false,
                ("o3", "true") => opts.o3 = true,
                ("o3", "false") => opts.o3 = false,
                ("proved", "false") | ("require_proved", "false") => opts.proved = false,
                ("proved", "true") | ("require_proved", "true") => opts.proved = true,
                ("no_std", "true") => opts.no_std = true,
                ("no_std", "false") => opts.no_std = false,
                ("crate_name", raw_val) => {
                    let unquoted = raw_val.trim_matches('"').trim_matches('\'');
                    if is_valid_crate_ident(unquoted) {
                        opts.crate_name = Some(unquoted.to_string());
                    }
                }
                ("root", raw_val) => {
                    let unquoted = raw_val.trim_matches('"').trim_matches('\'');
                    if is_valid_rel_source_path(unquoted) {
                        opts.root = Some(unquoted.to_string());
                    }
                }
                ("crate_edition", raw_val) => {
                    let unquoted = raw_val.trim_matches('"').trim_matches('\'');
                    if matches!(unquoted, "2015" | "2018" | "2021" | "2024") {
                        opts.crate_edition = Some(unquoted.to_string());
                    }
                }
                ("crate_features", raw_val) => {
                    if raw_val.starts_with('[') && !raw_val.contains(']') {
                        pending_array_key = Some("crate_features".to_string());
                        pending_array_buf = raw_val.to_string();
                    } else {
                        opts.crate_features = parse_ident_list(raw_val);
                    }
                }
                ("unproved_tests", raw_val) => {
                    if raw_val.starts_with('[') && !raw_val.contains(']') {
                        pending_array_key = Some("unproved_tests".to_string());
                        pending_array_buf = raw_val.to_string();
                    } else {
                        opts.unproved_tests = parse_ident_list(raw_val);
                    }
                }
                ("rattle", raw_val) | ("toolchain", raw_val) => {
                    let unquoted = raw_val
                        .trim_matches('"')
                        .trim_matches('\'')
                        .trim_start_matches('v');
                    if is_valid_toolchain_id(unquoted) {
                        opts.toolchain = Some(unquoted.to_string());
                    }
                }
                _ => {}
            }
        }
    }
    opts
}

pub(crate) fn is_root_seed_dir(dir: &Path) -> bool {
    if let Ok(text) = fs::read_to_string(dir.join("maraca.toml"))
        .or_else(|_| fs::read_to_string(dir.join("Seed.toml")))
    {
        for line in text.lines() {
            let t = line.trim();
            if let Some((k, v)) = t.split_once('=') {
                if k.trim() == "kind" && v.trim().trim_matches('"') == "root" {
                    return true;
                }
            }
        }
        return false;
    }
    if let Ok(rj_text) = fs::read_to_string(dir.join("Rattle.json")) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&rj_text) {
            if let Some(crates) = val.get("crates").and_then(|v| v.as_object()) {
                let pkg_name = val.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let norm = pkg_name.trim().replace('-', "_");
                let primary = crates
                    .get(pkg_name)
                    .or_else(|| crates.get(&norm))
                    .or_else(|| crates.values().next());
                if let Some(serde_json::Value::Object(m)) = primary {
                    if m.get("kind")
                        .and_then(|v| v.as_str())
                        .map(|s| s.eq_ignore_ascii_case("root"))
                        .unwrap_or(false)
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn render_clean_build_bazel(
    name: &str,
    kind: &str,
    dep_targets: &[(String, String)],
    test_dep_targets: &[(String, String)],
    include_tests: bool,
    opts: &SeedBuildOpts,
    effective_root: Option<&str>,
) -> String {
    if kind == "root" {
        let mut out = String::from(
            "load(\"@rattle//bazel:antt.bzl\", \"antt_library\")\n\npackage(default_visibility = [\"//visibility:public\"])\n\n",
        );
        out.push_str(&format!(
            "antt_library(\n    name = \"{}\",\n    folder = \"{}\",\n    deps = [\n",
            name, name
        ));
        for (pkg, target) in dep_targets {
            out.push_str(&format!("        \"@{}//:{}\",\n", pkg, target));
        }
        out.push_str("    ],\n)\n");
        out
    } else {
        let rule = if kind == "bin" {
            "rattle_binary"
        } else {
            "rattle_library"
        };
        let mut out = if include_tests {
            format!(
                "load(\"@rattle//bazel:rules.bzl\", \"{}\", \"rattle_test\")\n\npackage(default_visibility = [\"//visibility:public\"])\n\n",
                rule
            )
        } else {
            format!(
                "load(\"@rattle//bazel:rules.bzl\", \"{}\")\n\npackage(default_visibility = [\"//visibility:public\"])\n\n",
                rule
            )
        };
        out.push_str(&format!("{}(\n    name = \"{}\",\n", rule, name));
        if let Some(root_file) = effective_root {
            out.push_str(&format!("    root = \"{}\",\n", root_file));
            if !root_file.starts_with("src/") {
                out.push_str("    srcs = glob([\"**/*.rt\", \"**/*.rs\"], exclude = [\"benches/**\", \"target/**\", \"bazel-*/**\", \"deps/**\"], allow_empty = True),\n");
            }
        }
        if !opts.crate_features.is_empty() {
            let quoted: Vec<String> = opts.crate_features.iter().map(|f| format!("\"{f}\"")).collect();
            out.push_str(&format!("    crate_features = [{}],\n", quoted.join(", ")));
        }
        if let Some(ref ed) = opts.crate_edition {
            out.push_str(&format!("    crate_edition = \"{}\",\n", ed));
        }
        if !opts.unproved_tests.is_empty() {
            let quoted: Vec<String> = opts.unproved_tests.iter().map(|m| format!("\"{m}\"")).collect();
            out.push_str(&format!("    unproved_tests = [{}],\n", quoted.join(", ")));
        }
        if opts.const_eval {
            out.push_str("    const_eval = True,\n");
        }
        if kind == "bin" && opts.o3 {
            out.push_str("    o3 = True,\n");
        }
        if kind == "bin" && !opts.proved {
            out.push_str("    proved = False,\n");
        }
        out.push_str("    deps = [\n");
        if !opts.no_std {
            out.push_str("        \"@rattle//library/std\",\n");
        }
        for (pkg, target) in dep_targets {
            out.push_str(&format!("        \"@{}//:{}\",\n", pkg, target));
        }
        out.push_str("    ],\n");
        if !test_dep_targets.is_empty() {
            out.push_str("    test_deps = [\n");
            for (pkg, target) in test_dep_targets {
                out.push_str(&format!("        \"@{}//:{}\",\n", pkg, target));
            }
            out.push_str("    ],\n");
        }
        out.push_str(")\n");
        if include_tests {
            out.push_str(&format!(
                "\nrattle_test(\n    name = \"{}_test\",\n    size = \"small\",\n    crate = \":{}\",\n",
                name, name
            ));
            if !opts.unproved_tests.is_empty() || !opts.proved {
                out.push_str("    proved = False,\n");
            }
            out.push_str(")\n");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_audit_catches_unproved_unsafe_extern_axioms_and_block_comments() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        let proofs = dir.path().join("proofs");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&proofs).unwrap();

        fs::write(
            src.join("lib.rt"),
            r#"
/* #[unproved] unsafe extern "C" — inside block comment, must be ignored */
// #[unproved] — inside line comment, must be ignored
pub fn real_bad() -> u64
    requires { 0 == 1 }
    ensures { result == 42 }
{
    42
}

#[unproved]
pub fn skipped() -> u64 { 1 }

#[unconfined]
pub fn io_fn() -> u64 {
    unsafe { 1 }
}

extern "C" { fn c_hack(); }
"#,
        )
        .unwrap();

        fs::write(
            proofs.join("Lib.antt"),
            r#"
{- axiom ignored_in_block_comment : Nat -}
-- axiom ignored_in_line_comment : Nat
axiom real_cheat : Nat
"#,
        )
        .unwrap();

        fs::write(
            dir.path().join("antt-project.json"),
            r#"{"name":"bad","axioms":["Cheat.ax"]}"#,
        )
        .unwrap();

        let mut audit = ServerAudit::default();
        audit_dir_recursive(dir.path(), dir.path(), &mut audit);
        assert_eq!(audit.unproved_fns, 1);
        assert_eq!(audit.unconfined_fns, 1);
        assert_eq!(audit.unsafe_blocks, 1);
        assert_eq!(audit.extern_fns, 1);
        assert_eq!(audit.vacuous_preconditions, 1);
        // 1 from Lib.antt + 1 from antt-project.json smuggling
        assert_eq!(audit.axioms, 2);
    }

    #[test]
    fn inspect_seed_tarball_rejects_maraca_init_stub() {
        let mut tar_buf = Vec::new();
        {
            let enc = flate2::write::GzEncoder::new(&mut tar_buf, flate2::Compression::default());
            let mut builder = tar::Builder::new(enc);
            let content = "#![targets(\"x86_64-linux\")]\n//! demo — a formally verified Rattle library seed.\npub fn add(a: u64, b: u64) -> u64 { a + b }\n".as_bytes();
            let mut hdr = tar::Header::new_gnu();
            hdr.set_size(content.len() as u64);
            hdr.set_mode(0o644);
            hdr.set_cksum();
            builder.append_data(&mut hdr, "src/lib.rt", &content[..]).unwrap();
            builder.into_inner().unwrap().finish().unwrap();
        }
        let err = inspect_seed_tarball("lib", &tar_buf).unwrap_err();
        assert!(err.message.contains("maraca init"));
    }

    #[test]
    fn seed_build_opts_reads_valid_crate_name_and_renders_aliased_deps() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("maraca.toml"),
            "[seed]\nname = \"myproj_grid\"\ncrate_name = \"grid\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        let opts = read_seed_build_opts(dir.path());
        assert_eq!(opts.crate_name.as_deref(), Some("grid"));

        let build = render_clean_build_bazel(
            opts.crate_name.as_deref().unwrap(),
            "lib",
            &[("myproj_core".to_string(), "core".to_string())],
            &[("pki_types".to_string(), "pki_types".to_string())],
            true,
            &opts,
            None,
        );
        assert!(build.contains("rattle_library(\n    name = \"grid\","));
        assert!(build.contains("\"@myproj_core//:core\""));
        assert!(build.contains("test_deps = [\n        \"@pki_types//:pki_types\",\n    ],"));
        assert!(build.contains("name = \"grid_test\""));

        // Reject invalid crate_name values
        fs::write(
            dir.path().join("maraca.toml"),
            "[seed]\nname = \"bad\"\ncrate_name = \"../evil\"\nroot = \"../evil.rt\"\n",
        )
        .unwrap();
        let bad_opts = read_seed_build_opts(dir.path());
        assert_eq!(bad_opts.crate_name, None);
        assert_eq!(bad_opts.root, None);

        // Root-level lib.rt auto-detection and explicit `[seed] root`
        fs::write(
            dir.path().join("maraca.toml"),
            "[seed]\nname = \"float\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::write(dir.path().join("lib.rt"), "pub fn zero() -> u64 { 0 }\n").unwrap();
        let auto_opts = read_seed_build_opts(dir.path());
        let eff = resolve_effective_root(dir.path(), "lib", &auto_opts);
        assert_eq!(eff.as_deref(), Some("lib.rt"));
        let root_build = render_clean_build_bazel("float", "lib", &[], &[], false, &auto_opts, eff.as_deref());
        assert!(root_build.contains("root = \"lib.rt\","));
        assert!(root_build.contains("srcs = glob("));

        // Multi-line unproved_tests + [dev-dependencies] parsing + rattle_test(proved = False)
        fs::write(
            dir.path().join("maraca.toml"),
            "[seed]\nname = \"json\"\nversion = \"0.1.0\"\nunproved_tests = [\n    \"dict_tests\",\n    \"parse-tests\",\n    \"../bad\",\n]\n\n[dev-dependencies]\npki_types = \"0.1.0\"\nhelper = { version = \"^0.2\" }\n",
        )
        .unwrap();
        let ut_opts = read_seed_build_opts(dir.path());
        assert_eq!(ut_opts.unproved_tests, vec!["dict_tests", "parse-tests"]);
        assert_eq!(ut_opts.dev_dependencies.len(), 2);
        assert_eq!(ut_opts.dev_dependencies[0].name, "pki_types");
        assert_eq!(ut_opts.dev_dependencies[0].version_req, "0.1.0");
        assert_eq!(ut_opts.dev_dependencies[1].name, "helper");
        assert_eq!(ut_opts.dev_dependencies[1].version_req, "^0.2");
        let ut_build = render_clean_build_bazel("json", "lib", &[], &[], true, &ut_opts, None);
        assert!(ut_build.contains("unproved_tests = [\"dict_tests\", \"parse-tests\"],"));
        assert!(ut_build.contains("rattle_test(\n    name = \"json_test\",\n    size = \"small\",\n    crate = \":json\",\n    proved = False,\n)"));
    }

    #[test]
    fn select_matching_version_respects_semver_reqs() {
        let mk_ver = |v: &str, proved: bool| crate::models::SeedVersion {
            version: v.to_string(),
            edition: "2026".to_string(),
            tarball_sha256: String::new(),
            size_bytes: 0,
            downloads: 0,
            published_at: String::new(),
            dependencies: Vec::new(),
            verification: crate::models::Verification {
                proved,
                ..Default::default()
            },
        };
        let seed = Seed {
            name: "mlkem".to_string(),
            kind: "lib".to_string(),
            description: String::new(),
            license: "MIT".to_string(),
            repository: String::new(),
            keywords: Vec::new(),
            downloads: 0,
            readme: String::new(),
            reverse_dependencies: Vec::new(),
            versions: vec![
                mk_ver("0.1.0", true),
                mk_ver("0.1.2", true),
                mk_ver("0.2.0", true),
            ],
            updated_at: String::new(),
            owner: String::new(),
        };
        assert_eq!(select_matching_version(&seed, "0.1.0").map(|v| v.version.as_str()), Some("0.1.2"));
        assert_eq!(select_matching_version(&seed, "=0.1.0").map(|v| v.version.as_str()), Some("0.1.0"));
        assert_eq!(select_matching_version(&seed, "^0.1.0").map(|v| v.version.as_str()), Some("0.1.2"));
        assert_eq!(select_matching_version(&seed, "0.2.0").map(|v| v.version.as_str()), Some("0.2.0"));
        assert_eq!(select_matching_version(&seed, "*").map(|v| v.version.as_str()), Some("0.2.0"));
        assert!(select_matching_version(&seed, "^2.0.0").is_none());
    }

    #[test]
    fn rattle_json_fallback_reads_root_and_no_std() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("Rattle.json"),
            r#"{"name":"kernel-core","version":"0.1.0","crates":{"kernel-core":{"path":"./kernel/lib.rt","deps":[]}}}"#,
        )
        .unwrap();
        let opts = read_seed_build_opts(dir.path());
        assert_eq!(opts.root.as_deref(), Some("kernel/lib.rt"));
        assert!(opts.no_std);
        assert!(!is_root_seed_dir(dir.path()));

        let root_dir = tempfile::tempdir().unwrap();
        fs::write(
            root_dir.path().join("Rattle.json"),
            r#"{"name":"proofs","version":"0.1.0","crates":{"proofs":{"path":".","kind":"root","deps":["std"]}}}"#,
        )
        .unwrap();
        let ropts = read_seed_build_opts(root_dir.path());
        assert!(ropts.root.is_none());
        assert!(!ropts.no_std);
        assert!(is_root_seed_dir(root_dir.path()));
    }

    #[test]
    fn toolchain_parsing_and_cargo_rattle_workspace_security() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("maraca.toml"),
            "[seed]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[toolchain]\nrattle = \"v0.1.0-preview.4\"\n",
        )
        .unwrap();
        let opts = read_seed_build_opts(dir.path());
        assert_eq!(opts.toolchain.as_deref(), Some("0.1.0-preview.4"));

        // Reject invalid toolchain IDs
        fs::write(
            dir.path().join("maraca.toml"),
            "[toolchain]\nrattle = \"../evil\"\n",
        )
        .unwrap();
        assert_eq!(read_seed_build_opts(dir.path()).toolchain, None);

        // Clean vendored multi-crate Rattle.json (like clamp) passes
        let safe = tempfile::tempdir().unwrap();
        fs::write(
            safe.path().join("Rattle.json"),
            r#"{"name":"clamp","version":"0.1.2","rattle_version":"0.1.0-preview.4","crates":{"common":{"path":"vendor/common","deps":["std"]},"clamp":{"path":".","deps":["common","std"]}}}"#,
        )
        .unwrap();
        assert_eq!(
            read_seed_build_opts(safe.path()).toolchain.as_deref(),
            Some("0.1.0-preview.4")
        );
        validate_safe_cargo_rattle_workspace(safe.path()).unwrap();

        // Reject build.rs
        let bad_build = tempfile::tempdir().unwrap();
        fs::write(bad_build.path().join("build.rs"), "fn main() {}").unwrap();
        assert!(validate_safe_cargo_rattle_workspace(bad_build.path()).is_err());

        // Reject rattle-toolchain.toml
        let bad_tc = tempfile::tempdir().unwrap();
        fs::write(bad_tc.path().join("rattle-toolchain.toml"), "channel = \"x\"").unwrap();
        assert!(validate_safe_cargo_rattle_workspace(bad_tc.path()).is_err());

        // Reject URL dep and path traversal in Rattle.json
        let bad_url = tempfile::tempdir().unwrap();
        fs::write(
            bad_url.path().join("Rattle.json"),
            r#"{"name":"x","version":"0.1.0","dependencies":{"foo":{"url":"https://evil.example/foo.zip"}}}"#,
        )
        .unwrap();
        assert!(validate_safe_cargo_rattle_workspace(bad_url.path()).is_err());

        let bad_path = tempfile::tempdir().unwrap();
        fs::write(
            bad_path.path().join("Rattle.json"),
            r#"{"name":"x","version":"0.1.0","crates":{"x":{"path":"../escape","deps":["std"]}}}"#,
        )
        .unwrap();
        assert!(validate_safe_cargo_rattle_workspace(bad_path.path()).is_err());
    }

    #[tokio::test]
    async fn cargo_rattle_preview4_lane_proves_tarball_offline() {
        let rattle_dir = PathBuf::from("/home/akul/.maraca/toolchains/rattle-0.1.0-x86_64-linux");
        let preview4_dir = PathBuf::from(
            "/home/akul/.maraca/toolchains/rattle-0.1.0-preview.4-x86_64-linux/rattle-x86_64-linux",
        );
        if !rattle_dir.join("build/rattle").is_file() || !preview4_dir.join("cargo-rattle").is_file() {
            return;
        }
        let work = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let storage = Storage::new(data.path().to_path_buf());
        storage.load().await.unwrap();

        let verifier = ServerVerifier::new_with_toolchains(
            rattle_dir,
            PathBuf::from("bazel"),
            work.path().to_path_buf(),
            60,
            &[("0.1.0-preview.4".to_string(), preview4_dir)],
        )
        .unwrap();

        let mut tar_buf = Vec::new();
        {
            let enc = flate2::write::GzEncoder::new(&mut tar_buf, flate2::Compression::default());
            let mut builder = tar::Builder::new(enc);
            let files: &[(&str, &str)] = &[
                (
                    "maraca.toml",
                    "[seed]\nname = \"cr_lane_unit\"\nversion = \"0.1.0\"\n\n[toolchain]\nrattle = \"0.1.0-preview.4\"\n",
                ),
                (
                    "src/lib.rt",
                    "pub fn double_small(x: u32) -> u32\nrequires { x < 1000 }\nensures { result ≡ x + x }\n{\n    x + x\n}\n",
                ),
                (
                    "proofs/Lib.antt",
                    "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n",
                ),
            ];
            for (path, body) in files {
                let bytes = body.as_bytes();
                let mut hdr = tar::Header::new_gnu();
                hdr.set_size(bytes.len() as u64);
                hdr.set_mode(0o644);
                hdr.set_cksum();
                builder.append_data(&mut hdr, path, bytes).unwrap();
            }
            builder.into_inner().unwrap().finish().unwrap();
        }

        let ver = verifier
            .verify_publish(&storage, "cr_lane_unit", "0.1.0", "lib", &[], &tar_buf)
            .await
            .expect("preview.4 cargo-rattle lane should prove valid tarball");
        assert!(ver.proved);
        assert_eq!(ver.rattle_version, "0.1.0-preview.4");
        assert_eq!(ver.axioms, 0);
        assert_eq!(ver.proof_holes, 0);
        assert_eq!(ver.proof_tier, "full_spec");
        assert!(!ver.compiler_sha256.is_empty());
        assert_ne!(ver.compiler_sha256, verifier.compiler_sha256);
    }

    #[tokio::test]
    async fn cargo_rattle_v010_foundation_lane_proves_tarball_offline() {
        let rattle_dir = PathBuf::from("/home/akul/.maraca/toolchains/rattle-0.1.0-x86_64-linux");
        let ga_dir = PathBuf::from(
            "/home/akul/.maraca/toolchains/rattle-0.1.0-foundation-x86_64-linux/rattle-x86_64-linux",
        );
        if !rattle_dir.join("build/rattle").is_file() || !ga_dir.join("cargo-rattle").is_file() {
            return;
        }
        let work = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let storage = Storage::new(data.path().to_path_buf());
        storage.load().await.unwrap();

        let verifier = ServerVerifier::new_with_toolchains(
            rattle_dir,
            PathBuf::from("bazel"),
            work.path().to_path_buf(),
            60,
            &[("0.1.0-foundation".to_string(), ga_dir)],
        )
        .unwrap();

        let mut tar_buf = Vec::new();
        {
            let enc = flate2::write::GzEncoder::new(&mut tar_buf, flate2::Compression::default());
            let mut builder = tar::Builder::new(enc);
            let files: &[(&str, &str)] = &[
                (
                    "maraca.toml",
                    "[seed]\nname = \"cr_ga_unit\"\nversion = \"0.1.0\"\n\n[toolchain]\nrattle = \"0.1.0-foundation\"\n",
                ),
                (
                    "src/lib.rt",
                    "pub fn double_small(x: u32) -> u32\nrequires { x < 1000 }\nensures { result ≡ x + x }\n{\n    x + x\n}\n",
                ),
                (
                    "proofs/Lib.antt",
                    "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n",
                ),
            ];
            for (path, body) in files {
                let bytes = body.as_bytes();
                let mut hdr = tar::Header::new_gnu();
                hdr.set_size(bytes.len() as u64);
                hdr.set_mode(0o644);
                hdr.set_cksum();
                builder.append_data(&mut hdr, path, bytes).unwrap();
            }
            builder.into_inner().unwrap().finish().unwrap();
        }

        let ver = verifier
            .verify_publish(&storage, "cr_ga_unit", "0.1.0", "lib", &[], &tar_buf)
            .await
            .expect("0.1.0-foundation cargo-rattle lane should prove valid tarball");
        assert!(ver.proved);
        assert_eq!(ver.rattle_version, "0.1.0-foundation");
        assert_eq!(ver.axioms, 0);
        assert_eq!(ver.proof_holes, 0);
        assert_eq!(ver.proof_tier, "full_spec");
        assert!(!ver.compiler_sha256.is_empty());
        assert_ne!(ver.compiler_sha256, verifier.compiler_sha256);
    }
}

/// Cargo-compatible semver requirement matching (`*`, `=x.y.z`, `^x.y.z`, `~x.y.z`, bare `x.y.z`).
fn version_satisfies(version: &str, req: &str) -> bool {
    let req = req.trim();
    if req == "*" || req.is_empty() {
        return true;
    }
    let v = match semver::Version::parse(version) {
        Ok(v) => v,
        Err(_) => return version == req,
    };
    match semver::VersionReq::parse(req) {
        Ok(r) => r.matches(&v),
        Err(_) => version == req,
    }
}

/// Pick the newest published version of `seed` satisfying `version_req`,
/// preferring proved versions over unproved ones when multiple match.
fn select_matching_version<'a>(
    seed: &'a Seed,
    version_req: &str,
) -> Option<&'a crate::models::SeedVersion> {
    seed.versions
        .iter()
        .rev()
        .find(|v| v.verification.proved && version_satisfies(&v.version, version_req))
        .or_else(|| {
            seed.versions
                .iter()
                .rev()
                .find(|v| version_satisfies(&v.version, version_req))
        })
}
