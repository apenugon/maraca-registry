//! Backfill Couplet (`notrabbits/rattle-couplet`) formal contract-uniqueness
//! verification across existing `full_spec` seeds on `maraca.dev`.
//!
//! Runs `maraca_registry::couplet::run_server_couplet` on each latest `full_spec`
//! version that has not yet been Couplet-checked, updates `verification_json`
//! (and downgrades `proof_tier` if Couplet catches any `COUPLET` loose or
//! `WRITER'S BLOCK` impossible contract), and logs any findings to fix.

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use maraca_registry::couplet::run_server_couplet;
use maraca_registry::spec_strength::compute_tarball_proof_tier;
use maraca_registry::storage::Storage;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let data_dir = PathBuf::from("/home/akul/DevProjects/maraca-registry/data");
    let rattle_dir = PathBuf::from("/home/akul/.maraca/toolchains/rattle-0.1.0-x86_64-linux");
    let storage = Storage::new(data_dir);
    storage.load().await?;
    let all_seeds = storage.list_all_seeds()?;

    let args: Vec<String> = std::env::args().collect();
    let target_ver = args
        .iter()
        .position(|a| a == "--upgrade-to")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let only_seeds: Vec<String> = args
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            if a == "--seed" {
                args.get(i + 1).cloned()
            } else {
                None
            }
        })
        .collect();
    let limit: usize = args
        .iter()
        .position(|a| a == "--limit")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(usize::MAX);

    let targets: Vec<_> = all_seeds
        .iter()
        .filter(|s| {
            if !only_seeds.is_empty() {
                only_seeds.iter().any(|want| want == &s.name)
            } else {
                s.kind == "lib" && s.owner == "maraca-official"
            }
        })
        .filter_map(|s| {
            let v = s.versions.last()?;
            if !only_seeds.is_empty() {
                return Some((s.clone(), v.clone()));
            }
            let needs_run = match &target_ver {
                Some(want) => v.verification.couplet_version != *want,
                None => v.verification.couplet_version.is_empty(),
            };
            if v.verification.proof_tier == "full_spec" && needs_run {
                Some((s.clone(), v.clone()))
            } else {
                None
            }
        })
        .take(limit)
        .collect();

    println!(
        "Couplet backfill: {} full_spec @maraca-official seeds to check...",
        targets.len()
    );

    let tmp_root = PathBuf::from("/tmp/maraca-couplet-backfill");
    let _ = fs::remove_dir_all(&tmp_root);
    fs::create_dir_all(&tmp_root)?;

    let mut checked = 0usize;
    let mut total_one_liners = 0u64;
    let mut loose_seeds: Vec<(String, u64, String)> = Vec::new();
    let mut impossible_seeds: Vec<(String, u64, String)> = Vec::new();

    for (idx, (seed, ver)) in targets.iter().enumerate() {
        let blob_path = storage.seed_blob_path(&seed.name, &ver.version);
        let Ok(tarball) = storage.read_blob(&blob_path).await else {
            eprintln!("[{}/{}] {}: missing tarball", idx + 1, targets.len(), seed.name);
            continue;
        };

        let ws = tmp_root.join(&seed.name);
        let _ = fs::remove_dir_all(&ws);
        fs::create_dir_all(&ws)?;
        {
            let gz = flate2::read::GzDecoder::new(std::io::Cursor::new(&tarball));
            let mut archive = tar::Archive::new(gz);
            if archive.unpack(&ws).is_err() {
                let _ = fs::remove_dir_all(&ws);
                continue;
            }
        }

        // Stage transitive registry deps (BFS) and record their sub-dependencies.
        let mut all_deps: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut dep_crate_names: BTreeMap<String, String> = BTreeMap::new();
        let mut dep_sub_deps: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut direct_dep_names: Vec<String> = Vec::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        for d in &ver.dependencies {
            if !d.optional {
                direct_dep_names.push(d.name.clone());
                queue.push_back(d.name.clone());
            }
        }
        while let Some(dep_name) = queue.pop_front() {
            if all_deps.contains_key(&dep_name) {
                continue;
            }
            if let Some(ds) = all_seeds.iter().find(|x| x.name == dep_name) {
                if let Some(dv) = ds.versions.last() {
                    let db = storage.seed_blob_path(&ds.name, &dv.version);
                    if let Ok(dbytes) = storage.read_blob(&db).await {
                        let ddir = tmp_root.join(format!("_dep_{}_{}", seed.name, ds.name));
                        let _ = fs::remove_dir_all(&ddir);
                        let _ = fs::create_dir_all(&ddir);
                        let gz = flate2::read::GzDecoder::new(std::io::Cursor::new(&dbytes));
                        let mut ar = tar::Archive::new(gz);
                        if ar.unpack(&ddir).is_ok() {
                            let subs: Vec<String> = dv
                                .dependencies
                                .iter()
                                .filter(|sd| !sd.optional)
                                .map(|sd| sd.name.clone())
                                .collect();
                            for sd in &subs {
                                if !all_deps.contains_key(sd) {
                                    queue.push_back(sd.clone());
                                }
                            }
                            let dep_opts = maraca_registry::verifier::read_seed_build_opts(&ddir);
                            let dep_crate = dep_opts
                                .crate_name
                                .clone()
                                .unwrap_or_else(|| ds.name.clone());
                            dep_sub_deps.insert(ds.name.clone(), subs);
                            dep_crate_names.insert(ds.name.clone(), dep_crate);
                            all_deps.insert(ds.name.clone(), ddir);
                        }
                    }
                }
            }
        }

        let root_opts = maraca_registry::verifier::read_seed_build_opts(&ws);
        let effective_crate_name = root_opts
            .crate_name
            .as_deref()
            .unwrap_or(&seed.name);

        let rep = run_server_couplet(
            &rattle_dir,
            &ws,
            effective_crate_name,
            &seed.kind,
            &direct_dep_names,
            &all_deps,
            &dep_crate_names,
            &dep_sub_deps,
            root_opts.const_eval,
            root_opts.no_std,
            Duration::from_secs(480),
        )
        .await;

        let _ = fs::remove_dir_all(&ws);
        for ddir in all_deps.values() {
            let _ = fs::remove_dir_all(ddir);
        }

        if !rep.ran {
            eprintln!("[{}/{}] {}: couplet did not run ({})", idx + 1, targets.len(), seed.name, rep.note);
            continue;
        }

        let mut updated = ver.verification.clone();
        updated.couplet_version = rep.version.clone();
        updated.couplet_checked_fns = rep.checked_fns;
        updated.couplet_one_liners = rep.one_liners;
        updated.couplet_couplets = rep.couplets + rep.revised;
        updated.couplet_impossible = rep.impossible;
        // `draft_undecided` already counts every non-unsupported DRAFT (including `no_input` and `no_answer`).
        updated.couplet_draft = rep.draft_undecided;
        updated.couplet_findings_json = rep.findings_json();

        let (tier, label) = compute_tarball_proof_tier(
            &seed.kind,
            &tarball,
            updated.proved,
            updated.mutation_survived,
            updated.couplet_couplets,
            updated.couplet_impossible,
            updated.couplet_draft,
        );
        updated.proof_tier = tier;
        updated.proof_tier_label = label;

        storage.update_version_verification(&seed.name, &ver.version, &updated)?;
        checked += 1;
        total_one_liners += rep.one_liners;

        if updated.couplet_couplets > 0 {
            let detail: Vec<String> = rep
                .findings
                .iter()
                .filter(|f| f.verdict == "loose" || f.verdict == "changed")
                .map(|f| format!("{}: {}", f.function, f.counterexample))
                .collect();
            loose_seeds.push((seed.name.clone(), updated.couplet_couplets, detail.join("; ")));
            println!(
                "[{}/{}] ⚠ {}@{}: {} ONE-LINER, {} COUPLET (LOOSE!) — {}",
                idx + 1,
                targets.len(),
                seed.name,
                ver.version,
                rep.one_liners,
                updated.couplet_couplets,
                detail.join("; ")
            );
        } else if updated.couplet_impossible > 0 {
            let detail: Vec<String> = rep
                .findings
                .iter()
                .filter(|f| f.verdict == "impossible")
                .map(|f| format!("{}: {}", f.function, f.why))
                .collect();
            impossible_seeds.push((seed.name.clone(), updated.couplet_impossible, detail.join("; ")));
            println!(
                "[{}/{}] ✘ {}@{}: {} WRITER'S BLOCK — {}",
                idx + 1,
                targets.len(),
                seed.name,
                ver.version,
                updated.couplet_impossible,
                detail.join("; ")
            );
        } else if updated.couplet_draft > 0 {
            println!(
                "[{}/{}] ~ {}@{}: {}/{} ONE-LINER, {} DRAFT (not settled)",
                idx + 1,
                targets.len(),
                seed.name,
                ver.version,
                rep.one_liners,
                rep.checked_fns,
                updated.couplet_draft
            );
        } else {
            println!(
                "[{}/{}] ✓ {}@{}: {}/{} ONE-LINER (0 loose, 0 impossible)",
                idx + 1,
                targets.len(),
                seed.name,
                ver.version,
                rep.one_liners,
                rep.checked_fns
            );
        }
    }

    println!("\n=== COUPLET BACKFILL SUMMARY ===");
    println!("Checked seeds:       {checked}");
    println!("Total ONE-LINERs:    {total_one_liners}");
    println!("Loose (COUPLET):     {}", loose_seeds.len());
    for (n, c, d) in &loose_seeds {
        println!("  ⚠ {n} ({c}): {d}");
    }
    println!("Impossible (WB):     {}", impossible_seeds.len());
    for (n, c, d) in &impossible_seeds {
        println!("  ✘ {n} ({c}): {d}");
    }
    Ok(())
}
