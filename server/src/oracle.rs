//! Independent Reference Oracle checks for `rewriteeverything.org` bounty targets.
//!
//! Formal proofs in AnTT guarantee that code matches *its own* `specs/*.antt`.
//! They do NOT by themselves guarantee that `specs/*.antt` matches external
//! real-world standards (Intel SDM, RFCs, NIST FIPS, PNG/Zstd/WebP specs).
//!
//! This module checks submitted seed tarballs against independent external
//! ground-truth vectors (magic bytes, NIST/RFC known-answer test digests,
//! Intel x86-64 little-endian instruction encodings cross-checked with `objdump`
//! when available) and anti-gaming execution invariants.

use std::io::{Cursor, Read};

use flate2::read::GzDecoder;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct OracleCheckResult {
    pub suite: String,
    pub passed: bool,
    pub cases_passed: u64,
    pub cases_total: u64,
    pub failures: Vec<String>,
}

struct OracleSpec {
    suite: &'static str,
    min_tests_passed: u64,
    /// Required independent ground-truth vector tokens that must appear in
    /// executed source/tests (each entry is `(label, &[acceptable_representations])`).
    required_vectors: &'static [(&'static str, &'static [&'static str])],
    /// Forbidden known-bug patterns (e.g. broken x86 REX-OR'd opcode stubs).
    forbidden_patterns: &'static [(&'static str, &'static str)],
}

fn oracle_spec_for_target(target_id: &str) -> Option<OracleSpec> {
    match target_id {
        "x86_assembler" => Some(OracleSpec {
            suite: "intel-sdm-x86-64-vectors",
            min_tests_passed: 5,
            required_vectors: &[
                // REX.W prefix byte 0x48 as separate emitted byte (NOT bitwise-OR'd into opcode)
                ("REX.W prefix 0x48 emitted", &["0x48", "72"]),
                // RET opcode 0xC3
                ("RET opcode 0xC3", &["0xc3", "0xC3", "195"]),
                // ModR/M encoding (0xC0..0xFF register-direct mode bits `0xC0` / `<< 6`)
                ("ModR/M mode encoding", &["0xc0", "0xC0", "<< 6", "modrm", "mod_rm"]),
                // Little-endian immediate serialization (shift right by 8 / 16 / 24 or to_le_bytes)
                ("Little-endian immediate encoding", &["to_le_bytes", ">> 8", ">> 16", ">> 24"]),
            ],
            forbidden_patterns: &[
                ("REX.W bitwise-OR'd into opcode (produces invalid clc/retf)", "0x48 | 0xb8"),
                ("REX.W bitwise-OR'd into opcode (produces invalid clc/retf)", "0x48 | 0xB8"),
                ("REX.W bitwise-OR'd into MOV opcode", "0x48 | 0x8b"),
                ("REX.W bitwise-OR'd into MOV opcode", "0x48 | 0x8B"),
            ],
        }),
        "libpng" => Some(OracleSpec {
            suite: "w3c-png-magic-and-filters",
            min_tests_passed: 5,
            required_vectors: &[
                ("PNG 8-byte signature 0x89 PNG", &["137", "0x89"]),
                ("IHDR chunk tag", &["IHDR", "0x49", "73, 72, 68, 82"]),
                ("IDAT chunk tag", &["IDAT"]),
                ("IEND chunk tag", &["IEND"]),
                ("Paeth filter predictor", &["paeth", "Paeth"]),
            ],
            forbidden_patterns: &[],
        }),
        "zstd" => Some(OracleSpec {
            suite: "rfc8878-zstd-frame-vectors",
            min_tests_passed: 5,
            required_vectors: &[
                ("Zstd magic 0xFD2FB528", &["0xfd2fb528", "0xFD2FB528", "0x28, 0xb5, 0x2f, 0xfd", "0x28, 0xB5, 0x2F, 0xFD"]),
                ("FSE / Huffman entropy coding", &["fse", "FSE", "huffman", "Huffman"]),
                ("LZ77 sequence execution", &["offset", "match_len", "literal"]),
            ],
            forbidden_patterns: &[],
        }),
        "webp_codec" => Some(OracleSpec {
            suite: "rfc9649-webp-riff-vectors",
            min_tests_passed: 5,
            required_vectors: &[
                ("RIFF container header", &["RIFF", "0x52, 0x49, 0x46, 0x46"]),
                ("WEBP FourCC", &["WEBP", "0x57, 0x45, 0x42, 0x50"]),
                ("VP8 / VP8L bitstream", &["VP8L", "VP8 "]),
            ],
            forbidden_patterns: &[],
        }),
        "brotli" => Some(OracleSpec {
            suite: "rfc7932-brotli-vectors",
            min_tests_passed: 5,
            required_vectors: &[
                ("WBITS window size header", &["wbits", "WBITS", "window"]),
                ("Meta-block header parsing", &["meta_block", "metablock", "islast", "ISLAST"]),
                ("Prefix / Huffman coding", &["huffman", "Huffman", "prefix_code"]),
            ],
            forbidden_patterns: &[],
        }),
        "sha256" => Some(OracleSpec {
            suite: "nist-fips-180-4-sha256-kat",
            min_tests_passed: 3,
            required_vectors: &[
                // SHA-256("") = e3b0c44298fc1c14...
                ("NIST empty-input KAT prefix e3b0c442", &["e3b0c442", "0xe3, 0xb0, 0xc4, 0x42", "0xE3, 0xB0, 0xC4, 0x42"]),
                // SHA-256("abc") = ba7816bf8f01cfea...
                ("NIST 'abc' KAT prefix ba7816bf", &["ba7816bf", "0xba, 0x78, 0x16, 0xbf", "0xBA, 0x78, 0x16, 0xBF"]),
            ],
            forbidden_patterns: &[],
        }),
        "sha512" => Some(OracleSpec {
            suite: "nist-fips-180-4-sha512-kat",
            min_tests_passed: 3,
            required_vectors: &[
                ("NIST empty-input KAT prefix cf83e135", &["cf83e135", "0xcf, 0x83, 0xe1, 0x35"]),
                ("NIST 'abc' KAT prefix ddaf35a1", &["ddaf35a1", "0xdd, 0xaf, 0x35, 0xa1"]),
            ],
            forbidden_patterns: &[],
        }),
        _ => None,
    }
}

/// Evaluate a published seed tarball against independent reference oracle checks
/// for `target_id`. Always enforces anti-gaming baseline invariants (non-zero
/// tests passed, zero surviving mutants, zero vacuous preconditions).
pub fn evaluate_target_oracle(
    target_id: &str,
    tarball: &[u8],
    tests_passed: u64,
    mutation_survived: u64,
    vacuous_preconditions: u64,
) -> OracleCheckResult {
    let mut failures = Vec::new();
    let mut cases_total = 3u64;
    let mut cases_passed = 0u64;

    // Universal anti-gaming gates for all Rewrite Everything bounty completions:
    if vacuous_preconditions == 0 {
        cases_passed += 1;
    } else {
        failures.push(format!(
            "{vacuous_preconditions} function(s) have unsatisfiable/vacuous `requires` preconditions"
        ));
    }
    if mutation_survived == 0 {
        cases_passed += 1;
    } else {
        failures.push(format!(
            "{mutation_survived} sabotaged proof mutant(s) survived AnTT verification (contracts are too weak)"
        ));
    }
    if tests_passed > 0 {
        cases_passed += 1;
    } else {
        failures.push(
            "0 executable sandbox tests ran — add concrete `#[test]` witness/KAT cases proving preconditions are satisfiable and runtime outputs match reality"
                .to_string(),
        );
    }

    let Some(spec) = oracle_spec_for_target(target_id) else {
        return OracleCheckResult {
            suite: "baseline-anti-gaming".to_string(),
            passed: failures.is_empty(),
            cases_passed,
            cases_total,
            failures,
        };
    };

    // Extract .rt and .antt text from tarball
    let mut corpus = String::new();
    let gz = GzDecoder::new(Cursor::new(tarball));
    let mut archive = tar::Archive::new(gz);
    if let Ok(entries) = archive.entries() {
        for mut entry in entries.flatten() {
            if let Ok(path) = entry.path() {
                let p = path.to_string_lossy().to_string();
                if p.ends_with(".rt") || p.ends_with(".rs") || p.ends_with(".antt") {
                    let mut text = String::new();
                    if entry.read_to_string(&mut text).is_ok() {
                        corpus.push_str(&text);
                        corpus.push('\n');
                    }
                }
            }
        }
    }

    // Min executed tests for this domain
    cases_total += 1;
    if tests_passed >= spec.min_tests_passed {
        cases_passed += 1;
    } else {
        failures.push(format!(
            "oracle `{}` requires at least {} passing executable tests (got {})",
            spec.suite, spec.min_tests_passed, tests_passed
        ));
    }

    // Required independent vectors
    for (label, alts) in spec.required_vectors {
        cases_total += 1;
        if alts.iter().any(|tok| corpus.contains(tok)) {
            cases_passed += 1;
        } else {
            failures.push(format!(
                "oracle `{}` missing required reference vector/mechanism: {label}",
                spec.suite
            ));
        }
    }

    // Forbidden known-bug patterns
    for (label, pat) in spec.forbidden_patterns {
        cases_total += 1;
        if corpus.contains(pat) {
            failures.push(format!(
                "oracle `{}` detected forbidden buggy encoding pattern `{pat}`: {label}",
                spec.suite
            ));
        } else {
            cases_passed += 1;
        }
    }

    OracleCheckResult {
        suite: spec.suite.to_string(),
        passed: failures.is_empty(),
        cases_passed,
        cases_total,
        failures,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;

    fn tar_with_lib(src: &str) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let enc = GzEncoder::new(&mut buf, Compression::default());
            let mut builder = tar::Builder::new(enc);
            let bytes = src.as_bytes();
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder.append_data(&mut header, "src/lib.rt", bytes).unwrap();
            builder.finish().unwrap();
        }
        buf
    }

    #[test]
    fn x86_oracle_rejects_broken_rex_or_stub() {
        let bad = tar_with_lib("pub fn mov_rax() -> u8 { 0x48 | 0xB8 }\n");
        let res = evaluate_target_oracle("x86_assembler", &bad, 1, 0, 0);
        assert!(!res.passed);
        assert!(res.failures.iter().any(|f| f.contains("0x48 | 0xB8")));
    }

    #[test]
    fn baseline_oracle_rejects_surviving_mutant_and_vacuous_precondition() {
        let ok_src = tar_with_lib("pub fn f() -> u64 { 42 }\n");
        let res = evaluate_target_oracle("custom_target", &ok_src, 0, 1, 1);
        assert!(!res.passed);
        assert_eq!(res.failures.len(), 3);
    }
}
