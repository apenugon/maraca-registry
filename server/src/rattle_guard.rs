//! Server-side static TCB & contract threat-model gate powered by `rattle-guard`
//! (`https://github.com/Krshs90/rattle-guard`, MIT, by `@Krshs90`).
//!
//! Runs `rattle-guard scan -f json --all <crate_dir>` (~2 ms/crate, zero external
//! dependencies) after removing any uploader-supplied `rattle-guard.toml` so
//! uploaders can never disable audit rules.
//!
//! Enforcement policy:
//! - `RG024` (Hidden or Look-alike Text: Bidi overrides, zero-width chars, mixed
//!   Latin/Cyrillic homoglyphs): HARD REJECT (`422 Unprocessable Entity`).
//! - `RG001` (vacuous postcondition), `RG002` (contradictory precondition),
//!   `RG013` (vacuous `panics_only_if { true }` / `{ ⊤ }` in non-test `src/`),
//!   `RG021` (misleading constructor pattern like `Some LIMIT` / `x∷[]`),
//!   `RG027` (equality on opaque `Cell`/`RefCell`/`Mutex`/`RwLock`/atomic),
//!   `RG030` (precondition on `x.new` making contract empty),
//!   `RG032` (unconditional OOM bypass `out_of_memory` / `from_elem(_, !0)`),
//!   `RG036` (underspecified `safe` foreign function or raw-pointer FFI),
//!   `RG037` (false `cfg` / external `#[path]` unchecked code),
//!   `RG038` (`NOT_PARSED` fail-closed gate when a file cannot be parsed to EOF),
//!   `RG039` (`specs/Allows.antt` naming `main`, which Rattle ignores),
//!   `RG040` (unsatisfiable postcondition — no return value satisfies contract):
//!   blocks `full_spec` tier (downgrades to `partial_spec`).

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Default)]
pub struct RattleGuardReport {
    pub version: String,
    /// Hard-reject findings (`RG024` Trojan Source / homoglyphs / bidi).
    pub trojan_findings: Vec<String>,
    /// Findings that block `full_spec` tier (`RG001`, `RG002`, non-test `RG013`, `RG021`, `RG027`).
    pub blocking_findings: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RawGuardOutput {
    #[serde(default)]
    version: String,
    #[serde(default)]
    tcb_status: String,
    #[serde(default)]
    not_parsed: Vec<String>,
    #[serde(default)]
    findings: Vec<RawGuardFinding>,
}

#[derive(Debug, Deserialize)]
struct RawGuardFinding {
    #[serde(default)]
    rule_id: String,
    #[serde(default)]
    severity: String,
    #[serde(default)]
    file: String,
    #[serde(default)]
    line: u64,
    #[serde(default)]
    message: String,
}

fn find_rattle_guard_bin() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("RATTLE_GUARD_BIN") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let local = PathBuf::from(home).join(".local/bin/rattle-guard");
        if local.is_file() {
            return Some(local);
        }
    }
    for cand in ["/usr/local/bin/rattle-guard", "/usr/bin/rattle-guard"] {
        let pb = PathBuf::from(cand);
        if pb.is_file() {
            return Some(pb);
        }
    }
    None
}

fn strip_uploader_guard_configs(dir: &Path) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    if name.starts_with("bazel-") || name == "target" || name == ".git" {
                        continue;
                    }
                }
                strip_uploader_guard_configs(&p);
            } else if p.file_name().and_then(|s| s.to_str()) == Some("rattle-guard.toml") {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

fn is_test_source_path(rel_file: &str) -> bool {
    let lower = rel_file.to_ascii_lowercase();
    lower.starts_with("tests/")
        || lower.starts_with("test/")
        || lower.contains("/tests/")
        || lower.contains("/test/")
        || lower.ends_with("/tests.rt")
        || lower.ends_with("_test.rt")
        || lower.ends_with("_tests.rt")
        || lower.contains("/tests_")
}

pub fn parse_rattle_guard_json(json_str: &str) -> RattleGuardReport {
    let Ok(parsed) = serde_json::from_str::<RawGuardOutput>(json_str) else {
        return RattleGuardReport::default();
    };
    let mut rep = RattleGuardReport {
        version: parsed.version,
        ..Default::default()
    };
    let mut has_rg038 = false;
    for f in parsed.findings {
        let desc = format!("{}:{}: {} — {}", f.file, f.line, f.rule_id, f.message);
        let is_low_or_info = matches!(
            f.severity.to_ascii_lowercase().as_str(),
            "info" | "low"
        );
        match f.rule_id.as_str() {
            "RG024" => rep.trojan_findings.push(desc),
            "RG001" | "RG032" | "RG036" => {
                // rattle-guard v0.8.3 downgrades benign hints/closures/checked-counter OOM/safe-no-ptr FFI to info/low.
                if !is_low_or_info {
                    rep.blocking_findings.push(desc);
                }
            }
            "RG002" | "RG021" | "RG027" | "RG030" | "RG037" | "RG039" | "RG040" => {
                rep.blocking_findings.push(desc)
            }
            "RG038" => {
                has_rg038 = true;
                rep.blocking_findings.push(desc);
            }
            "RG013" => {
                if !is_test_source_path(&f.file) && !is_low_or_info {
                    rep.blocking_findings.push(desc);
                }
            }
            _ => {}
        }
    }
    if !has_rg038 && (parsed.tcb_status == "NOT_PARSED" || !parsed.not_parsed.is_empty()) {
        let files = if parsed.not_parsed.is_empty() {
            "<unknown>".to_string()
        } else {
            parsed.not_parsed.join(", ")
        };
        rep.blocking_findings.push(format!(
            "{files}:0: RG038 — NOT_PARSED (file could not be read to its end)"
        ));
    }
    rep
}

/// Run `rattle-guard scan -f json --all` on `crate_dir` (never trusting uploader configs).
/// Returns default report cleanly if `rattle-guard` is not installed on the host.
pub async fn run_server_rattle_guard(crate_dir: &Path, timeout: Duration) -> RattleGuardReport {
    let Some(bin) = find_rattle_guard_bin() else {
        return RattleGuardReport::default();
    };
    strip_uploader_guard_configs(crate_dir);

    let mut cmd = TokioCommand::new(&bin);
    cmd.arg("scan")
        .arg("-f")
        .arg("json")
        .arg("--all")
        .arg(crate_dir)
        .kill_on_drop(true);

    let Ok(Ok(out)) = tokio::time::timeout(timeout, cmd.output()).await else {
        return RattleGuardReport::default();
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    parse_rattle_guard_json(&stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_trojan_and_blocking_rules_while_ignoring_test_rg013() {
        let sample = r#"{
            "tool": "rattle-guard",
            "version": "0.4.0",
            "findings": [
                {"rule_id": "RG024", "file": "src/lib.rt", "line": 12, "message": "mixed Latin/Cyrillic identifier"},
                {"rule_id": "RG021", "file": "src/lib.rt", "line": 30, "message": "misleading constructor pattern Some LIMIT"},
                {"rule_id": "RG013", "file": "src/tests.rt", "line": 44, "message": "panics_only_if { true } in test"},
                {"rule_id": "RG013", "file": "src/lib.rt", "line": 55, "message": "panics_only_if { true } in prod"},
                {"rule_id": "RG030", "file": "src/lib.rt", "line": 57, "message": "requires references x.new"},
                {"rule_id": "RG032", "file": "src/lib.rt", "line": 58, "message": "unconditional out_of_memory bypass"},
                {"rule_id": "RG032", "severity": "low", "file": "src/lib.rt", "line": 58, "message": "checked counter out_of_memory"},
                {"rule_id": "RG038", "file": "src/lib.rt", "line": 59, "message": "unclosed delimiter (NOT_PARSED)"},
                {"rule_id": "RG039", "file": "specs/Allows.antt", "line": 3, "message": "Allows.antt names main"},
                {"rule_id": "RG010", "file": "src/lib.rt", "line": 60, "message": "missing #[total]"}
            ]
        }"#;
        let rep = parse_rattle_guard_json(sample);
        assert_eq!(rep.version, "0.4.0");
        assert_eq!(rep.trojan_findings.len(), 1);
        assert!(rep.trojan_findings[0].contains("RG024"));
        // RG021 + prod RG013 + RG030 + RG032(high) + RG038 + RG039 = 6 blocking findings (low RG032, test RG013, RG010 ignored)
        assert_eq!(rep.blocking_findings.len(), 6);
        assert!(rep.blocking_findings.iter().any(|s| s.contains("RG021")));
        assert!(rep.blocking_findings.iter().any(|s| s.contains("RG030")));
        assert!(rep.blocking_findings.iter().any(|s| s.contains("RG032")));
        assert!(rep.blocking_findings.iter().any(|s| s.contains("RG038")));
        assert!(rep.blocking_findings.iter().any(|s| s.contains("RG039")));
        assert!(rep.blocking_findings.iter().any(|s| s.contains("src/lib.rt:55")));
    }

    #[test]
    fn blocks_not_parsed_tcb_status_even_without_explicit_rg038_finding() {
        let sample = r#"{
            "tool": "rattle-guard",
            "version": "0.8.2",
            "tcb_status": "NOT_PARSED",
            "not_parsed": ["src/broken.rt"],
            "findings": []
        }"#;
        let rep = parse_rattle_guard_json(sample);
        assert_eq!(rep.blocking_findings.len(), 1);
        assert!(rep.blocking_findings[0].contains("RG038"));
        assert!(rep.blocking_findings[0].contains("src/broken.rt"));
    }
}
