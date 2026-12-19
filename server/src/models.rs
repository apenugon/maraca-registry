//! Wire-format models shared between the API and `db.json`.
use serde::{Deserialize, Serialize};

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
}

impl SeedSummary {
    pub fn from_seed(seed: &Seed) -> Self {
        let latest = seed.versions.last();
        let v = latest.map(|v| &v.verification);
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
}

impl SeedDetail {
    pub fn from_seed(seed: &Seed, all_seeds: &[Seed]) -> Self {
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
        }
    }
}