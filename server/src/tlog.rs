//! Signed Append-Only Transparency Log & RFC 6962 Binary Merkle Tree.
//!
//! Every package publish, yank/delete, and toolchain release on `maraca.dev` is
//! appended to an immutable SQLite log (`transparency_log`) with a deterministic
//! RFC 6962 leaf hash (`SHA-256(0x00 || canonical_entry)`). Checkpoints over the
//! Merkle root are signed with a persistent Ed25519 key (`<data_dir>/log_signing_key.ed25519`).
//!
//! Any client (`maraca verify-log` or third-party auditor) can fetch a checkpoint
//! and an `O(log N)` inclusion proof and verify locally that a downloaded tarball
//! hash is committed in the signed public log.

use std::fs;
use std::path::Path;

use anyhow::{anyhow, Context, Result};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const LOG_ORIGIN: &str = "maraca.dev/transparency-log/v1";

/// A single immutable entry in the transparency log.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LogEntry {
    /// 1-indexed strictly monotonic sequence number (leaf index = `seq - 1`).
    pub seq: i64,
    pub ts: String,
    /// `"publish"` | `"yank"` | `"toolchain"`
    pub kind: String,
    /// Seed name (or toolchain target for `kind == "toolchain"`).
    pub subject: String,
    pub version: String,
    pub sha256: String,
    pub actor: String,
    pub payload_json: String,
    pub leaf_hash: String,
}

/// One step in an RFC 6962 Merkle inclusion proof.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProofStep {
    /// `"left"` if `hash` is concatenated to the left of the running digest,
    /// `"right"` if concatenated to the right.
    pub side: String,
    pub hash: String,
}

/// Complete Merkle inclusion proof for a single log entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InclusionProof {
    pub leaf_index: usize,
    pub tree_size: usize,
    pub leaf_hash: String,
    pub root_hash: String,
    pub steps: Vec<ProofStep>,
}

/// Ed25519-signed checkpoint committing to the entire transparency log up to `tree_size`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedCheckpoint {
    pub origin: String,
    pub tree_size: usize,
    pub root_hash: String,
    pub key_id: String,
    pub public_key_hex: String,
    pub signature_hex: String,
    pub signed_at: String,
}

/// Canonical byte representation of a log entry hashed into the Merkle leaf.
pub fn canonical_entry_bytes(
    seq: i64,
    ts: &str,
    kind: &str,
    subject: &str,
    version: &str,
    sha256: &str,
    actor: &str,
    payload_json: &str,
) -> Vec<u8> {
    format!("{seq}\n{ts}\n{kind}\n{subject}\n{version}\n{sha256}\n{actor}\n{payload_json}")
        .into_bytes()
}

/// RFC 6962 leaf hash: `SHA-256(0x00 || entry_bytes)`.
pub fn hash_leaf(entry_bytes: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([0x00]);
    h.update(entry_bytes);
    h.finalize().into()
}

/// RFC 6962 interior node hash: `SHA-256(0x01 || left || right)`.
pub fn hash_node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([0x01]);
    h.update(left);
    h.update(right);
    h.finalize().into()
}

/// Largest power of 2 strictly less than `n` (requires `n >= 2`).
fn largest_pow2_less_than(n: usize) -> usize {
    let mut k = 1usize;
    while (k << 1) < n {
        k <<= 1;
    }
    k
}

/// RFC 6962 Merkle Tree Hash `MTH(D[0..n])`.
pub fn merkle_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    match leaves.len() {
        0 => Sha256::digest(b"").into(),
        1 => leaves[0],
        n => {
            let k = largest_pow2_less_than(n);
            let left = merkle_root(&leaves[..k]);
            let right = merkle_root(&leaves[k..]);
            hash_node(&left, &right)
        }
    }
}

/// RFC 6962 inclusion proof `PATH(index, D[0..n])` returning bottom-up sibling steps.
pub fn inclusion_proof(leaves: &[[u8; 32]], index: usize) -> Result<InclusionProof> {
    let n = leaves.len();
    if index >= n {
        return Err(anyhow!("leaf index {index} out of bounds for tree size {n}"));
    }
    let mut steps = Vec::new();
    build_path(leaves, index, &mut steps);
    let root = merkle_root(leaves);
    Ok(InclusionProof {
        leaf_index: index,
        tree_size: n,
        leaf_hash: hex::encode(leaves[index]),
        root_hash: hex::encode(root),
        steps,
    })
}

fn build_path(leaves: &[[u8; 32]], index: usize, out: &mut Vec<ProofStep>) {
    let n = leaves.len();
    if n <= 1 {
        return;
    }
    let k = largest_pow2_less_than(n);
    if index < k {
        build_path(&leaves[..k], index, out);
        let right = merkle_root(&leaves[k..]);
        out.push(ProofStep {
            side: "right".to_string(),
            hash: hex::encode(right),
        });
    } else {
        build_path(&leaves[k..], index - k, out);
        let left = merkle_root(&leaves[..k]);
        out.push(ProofStep {
            side: "left".to_string(),
            hash: hex::encode(left),
        });
    }
}

/// Verify an RFC 6962 inclusion proof locally given the claimed leaf hash and expected root hash.
pub fn verify_inclusion_proof(proof: &InclusionProof, expected_root_hex: &str) -> Result<()> {
    let leaf_bytes = hex::decode(&proof.leaf_hash).context("invalid leaf_hash hex")?;
    if leaf_bytes.len() != 32 {
        return Err(anyhow!("leaf_hash must be 32 bytes"));
    }
    let mut cur = [0u8; 32];
    cur.copy_from_slice(&leaf_bytes);

    for step in &proof.steps {
        let sib_bytes = hex::decode(&step.hash).context("invalid proof sibling hex")?;
        if sib_bytes.len() != 32 {
            return Err(anyhow!("proof sibling must be 32 bytes"));
        }
        let mut sib = [0u8; 32];
        sib.copy_from_slice(&sib_bytes);
        cur = match step.side.as_str() {
            "left" => hash_node(&sib, &cur),
            "right" => hash_node(&cur, &sib),
            other => return Err(anyhow!("invalid proof step side `{other}`")),
        };
    }

    let computed = hex::encode(cur);
    if computed != expected_root_hex || computed != proof.root_hash {
        return Err(anyhow!(
            "Merkle root mismatch: computed {computed}, expected {expected_root_hex}"
        ));
    }
    Ok(())
}

/// Canonical checkpoint text signed by the registry's Ed25519 key.
pub fn checkpoint_signing_message(origin: &str, tree_size: usize, root_hash: &str) -> Vec<u8> {
    format!("{origin}\n{tree_size}\n{root_hash}\n").into_bytes()
}

/// Load or generate a persistent Ed25519 signing key at `<data_dir>/log_signing_key.ed25519`.
pub fn load_or_create_signing_key(data_dir: &Path) -> Result<SigningKey> {
    let key_path = data_dir.join("log_signing_key.ed25519");
    if key_path.exists() {
        let raw = fs::read_to_string(&key_path)
            .with_context(|| format!("reading {}", key_path.display()))?;
        let bytes = hex::decode(raw.trim()).context("decoding Ed25519 key hex")?;
        if bytes.len() != 32 {
            return Err(anyhow!("invalid Ed25519 key length in {}", key_path.display()));
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        return Ok(SigningKey::from_bytes(&arr));
    }
    fs::create_dir_all(data_dir)?;
    let key = SigningKey::generate(&mut rand::rngs::OsRng);
    fs::write(&key_path, format!("{}\n", hex::encode(key.to_bytes())))
        .with_context(|| format!("writing {}", key_path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
    }
    Ok(key)
}

/// Produce a signed Ed25519 checkpoint over `(tree_size, root_hash)`.
pub fn sign_checkpoint(key: &SigningKey, tree_size: usize, root_hash: &str) -> SignedCheckpoint {
    let pub_key = key.verifying_key();
    let pub_bytes = pub_key.to_bytes();
    let key_id = hex::encode(Sha256::digest(pub_bytes))[..8].to_string();
    let msg = checkpoint_signing_message(LOG_ORIGIN, tree_size, root_hash);
    let sig: Signature = key.sign(&msg);
    SignedCheckpoint {
        origin: LOG_ORIGIN.to_string(),
        tree_size,
        root_hash: root_hash.to_string(),
        key_id,
        public_key_hex: hex::encode(pub_bytes),
        signature_hex: hex::encode(sig.to_bytes()),
        signed_at: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    }
}

/// Verify an Ed25519 signed checkpoint.
pub fn verify_checkpoint(cp: &SignedCheckpoint) -> Result<()> {
    let pk_bytes = hex::decode(&cp.public_key_hex).context("invalid public_key_hex")?;
    if pk_bytes.len() != 32 {
        return Err(anyhow!("public key must be 32 bytes"));
    }
    let mut pk_arr = [0u8; 32];
    pk_arr.copy_from_slice(&pk_bytes);
    let vk = VerifyingKey::from_bytes(&pk_arr).context("invalid Ed25519 public key")?;

    let expected_kid = hex::encode(Sha256::digest(pk_bytes))[..8].to_string();
    if cp.key_id != expected_kid {
        return Err(anyhow!("checkpoint key_id mismatch"));
    }

    let sig_bytes = hex::decode(&cp.signature_hex).context("invalid signature_hex")?;
    if sig_bytes.len() != 64 {
        return Err(anyhow!("signature must be 64 bytes"));
    }
    let mut sig_arr = [0u8; 64];
    sig_arr.copy_from_slice(&sig_bytes);
    let sig = Signature::from_bytes(&sig_arr);

    let msg = checkpoint_signing_message(&cp.origin, cp.tree_size, &cp.root_hash);
    vk.verify(&msg, &sig)
        .map_err(|e| anyhow!("Ed25519 checkpoint signature verification failed: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merkle_inclusion_proofs_verify_for_all_tree_sizes() {
        for n in 1..=17 {
            let leaves: Vec<[u8; 32]> = (0..n)
                .map(|i| {
                    let bytes = canonical_entry_bytes(
                        (i + 1) as i64,
                        "2026-12-21T00:00:00Z",
                        "publish",
                        &format!("seed_{i}"),
                        "0.1.0",
                        "deadbeef",
                        "tester",
                        "{}",
                    );
                    hash_leaf(&bytes)
                })
                .collect();
            let root_hex = hex::encode(merkle_root(&leaves));
            for idx in 0..n {
                let proof = inclusion_proof(&leaves, idx).unwrap();
                verify_inclusion_proof(&proof, &root_hex).unwrap();
            }
            // Tampering with leaf hash must fail verification
            let mut bad = inclusion_proof(&leaves, 0).unwrap();
            bad.leaf_hash = hex::encode([0xAAu8; 32]);
            assert!(verify_inclusion_proof(&bad, &root_hex).is_err());
        }
    }

    #[test]
    fn ed25519_checkpoint_sign_and_verify() {
        let dir = tempfile::tempdir().unwrap();
        let k1 = load_or_create_signing_key(dir.path()).unwrap();
        let k2 = load_or_create_signing_key(dir.path()).unwrap();
        assert_eq!(k1.to_bytes(), k2.to_bytes());

        let root = hex::encode(merkle_root(&[hash_leaf(b"entry-1")]));
        let mut cp = sign_checkpoint(&k1, 1, &root);
        verify_checkpoint(&cp).unwrap();

        cp.tree_size = 2;
        assert!(verify_checkpoint(&cp).is_err());
    }
}
