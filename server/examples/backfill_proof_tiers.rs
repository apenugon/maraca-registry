//! Backfill `proof_tier` and `proof_tier_label` onto `seed_versions.verification_json`
//! for all existing seeds in `data/maraca.db` using the canonical `compute_tarball_proof_tier`.
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use maraca_registry::models::Verification;
use maraca_registry::spec_strength::compute_tarball_proof_tier;
use rusqlite::{params, Connection};

fn main() -> anyhow::Result<()> {
    let data_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/home/akul/DevProjects/maraca-registry/data"));
    let db_path = data_dir.join("maraca.db");
    let conn = Connection::open(&db_path)?;
    conn.busy_timeout(std::time::Duration::from_secs(10))?;

    let mut stmt = conn.prepare(
        "SELECT sv.seed_name, sv.version, s.kind, sv.verification_json
         FROM seed_versions sv
         JOIN seeds s ON s.name = sv.seed_name
         ORDER BY sv.seed_name, sv.version",
    )?;
    let rows: Vec<(String, String, String, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(stmt);

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut updated = 0usize;
    let mut missing_blob = 0usize;

    let tx = conn.unchecked_transaction()?;
    for (name, version, kind, vjson) in &rows {
        let mut v: Verification = serde_json::from_str(vjson).unwrap_or_default();
        let blob_path = data_dir
            .join("blobs/seeds")
            .join(format!("{name}-{version}.tar.gz"));
        let (tier, label) = if let Ok(tarball) = fs::read(&blob_path) {
            compute_tarball_proof_tier(kind, &tarball, v.proved, v.mutation_survived, v.couplet_couplets, v.couplet_impossible)
        } else {
            missing_blob += 1;
            if !v.proved {
                ("unproved_bin".to_string(), "Compiled (Unproved)".to_string())
            } else if kind == "root" {
                ("proof_root".to_string(), "AnTT Proof Library".to_string())
            } else {
                ("memory_safe_io".to_string(), "Memory & Bounds Safe".to_string())
            }
        };
        *counts.entry(tier.clone()).or_default() += 1;
        if v.proof_tier != tier || v.proof_tier_label != label {
            v.proof_tier = tier;
            v.proof_tier_label = label;
            let new_json = serde_json::to_string(&v)?;
            tx.execute(
                "UPDATE seed_versions SET verification_json = ?1 WHERE seed_name = ?2 AND version = ?3",
                params![new_json, name, version],
            )?;
            updated += 1;
        }
    }
    tx.commit()?;

    println!(
        "Backfilled {updated}/{} seed_versions (missing blobs: {missing_blob})",
        rows.len()
    );
    for (tier, n) in counts {
        println!("  {tier:<22} : {n}");
    }
    Ok(())
}
