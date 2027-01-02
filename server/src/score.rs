//! Deterministic Verification-First Quality Score (0-100, plus 0-1000 tenths)
//! for Rattle Seeds.
//!
//! Every score is computed purely from machine-checked verification metadata,
//! independent static/contract audits (Couplet, rattle-guard), testing/mutation/
//! benchmark rigor, and ecosystem metadata — with full transparent breakdowns.
//! `score_tenths` refines the 0-100 `score` with deterministic sub-point
//! tie-breaking tenths so ranking order stays stable and total across seeds
//! whose integer scores collide.

use serde::{Deserialize, Serialize};

use crate::models::{ClosureVerification, Seed};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScoreDimension {
    pub score: u8,
    pub max: u8,
    pub level: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScoreDimensions {
    pub verification: ScoreDimension,
    pub audit: ScoreDimension,
    pub rigor: ScoreDimension,
    pub ecosystem: ScoreDimension,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SeedScore {
    pub seed: String,
    pub version: String,
    pub score: u8,
    /// Tenths-precision variant of `score` in 0..=1000 (e.g. 924 = 92.4/100).
    /// Strict invariant: `score_tenths / 10 == u16::from(score)` and
    /// `score_tenths % 10` acts as a deterministic tie-breaker sub-point.
    pub score_tenths: u16,
    pub max_score: u8,
    pub grade: String,
    pub proof_tier: String,
    pub dimensions: ScoreDimensions,
}

pub fn grade_for(score: u8) -> &'static str {
    match score {
        90..=100 => "A+",
        80..=89 => "A",
        65..=79 => "B",
        50..=64 => "C",
        _ => "D",
    }
}

fn level_for(score: u8, max: u8) -> &'static str {
    if max == 0 {
        return "none";
    }
    let pct = (score as u32 * 100) / (max as u32);
    match pct {
        90..=100 => "exemplary",
        70..=89 => "strong",
        45..=69 => "moderate",
        1..=44 => "basic",
        _ => "none",
    }
}

/// Deterministic sub-point tie-breaker tenths (0..=9) derived purely from the
/// verification/ecosystem facts already used by the 0-100 score, so two seeds
/// with identical integer scores can still be ranked precisely.
///
/// Invariant: `total * 10 + tenths` never crosses a 10 boundary, hence
/// `(total * 10 + tenths) / 10 == total` holds for every input, and the
/// perfect seed (total == 100) maps to exactly 1000.
///
/// * +0..=4  spec rigor: proof-file ratio, spec density, test count, and
///   zero-holes/axioms/unsafe soundness surface
/// * +0..=3  test suite depth: log2-scaled `tests_passed` (capped at 3)
/// * +0..=2  adoption depth: download count then reverse-dependency count
///   (capped at 2)
fn sub_point_tenths(
    total: u8,
    proof_files: u64,
    spec_files: u64,
    tests_passed: u64,
    axioms: u64,
    proof_holes: u64,
    unsafe_blocks: u64,
    downloads: u64,
    rev_dep_count: usize,
) -> u16 {
    if total >= 100 {
        // Perfect seed: 100 maps to exactly 1000 (no tenths headroom).
        return 0;
    }
    let mut tenths: u16 = 0;

    // +0..=4 spec-rigor facts (each fact contributes at most 1 tenth).
    if proof_files > 0 && spec_files > 0 && proof_files * 2 >= spec_files {
        tenths += 1;
    }
    if spec_files >= 1 {
        tenths += 1;
    }
    if tests_passed >= 8 {
        tenths += 1;
    }
    if axioms == 0 && proof_holes == 0 && unsafe_blocks == 0 {
        tenths += 1;
    }

    // +0..=3 test-suite depth (log2 of tests_passed, capped at 3 tenths).
    let mut log2_tests: u16 = 0;
    let mut remaining: u64 = tests_passed;
    while remaining >= 2 && log2_tests < 3 {
        remaining /= 2;
        log2_tests += 1;
    }
    tenths += log2_tests;

    // +0..=2 adoption depth (downloads >= 1 and reverse dependencies >= 1,
    // each contributing 1 tenth; total < 100 already guarded above so a
    // perfect 100-point seed always maps to exactly 1000).
    if downloads >= 1 {
        tenths += 1;
    }
    if rev_dep_count >= 1 {
        tenths += 1;
    }

    tenths.min(9)
}

/// Convert an integer 0-100 score into 0-1000 tenths plus deterministic
/// sub-point tie-breaking tenths, preserving `tenths / 10 == score`.
pub fn tenths_for(
    total: u8,
    proof_files: u64,
    spec_files: u64,
    tests_passed: u64,
    axioms: u64,
    proof_holes: u64,
    unsafe_blocks: u64,
    downloads: u64,
    rev_dep_count: usize,
) -> u16 {
    let tenths = sub_point_tenths(
        total,
        proof_files,
        spec_files,
        tests_passed,
        axioms,
        proof_holes,
        unsafe_blocks,
        downloads,
        rev_dep_count,
    );
    (u16::from(total) * 10).saturating_add(tenths).min(1000)
}

/// Compute the deterministic 0-100 Verification-First Quality Score for `seed`.
pub fn compute_seed_score(
    seed: &Seed,
    closure: &ClosureVerification,
    rev_dep_count: usize,
    has_benchmark: bool,
) -> SeedScore {
    let latest = seed.versions.last();
    let version = latest.map(|v| v.version.clone()).unwrap_or_default();
    let v = latest.map(|v| &v.verification);

    let proof_tier = v.map(|v| v.proof_tier.as_str()).unwrap_or("");
    let proved = v.map(|v| v.proved).unwrap_or(false);

    // 1. Verification (0-45): proof tier (0-35) + clean soundness surface (0-10)
    let tier_pts: u8 = match proof_tier {
        "full_spec" | "proof_root" => 35,
        "partial_spec" => 28,
        "verified_bin" => 26,
        "partial_functional" => 22,
        "total_safe" => 18,
        "memory_safe_io" => 14,
        "unproved_bin" => 6,
        _ if proved => 14,
        _ => 0,
    };
    let soundness_pts: u8 = if let Some(v) = v {
        if v.proved
            && v.axioms == 0
            && v.unproved_modules == 0
            && v.proof_holes == 0
            && v.unsafe_blocks == 0
            && v.extern_fns == 0
            && v.vacuous_preconditions == 0
        {
            10
        } else if v.proved && v.axioms == 0 && v.proof_holes == 0 {
            5
        } else {
            0
        }
    } else {
        0
    };
    let ver_score = tier_pts.saturating_add(soundness_pts).min(45);
    let ver_summary = if ver_score == 45 {
        format!("tier={} with zero axioms, proof holes, unsafe, or externs", proof_tier)
    } else if proved {
        format!("tier={} (soundness +{}/10)", proof_tier, soundness_pts)
    } else {
        format!("tier={} (unproved)", if proof_tier.is_empty() { "none" } else { proof_tier })
    };

    // 2. Audit (0-25): Couplet (0-10) + rattle-guard (0-10) + transitive closure (0-5)
    let couplet_checked = v.map(|v| v.couplet_checked_fns).unwrap_or(0);
    let couplet_pts: u8 = if let Some(v) = v {
        if !v.couplet_version.is_empty() && v.couplet_checked_fns > 0 {
            // ONE-LINER proves uniqueness. The verifier counts COUPLET and REVISED together.
            // Confirmed refutations (IMPOSSIBLE / COUPLET) always score below clean DRAFT
            // (solver-undecided with zero refutations), which scales monotonically with the
            // fraction of settled ONE-LINERs (4..=8/10) and never claims 10/10.
            // Runs that timed out or checked 0 functions earn 0 points ("not checked").
            if v.couplet_impossible > 0 {
                2
            } else if v.couplet_couplets > 0 {
                4
            } else if v.couplet_draft == 0 && v.couplet_one_liners == v.couplet_checked_fns {
                10
            } else {
                let ratio_bonus =
                    ((4 * v.couplet_one_liners) / v.couplet_checked_fns).min(4) as u8;
                4 + ratio_bonus
            }
        } else {
            0
        }
    } else {
        0
    };
    let guard_pts: u8 = if let Some(v) = v {
        if !v.rattle_guard_version.is_empty() {
            if v.rattle_guard_blocking == 0 {
                10
            } else {
                3
            }
        } else {
            0
        }
    } else {
        0
    };
    let closure_pts: u8 = if closure.verified_together && closure.transitive_axioms == 0 {
        5
    } else if closure.verified_together {
        3
    } else {
        0
    };
    let audit_score = couplet_pts
        .saturating_add(guard_pts)
        .saturating_add(closure_pts)
        .min(25);
    let couplet_summary = if couplet_checked == 0 {
        "couplet not checked (0/10)".to_string()
    } else {
        format!("couplet {}/10", couplet_pts)
    };
    let audit_summary = format!(
        "{}, rattle-guard {}/10, closure {}/5",
        couplet_summary, guard_pts, closure_pts
    );

    // 3. Rigor (0-15): tests (0-5) + mutation/oracle (0-5) + benchmark (0-5)
    let tests_pts: u8 = match v.map(|v| v.tests_passed).unwrap_or(0) {
        5.. => 5,
        1..=4 => 3,
        0 => 0,
    };
    let mut_pts: u8 = if let Some(v) = v {
        if v.mutation_tested > 0 && v.mutation_survived == 0 {
            5
        } else if v.oracle_cases_total > 0 && v.oracle_cases_passed == v.oracle_cases_total {
            4
        } else if v.mutation_tested > 0 && v.mutation_killed > 0 {
            3
        } else {
            0
        }
    } else {
        0
    };
    let bench_pts: u8 = if has_benchmark { 5 } else { 0 };
    let rigor_score = tests_pts
        .saturating_add(mut_pts)
        .saturating_add(bench_pts)
        .min(15);
    let rigor_summary = format!(
        "tests {}/5, mutation/oracle {}/5, benchmark {}/5",
        tests_pts, mut_pts, bench_pts
    );

    // 4. Ecosystem (0-15): license (0-4) + desc/repo (0-4) + docs/specs (0-3) + adoption (0-4)
    let lic_pts: u8 = if !seed.license.trim().is_empty() { 4 } else { 0 };
    let meta_pts: u8 = (if !seed.description.trim().is_empty() { 2 } else { 0 })
        + (if !seed.repository.trim().is_empty() { 2 } else { 0 });
    let doc_pts: u8 = if !seed.readme.trim().is_empty()
        || v.map(|v| v.spec_files > 0).unwrap_or(false)
    {
        3
    } else {
        0
    };
    let adopt_pts: u8 = if seed.downloads >= 5 || rev_dep_count >= 2 {
        4
    } else if seed.downloads >= 1 || rev_dep_count >= 1 {
        2
    } else {
        0
    };
    let eco_score = lic_pts
        .saturating_add(meta_pts)
        .saturating_add(doc_pts)
        .saturating_add(adopt_pts)
        .min(15);
    let eco_summary = format!(
        "license {}/4, metadata {}/4, docs {}/3, adoption {}/4",
        lic_pts, meta_pts, doc_pts, adopt_pts
    );

    let total = ver_score
        .saturating_add(audit_score)
        .saturating_add(rigor_score)
        .saturating_add(eco_score)
        .min(100);

    // Tenths-precision score: same integer score, deterministic sub-point tenths.
    let (proof_files, spec_files, tests_passed, axioms, proof_holes, unsafe_blocks) =
        v.map(
            |v| {
                (
                    v.proof_files,
                    v.spec_files,
                    v.tests_passed,
                    v.axioms,
                    v.proof_holes,
                    v.unsafe_blocks,
                )
            },
        )
        .unwrap_or((0, 0, 0, 0, 0, 0));
    let score_tenths = tenths_for(
        total,
        proof_files,
        spec_files,
        tests_passed,
        axioms,
        proof_holes,
        unsafe_blocks,
        seed.downloads,
        rev_dep_count,
    );

    SeedScore {
        seed: seed.name.clone(),
        version,
        score: total,
        score_tenths,
        max_score: 100,
        grade: grade_for(total).to_string(),
        proof_tier: proof_tier.to_string(),
        dimensions: ScoreDimensions {
            verification: ScoreDimension {
                score: ver_score,
                max: 45,
                level: level_for(ver_score, 45).to_string(),
                summary: ver_summary,
            },
            audit: ScoreDimension {
                score: audit_score,
                max: 25,
                level: level_for(audit_score, 25).to_string(),
                summary: audit_summary,
            },
            rigor: ScoreDimension {
                score: rigor_score,
                max: 15,
                level: level_for(rigor_score, 15).to_string(),
                summary: rigor_summary,
            },
            ecosystem: ScoreDimension {
                score: eco_score,
                max: 15,
                level: level_for(eco_score, 15).to_string(),
                summary: eco_summary,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SeedVersion, Verification};

    fn sample_seed(tier: &str, proved: bool) -> Seed {
        Seed {
            name: "sha256".into(),
            kind: "lib".into(),
            description: "Formally verified SHA-256".into(),
            license: "MIT".into(),
            repository: "https://github.com/example/sha256".into(),
            keywords: vec!["crypto".into()],
            downloads: 42,
            readme: "# sha256".into(),
            reverse_dependencies: vec![],
            versions: vec![SeedVersion {
                version: "0.1.0".into(),
                edition: "2026".into(),
                tarball_sha256: "abc".into(),
                size_bytes: 1234,
                downloads: 42,
                published_at: "2026-12-26T00:00:00Z".into(),
                dependencies: vec![],
                verification: Verification {
                    proved,
                    proof_tier: tier.into(),
                    tests_passed: 8,
                    spec_files: 1,
                    proof_files: 1,
                    couplet_version: "0.7.0".into(),
                    couplet_checked_fns: 2,
                    couplet_one_liners: 2,
                    rattle_guard_version: "0.11.0".into(),
                    mutation_tested: 12,
                    mutation_killed: 12,
                    mutation_survived: 0,
                    compiler_sha256: "deadbeef".into(),
                    ..Verification::default()
                },
            }],
            updated_at: "2026-12-26T00:00:00Z".into(),
            owner: "apenugon".into(),
        }
    }

    #[test]
    fn perfect_full_spec_scores_100() {
        let s = sample_seed("full_spec", true);
        let closure = ClosureVerification::compute(&s, std::slice::from_ref(&s));
        let sc = compute_seed_score(&s, &closure, 3, true);
        assert_eq!(sc.score, 100);
        assert_eq!(sc.grade, "A+");
        assert_eq!(sc.dimensions.verification.score, 45);
        assert_eq!(sc.dimensions.audit.score, 25);
        assert_eq!(sc.dimensions.rigor.score, 15);
        assert_eq!(sc.dimensions.ecosystem.score, 15);
    }

    fn audit_score_with_couplet(tight: u64, loose: u64) -> u8 {
        let mut s = sample_seed("partial_spec", true);
        let v = &mut s.versions[0].verification;
        v.couplet_checked_fns = tight + loose;
        v.couplet_one_liners = tight;
        v.couplet_couplets = loose;
        let closure = ClosureVerification::compute(&s, std::slice::from_ref(&s));
        compute_seed_score(&s, &closure, 3, true)
            .dimensions
            .audit
            .score
    }

    #[test]
    fn couplet_audit_gives_full_credit_for_tight_contracts() {
        assert_eq!(audit_score_with_couplet(2, 0), 25);
    }

    #[test]
    fn couplet_audit_deducts_for_any_loose_contract() {
        assert_eq!(audit_score_with_couplet(0, 2), 19);
        assert_eq!(audit_score_with_couplet(1, 1), 19);
    }

    #[test]
    fn couplet_audit_gives_zero_when_nothing_checked() {
        let mut s = sample_seed("full_spec", true);
        let v = &mut s.versions[0].verification;
        v.couplet_version = "0.8.0".into();
        v.couplet_checked_fns = 0;
        v.couplet_one_liners = 0;
        v.couplet_couplets = 0;
        v.couplet_impossible = 0;
        v.couplet_draft = 0;
        let closure = ClosureVerification::compute(&s, std::slice::from_ref(&s));
        let sc = compute_seed_score(&s, &closure, 3, true);
        assert_eq!(sc.dimensions.audit.score, 15);
        assert!(sc.dimensions.audit.summary.contains("couplet not checked"));
    }

    #[test]
    fn couplet_audit_gives_partial_credit_for_draft_not_settled() {
        let mut s = sample_seed("partial_spec", true);
        let v = &mut s.versions[0].verification;
        v.couplet_checked_fns = 5;
        v.couplet_one_liners = 4;
        v.couplet_couplets = 0;
        v.couplet_impossible = 0;
        v.couplet_draft = 1;
        let closure = ClosureVerification::compute(&s, std::slice::from_ref(&s));
        let sc = compute_seed_score(&s, &closure, 3, true);
        // 4/5 ONE-LINER + 1 clean DRAFT => 4 + (4*4)/5 = 7/10 couplet + 10 guard + 5 closure = 22
        assert_eq!(sc.dimensions.audit.score, 22);
        // Strictly below 100% ONE-LINER (25) and strictly above confirmed loose COUPLET (19)
        assert!(sc.dimensions.audit.score < audit_score_with_couplet(5, 0));
        assert!(sc.dimensions.audit.score > audit_score_with_couplet(4, 1));
    }

    #[test]
    fn unproved_seed_scores_low() {
        let mut s = sample_seed("unproved_bin", false);
        s.versions[0].verification.couplet_version.clear();
        s.versions[0].verification.rattle_guard_version.clear();
        s.versions[0].verification.mutation_tested = 0;
        s.versions[0].verification.tests_passed = 0;
        s.downloads = 0;
        s.readme.clear();
        let closure = ClosureVerification::compute(&s, std::slice::from_ref(&s));
        let sc = compute_seed_score(&s, &closure, 0, false);
        assert!(sc.score < 20, "expected low score, got {}", sc.score);
        assert_eq!(sc.grade, "D");
    }

    #[test]
    fn perfect_full_spec_maps_to_exactly_1000_tenths() {
        let s = sample_seed("full_spec", true);
        let closure = ClosureVerification::compute(&s, std::slice::from_ref(&s));
        let sc = compute_seed_score(&s, &closure, 3, true);
        assert_eq!(sc.score, 100);
        assert_eq!(sc.score_tenths, 1000);
        assert_eq!(sc.score_tenths / 10, u16::from(sc.score));
    }

    #[test]
    fn score_tenths_within_bounds_and_consistent_with_score() {
        // Sweep a wide range of verification/ecosystem fact combinations and
        // assert the strict invariant `score_tenths / 10 == score` plus the
        // 0..=1000 bound for every computed seed score.
        for tier in [
            "full_spec",
            "proof_root",
            "partial_spec",
            "verified_bin",
            "partial_functional",
            "total_safe",
            "memory_safe_io",
            "unproved_bin",
            "",
        ] {
            for proved in [true, false] {
                for tests in [0u64, 1, 4, 8, 19] {
                    for downloads in [0u64, 3, 42] {
                        for rev_deps in [0usize, 1, 3] {
                            let mut s = sample_seed(tier, proved);
                            s.versions[0].verification.tests_passed = tests;
                            s.downloads = downloads;
                            let closure = ClosureVerification::compute(&s, std::slice::from_ref(&s));
                            let sc = compute_seed_score(&s, &closure, rev_deps, false);
                            assert!(
                                sc.score_tenths <= 1000,
                                "score_tenths {} out of bounds (score {})",
                                sc.score_tenths,
                                sc.score
                            );
                            assert_eq!(
                                sc.score_tenths / 10,
                                u16::from(sc.score),
                                "tenths/score mismatch: tier={tier} proved={proved} tests={tests} dl={downloads} rev={rev_deps} score={} tenths={}",
                                sc.score,
                                sc.score_tenths
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn sub_point_tenths_break_ties_by_verification_depth() {
        // Two seeds with the same integer score: the one with deeper test
        // suites and cleaner soundness surface must rank higher on tenths.
        let weak = tenths_for(50, 0, 0, 1, 1, 1, 1, 0, 0);
        let strong = tenths_for(50, 2, 2, 16, 0, 0, 0, 5, 1);
        assert_eq!(weak / 10, 50);
        assert_eq!(strong / 10, 50);
        assert!(
            strong > weak,
            "expected stronger seed tenths ({strong}) > weaker ({weak})"
        );
        assert!(strong % 10 <= 9);
    }

    #[test]
    fn tenths_for_never_crosses_integer_boundary() {
        // Exhaustive-ish check of the helper: for every integer score 0..=100
        // and every fact combination, `tenths_for / 10 == total` and the
        // result stays within 0..=1000.
        for total in 0u8..=100 {
            for proof_files in [0u64, 1, 5] {
                for spec_files in [0u64, 1, 3] {
                    for tests in [0u64, 7, 64] {
                        for axioms in [0u64, 2] {
                            for holes in [0u64, 1] {
                                for unsafe_blocks in [0u64, 1] {
                                    for downloads in [0u64, 7, 100] {
                                        for rev in [0usize, 2, 9] {
                                            let t = tenths_for(
                                                total,
                                                proof_files,
                                                spec_files,
                                                tests,
                                                axioms,
                                                holes,
                                                unsafe_blocks,
                                                downloads,
                                                rev,
                                            );
                                            assert!(t <= 1000, "out of bounds: {t}");
                                            assert_eq!(t / 10, u16::from(total));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // Perfect seed maps to exactly 1000.
        assert_eq!(tenths_for(100, 9, 9, 1000, 0, 0, 0, 1_000_000, 999), 1000);
    }
}
