//! Audit all registry-authored (`apenugon` / unattributed) seeds against our
//! hardened anti-gaming verification standards without touching external users'
//! seeds or upstream GitHub mirrors.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

use flate2::read::GzDecoder;
use maraca_registry::models::Verification;
use maraca_registry::oracle::evaluate_target_oracle;
use maraca_registry::spec_strength::{
    collect_shape_only_specs, extract_pub_fn_decls, extract_standalone_theorems,
    grade_pub_fn_decl, ContractStrength,
};
use maraca_registry::target_contracts::evaluate_tarball_against_contract;
use maraca_registry::verifier::audit_tarball_static;
use rusqlite::Connection;

fn grade_tarball_specs(
    kind: &str,
    tarball: &[u8],
) -> (usize, usize, usize, usize, usize, usize, Vec<String>) {
    let mut raw_src_files: Vec<(String, String)> = Vec::new();
    let mut raw_spec_texts: Vec<String> = Vec::new();
    let mut raw_antt_files: Vec<(String, String)> = Vec::new();

    let gz = GzDecoder::new(std::io::Cursor::new(tarball));
    let mut archive = tar::Archive::new(gz);
    if let Ok(entries) = archive.entries() {
        for entry in entries.flatten() {
            let path_str = match entry.path() {
                Ok(p) => p.to_string_lossy().to_string(),
                Err(_) => continue,
            };
            let norm = path_str.trim_start_matches("./");
            let is_src = norm.ends_with(".rt")
                && (norm.starts_with("src/") || norm.contains("/src/"));
            let is_spec = norm.ends_with(".antt")
                && (norm.starts_with("specs/")
                    || norm.contains("/specs/")
                    || kind == "root");
            let is_proof = norm.ends_with(".antt")
                && (norm.starts_with("proofs/") || norm.contains("/proofs/"));
            if !is_src && !is_spec && !is_proof {
                continue;
            }
            let mut text = String::new();
            if entry.take(512 * 1024).read_to_string(&mut text).is_err() {
                continue;
            }
            if is_src {
                raw_src_files.push((norm.to_string(), text));
            } else if is_spec {
                raw_antt_files.push((norm.to_string(), text.clone()));
                raw_spec_texts.push(text);
            } else if is_proof {
                raw_antt_files.push((norm.to_string(), text));
            }
        }
    }

    let shape_only = collect_shape_only_specs(&raw_spec_texts);
    let thms = extract_standalone_theorems(&raw_antt_files);
    let (mut pub_n, mut full_n, mut bounds_n, mut vac_n, mut none_n) = (0, 0, 0, 0, 0);
    let mut weak_names = Vec::new();

    for (file_path, src_text) in &raw_src_files {
        for (fn_name, decl) in extract_pub_fn_decls(src_text) {
            let rep = grade_pub_fn_decl(file_path, &fn_name, &decl, &shape_only);
            pub_n += 1;
            match rep.strength {
                ContractStrength::FullSpec => full_n += 1,
                ContractStrength::BoundsOnly => {
                    bounds_n += 1;
                    weak_names.push(format!("{}(bounds:{})", rep.name, rep.reason));
                }
                ContractStrength::Vacuous => {
                    vac_n += 1;
                    weak_names.push(format!("{}(VACUOUS:{})", rep.name, rep.reason));
                }
                ContractStrength::None => {
                    none_n += 1;
                    weak_names.push(format!("{}(none)", rep.name));
                }
            }
        }
    }

    (pub_n, full_n, bounds_n, vac_n, none_n, thms.len(), weak_names)
}

fn main() -> anyhow::Result<()> {
    let data_dir = PathBuf::from("/home/akul/DevProjects/maraca-registry/data");
    let conn = Connection::open(data_dir.join("maraca.db"))?;

    // Map maraca_seed -> (target_id, tier, status) for completed world targets
    let mut world_map: BTreeMap<String, (String, String, String)> = BTreeMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT id, tier, status, maraca_seed FROM world_targets WHERE maraca_seed != ''",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        for r in rows.flatten() {
            world_map.insert(r.3, (r.0, r.1, r.2));
        }
    }

    let mut stmt = conn.prepare(
        "SELECT s.name, s.kind, s.repository, s.owner_user_id,
                sv.version, sv.verification_json
         FROM seeds s
         JOIN seed_versions sv ON sv.seed_name = s.name
         WHERE sv.id = (
             SELECT id FROM seed_versions sv2
             WHERE sv2.seed_name = s.name
             ORDER BY sv2.published_at DESC, sv2.id DESC
             LIMIT 1
         )
         ORDER BY s.name ASC",
    )?;

    let mut total_ours = 0usize;
    let mut hard_fails: Vec<String> = Vec::new();
    let mut world_contract_fails: Vec<String> = Vec::new();
    let mut partial_spec_seeds: Vec<String> = Vec::new();
    let mut zero_test_seeds: Vec<String> = Vec::new();
    let mut unmutated_full_spec: Vec<String> = Vec::new();
    let mut passing_full_spec = 0usize;

    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Option<i64>>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, String>(5)?,
        ))
    })?;

    for row in rows.flatten() {
        let (name, kind, repo, owner_uid, version, ver_json) = row;
        let rl = repo.trim().to_ascii_lowercase();
        let is_external_owner = owner_uid.is_some();
        let is_external_mirror = rl.starts_with("https://github.com/")
            && !rl.starts_with("https://github.com/apenugon/");
        if is_external_owner || is_external_mirror {
            continue;
        }
        total_ours += 1;

        let v: Verification = serde_json::from_str(&ver_json).unwrap_or_default();
        let blob_path = data_dir
            .join("blobs/seeds")
            .join(format!("{name}-{version}.tar.gz"));
        let Ok(tarball) = std::fs::read(&blob_path) else {
            hard_fails.push(format!("{name}@{version}: MISSING BLOB {}", blob_path.display()));
            continue;
        };

        let audit = match audit_tarball_static(&tarball) {
            Ok(a) => a,
            Err(e) => {
                hard_fails.push(format!("{name}@{version}: TARBALL AUDIT ERR: {e}"));
                continue;
            }
        };

        let (pub_n, full_n, bounds_n, vac_n, none_n, thm_n, weak_names) =
            grade_tarball_specs(&kind, &tarball);

        let mut reasons = Vec::new();
        if !v.proved && kind != "bin" {
            reasons.push("proved=false".to_string());
        }
        if audit.axioms > 0 || v.axioms > 0 {
            reasons.push(format!("axioms={}/{}", audit.axioms, v.axioms));
        }
        if audit.proof_holes > 0 || v.proof_holes > 0 {
            reasons.push(format!("holes={}/{}", audit.proof_holes, v.proof_holes));
        }
        if audit.unproved_modules > 0 || v.unproved_modules > 0 {
            reasons.push(format!("unproved_mods={}", audit.unproved_modules));
        }
        if audit.unproved_fns > 0 {
            reasons.push(format!("#[unproved]={}", audit.unproved_fns));
        }
        if audit.vacuous_preconditions > 0 {
            reasons.push(format!("vacuous_requires={}", audit.vacuous_preconditions));
        }
        if vac_n > 0 {
            reasons.push(format!("vacuous_ensures={vac_n}"));
        }
        if audit.unsafe_blocks > 0 || audit.extern_fns > 0 {
            reasons.push(format!(
                "unsafe={},extern={}",
                audit.unsafe_blocks, audit.extern_fns
            ));
        }
        if v.mutation_survived > 0 {
            reasons.push(format!("mutation_survived={}", v.mutation_survived));
        }

        if !reasons.is_empty() {
            hard_fails.push(format!(
                "{name}@{version} [{kind}]: {} | pub={pub_n} full={full_n} bounds={bounds_n} none={none_n} tests={}",
                reasons.join(", "),
                v.tests_passed
            ));
        }

        if let Some((tid, tier, status)) = world_map.get(&name) {
            if status == "full_spec" || status == "verified" {
                let eval = evaluate_tarball_against_contract(tid, tier, &tarball, v.tests_passed);
                let oracle = evaluate_target_oracle(
                    tid,
                    &tarball,
                    v.tests_passed,
                    v.mutation_survived,
                    audit.vacuous_preconditions,
                );
                if !eval.passed || !oracle.passed {
                    world_contract_fails.push(format!(
                        "{name}@{version} (target={tid}, tier={tier}, status={status}): layers={}/{} full={}/{} thms={}/{} tests={}/{} oracle={}({}/{}) fails={:?}",
                        eval.layers_satisfied,
                        eval.layers_total,
                        eval.full_spec_count,
                        eval.min_full_spec_fns,
                        eval.proved_theorems_count,
                        eval.min_proved_theorems,
                        eval.tests_passed,
                        eval.min_tests_passed,
                        oracle.suite,
                        oracle.cases_passed,
                        oracle.cases_total,
                        oracle.failures
                    ));
                }
            }
        }

        if kind == "lib" && pub_n > 0 {
            if full_n < pub_n {
                let sample: Vec<String> = weak_names.into_iter().take(4).collect();
                partial_spec_seeds.push(format!(
                    "{name}@{version}: full={full_n}/{pub_n} (bounds={bounds_n}, none={none_n}, vac={vac_n}, thms={thm_n}, tests={}) sample=[{}]",
                    v.tests_passed,
                    sample.join("; ")
                ));
            } else {
                passing_full_spec += 1;
                if v.mutation_tested == 0 {
                    unmutated_full_spec.push(format!("{name}@{version}"));
                }
            }
        }

        if kind == "lib" && v.tests_passed == 0 {
            zero_test_seeds.push(format!("{name}@{version} (pub={pub_n}, full={full_n})"));
        }
    }

    println!("=== AUDIT SUMMARY FOR OUR SEEDS ===");
    println!("Total OUR seeds audited: {total_ours}");
    println!("Full-spec libs (100% pub fns FullSpec): {passing_full_spec}");
    println!("Hard-gate failures (axioms/holes/unproved/vacuous/unsafe/extern/unproved_lib): {}", hard_fails.len());
    for f in &hard_fails {
        println!("  [HARD] {f}");
    }
    println!("\nCompleted world_targets failing new contracts/oracles: {}", world_contract_fails.len());
    for f in &world_contract_fails {
        println!("  [WORLD] {f}");
    }
    println!("\nOur libs with 0 sandbox tests: {}", zero_test_seeds.len());
    for f in &zero_test_seeds {
        println!("  [0-TEST] {f}");
    }
    println!("\nOur libs below 100% FullSpec: {}", partial_spec_seeds.len());
    for f in &partial_spec_seeds {
        println!("  [PARTIAL] {f}");
    }
    println!("\nFullSpec libs not yet mutation-tested on server: {}", unmutated_full_spec.len());

    Ok(())
}
