//! Machine-checkable per-target Verification Contracts (layer matrices, required
//! standalone AnTT theorems, and conformance test minimums) for `rewriteeverything.org`.
//!
//! Prevents reward-hacking (e.g. closing `libpng` with only a 3-function header stub or
//! `rg_rattle` with `newline_byte() -> 10`). A target can only be flipped to `full_spec`
//! via `/api/desk/complete` when its published crate on `maraca.dev` satisfies EVERY
//! verification layer, payload-bound `full_spec` requirement, standalone AnTT theorem,
//! and sandboxed conformance test minimum.

use std::io::{Cursor, Read};

use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};

use crate::spec_strength::{
    collect_shape_only_specs, extract_pub_fn_decls, extract_standalone_theorems,
    grade_pub_fn_decl, ContractStrength, FnContractReport, ProvedTheorem,
};

#[derive(Debug, Clone, Serialize)]
pub struct VerificationLayerSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// At least one `FullSpec` `pub fn` whose lowercase name contains one of these tokens.
    pub fn_patterns: &'static [&'static str],
    /// At least one standalone proved theorem in `proofs/*.antt` matching a category or name token.
    pub theorem_patterns: &'static [&'static str],
    /// Minimum passing sandboxed unit/conformance tests required for this layer (if > 0).
    pub min_tests: u64,
}

#[derive(Debug, Clone)]
pub struct TargetContract {
    pub target_id: String,
    pub min_full_spec_fns: usize,
    pub min_proved_theorems: usize,
    pub min_tests_passed: u64,
    pub layers: Vec<VerificationLayerSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerStatus {
    pub id: String,
    pub label: String,
    pub description: String,
    pub satisfied: bool,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractEvaluation {
    pub target_id: String,
    pub passed: bool,
    pub layers_satisfied: usize,
    pub layers_total: usize,
    pub pub_fn_count: usize,
    pub full_spec_count: usize,
    pub min_full_spec_fns: usize,
    pub proved_theorems_count: usize,
    pub min_proved_theorems: usize,
    pub tests_passed: u64,
    pub min_tests_passed: u64,
    pub layers: Vec<LayerStatus>,
    pub blockers: Vec<String>,
    pub weak_functions: Vec<FnContractReport>,
    pub proved_theorems: Vec<ProvedTheorem>,
}

/// Return the machine-checkable Verification Contract for a Rewrite Everything target.
pub fn contract_for_target(target_id: &str, tier: &str) -> TargetContract {
    match target_id {
        "libpng" => TargetContract {
            target_id: target_id.to_string(),
            min_full_spec_fns: 10,
            min_proved_theorems: 2,
            min_tests_passed: 8,
            layers: vec![
                VerificationLayerSpec {
                    id: "signature",
                    label: "PNG Signature",
                    description: "Exact 8-byte RFC 2083 signature recognition (`89 50 4E 47 0D 0A 1A 0A`)",
                    fn_patterns: &["sig", "signature", "magic"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "chunks_crc",
                    label: "Chunk Framing & CRC-32",
                    description: "Chunk length, type, ordering, and IEEE CRC-32 verification over type+data",
                    fn_patterns: &["chunk", "crc"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "ihdr",
                    label: "Complete IHDR Validation",
                    description: "Non-zero width/height, valid (color_type, bit_depth) pairs, payload-bound Header fields",
                    fn_patterns: &["ihdr", "header"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "palette_trns",
                    label: "Palette (PLTE) & Transparency (tRNS)",
                    description: "PLTE RGB triplet parsing & indexed-color bounds; tRNS alpha/key validation",
                    fn_patterns: &["plte", "palette", "trns", "trans"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "deflate",
                    label: "zlib / DEFLATE Decompression",
                    description: "RFC 1950/1951 zlib wrapper + Adler-32 + DEFLATE stream decompression of IDAT",
                    fn_patterns: &["idat", "zlib", "deflate", "decompress", "inflate"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "filters",
                    label: "All 5 PNG Scanline Filters",
                    description: "None, Sub, Up, Average, and Paeth unfilter & filter reconstruction",
                    fn_patterns: &["filter", "unfilter", "paeth", "scanline"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "adam7",
                    label: "Adam7 Interlacing",
                    description: "7-pass Adam7 de-interlacing and sub-image dimension geometry",
                    fn_patterns: &["adam7", "interlace", "deinterlace"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "pixel_decode",
                    label: "End-to-End Pixel Decoder",
                    description: "Full `decode_png` reconstructing exact output pixels with error handling on malformed inputs",
                    fn_patterns: &["decode_png", "decode_image", "decode_pixels", "decode"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "encoder",
                    label: "PNG Encoder",
                    description: "Valid RFC 2083 PNG encoder emitting signature, IHDR, filtered IDAT, IEND + CRCs",
                    fn_patterns: &["encode_png", "encode_image", "encode"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "theorems",
                    label: "Soundness & Round-Trip Theorems (AnTT)",
                    description: "Standalone proved theorems in `proofs/*.antt`: `decode(encode(img)) = Ok(img)` & decoder soundness",
                    fn_patterns: &[],
                    theorem_patterns: &["round_trip", "soundness"],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "conformance",
                    label: "Conformance Test Vectors",
                    description: "At least 8 passing unit/conformance tests covering valid & malformed PNG streams",
                    fn_patterns: &[],
                    theorem_patterns: &[],
                    min_tests: 8,
                },
            ],
        },
        "rg_rattle" => TargetContract {
            target_id: target_id.to_string(),
            min_full_spec_fns: 6,
            min_proved_theorems: 2,
            min_tests_passed: 6,
            layers: vec![
                VerificationLayerSpec {
                    id: "literal_search",
                    label: "Exact Literal Byte/Subslice Search",
                    description: "Sound and complete literal pattern finder returning exact byte offsets",
                    fn_patterns: &["find", "search", "index_of", "match_literal"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "regex_search",
                    label: "Regex / Pattern Matcher",
                    description: "Regular expression or glob/class search with value-level match semantics",
                    fn_patterns: &["regex", "pattern", "compile", "is_match", "matches"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "line_extraction",
                    label: "Line Numbering & Match Spans",
                    description: "Exact line bounds, 1-indexed line numbers, and context-line extraction",
                    fn_patterns: &["line_bounds", "line_number", "extract_line", "search_lines", "spans"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "ignore_filter",
                    label: "Path / Ignore Rule Matcher",
                    description: "`.gitignore`-style path filtering and binary-file detection",
                    fn_patterns: &["ignore", "is_binary", "filter_path", "glob"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "theorems",
                    label: "Search Soundness & Completeness Theorems",
                    description: "Standalone AnTT theorems proving every reported offset is a true match and no match is missed",
                    fn_patterns: &[],
                    theorem_patterns: &["soundness", "completeness"],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "conformance",
                    label: "Conformance Test Vectors",
                    description: "At least 6 passing search tests (multi-line, Unicode/UTF-8, edge cases, no-match)",
                    fn_patterns: &[],
                    theorem_patterns: &[],
                    min_tests: 6,
                },
            ],
        },
        "fat32_fs" => TargetContract {
            target_id: target_id.to_string(),
            min_full_spec_fns: 7,
            min_proved_theorems: 2,
            min_tests_passed: 6,
            layers: vec![
                VerificationLayerSpec {
                    id: "bpb_parse",
                    label: "Boot Sector / BPB Parser",
                    description: "Full 512-byte BPB & FAT32 EBPB byte parser with payload-bound struct ensures",
                    fn_patterns: &["parse_bpb", "parse_boot", "boot_sector", "parse_header"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "cluster_math",
                    label: "Cluster <-> LBA Geometry",
                    description: "Overflow-free cluster-to-LBA and LBA-to-cluster inverse mapping",
                    fn_patterns: &["cluster_to_lba", "lba_to_cluster", "cluster_offset"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "fat_chain",
                    label: "FAT32 Entry & Cluster Chain Traversal",
                    description: "28-bit FAT entry decoding, EOC/bad-cluster detection, cycle-safe chain walking",
                    fn_patterns: &["fat_entry", "next_cluster", "walk_chain", "cluster_chain", "read_fat"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "dir_lookup",
                    label: "8.3 & LFN Directory Parsing / Lookup",
                    description: "32-byte directory entry parser, checksum validation, and filename lookup",
                    fn_patterns: &["parse_dir", "dir_entry", "lookup", "find_entry", "lfn"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "file_read",
                    label: "File Data Reader",
                    description: "Bounds-checked file byte extraction across cluster chains up to file_size",
                    fn_patterns: &["read_file", "extract_file", "read_cluster"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "theorems",
                    label: "Geometry Inverse & Chain Termination Theorems",
                    description: "Standalone AnTT theorems proving LBA/cluster round-trip and chain soundness",
                    fn_patterns: &[],
                    theorem_patterns: &["round_trip", "soundness"],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "conformance",
                    label: "Conformance Test Vectors",
                    description: "At least 6 passing tests against real FAT32 disk-image byte fixtures",
                    fn_patterns: &[],
                    theorem_patterns: &[],
                    min_tests: 6,
                },
            ],
        },
        "x86_assembler" => TargetContract {
            target_id: target_id.to_string(),
            min_full_spec_fns: 8,
            min_proved_theorems: 2,
            min_tests_passed: 8,
            layers: vec![
                VerificationLayerSpec {
                    id: "rex_modrm",
                    label: "REX Prefix, ModR/M & SIB Encoding",
                    description: "Exact Intel SDM REX (0x40..0x4F separate prefix byte, never OR'd into opcode), ModR/M, and SIB byte encoders",
                    fn_patterns: &["rex", "modrm", "mod_rm", "sib"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "instructions",
                    label: "Multi-Operand x86-64 Instruction Encoder",
                    description: "Verified encoders for MOV/ALU/branches/calls/stack ops with little-endian immediates & displacements",
                    fn_patterns: &["encode_mov", "encode_alu", "encode_add", "encode_jmp", "encode_call", "encode_inst", "encode_instr"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "decoder",
                    label: "x86-64 Instruction Decoder",
                    description: "Instruction byte decoder reconstructing parsed opcode/registers/immediates for true round-trip proofs",
                    fn_patterns: &["decode", "disasm"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "parser_labels",
                    label: "Assembly Parser & Label/Relocation Resolver",
                    description: "Assembly text parser and two-pass label/relative-offset relocation resolver over multi-instruction programs",
                    fn_patterns: &["parse_", "assemble_program", "resolve_label", "reloc", "pass"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "theorems",
                    label: "Quantified Round-Trip & Soundness Theorems (AnTT)",
                    description: "Non-trivial universally quantified theorems in `proofs/*.antt` (e.g. `decode(encode(inst)) = some inst`, no trivial `= refl`)",
                    fn_patterns: &[],
                    theorem_patterns: &["round_trip", "soundness"],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "conformance",
                    label: "Intel SDM Conformance Test Vectors",
                    description: "At least 8 passing tests verifying exact Intel SDM machine-code bytes (little-endian immediates, REX+ModR/M, branches)",
                    fn_patterns: &[],
                    theorem_patterns: &[],
                    min_tests: 8,
                },
            ],
        },
        "libjpeg" | "brotli" | "xz" | "bzip2" | "flac_codec" | "avif_decoder" | "webp_codec"
        | "zstd" => TargetContract {
            target_id: target_id.to_string(),
            min_full_spec_fns: 7,
            min_proved_theorems: 2,
            min_tests_passed: 6,
            layers: vec![
                VerificationLayerSpec {
                    id: "header",
                    label: "Container / Stream Header Parser",
                    description: "Exact magic, framing, and payload-bound header parsing",
                    fn_patterns: &["header", "magic", "marker", "parse_frame", "sig"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "entropy",
                    label: "Bit-Reader & Entropy / Transform Core",
                    description: "Verified Huffman/range/Rice/BWT/DCT/CRC core decoding steps",
                    fn_patterns: &["bit", "huffman", "dct", "dequant", "bwt", "mtf", "rice", "lz", "crc"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "decode",
                    label: "End-to-End Decoder",
                    description: "Full stream decoder with exact value-level postcondition and malformed-input errors",
                    fn_patterns: &["decode", "decompress"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "encode",
                    label: "Encoder / Compressor",
                    description: "Verified encoder producing valid spec-compliant streams",
                    fn_patterns: &["encode", "compress"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "theorems",
                    label: "Round-Trip & Soundness Theorems (AnTT)",
                    description: "Standalone proved theorems in `proofs/*.antt`: `decode(encode(x)) = Ok(x)` & decoder soundness",
                    fn_patterns: &[],
                    theorem_patterns: &["round_trip", "soundness"],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "conformance",
                    label: "Conformance Test Vectors",
                    description: "At least 6 passing tests with official format test vectors and corrupt-input cases",
                    fn_patterns: &[],
                    theorem_patterns: &[],
                    min_tests: 6,
                },
            ],
        },
        "yaml" | "xml" | "toml_query" | "sql_parser" | "protobuf" | "msgpack" | "redis_resp"
        | "html5_parser" | "css_engine" | "jq_rattle" | "bpe_tokenizer" => TargetContract {
            target_id: target_id.to_string(),
            min_full_spec_fns: 6,
            min_proved_theorems: 2,
            min_tests_passed: 6,
            layers: vec![
                VerificationLayerSpec {
                    id: "lexer_wire",
                    label: "Lexer / Wire Framing",
                    description: "Exact tokenizing or binary wire-tag/varint decoding with payload-bound ensures",
                    fn_patterns: &["lex", "token", "next_", "tag", "varint", "scan", "read_"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "parser_eval",
                    label: "Complete Parser / Evaluator",
                    description: "Full recursive/iterative parser or query evaluator with value-level AST/result specs",
                    fn_patterns: &["parse", "decode", "eval", "query", "match_selector", "tokenize"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "serializer",
                    label: "Encoder / Formatter / Validator",
                    description: "Canonical serializer, encoder, or full structural validator",
                    fn_patterns: &["encode", "format", "serialize", "emit", "validate", "render"],
                    theorem_patterns: &[],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "theorems",
                    label: "Round-Trip & Soundness Theorems (AnTT)",
                    description: "Standalone proved theorems in `proofs/*.antt` (round-trip and/or parser soundness)",
                    fn_patterns: &[],
                    theorem_patterns: &["round_trip", "soundness"],
                    min_tests: 0,
                },
                VerificationLayerSpec {
                    id: "conformance",
                    label: "Conformance Test Vectors",
                    description: "At least 6 passing unit tests covering valid specs, nesting, and malformed inputs",
                    fn_patterns: &[],
                    theorem_patterns: &[],
                    min_tests: 6,
                },
            ],
        },
        _ => default_contract_for_tier(target_id, tier),
    }
}

fn default_contract_for_tier(target_id: &str, tier: &str) -> TargetContract {
    let (min_fns, min_thms, min_tests) = match tier {
        "moonshot" => (12, 3, 10),
        "subsystem" => (7, 2, 6),
        "primitive" => (3, 1, 4),
        _ => (5, 1, 5), // library
    };
    TargetContract {
        target_id: target_id.to_string(),
        min_full_spec_fns: min_fns,
        min_proved_theorems: min_thms,
        min_tests_passed: min_tests,
        layers: vec![
            VerificationLayerSpec {
                id: "api_surface",
                label: "Substantive Public API Surface",
                description: "Complete domain API (not a 1–2 function stub) with 100% payload-bound `full_spec` contracts",
                fn_patterns: &[],
                theorem_patterns: &[],
                min_tests: 0,
            },
            VerificationLayerSpec {
                id: "theorems",
                label: "Standalone Mathematical Theorems (AnTT)",
                description: "Machine-checked soundness, completeness, or round-trip theorems in `proofs/*.antt`",
                fn_patterns: &[],
                theorem_patterns: &["round_trip", "soundness", "completeness", "algebraic", "lemma"],
                min_tests: 0,
            },
            VerificationLayerSpec {
                id: "conformance",
                label: "Conformance Test Suite",
                description: "Reference test vectors & malformed-input tests executed and passed in offline sandbox",
                fn_patterns: &[],
                theorem_patterns: &[],
                min_tests,
            },
        ],
    }
}

/// Evaluate a published seed tarball + server-verified test count against a target's Verification Contract.
pub fn evaluate_tarball_against_contract(
    target_id: &str,
    tier: &str,
    tarball: &[u8],
    tests_passed: u64,
) -> ContractEvaluation {
    let contract = contract_for_target(target_id, tier);

    let mut raw_src_files: Vec<(String, String)> = Vec::new();
    let mut raw_spec_texts: Vec<String> = Vec::new();
    let mut raw_antt_files: Vec<(String, String)> = Vec::new();

    let gz = GzDecoder::new(Cursor::new(tarball));
    let mut archive = tar::Archive::new(gz);
    if let Ok(entries) = archive.entries() {
        for entry_res in entries.flatten() {
            let entry = entry_res;
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let Ok(path) = entry.path().map(|p| p.to_string_lossy().to_string()) else {
                continue;
            };
            let norm = path.trim_start_matches("./");
            let is_src = norm.starts_with("src/") && (norm.ends_with(".rt") || norm.ends_with(".rs"));
            let is_spec = norm.starts_with("specs/") && norm.ends_with(".antt");
            let is_proof = norm.starts_with("proofs/") && norm.ends_with(".antt");
            if !(is_src || is_spec || is_proof) {
                continue;
            }
            let mut text = String::new();
            if entry.take(1024 * 1024).read_to_string(&mut text).is_ok() {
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
    }

    let shape_only = collect_shape_only_specs(&raw_spec_texts);
    let proved_theorems = extract_standalone_theorems(&raw_antt_files);

    let mut pub_fn_count = 0usize;
    let mut full_spec_names: Vec<String> = Vec::new();
    let mut weak_functions: Vec<FnContractReport> = Vec::new();

    for (file_path, src_text) in &raw_src_files {
        for (fn_name, decl) in extract_pub_fn_decls(src_text) {
            let rep = grade_pub_fn_decl(file_path, &fn_name, &decl, &shape_only);
            pub_fn_count += 1;
            if rep.strength == ContractStrength::FullSpec {
                full_spec_names.push(fn_name.to_ascii_lowercase());
            } else {
                weak_functions.push(rep);
            }
        }
    }

    let full_spec_count = full_spec_names.len();
    let mut blockers: Vec<String> = Vec::new();

    if pub_fn_count == 0 {
        blockers.push("crate exports 0 public functions".to_string());
    }
    if !weak_functions.is_empty() {
        let sample: Vec<String> = weak_functions
            .iter()
            .take(5)
            .map(|f| format!("{} ({})", f.name, f.reason))
            .collect();
        blockers.push(format!(
            "{}/{} public functions fail payload-bound `full_spec`: {}",
            weak_functions.len(),
            pub_fn_count,
            sample.join("; ")
        ));
    }
    if full_spec_count < contract.min_full_spec_fns {
        blockers.push(format!(
            "API coverage too small: {full_spec_count} `full_spec` pub fns (target `{target_id}` requires at least {})",
            contract.min_full_spec_fns
        ));
    }
    if proved_theorems.len() < contract.min_proved_theorems {
        blockers.push(format!(
            "insufficient standalone AnTT theorems in `proofs/*.antt`: found {}, target requires at least {} (e.g. soundness / round-trip theorems)",
            proved_theorems.len(),
            contract.min_proved_theorems
        ));
    }
    if tests_passed < contract.min_tests_passed {
        blockers.push(format!(
            "insufficient passing sandbox conformance tests: {tests_passed} passed, target requires at least {}",
            contract.min_tests_passed
        ));
    }

    let mut layer_statuses: Vec<LayerStatus> = Vec::new();
    let mut layers_satisfied = 0usize;

    for layer in &contract.layers {
        let (sat, ev) = if !layer.fn_patterns.is_empty() {
            let matched: Vec<&String> = full_spec_names
                .iter()
                .filter(|n| layer.fn_patterns.iter().any(|p| n.contains(p)))
                .collect();
            if !matched.is_empty() {
                (
                    true,
                    format!(
                        "verified `full_spec` fn(s): {}",
                        matched
                            .iter()
                            .take(3)
                            .map(|s| s.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                )
            } else {
                blockers.push(format!(
                    "missing layer `{}` ({}): needs at least one `full_spec` pub fn matching [{}]",
                    layer.label,
                    layer.id,
                    layer.fn_patterns.join(", ")
                ));
                (false, format!("missing: {}", layer.description))
            }
        } else if !layer.theorem_patterns.is_empty() {
            let matched: Vec<&ProvedTheorem> = proved_theorems
                .iter()
                .filter(|th| {
                    let lname = th.name.to_ascii_lowercase();
                    layer
                        .theorem_patterns
                        .iter()
                        .any(|p| th.category == *p || lname.contains(p))
                })
                .collect();
            if matched.len() >= contract.min_proved_theorems.min(1) && proved_theorems.len() >= contract.min_proved_theorems {
                (
                    true,
                    format!(
                        "{} proved theorem(s): {}",
                        matched.len(),
                        matched
                            .iter()
                            .take(3)
                            .map(|t| t.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                )
            } else {
                blockers.push(format!(
                    "missing layer `{}`: need ≥{} standalone proved theorem(s) in `proofs/*.antt` covering [{}]",
                    layer.label,
                    contract.min_proved_theorems,
                    layer.theorem_patterns.join(", ")
                ));
                (false, format!("found {}/{} required theorem(s)", proved_theorems.len(), contract.min_proved_theorems))
            }
        } else if layer.min_tests > 0 {
            if tests_passed >= layer.min_tests {
                (true, format!("{tests_passed} conformance tests passed in offline sandbox"))
            } else {
                (false, format!("{tests_passed}/{} conformance tests passed", layer.min_tests))
            }
        } else {
            // General API surface layer
            if full_spec_count >= contract.min_full_spec_fns && weak_functions.is_empty() {
                (true, format!("{full_spec_count}/{} `full_spec` pub fns verified", contract.min_full_spec_fns))
            } else {
                (false, format!("{full_spec_count}/{} `full_spec` pub fns", contract.min_full_spec_fns))
            }
        };

        if sat {
            layers_satisfied += 1;
        }
        layer_statuses.push(LayerStatus {
            id: layer.id.to_string(),
            label: layer.label.to_string(),
            description: layer.description.to_string(),
            satisfied: sat,
            evidence: ev,
        });
    }

    let layers_total = layer_statuses.len();
    let passed = blockers.is_empty() && layers_satisfied == layers_total;

    ContractEvaluation {
        target_id: target_id.to_string(),
        passed,
        layers_satisfied,
        layers_total,
        pub_fn_count,
        full_spec_count,
        min_full_spec_fns: contract.min_full_spec_fns,
        proved_theorems_count: proved_theorems.len(),
        min_proved_theorems: contract.min_proved_theorems,
        tests_passed,
        min_tests_passed: contract.min_tests_passed,
        layers: layer_statuses,
        blockers,
        weak_functions,
        proved_theorems,
    }
}

/// Format a target's Verification Contract cleanly for `/t/:id/agent.txt`.
pub fn format_contract_brief(target_id: &str, tier: &str) -> String {
    let c = contract_for_target(target_id, tier);
    let mut out = String::new();
    out.push_str(&format!(
        "REQUIRED VERIFICATION CONTRACT (SERVER-ENFORCED BY /api/desk/complete)\n\
         - Minimum payload-bound `full_spec` public functions: {}\n\
         - Minimum standalone proved AnTT theorems in `proofs/*.antt`: {}\n\
         - Minimum passing conformance tests (`#[test]`, verified in offline sandbox): {}\n\
         - Anti-cheating rules:\n\
           * NO `Ok _` or `Some _` wildcards on non-unit `Result<T, E>` / `Option<T>` — bind and prove the returned payload value!\n\
           * NO vacuous `⊤` or one-sided `| Err _ ↦ ⊤` arms.\n\
           * NO nullary ground facts or trivial `= refl` tautologies as standalone theorems — theorems must be universally quantified over inputs and proved non-trivially.\n\
           * Partial stubs (e.g. header-only parsers or constant-byte wrappers) will be REJECTED (HTTP 422) by `/api/desk/complete` with a layer-by-layer checklist.\n\
         - Verification layers required ({} total):\n",
        c.min_full_spec_fns,
        c.min_proved_theorems,
        c.min_tests_passed,
        c.layers.len()
    ));
    for (idx, l) in c.layers.iter().enumerate() {
        out.push_str(&format!("  {}. [{}] {} — {}\n", idx + 1, l.id, l.label, l.description));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;

    fn make_tarball(files: &[(&str, &str)]) -> Vec<u8> {
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        {
            let mut builder = tar::Builder::new(&mut enc);
            for (path, content) in files {
                let bytes = content.as_bytes();
                let mut hdr = tar::Header::new_gnu();
                hdr.set_size(bytes.len() as u64);
                hdr.set_mode(0o644);
                hdr.set_cksum();
                builder.append_data(&mut hdr, path, bytes).unwrap();
            }
            builder.finish().unwrap();
        }
        enc.finish().unwrap()
    }

    #[test]
    fn rejects_libpng_header_stub_with_ok_wildcard() {
        let tb = make_tarball(&[
            (
                "src/lib.rt",
                r#"
#[total]
pub fn check_signature(buf: &[u8]) -> Result<(), Error>
    ensures { elim result [ | Ok _ ↦ has_png_sig buf.now ≡ true | Err _ ↦ has_png_sig buf.now ≡ false ] }
{ Ok(()) }

#[total]
pub fn parse_ihdr(buf: &[u8]) -> Result<Header, Error>
    ensures { elim result [ | Ok _ ↦ ihdr_data_valid buf.now ≡ true | Err _ ↦ ihdr_data_valid buf.now ≡ false ] }
{ Err(Error::InvalidIhdr) }
"#,
            ),
            (
                "specs/Lib.antt",
                "abbrev pub has_png_sig : List ℕ → Bool\nhas_png_sig buf = eqb (length buf) 8\n\nabbrev pub ihdr_data_valid : List ℕ → Bool\nihdr_data_valid buf = eqb (length buf) 13\n",
            ),
        ]);

        let eval = evaluate_tarball_against_contract("libpng", "subsystem", &tb, 3);
        assert!(!eval.passed, "3-fn header stub must NOT pass libpng contract");
        assert_eq!(eval.full_spec_count, 1, "parse_ihdr with Ok _ must be rejected as weak");
        assert_eq!(eval.weak_functions.len(), 1);
        assert!(eval.layers_satisfied < 3);
        assert!(eval.blockers.iter().any(|b| b.contains("payload-ignoring")));
        assert!(eval.blockers.iter().any(|b| b.contains("standalone AnTT theorems")));
    }

    #[test]
    fn rejects_rg_rattle_two_fn_stub() {
        let tb = make_tarball(&[(
            "src/lib.rt",
            r#"
pub fn newline_byte() -> u8 ensures { result ≡ 10 } { 10 }
pub fn count_lines(text: &[u8]) -> usize ensures { result ≡ line_count_spec text.now } { 0 }
"#,
        )]);
        let eval = evaluate_tarball_against_contract("rg_rattle", "library", &tb, 2);
        assert!(!eval.passed);
        assert!(eval.blockers.iter().any(|b| b.contains("API coverage too small")));
    }

    #[test]
    fn rejects_x86_assembler_constant_stub_and_refl_theorems() {
        let tb = make_tarball(&[
            (
                "src/lib.rt",
                r#"
pub fn assemble_ret() -> Vec<u8> ensures { result ≡ [ 0xC3 ] } { vec![0xC3] }
pub fn assemble_nop() -> Vec<u8> ensures { result ≡ [ 0x90 ] } { vec![0x90] }
pub fn assemble_push_rax() -> Vec<u8> ensures { result ≡ [ 0x50 ] } { vec![0x50] }
pub fn assemble_pop_rax() -> Vec<u8> ensures { result ≡ [ 0x58 ] } { vec![0x58] }
pub fn assemble_syscall() -> Vec<u8> ensures { result ≡ [ 0x0F, 0x05 ] } { vec![0x0F, 0x05] }
pub fn assemble_mov_rax_imm(reg: u8, imm: u32) -> Vec<u8> ensures { result ≡ [ 0xF8 ] } { vec![0xF8] }
pub fn assemble_mov_rmem_r(reg: u8) -> Vec<u8> ensures { result ≡ [ 0xCB, reg ] } { vec![0xCB, reg] }
pub fn assemble_call_rel32(off: u32) -> Vec<u8> ensures { result ≡ [ 0xE8 ] } { vec![0xE8] }
"#,
            ),
            (
                "proofs/Lib.antt",
                r#"
pub soundness_ret : length ret_spec ≡ 1 × all_bytes_valid ret_spec ≡ true
soundness_ret = grind_qf

pub round_trip_ret : ret_spec ≡ [ 0xC3 ]
round_trip_ret = refl

pub round_trip_call_rel32 : (target : ℕ) → (target < 2 ^ 32) → call_rel32_spec target ≡ [ 0xE8 ]
round_trip_call_rel32 target _ = refl
"#,
            ),
        ]);
        let eval = evaluate_tarball_against_contract("x86_assembler", "subsystem", &tb, 8);
        assert!(!eval.passed, "constant-byte x86 stub with refl theorems must be rejected");
        assert_eq!(eval.proved_theorems_count, 0, "nullary & refl theorems must not count");
        assert!(eval.layers_satisfied <= 1);
    }
}
