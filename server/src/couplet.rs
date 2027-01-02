//! Direct integration of Couplet (`https://github.com/notrabbits/rattle-couplet`,
//! Apache-2.0, by Angel Linares / `@notrabbits`) into the `maraca.dev` sandboxed
//! verification pipeline.
//!
//! Couplet asks AnTT a kernel-checked mathematical question for every checkable
//! public function:
//!   "For the same allowed input, can two different results both satisfy `ensures`?"
//!
//! Verdicts:
//! - `tight` (`ONE-LINER`): AnTT proved uniqueness (`∀ x r s, req x → ens x r → ens x s → r ≡ s`).
//! - `loose` (`COUPLET`): AnTT confirmed a counterexample `(x, r, s)` and Rattle verified both witness bodies.
//! - `impossible` (`WRITER'S BLOCK`): Contradictory `requires` or unsatisfiable `ensures`.
//! - `accepted` (`FREE VERSE`) / `changed` (`REVISED`) / `unknown` (`DRAFT`).
//!
//! Highest-tier (`full_spec`) requirement on `maraca.dev`:
//!   0 `COUPLET` (loose), 0 `WRITER'S BLOCK` (impossible), 0 `REVISED` verdicts.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::process::Command as TokioCommand;

/// Per-function verdict extracted from Couplet Schema 1 JSON.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CoupletFinding {
    pub function: String,
    /// Plain verdict: `tight`, `loose`, `impossible`, `accepted`, `changed`, `unknown`.
    pub verdict: String,
    /// Display name: `ONE-LINER`, `COUPLET`, `WRITER'S BLOCK`, `FREE VERSE`, `REVISED`, `DRAFT`.
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub strategy: String,
    /// Couplet 0.9.0+: `exact` or `model` (on `ONE-LINER` verdicts).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub equality: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub counterexample: String,
}

/// Summary of a Couplet verification run against one crate.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CoupletReport {
    pub ran: bool,
    pub version: String,
    pub checked_fns: u64,
    pub one_liners: u64,
    pub couplets: u64,
    pub impossible: u64,
    pub revised: u64,
    pub accepted: u64,
    pub draft_undecided: u64,
    pub draft_unsupported: u64,
    #[serde(default)]
    pub draft_no_input: u64,
    #[serde(default)]
    pub draft_no_answer: u64,
    #[serde(default)]
    pub unread_public: u64,
    #[serde(default)]
    pub skipped: bool,
    pub findings: Vec<CoupletFinding>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

impl CoupletReport {
    /// Does this crate have zero Couplet refutations / vacuous-or-impossible flags?
    /// Note: this does NOT claim every function is ONE-LINER when `DRAFT (unsupported)` or
    /// `unread_public > 0` is present; use [`Self::is_strict_couplet_pass`] for a full Couplet pass.
    pub fn passes_highest_tier(&self) -> bool {
        self.couplets == 0
            && self.impossible == 0
            && self.revised == 0
            && self.draft_no_input == 0
            && self.draft_no_answer == 0
    }

    /// Strict Couplet gate per `notrabbits/rattle-couplet/docs/json.md#as-a-gate-for-other-peoples-crates`:
    /// Couplet ran without error/skip, read every public function (`unread_public == 0`), checked at
    /// least one function, and proved 100% of them `ONE-LINER` (zero `DRAFT`, `COUPLET`, `REVISED`,
    /// `WRITER'S BLOCK`).
    pub fn is_strict_couplet_pass(&self) -> bool {
        self.ran
            && !self.skipped
            && self.note.is_empty()
            && self.unread_public == 0
            && self.checked_fns > 0
            && self.one_liners == self.checked_fns
            && self.couplets == 0
            && self.impossible == 0
            && self.revised == 0
            && self.draft_undecided == 0
            && self.draft_unsupported == 0
            && self.draft_no_input == 0
            && self.draft_no_answer == 0
    }

    pub fn findings_json(&self) -> String {
        if self.findings.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&self.findings).unwrap_or_default()
        }
    }
}

/// Locate the installed `notrabbits/rattle-couplet` checkout (`<rattle_dir>/playground/couplet`).
pub fn find_couplet_dir(rattle_dir: &Path) -> Option<PathBuf> {
    let cand = rattle_dir.join("playground/couplet");
    if cand.join("couplet.py").is_file() {
        return Some(cand);
    }
    None
}

/// Parse Couplet Schema 1 JSON output (from `couplet check --json --no-fail <crate>`).
pub fn parse_couplet_json(raw: &str) -> Result<CoupletReport, String> {
    let v: serde_json::Value =
        serde_json::from_str(raw.trim()).map_err(|e| format!("invalid couplet JSON: {e}"))?;
    let mut rep = CoupletReport {
        ran: true,
        version: v
            .get("version")
            .and_then(|x| x.as_str())
            .unwrap_or("0.9.0")
            .to_string(),
        ..Default::default()
    };

    if let Some(err) = v.get("error").and_then(|x| x.as_str()) {
        if !err.is_empty() {
            rep.note = err.to_string();
        }
    }

    let Some(crates) = v.get("crates").and_then(|x| x.as_array()) else {
        return Ok(rep);
    };

    for cr in crates {
        if let Some(skip) = cr.get("skipped").and_then(|x| x.as_str()) {
            if !skip.is_empty() {
                rep.skipped = true;
                rep.note = format!("skipped: {skip}");
            }
        }
        if let Some(err) = cr.get("error").and_then(|x| x.as_str()) {
            if !err.is_empty() {
                rep.note = format!("error: {err}");
            }
        }
        if let Some(unread) = cr.get("unread_public").and_then(|x| x.as_u64()) {
            rep.unread_public += unread;
        }
        let Some(fns) = cr.get("functions").and_then(|x| x.as_array()) else {
            continue;
        };
        for f in fns {
            let func_name = f
                .get("function")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let verdict = f
                .get("verdict")
                .and_then(|x| x.as_str())
                .unwrap_or("unknown")
                .to_string();
            let name = f
                .get("name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let strategy = f
                .get("strategy")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let equality = f
                .get("equality")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let reason = f
                .get("reason")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let why = f
                .get("why")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let counterexample = f
                .get("counterexample")
                .map(|cx| format_counterexample(cx))
                .unwrap_or_default();

            match verdict.as_str() {
                "tight" => {
                    rep.checked_fns += 1;
                    rep.one_liners += 1;
                }
                "loose" => {
                    rep.checked_fns += 1;
                    rep.couplets += 1;
                }
                "impossible" => {
                    rep.checked_fns += 1;
                    rep.impossible += 1;
                }
                "changed" => {
                    rep.checked_fns += 1;
                    rep.revised += 1;
                }
                "accepted" => {
                    rep.checked_fns += 1;
                    rep.accepted += 1;
                }
                _ => {
                    if reason == "unsupported" {
                        rep.draft_unsupported += 1;
                    } else if reason == "no_input" {
                        rep.checked_fns += 1;
                        rep.draft_no_input += 1;
                        rep.draft_undecided += 1;
                    } else if reason == "no_answer" {
                        rep.checked_fns += 1;
                        rep.draft_no_answer += 1;
                        rep.draft_undecided += 1;
                    } else {
                        rep.checked_fns += 1;
                        rep.draft_undecided += 1;
                    }
                }
            }

            // Record every non-unsupported finding (all tight/loose/impossible/revised/accepted/undecided).
            if verdict != "unknown" || reason != "unsupported" {
                rep.findings.push(CoupletFinding {
                    function: func_name,
                    verdict,
                    name,
                    strategy,
                    equality,
                    reason,
                    why,
                    counterexample,
                });
            }
        }
    }
    Ok(rep)
}

fn format_counterexample(cx: &serde_json::Value) -> String {
    let mut parts = Vec::new();
    if let Some(inputs) = cx.get("inputs").and_then(|x| x.as_object()) {
        let mut keys: Vec<&String> = inputs.keys().collect();
        keys.sort();
        for k in keys {
            parts.push(format!("{k}={}", inputs[k]));
        }
    }
    let r = cx.get("r").map(|x| x.to_string()).unwrap_or_default();
    let s = cx.get("s").map(|x| x.to_string()).unwrap_or_default();
    if parts.is_empty() {
        format!("both {r} and {s} satisfy ensures")
    } else {
        format!("{} → both {r} and {s} satisfy ensures", parts.join(" "))
    }
}

/// Stage a verified crate (plus any registry deps) inside
/// `<rattle_dir>/playground/couplet/work/maraca_stage_<name>` and run
/// `notrabbits/rattle-couplet` directly (`./couplet check --json --no-fail`).
///
/// Only runs on `lib` / `bin` crates that have at least one Couplet-checkable
/// function signature (checked quickly via `scan` / signature pre-filter) or
/// runs directly when Couplet is installed. Cleans up its staging folder after use.
#[allow(clippy::too_many_arguments)]
pub async fn run_server_couplet(
    rattle_dir: &Path,
    workspace: &Path,
    seed_name: &str,
    kind: &str,
    direct_deps: &[String],
    all_deps: &BTreeMap<String, PathBuf>,
    dep_crate_names: &BTreeMap<String, String>,
    dep_sub_deps: &BTreeMap<String, Vec<String>>,
    const_eval: bool,
    no_std: bool,
    timeout: Duration,
) -> CoupletReport {
    if kind == "root" {
        return CoupletReport::default();
    }
    let Some(couplet_dir) = find_couplet_dir(rattle_dir) else {
        return CoupletReport::default();
    };

    let stage_root = couplet_dir
        .join("work")
        .join(format!("maraca_stage_{}", sanitize_dir_name(seed_name)));
    let _ = fs::remove_dir_all(&stage_root);
    if fs::create_dir_all(&stage_root).is_err() {
        return CoupletReport::default();
    }

    // Copy src/, specs/, proofs/, lemmas/ plus any top-level .rt/.rs files from verified workspace.
    // SECURITY: NEVER copy an uploader-supplied `couplet.ledger.json` — per Couplet's
    // gate rules (`docs/json.md#as-a-gate-for-other-peoples-crates`), `COUPLET_LEDGER`
    // must always be server-controlled so an author cannot self-accept loose contracts.
    for sub in ["src", "specs", "proofs", "lemmas"] {
        let src_sub = workspace.join(sub);
        if src_sub.is_dir() {
            if copy_dir_recursive(&src_sub, &stage_root.join(sub)).is_err() {
                let _ = fs::remove_dir_all(&stage_root);
                return CoupletReport::default();
            }
        }
    }
    if let Ok(entries) = fs::read_dir(workspace) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() && matches!(p.extension().and_then(|e| e.to_str()), Some("rt" | "rs")) {
                let _ = fs::copy(&p, stage_root.join(entry.file_name()));
            }
        }
    }
    let root_opts = crate::verifier::read_seed_build_opts(workspace);
    let effective_root = crate::verifier::resolve_effective_root(workspace, kind, &root_opts);
    if let Some(ref rf) = effective_root {
        let src_rf = workspace.join(rf);
        let dst_rf = stage_root.join(rf);
        if src_rf.is_file() && !dst_rf.is_file() {
            if let Some(parent) = dst_rf.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::copy(&src_rf, &dst_rf);
        }
    }

    // Stage any registry dependencies as sibling subpackages inside stage_root/deps/<dep>.
    let stage_rel_prefix = format!(
        "//playground/couplet/work/maraca_stage_{}",
        sanitize_dir_name(seed_name)
    );
    for (dep_name, dep_path) in all_deps {
        if crate::verifier::is_root_seed_dir(dep_path) {
            continue;
        }
        let dep_dest = stage_root.join("deps").join(dep_name);
        if fs::create_dir_all(&dep_dest).is_err() {
            continue;
        }
        for sub in ["src", "specs", "proofs", "lemmas"] {
            let s = dep_path.join(sub);
            if s.is_dir() {
                let _ = copy_dir_recursive(&s, &dep_dest.join(sub));
            }
        }
        if let Ok(entries) = fs::read_dir(dep_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() && matches!(p.extension().and_then(|e| e.to_str()), Some("rt" | "rs")) {
                    let _ = fs::copy(&p, dep_dest.join(entry.file_name()));
                }
            }
        }
        let dep_opts = crate::verifier::read_seed_build_opts(dep_path);
        let dep_root = crate::verifier::resolve_effective_root(dep_path, "lib", &dep_opts);
        let dep_crate = dep_crate_names
            .get(dep_name)
            .map(|s| s.as_str())
            .unwrap_or(dep_name.as_str());
        let sub_deps = dep_sub_deps.get(dep_name).map(|v| v.as_slice()).unwrap_or(&[]);
        let dep_build = render_couplet_dep_build_bazel(
            dep_crate,
            dep_root.as_deref(),
            &dep_opts,
            sub_deps,
            all_deps,
            dep_crate_names,
            &stage_rel_prefix,
        );
        let _ = fs::write(dep_dest.join("BUILD.bazel"), dep_build);
    }

    // Write clean BUILD.bazel referencing `//bazel:rules.bzl` and `//library/std` inside rattle_dir.
    let rule = if kind == "bin" {
        "rattle_binary"
    } else {
        "rattle_library"
    };
    let mut build = format!(
        "load(\"//bazel:rules.bzl\", \"{rule}\")\n\
         package(default_visibility = [\"//visibility:public\"])\n\
         {rule}(\n    name = \"{seed_name}\",\n"
    );
    if let Some(ref rf) = effective_root {
        build.push_str(&format!("    root = \"{rf}\",\n"));
        if !rf.starts_with("src/") {
            build.push_str("    srcs = glob([\"**/*.rt\", \"**/*.rs\"], exclude = [\"benches/**\", \"target/**\", \"deps/**\"], allow_empty = True),\n");
        }
    }
    if !root_opts.crate_features.is_empty() {
        let quoted: Vec<String> = root_opts.crate_features.iter().map(|f| format!("\"{f}\"")).collect();
        build.push_str(&format!("    crate_features = [{}],\n", quoted.join(", ")));
    }
    if let Some(ref ed) = root_opts.crate_edition {
        build.push_str(&format!("    crate_edition = \"{ed}\",\n"));
    }
    if !root_opts.unproved_tests.is_empty() {
        let quoted: Vec<String> = root_opts.unproved_tests.iter().map(|m| format!("\"{m}\"")).collect();
        build.push_str(&format!("    unproved_tests = [{}],\n", quoted.join(", ")));
    }
    if const_eval {
        build.push_str("    const_eval = True,\n");
    }
    build.push_str("    deps = [\n");
    if !no_std {
        build.push_str("        \"//library/std\",\n");
    }
    for d in direct_deps {
        if let Some(dp) = all_deps.get(d) {
            if crate::verifier::is_root_seed_dir(dp) {
                continue;
            }
            let dep_crate = dep_crate_names
                .get(d)
                .map(|s| s.as_str())
                .unwrap_or(d.as_str());
            build.push_str(&format!("        \"{stage_rel_prefix}/deps/{d}:{dep_crate}\",\n"));
        }
    }
    build.push_str("    ],\n)\n");
    if fs::write(stage_root.join("BUILD.bazel"), build).is_err() {
        let _ = fs::remove_dir_all(&stage_root);
        return CoupletReport::default();
    }

    // Couplet 0.9.0+ `--minutes N` budgets question-solving time (`CRATE_LIMIT = N*60`)
    // and grants up to a second `CRATE_LIMIT` for `last=True` confirmation builds
    // (`2*N*60` total). Reserve 120s of outer headroom for Bazel setup, SIGINT grace,
    // and JSON output so the outer timeout never truncates completed verdicts.
    let couplet_minutes = (timeout.as_secs().saturating_sub(120) / 120).max(1);
    let mut cmd = TokioCommand::new("python3");
    cmd.arg(couplet_dir.join("couplet.py"))
        .arg("check")
        .arg("--json")
        .arg("--no-fail")
        .arg("--minutes")
        .arg(couplet_minutes.to_string())
        .arg(&stage_root)
        .current_dir(&couplet_dir)
        .env("COUPLET_LEDGER", stage_root.join(".maraca-server-ledger.json"))
        .kill_on_drop(true);

    let report = match tokio::time::timeout(timeout, cmd.output()).await {
        Ok(Ok(out)) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            parse_couplet_json(&stdout).unwrap_or_else(|e| CoupletReport {
                ran: true,
                version: "0.9.0".to_string(),
                note: e,
                ..Default::default()
            })
        }
        Ok(Err(e)) => CoupletReport {
            ran: false,
            note: format!("failed to spawn couplet: {e}"),
            ..Default::default()
        },
        Err(_) => CoupletReport {
            ran: false,
            version: "0.9.0".to_string(),
            note: format!("couplet timed out after {}s", timeout.as_secs()),
            ..Default::default()
        },
    };

    let _ = fs::remove_dir_all(&stage_root);
    // Also clean Couplet's own internal work copy of our staging directory.
    let couplet_copy = couplet_dir.join("work").join(format!(
        "playground_couplet_work_maraca_stage_{}",
        sanitize_dir_name(seed_name)
    ));
    let _ = fs::remove_dir_all(&couplet_copy);
    report
}

fn render_couplet_dep_build_bazel(
    dep_crate: &str,
    dep_root: Option<&str>,
    dep_opts: &crate::verifier::SeedBuildOpts,
    sub_deps: &[String],
    all_deps: &BTreeMap<String, PathBuf>,
    dep_crate_names: &BTreeMap<String, String>,
    stage_rel_prefix: &str,
) -> String {
    let mut dep_build = format!(
        "load(\"//bazel:rules.bzl\", \"rattle_library\")\n\
         package(default_visibility = [\"//visibility:public\"])\n\
         rattle_library(\n    name = \"{dep_crate}\",\n"
    );
    if let Some(rf) = dep_root {
        dep_build.push_str(&format!("    root = \"{rf}\",\n"));
        if !rf.starts_with("src/") {
            dep_build.push_str("    srcs = glob([\"**/*.rt\", \"**/*.rs\"], exclude = [\"benches/**\", \"target/**\"], allow_empty = True),\n");
        }
    }
    if !dep_opts.crate_features.is_empty() {
        let quoted: Vec<String> = dep_opts
            .crate_features
            .iter()
            .map(|f| format!("\"{f}\""))
            .collect();
        dep_build.push_str(&format!("    crate_features = [{}],\n", quoted.join(", ")));
    }
    if let Some(ref ed) = dep_opts.crate_edition {
        dep_build.push_str(&format!("    crate_edition = \"{ed}\",\n"));
    }
    if !dep_opts.unproved_tests.is_empty() {
        let quoted: Vec<String> = dep_opts
            .unproved_tests
            .iter()
            .map(|m| format!("\"{m}\""))
            .collect();
        dep_build.push_str(&format!("    unproved_tests = [{}],\n", quoted.join(", ")));
    }
    if dep_opts.const_eval {
        dep_build.push_str("    const_eval = True,\n");
    }
    dep_build.push_str("    deps = [\n");
    if !dep_opts.no_std {
        dep_build.push_str("        \"//library/std\",\n");
    }
    for sd in sub_deps {
        if let Some(sd_path) = all_deps.get(sd) {
            if crate::verifier::is_root_seed_dir(sd_path) {
                continue;
            }
            let sd_crate = dep_crate_names
                .get(sd)
                .map(|s| s.as_str())
                .unwrap_or(sd.as_str());
            dep_build.push_str(&format!(
                "        \"{stage_rel_prefix}/deps/{sd}:{sd_crate}\",\n"
            ));
        }
    }
    dep_build.push_str("    ],\n)\n");
    dep_build
}

fn sanitize_dir_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &to)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_couplet_schema_v1_and_enforces_highest_tier_gate() {
        let sample = r#"{
          "schema_version": 1,
          "version": "0.6.0",
          "exit_code": 0,
          "crates": [
            {
              "crate": "examples/bigger_weak",
              "target": "bigger_weak",
              "final_build": "passed",
              "functions": [
                {
                  "function": "bigger",
                  "verdict": "loose",
                  "name": "COUPLET",
                  "strategy": "omega-model",
                  "counterexample": { "inputs": { "x": 0, "y": 0 }, "r": 1, "s": 0 }
                },
                {
                  "function": "exact_add",
                  "verdict": "tight",
                  "name": "ONE-LINER",
                  "strategy": "omega"
                },
                {
                  "function": "decode_vec",
                  "verdict": "unknown",
                  "name": "DRAFT",
                  "reason": "unsupported",
                  "why": "result type Option<Vec<u8>> is unsupported"
                }
              ]
            }
          ]
        }"#;
        let rep = parse_couplet_json(sample).unwrap();
        assert!(rep.ran);
        assert_eq!(rep.version, "0.6.0");
        assert_eq!(rep.one_liners, 1);
        assert_eq!(rep.couplets, 1);
        assert_eq!(rep.impossible, 0);
        assert_eq!(rep.draft_unsupported, 1);
        assert_eq!(rep.checked_fns, 2);
        assert!(!rep.passes_highest_tier());
        assert_eq!(rep.findings.len(), 2);
        assert!(rep.findings[0]
            .counterexample
            .contains("x=0 y=0 → both 1 and 0 satisfy ensures"));
    }

    #[test]
    fn tight_plus_unsupported_passes_highest_tier() {
        let sample = r#"{
          "schema_version": 1,
          "version": "0.6.0",
          "exit_code": 0,
          "crates": [{
            "crate": "examples/bigger_fixed",
            "functions": [
              { "function": "bigger", "verdict": "tight", "name": "ONE-LINER", "strategy": "omega" },
              { "function": "encode", "verdict": "unknown", "name": "DRAFT", "reason": "unsupported", "why": "result type Vec<u8> is unsupported" }
            ]
          }]
        }"#;
        let rep = parse_couplet_json(sample).unwrap();
        assert_eq!(rep.one_liners, 1);
        assert_eq!(rep.couplets, 0);
        assert!(rep.passes_highest_tier());
    }

    #[test]
    fn staged_dep_build_wires_transitive_deps_and_opts() {
        let mut all_deps = BTreeMap::new();
        all_deps.insert("rattle_jobs".to_string(), PathBuf::from("/tmp/nonexistent-jobs"));
        all_deps.insert(
            "rattle_tls_crypto".to_string(),
            PathBuf::from("/tmp/nonexistent-crypto"),
        );
        let mut dep_crate_names = BTreeMap::new();
        dep_crate_names.insert("rattle_jobs".to_string(), "rattle_jobs".to_string());
        dep_crate_names.insert(
            "rattle_tls_crypto".to_string(),
            "tls_crypto_mod".to_string(),
        );
        let opts = crate::verifier::SeedBuildOpts {
            const_eval: true,
            no_std: true,
            ..Default::default()
        };
        let rendered = render_couplet_dep_build_bazel(
            "rattle_jobs",
            Some("src/lib.rt"),
            &opts,
            &["rattle_tls_crypto".to_string()],
            &all_deps,
            &dep_crate_names,
            "//playground/couplet/work/maraca_stage_rattle_jobs_sqlite",
        );
        assert!(rendered.contains("const_eval = True,"));
        assert!(!rendered.contains("\"//library/std\""));
        assert!(rendered.contains(
            "\"//playground/couplet/work/maraca_stage_rattle_jobs_sqlite/deps/rattle_tls_crypto:tls_crypto_mod\""
        ));
    }

    #[test]
    fn parses_couplet_v0_9_equality_and_partial_timeout_verdicts() {
        let sample = r#"{
          "schema_version": 1,
          "version": "0.9.0",
          "exit_code": 0,
          "crates": [{
            "crate": "examples/partial_crate",
            "unread_public": 0,
            "functions": [
              { "function": "exact_fn", "verdict": "tight", "name": "ONE-LINER", "strategy": "omega", "equality": "exact" },
              { "function": "model_fn", "verdict": "tight", "name": "ONE-LINER", "strategy": "grind", "equality": "model" },
              { "function": "slow_fn", "verdict": "unknown", "name": "DRAFT", "reason": "timeout", "why": "time limit reached" }
            ]
          }]
        }"#;
        let rep = parse_couplet_json(sample).unwrap();
        assert_eq!(rep.version, "0.9.0");
        assert_eq!(rep.one_liners, 2);
        assert_eq!(rep.draft_undecided, 1);
        assert_eq!(rep.checked_fns, 3);
        assert!(rep.passes_highest_tier());
        assert!(!rep.is_strict_couplet_pass());
        assert_eq!(rep.findings[0].equality, "exact");
        assert_eq!(rep.findings[1].equality, "model");
        assert_eq!(rep.findings[2].reason, "timeout");
    }
}
