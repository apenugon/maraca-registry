//! GitHub Actions OIDC Trusted Publishing verifier.
//!
//! Verifies RS256 OIDC JWTs minted by `https://token.actions.githubusercontent.com`
//! against GitHub's live JWKS endpoint (cached in-memory for 10 minutes), checks
//! issuer, audience (`https://maraca.dev`), expiration, and matches the claims
//! (`repository`, `job_workflow_ref`, `environment`) against `trusted_publishers`.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use jsonwebtoken::{decode, decode_header, jwk::JwkSet, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

pub const GITHUB_OIDC_ISSUER: &str = "https://token.actions.githubusercontent.com";
pub const GITHUB_OIDC_JWKS_URL: &str = "https://token.actions.githubusercontent.com/.well-known/jwks";
pub const DEFAULT_OIDC_AUDIENCE: &str = "https://maraca.dev";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustedPublisher {
    pub id: i64,
    pub seed_name: String,
    pub provider: String,
    pub repository: String,
    pub workflow: String,
    pub environment: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubOidcClaims {
    pub iss: String,
    pub sub: String,
    pub aud: serde_json::Value,
    pub exp: usize,
    #[serde(default)]
    pub nbf: usize,
    #[serde(default)]
    pub iat: usize,
    /// e.g. `"apenugon/my-seed"`
    pub repository: String,
    #[serde(default)]
    pub repository_owner: String,
    /// e.g. `"apenugon/my-seed/.github/workflows/release.yml@refs/tags/v0.1.0"`
    #[serde(default)]
    pub job_workflow_ref: String,
    #[serde(default)]
    pub workflow: String,
    #[serde(default)]
    pub environment: String,
    #[serde(default)]
    pub sha: String,
    #[serde(default, rename = "ref")]
    pub git_ref: String,
}

struct CachedJwks {
    jwks: JwkSet,
    fetched_at: Instant,
}

static JWKS_CACHE: Mutex<Option<CachedJwks>> = Mutex::new(None);

/// Fetch GitHub Actions JWKS with a 10-minute in-memory cache.
pub async fn fetch_github_jwks() -> Result<JwkSet> {
    {
        if let Ok(guard) = JWKS_CACHE.lock() {
            if let Some(c) = guard.as_ref() {
                if c.fetched_at.elapsed() < Duration::from_secs(600) {
                    return Ok(c.jwks.clone());
                }
            }
        }
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()?;
    let jwks: JwkSet = client
        .get(GITHUB_OIDC_JWKS_URL)
        .send()
        .await
        .context("fetching GitHub OIDC JWKS")?
        .error_for_status()
        .context("GitHub OIDC JWKS returned non-200")?
        .json()
        .await
        .context("parsing GitHub OIDC JWKS JSON")?;
    if let Ok(mut guard) = JWKS_CACHE.lock() {
        *guard = Some(CachedJwks {
            jwks: jwks.clone(),
            fetched_at: Instant::now(),
        });
    }
    Ok(jwks)
}

/// Verify a GitHub Actions OIDC JWT against a supplied `JwkSet` and expected audience.
pub fn verify_github_oidc_with_jwks(
    token: &str,
    jwks: &JwkSet,
    expected_audience: &str,
) -> Result<GitHubOidcClaims> {
    let header = decode_header(token).context("invalid JWT header")?;
    if header.alg != Algorithm::RS256 {
        return Err(anyhow!("unsupported OIDC JWT algorithm: {:?}", header.alg));
    }
    let kid = header
        .kid
        .as_deref()
        .ok_or_else(|| anyhow!("OIDC JWT missing `kid` header"))?;
    let jwk = jwks
        .find(kid)
        .ok_or_else(|| anyhow!("OIDC JWT key id `{kid}` not found in GitHub JWKS"))?;
    let decoding_key = DecodingKey::from_jwk(jwk).context("invalid JWK key material")?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_issuer(&[GITHUB_OIDC_ISSUER]);
    validation.set_audience(&[expected_audience]);
    validation.validate_exp = true;
    validation.validate_nbf = true;

    let data = decode::<GitHubOidcClaims>(token, &decoding_key, &validation)
        .context("OIDC JWT signature or claims verification failed")?;
    if data.claims.repository.trim().is_empty() {
        return Err(anyhow!("OIDC JWT missing `repository` claim"));
    }
    Ok(data.claims)
}

/// Verify a GitHub Actions OIDC JWT using live GitHub JWKS.
pub async fn verify_github_oidc_token(
    token: &str,
    expected_audience: &str,
) -> Result<GitHubOidcClaims> {
    let jwks = fetch_github_jwks().await?;
    verify_github_oidc_with_jwks(token, &jwks, expected_audience)
}

/// Check whether a `TrustedPublisher` rule authorizes the verified OIDC claims.
pub fn publisher_matches_claims(pub_rule: &TrustedPublisher, claims: &GitHubOidcClaims) -> bool {
    if !pub_rule.provider.eq_ignore_ascii_case("github") {
        return false;
    }
    if !pub_rule
        .repository
        .eq_ignore_ascii_case(claims.repository.trim())
    {
        return false;
    }
    if !pub_rule.workflow.trim().is_empty() {
        let wf = pub_rule.workflow.trim();
        // Match either workflow filename suffix inside `job_workflow_ref`
        // (e.g. `owner/repo/.github/workflows/release.yml@refs/tags/v1`) or `workflow` name.
        let wf_path_part = claims
            .job_workflow_ref
            .split('@')
            .next()
            .unwrap_or(&claims.job_workflow_ref);
        let matches_ref = wf_path_part.ends_with(&format!("/{wf}"))
            || wf_path_part.eq_ignore_ascii_case(wf);
        let matches_name = claims.workflow.eq_ignore_ascii_case(wf);
        if !(matches_ref || matches_name) {
            return false;
        }
    }
    if !pub_rule.environment.trim().is_empty()
        && !pub_rule
            .environment
            .trim()
            .eq_ignore_ascii_case(claims.environment.trim())
    {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publisher_rule_matching_checks_repo_workflow_and_env() {
        let rule = TrustedPublisher {
            id: 1,
            seed_name: "my_seed".into(),
            provider: "github".into(),
            repository: "apenugon/my-seed".into(),
            workflow: "release.yml".into(),
            environment: "production".into(),
            created_at: "2026-12-21T00:00:00Z".into(),
        };
        let good = GitHubOidcClaims {
            iss: GITHUB_OIDC_ISSUER.into(),
            sub: "repo:apenugon/my-seed:environment:production".into(),
            aud: serde_json::json!(DEFAULT_OIDC_AUDIENCE),
            exp: 9999999999,
            nbf: 0,
            iat: 0,
            repository: "Apenugon/My-Seed".into(),
            repository_owner: "apenugon".into(),
            job_workflow_ref: "apenugon/my-seed/.github/workflows/release.yml@refs/tags/v0.1.0"
                .into(),
            workflow: "Release".into(),
            environment: "production".into(),
            sha: "abc".into(),
            git_ref: "refs/tags/v0.1.0".into(),
        };
        assert!(publisher_matches_claims(&rule, &good));

        let mut wrong_wf = good.clone();
        wrong_wf.job_workflow_ref = "apenugon/my-seed/.github/workflows/ci.yml@refs/heads/main".into();
        assert!(!publisher_matches_claims(&rule, &wrong_wf));

        let mut wrong_env = good.clone();
        wrong_env.environment = "staging".into();
        assert!(!publisher_matches_claims(&rule, &wrong_env));

        let mut wrong_repo = good.clone();
        wrong_repo.repository = "evil/my-seed".into();
        assert!(!publisher_matches_claims(&rule, &wrong_repo));
    }
}
