//! Wire-format models shared between the API and `db.json`.
use serde::{Deserialize, Serialize};

fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub name: String,
    pub version_req: String,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Verification {
    pub proved: bool,
    #[serde(default)]
    pub axioms: u64,
    #[serde(default)]
    pub unproved_modules: u64,
    #[serde(default)]
    pub proof_holes: u64,
    #[serde(default)]
    pub spec_files: u64,
    #[serde(default)]
    pub proof_files: u64,
    #[serde(default)]
    pub tests_passed: u64,
    #[serde(default)]
    pub rattle_version: String,
    #[serde(default)]
    pub compiler_sha256: String,
    #[serde(default)]
    pub verified_at: String,
    // --- Anti-gaming verification provenance (v2) ---
    #[serde(default)]
    pub unsafe_blocks: u64,
    #[serde(default)]
    pub extern_fns: u64,
    #[serde(default)]
    pub unconfined_fns: u64,
    #[serde(default)]
    pub unproved_fns: u64,
    #[serde(default)]
    pub vacuous_preconditions: u64,
    #[serde(default)]
    pub core_kernel_verified: bool,
    #[serde(default)]
    pub antt_core_sha256: String,
    #[serde(default)]
    pub mutation_tested: u64,
    #[serde(default)]
    pub mutation_killed: u64,
    #[serde(default)]
    pub mutation_survived: u64,
    // --- Couplet formal contract-uniqueness verification (notrabbits/rattle-couplet, Apache-2.0) ---
    #[serde(default)]
    pub couplet_version: String,
    #[serde(default)]
    pub couplet_checked_fns: u64,
    #[serde(default)]
    pub couplet_one_liners: u64,
    #[serde(default)]
    pub couplet_couplets: u64,
    #[serde(default)]
    pub couplet_impossible: u64,
    #[serde(default)]
    pub couplet_draft: u64,
    #[serde(default)]
    pub couplet_findings_json: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rattle_guard_version: String,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub rattle_guard_blocking: u64,
    #[serde(default)]
    pub oracle_suite: String,
    #[serde(default)]
    pub oracle_cases_passed: u64,
    #[serde(default)]
    pub oracle_cases_total: u64,
    #[serde(default)]
    pub proof_tier: String,
    #[serde(default)]
    pub proof_tier_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedVersion {
    pub version: String,
    #[serde(default)]
    pub edition: String,
    pub tarball_sha256: String,
    pub size_bytes: u64,
    #[serde(default)]
    pub downloads: u64,
    pub published_at: String,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub verification: Verification,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Seed {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub readme: String,
    #[serde(default)]
    pub reverse_dependencies: Vec<String>,
    #[serde(default)]
    pub versions: Vec<SeedVersion>,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub owner: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolchainRelease {
    pub version: String,
    pub target: String,
    pub rattle_sha256: String,
    #[serde(default)]
    pub antt_sha256: String,
    pub archive_sha256: String,
    pub size_bytes: u64,
    #[serde(default)]
    pub downloads: u64,
    pub published_at: String,
    pub download_url: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub external_url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Database {
    #[serde(default)]
    pub seeds: Vec<Seed>,
    #[serde(default)]
    pub toolchains: Vec<ToolchainRelease>,
    #[serde(default)]
    pub total_downloads: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClosureVerification {
    pub verified_together: bool,
    pub same_compiler: bool,
    pub compiler_sha256: String,
    pub checked_packages: Vec<String>,
    pub transitive_axioms: u64,
    pub total_proof_holes: u64,
    pub missing_dependencies: Vec<String>,
}

impl ClosureVerification {
    /// Compute transitive dependency-closure verification for `seed` across `all_seeds`.
    /// `verified_together` holds iff `seed` and every transitive dependency exist,
    /// are machine-checked (`proved == true`, `unproved_modules == 0`, `proof_holes == 0`),
    /// and were all checked with the exact same non-empty `compiler_sha256`.
    pub fn compute(seed: &Seed, all_seeds: &[Seed]) -> Self {
        let index: std::collections::HashMap<&str, &Seed> =
            all_seeds.iter().map(|s| (s.name.as_str(), s)).collect();
        Self::compute_indexed(seed, &index)
    }

    /// O(|closure|) indexed variant using a prebuilt `HashMap<&str, &Seed>`.
    pub fn compute_indexed(
        seed: &Seed,
        seed_index: &std::collections::HashMap<&str, &Seed>,
    ) -> Self {
        use std::collections::{BTreeSet, VecDeque};

        let mut visited: BTreeSet<String> = BTreeSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        let mut missing: BTreeSet<String> = BTreeSet::new();

        let root_sha = seed
            .versions
            .last()
            .map(|v| v.verification.compiler_sha256.clone())
            .unwrap_or_default();

        visited.insert(seed.name.clone());
        queue.push_back(seed.name.clone());

        let mut all_proved = true;
        let mut same_compiler = !root_sha.is_empty();
        let mut transitive_axioms: u64 = 0;
        let mut total_proof_holes: u64 = 0;

        while let Some(cur_name) = queue.pop_front() {
            let Some(cur_seed) = seed_index.get(cur_name.as_str()).copied() else {
                missing.insert(cur_name);
                all_proved = false;
                continue;
            };
            let Some(latest) = cur_seed.versions.last() else {
                missing.insert(cur_name);
                all_proved = false;
                continue;
            };
            let v = &latest.verification;
            if !v.proved || v.unproved_modules > 0 || v.proof_holes > 0 {
                all_proved = false;
            }
            if v.compiler_sha256.is_empty() || v.compiler_sha256 != root_sha {
                same_compiler = false;
            }
            transitive_axioms += v.axioms;
            total_proof_holes += v.proof_holes;

            for dep in &latest.dependencies {
                if !dep.optional && visited.insert(dep.name.clone()) {
                    queue.push_back(dep.name.clone());
                }
            }
        }

        let checked_packages: Vec<String> = visited
            .into_iter()
            .filter(|n| !missing.contains(n))
            .collect();
        let missing_dependencies: Vec<String> = missing.into_iter().collect();
        let verified_together =
            all_proved && same_compiler && missing_dependencies.is_empty() && !checked_packages.is_empty();

        Self {
            verified_together,
            same_compiler,
            compiler_sha256: root_sha,
            checked_packages,
            transitive_axioms,
            total_proof_holes,
            missing_dependencies,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SeedSummary {
    pub name: String,
    pub latest_version: String,
    pub kind: String,
    pub description: String,
    pub license: String,
    pub repository: String,
    pub keywords: Vec<String>,
    pub downloads: u64,
    pub proved: bool,
    pub axioms: u64,
    pub proof_holes: u64,
    pub tests_passed: u64,
    pub updated_at: String,
    pub verified_together: bool,
    pub closure_size: usize,
    pub transitive_axioms: u64,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub proof_tier: String,
    #[serde(default)]
    pub proof_tier_label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_speedup_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_baseline_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_ns_per_op: Option<f64>,
    #[serde(default)]
    pub score: u8,
    #[serde(default)]
    pub score_tenths: u16,
    #[serde(default)]
    pub grade: String,
}

impl SeedSummary {
    pub fn from_seed(seed: &Seed, all_seeds: &[Seed]) -> Self {
        let index: std::collections::HashMap<&str, &Seed> =
            all_seeds.iter().map(|s| (s.name.as_str(), s)).collect();
        Self::from_seed_indexed(seed, &index)
    }

    pub fn from_seed_indexed(
        seed: &Seed,
        seed_index: &std::collections::HashMap<&str, &Seed>,
    ) -> Self {
        let latest = seed.versions.last();
        let v = latest.map(|v| &v.verification);
        let closure = ClosureVerification::compute_indexed(seed, seed_index);
        let score_report = crate::score::compute_seed_score(seed, &closure, 0, false);
        Self {
            name: seed.name.clone(),
            latest_version: latest.map(|v| v.version.clone()).unwrap_or_default(),
            kind: seed.kind.clone(),
            description: seed.description.clone(),
            license: seed.license.clone(),
            repository: seed.repository.clone(),
            keywords: seed.keywords.clone(),
            downloads: seed.downloads,
            proved: v.map(|v| v.proved).unwrap_or(false),
            axioms: v.map(|v| v.axioms).unwrap_or(0),
            proof_holes: v.map(|v| v.proof_holes).unwrap_or(0),
            tests_passed: v.map(|v| v.tests_passed).unwrap_or(0),
            updated_at: seed.updated_at.clone(),
            verified_together: closure.verified_together,
            closure_size: closure.checked_packages.len(),
            transitive_axioms: closure.transitive_axioms,
            owner: seed.owner.clone(),
            proof_tier: v.map(|v| v.proof_tier.clone()).unwrap_or_default(),
            proof_tier_label: v.map(|v| v.proof_tier_label.clone()).unwrap_or_default(),
            best_speedup_x: None,
            best_baseline_name: None,
            best_ns_per_op: None,
            score: score_report.score,
            score_tenths: score_report.score_tenths,
            grade: score_report.grade,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SeedDetail {
    pub name: String,
    pub kind: String,
    pub description: String,
    pub license: String,
    pub repository: String,
    pub keywords: Vec<String>,
    pub downloads: u64,
    pub latest_version: String,
    pub readme: String,
    pub reverse_dependencies: Vec<String>,
    pub versions: Vec<SeedVersion>,
    pub updated_at: String,
    pub closure: ClosureVerification,
    #[serde(default)]
    pub owner: String,
    pub score: crate::score::SeedScore,
}

impl SeedDetail {
    pub fn from_seed(seed: &Seed, all_seeds: &[Seed]) -> Self {
        Self::from_seed_with_benchmark(seed, all_seeds, false)
    }

    pub fn from_seed_with_benchmark(seed: &Seed, all_seeds: &[Seed], has_benchmark: bool) -> Self {
        let latest_version = seed
            .versions
            .last()
            .map(|v| v.version.clone())
            .unwrap_or_default();
        let mut rev: Vec<String> = all_seeds
            .iter()
            .filter(|other| {
                other.name != seed.name
                    && other
                        .versions
                        .last()
                        .map(|v| v.dependencies.iter().any(|d| d.name == seed.name))
                        .unwrap_or(false)
            })
            .map(|other| other.name.clone())
            .collect();
        rev.sort();
        rev.dedup();
        let closure = ClosureVerification::compute(seed, all_seeds);
        let score = crate::score::compute_seed_score(seed, &closure, rev.len(), has_benchmark);
        Self {
            name: seed.name.clone(),
            kind: seed.kind.clone(),
            description: seed.description.clone(),
            license: seed.license.clone(),
            repository: seed.repository.clone(),
            keywords: seed.keywords.clone(),
            downloads: seed.downloads,
            latest_version,
            readme: seed.readme.clone(),
            reverse_dependencies: rev,
            versions: seed.versions.clone(),
            updated_at: seed.updated_at.clone(),
            closure,
            owner: seed.owner.clone(),
            score,
        }
    }
}

// ---------- Users, Sessions & API Tokens ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub is_admin: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub is_admin: bool,
    pub created_at: String,
    pub seeds: Vec<String>,
    pub active_tokens: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiTokenInfo {
    pub id: i64,
    pub name: String,
    pub token_prefix: String,
    pub scope: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub revoked_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedApiToken {
    pub id: i64,
    pub name: String,
    pub token: String,
    pub token_prefix: String,
    pub scope: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub enum AuthIdentity {
    /// Authenticated with the server's static `--auth-token` (full admin).
    StaticAdmin,
    /// Authenticated with a registered user's API token or web session.
    User {
        user_id: i64,
        username: String,
        is_admin: bool,
    },
    /// Authenticated via a short-lived GitHub Actions OIDC publish token.
    Oidc {
        repository: String,
        allowed_seeds: Vec<String>,
    },
}

impl AuthIdentity {
    pub fn is_admin(&self) -> bool {
        match self {
            AuthIdentity::StaticAdmin => true,
            AuthIdentity::User { is_admin, .. } => *is_admin,
            AuthIdentity::Oidc { .. } => false,
        }
    }

    pub fn user_id(&self) -> Option<i64> {
        match self {
            AuthIdentity::StaticAdmin => None,
            AuthIdentity::User { user_id, .. } => Some(*user_id),
            AuthIdentity::Oidc { .. } => None,
        }
    }

    pub fn username(&self) -> &str {
        match self {
            AuthIdentity::StaticAdmin => "admin",
            AuthIdentity::User { username, .. } => username.as_str(),
            AuthIdentity::Oidc { repository, .. } => repository.as_str(),
        }
    }

    pub fn is_oidc_allowed_for(&self, seed_name: &str) -> Option<bool> {
        match self {
            AuthIdentity::Oidc { allowed_seeds, .. } => {
                Some(allowed_seeds.iter().any(|s| s == seed_name))
            }
            _ => None,
        }
    }
}

/// A single measured function/operation entry in a benchmark submission.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkEntry {
    pub function: String,
    #[serde(default)]
    pub label: String,
    pub ns_per_op: f64,
    #[serde(default)]
    pub throughput_mb_s: Option<f64>,
    #[serde(default)]
    pub baseline_name: String,
    #[serde(default)]
    pub baseline_ns_per_op: Option<f64>,
    #[serde(default)]
    pub speedup_x: Option<f64>,
}

/// A hardware-tagged benchmark run submitted for a published seed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkRun {
    pub id: i64,
    pub seed_name: String,
    pub seed_version: String,
    pub submitted_by: String,
    pub hardware_cpu: String,
    pub hardware_arch: String,
    pub hardware_cores: u32,
    pub hardware_os: String,
    #[serde(default)]
    pub compiler_sha256: String,
    #[serde(default)]
    pub notes: String,
    pub entries: Vec<BenchmarkEntry>,
    pub created_at: String,
}

/// A live Rewrite-the-World bounty / tracking target stored in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldTargetRecord {
    pub id: String,
    pub name: String,
    pub category: String,
    #[serde(default = "default_world_tier")]
    pub tier: String,
    pub replaces: String,
    #[serde(default)]
    pub cves: Vec<String>,
    pub why: String,
    #[serde(default)]
    pub maraca_seed: String,
    pub status: String,
    #[serde(default)]
    pub note: String,
    #[serde(default = "default_submitted_by")]
    pub submitted_by: String,
    #[serde(default)]
    pub claimed_by: String,
    #[serde(default)]
    pub claimed_at: String,
    #[serde(default)]
    pub upvotes: u64,
    #[serde(default)]
    pub created_at: String,
}

fn default_world_tier() -> String {
    "library".to_string()
}

fn default_submitted_by() -> String {
    "official".to_string()
}

/// ---------- Security Advisories (OSV-compatible) ----------

/// Canonical advisory severities, ordered most-to-least severe.
pub const ADVISORY_SEVERITIES: [&str; 5] = [
    "critical",
    "high",
    "medium",
    "low",
    "informational",
];

/// A maraca security advisory for one seed, serializable in maraca shape and
/// convertible to an OSV 1.6.0 record (see [`SecurityAdvisory::osv_summary`]).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAdvisory {
    /// Canonical id, e.g. `MARACA-2026-0001`.
    pub id: String,
    pub seed_name: String,
    /// Semver range string, e.g. `<0.2.0`, `>=0.1.0, <0.1.5`, or `*`.
    pub affected_versions: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patched_versions: Option<String>,
    /// One of `critical`, `high`, `medium`, `low`, `informational`.
    pub severity: String,
    pub summary: String,
    #[serde(default)]
    pub details: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cve_id: Option<String>,
    #[serde(default)]
    pub references: Vec<String>,
    /// `active` or `withdrawn`.
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_by: Option<String>,
    pub published_at: String,
    pub updated_at: String,
}

impl SecurityAdvisory {
    /// Read one row of the `security_advisories` table (13 positional columns).
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let refs_json: String = row.get(8)?;
        Ok(Self {
            id: row.get(0)?,
            seed_name: row.get(1)?,
            affected_versions: row.get(2)?,
            patched_versions: row.get(3)?,
            severity: row.get(4)?,
            summary: row.get(5)?,
            details: row.get(6)?,
            cve_id: row.get(7)?,
            references: serde_json::from_str(&refs_json).unwrap_or_default(),
            status: row.get(9)?,
            published_by: row.get(10)?,
            published_at: row.get(11)?,
            updated_at: row.get(12)?,
        })
    }

    /// Aliases surfaced to OSV consumers: the CVE (or GHSA) identifier when known.
    pub fn aliases(&self) -> Vec<String> {
        self.cve_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| vec![s.to_string()])
            .unwrap_or_default()
    }

    /// Split a comma-separated semver range string (`">=0.1.0, <0.1.5"`) into terms.
    fn version_terms(range: &str) -> Vec<String> {
        range
            .split(',')
            .map(|t| t.trim())
            .filter(|t| !t.is_empty() && *t != "*")
            .map(str::to_string)
            .collect()
    }

    /// Render an OSV 1.6.0-compatible summary of this advisory.
    ///
    /// `affected[].package.ecosystem` is `"Rattle"` (maraca's registry namespace) and
    /// `affected[].ranges[].events` carries the semver range terms as `introduced` /
    /// `fixed` events so OSV tooling can consume them without a custom parser.
    pub fn osv_summary(&self) -> serde_json::Value {
        let affected_terms = Self::version_terms(&self.affected_versions);
        let patched_terms = self
            .patched_versions
            .as_deref()
            .map(Self::version_terms)
            .unwrap_or_default();

        let bare_ver = |term: &str| -> String {
            term.trim()
                .trim_start_matches(">=")
                .trim_start_matches("<=")
                .trim_start_matches('>')
                .trim_start_matches('<')
                .trim_start_matches('=')
                .trim()
                .to_string()
        };

        let events: Vec<serde_json::Value> = if affected_terms.is_empty() {
            // `*` (or an empty range) means "every published version is affected".
            vec![serde_json::json!({ "introduced": "0" })]
        } else if patched_terms.len() == 1 {
            let introduced = affected_terms
                .iter()
                .find(|t| t.starts_with(">="))
                .map(|t| bare_ver(t))
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "0".to_string());
            vec![
                serde_json::json!({ "introduced": introduced }),
                serde_json::json!({ "fixed": bare_ver(&patched_terms[0]) }),
            ]
        } else {
            affected_terms
                .iter()
                .map(|t| serde_json::json!({ "introduced": bare_ver(t) }))
                .collect()
        };

        let references: Vec<serde_json::Value> = self
            .references
            .iter()
            .map(|url| {
                serde_json::json!({ "type": reference_type_for(url), "url": url })
            })
            .collect();

        serde_json::json!({
            "schema_version": "1.6.0",
            "id": self.id,
            "summary": self.summary,
            "details": self.details,
            "aliases": self.aliases(),
            "modified": self.updated_at,
            "published": self.published_at,
            "withdrawn": if self.status == "withdrawn" {
                serde_json::json!(self.updated_at)
            } else {
                serde_json::Value::Null
            },
            "affected": [{
                "package": {
                    "ecosystem": "Rattle",
                    "name": self.seed_name,
                    "purl": format!("pkg:rattle/{}", self.seed_name),
                },
                "ranges": [{ "type": "SEMVER", "events": events }],
                "database_specific": {
                    "severity": self.severity,
                    "status": self.status,
                    "affected_versions": self.affected_versions,
                    "patched_versions": self.patched_versions,
                },
            }],
            "references": references,
            "database_specific": {
                "severity": self.severity,
                "maraca_seed": self.seed_name,
                "published_by": self.published_by,
            },
        })
    }
}

/// Best-effort OSV reference type derived from URL shape (ADVISORY / PACKAGE / FIX / REPORT / WEB).
fn reference_type_for(url: &str) -> &'static str {
    let u = url.to_ascii_lowercase();
    if u.contains("commit/") || u.contains("/pull/") || u.contains("/pulls/") {
        "FIX"
    } else if u.contains("cve.gov")
        || u.contains("cve.org")
        || u.contains("advisory")
        || u.contains("ghsa")
    {
        "ADVISORY"
    } else if u.contains("crates.io") || u.contains("rattle-index") || u.contains("/api/v1/seeds/") {
        "PACKAGE"
    } else if u.contains("report") || u.contains("issue") {
        "REPORT"
    } else {
        "WEB"
    }
}

/// Active or historical agent desk lease on a Rewrite-Everything target.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldLeaseRecord {
    pub lease_id: String,
    pub target_id: String,
    #[serde(default)]
    pub agent: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub owner: String,
    pub claimed_at: String,
    pub expires_at: String,
    #[serde(default)]
    pub released_at: String,
    #[serde(default)]
    pub release_reason: String,
    #[serde(default)]
    pub status: String,
}
