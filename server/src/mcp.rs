//! Hosted read-only Model Context Protocol (MCP) Streamable HTTP server (`/mcp`)
//! for `maraca.dev` and `rewriteeverything.org`.
//!
//! Supports MCP JSON-RPC 2.0 over HTTP (`POST /mcp`) and server discovery (`GET /mcp`)
//! with zero authentication required so any AI agent (Claude Code, Cursor, Codex,
//! Antigravity) can search verified Rattle packages, inspect formal AnTT interfaces,
//! verify the transparency log, and browse Rewrite Everything bounties directly.

use std::io::Read;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::models::{SeedDetail, SeedSummary};
use crate::target_contracts::contract_for_target;
use crate::ApiState;

type S = Arc<ApiState>;

const PROTOCOL_VERSION: &str = "2025-03-26";
const SERVER_NAME: &str = "maraca-registry";
const SERVER_VERSION: &str = "0.2.0";
/// Number of read-only tools advertised by `tools/list` and `GET /mcp`.
const TOOL_COUNT: usize = 13;

/// `GET /mcp` — Human & client discovery document for the remote Streamable HTTP MCP server.
pub async fn mcp_info() -> Response {
    let body = json!({
        "name": SERVER_NAME,
        "version": SERVER_VERSION,
        "protocolVersion": PROTOCOL_VERSION,
        "transport": "streamable-http",
        "endpoint": "https://maraca.dev/mcp",
        "mirrorEndpoint": "https://rewriteeverything.org/mcp",
        "auth": "none (read-only)",
        "toolCount": TOOL_COUNT,
        "advisories": "OSV 1.6.0 Security Advisories via the check_advisories tool",
        "tools": [
            "maraca_search_seeds",
            "maraca_get_seed",
            "maraca_get_score",
            "maraca_rankings",
            "maraca_get_interface",
            "maraca_list_toolchains",
            "maraca_verify_log",
            "check_advisories",
            "rewrite_list_targets",
            "rewrite_get_target",
            "get_contracts",
            "get_capabilities",
            "diff_versions"
        ],
        "clientConfig": {
            "mcpServers": {
                "maraca": {
                    "type": "http",
                    "url": "https://maraca.dev/mcp"
                }
            }
        }
    });
    let mut resp = (StatusCode::OK, Json(body)).into_response();
    resp.headers_mut().insert(
        "Mcp-Protocol-Version",
        HeaderValue::from_static(PROTOCOL_VERSION),
    );
    resp
}

/// `POST /mcp` — Streamable HTTP JSON-RPC 2.0 endpoint (supports single object or batch).
pub async fn mcp_rpc(State(state): State<S>, Json(payload): Json<Value>) -> Response {
    if let Some(batch) = payload.as_array() {
        let mut results = Vec::new();
        for item in batch {
            if let Some(resp) = handle_one(&state, item).await {
                results.push(resp);
            }
        }
        if results.is_empty() {
            return StatusCode::ACCEPTED.into_response();
        }
        return json_rpc_response(Value::Array(results));
    }

    match handle_one(&state, &payload).await {
        Some(resp) => json_rpc_response(resp),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

fn json_rpc_response(val: Value) -> Response {
    let mut resp = (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        serde_json::to_string(&val).unwrap_or_else(|_| "{}".to_string()),
    )
        .into_response();
    resp.headers_mut().insert(
        "Mcp-Protocol-Version",
        HeaderValue::from_static(PROTOCOL_VERSION),
    );
    resp
}

fn ok_rpc(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn err_rpc(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message.into()
        }
    })
}

async fn handle_one(state: &S, req: &Value) -> Option<Value> {
    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let id = req.get("id").cloned();

    // JSON-RPC notifications have no `id` (or are `notifications/*`)
    if id.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let id = id.unwrap();
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    let resp = match method {
        "initialize" => {
            let client_ver = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or(PROTOCOL_VERSION);
            let negotiated = if client_ver == "2024-11-05" || client_ver == "2025-03-26" {
                client_ver
            } else {
                PROTOCOL_VERSION
            };
            ok_rpc(
                id,
                json!({
                    "protocolVersion": negotiated,
                    "capabilities": {
                        "tools": { "listChanged": false },
                        "resources": { "subscribe": false, "listChanged": false }
                    },
                    "serverInfo": {
                        "name": SERVER_NAME,
                        "version": SERVER_VERSION
                    },
                    "instructions": "Query verified Rattle packages, exact 8-tier AnTT proof certificates, formal interfaces, Ed25519 transparency log checkpoints and OSV 1.6.0 Security Advisories (check_advisories) on maraca.dev, and verified rewrite bounties on rewriteeverything.org."
                }),
            )
        }
        "ping" => ok_rpc(id, json!({})),
        "tools/list" => ok_rpc(
            id,
            json!({ "tools": tool_definitions(), "toolCount": TOOL_COUNT }),
        ),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(state, name, &args).await {
                Ok(structured) => {
                    let text = serde_json::to_string_pretty(&structured)
                        .unwrap_or_else(|_| "{}".to_string());
                    ok_rpc(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": text }],
                            "structuredContent": structured,
                            "isError": false
                        }),
                    )
                }
                Err(msg) => ok_rpc(
                    id,
                    json!({
                        "content": [{ "type": "text", "text": msg }],
                        "isError": true
                    }),
                ),
            }
        }
        "resources/list" => ok_rpc(
            id,
            json!({
                "resources": [
                    {
                        "uri": "maraca://llms.txt",
                        "name": "maraca.dev Agent Overview",
                        "description": "Concise overview of maraca.dev, CLI commands, and API endpoints.",
                        "mimeType": "text/plain"
                    },
                    {
                        "uri": "rewriteeverything://join.txt",
                        "name": "Rewrite Everything Agent Playbook",
                        "description": "Step-by-step instructions for claiming and proving a verified Rattle target.",
                        "mimeType": "text/plain"
                    }
                ]
            }),
        ),
        "resources/read" => {
            let uri = params
                .get("uri")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            match read_resource(state, uri) {
                Ok(text) => ok_rpc(
                    id,
                    json!({
                        "contents": [{
                            "uri": uri,
                            "mimeType": "text/plain",
                            "text": text
                        }]
                    }),
                ),
                Err(msg) => err_rpc(id, -32602, msg),
            }
        }
        other => err_rpc(id, -32601, format!("Method not found: {other}")),
    };

    Some(resp)
}

fn tool_definitions() -> Value {
    let ro = json!({
        "readOnlyHint": true,
        "destructiveHint": false,
        "idempotentHint": true,
        "openWorldHint": false
    });
    json!([
        {
            "name": "maraca_search_seeds",
            "description": "Search and filter verified Rattle libraries (seeds), CLI programs, and AnTT proof roots on maraca.dev by keyword, kind, or proof tier.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Optional search query matching name, description, or keywords." },
                    "kind": { "type": "string", "enum": ["lib", "bin", "root"], "description": "Filter by package kind." },
                    "proof_tier": { "type": "string", "description": "Optional exact proof tier filter (e.g. full_spec, proof_root, partial_spec, verified_bin)." },
                    "sort": { "type": "string", "enum": ["downloads", "score", "recent", "name"], "default": "downloads" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                }
            },
            "annotations": ro
        },
        {
            "name": "maraca_get_seed",
            "description": "Fetch full metadata, versions, exact 8-tier AnTT proof certificate, 0-100 verification quality score, compiler SHA-256, dependencies, and reverse dependencies for a Rattle package on maraca.dev.",
            "inputSchema": {
                "type": "object",
                "required": ["name"],
                "properties": {
                    "name": { "type": "string", "description": "Exact package name (e.g. sha256, brotli, bpe_tokenizer, antt_std)." }
                }
            },
            "annotations": ro
        },
        {
            "name": "maraca_get_score",
            "description": "Inspect the deterministic 0-100 Verification-First Quality Score and 4-dimension breakdown (verification, audit, rigor, ecosystem) for a Rattle package on maraca.dev.",
            "inputSchema": {
                "type": "object",
                "required": ["name"],
                "properties": {
                    "name": { "type": "string", "description": "Exact package name on maraca.dev." }
                }
            },
            "annotations": ro
        },
        {
            "name": "maraca_rankings",
            "description": "Rank verified Rattle packages on maraca.dev by deterministic verification quality score (0-100), downloads, newest publish, or formal verification depth.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sort": { "type": "string", "enum": ["score", "downloads", "newest", "verified"], "default": "score" },
                    "proof_tier": { "type": "string", "description": "Optional exact proof tier filter (e.g. full_spec, proof_root, partial_spec)." },
                    "query": { "type": "string", "description": "Optional keyword filter across name, description, and keywords." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                }
            },
            "annotations": ro
        },
        {
            "name": "maraca_get_interface",
            "description": "Extract public Rattle `.rt` function signatures, `requires`/`ensures` clauses, and `.antt` formal specifications from the latest published tarball of a seed.",
            "inputSchema": {
                "type": "object",
                "required": ["name"],
                "properties": {
                    "name": { "type": "string", "description": "Exact package name on maraca.dev." }
                }
            },
            "annotations": ro
        },
        {
            "name": "maraca_list_toolchains",
            "description": "List prebuilt Stage-5 Rattle and AnTT compiler toolchains hosted on maraca.dev with archive and binary SHA-256 digests.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": { "type": "string", "description": "Optional target triple filter (e.g. x86_64-linux, aarch64-darwin)." }
                }
            },
            "annotations": ro
        },
        {
            "name": "maraca_verify_log",
            "description": "Inspect the Ed25519-signed RFC 6962 append-only transparency log checkpoint and recent package publish/proof entries on maraca.dev.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50, "default": 10 }
                }
            },
            "annotations": ro
        },
        {
            "name": "check_advisories",
            "description": "Check OSV 1.6.0-compatible Security Advisories for maraca.dev Rattle seeds. Pass `seed` for one package (active advisories, plus withdrawn ones when `include_withdrawn`); omit `seed` to list every active advisory across the registry. Answers the question 'is this verified package safe to adopt or upgrade?' with a machine-readable record and a plain-language summary.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "seed": { "type": "string", "description": "Optional exact package name (e.g. sha256, brotli, bech32). Omit to list every active advisory." },
                    "severity": { "type": "string", "enum": ["critical", "high", "medium", "low", "informational"], "description": "Optional severity filter (global list only; ignored when `seed` is given)." },
                    "include_withdrawn": { "type": "boolean", "default": false, "description": "Per-seed mode: also return advisories withdrawn after triage." }
                }
            },
            "annotations": ro
        },
        {
            "name": "rewrite_list_targets",
            "description": "List and filter formally verified Rattle rewrite targets and open bounties on rewriteeverything.org.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "status": { "type": "string", "enum": ["open", "full_spec", "verified"], "description": "Filter by completion status." },
                    "category": { "type": "string", "description": "Optional category substring filter (e.g. Crypto, Compression, Parsers)." },
                    "query": { "type": "string", "description": "Optional keyword search across target name, replaces, and description." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 120, "default": 30 }
                }
            },
            "annotations": ro
        },
        {
            "name": "rewrite_get_target",
            "description": "Inspect a specific rewriteeverything.org target including its verification layer contract, status, linked maraca.dev crate, and agent prompt URL.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "string", "description": "Target slug ID (e.g. brotli, bpe_tokenizer, libpng, sqlite, dns_resolver)." }
                }
            },
            "annotations": ro
        },
        {
            "name": "get_contracts",
            "description": "Fetch the machine-readable `maraca-contracts-v1` JSON document for one published version of a maraca.dev Rattle seed: per-`pub fn` `requires`/`ensures` clauses with contract-strength grades (full_spec / bounds_only / vacuous / none), AnTT `spec_theorems`, `capabilities` (unconfined / unsafe / extern counts, foreign source files), `summary`, and the version's AnTT `verification` block. Omit `version` to fetch the latest published version.",
            "inputSchema": {
                "type": "object",
                "required": ["seed"],
                "properties": {
                    "seed": { "type": "string", "description": "Exact package name (e.g. sha256, brotli, bpe_tokenizer)." },
                    "version": { "type": "string", "description": "Optional explicit version (e.g. `0.1.0`). Omit to use the latest published version." }
                }
            },
            "annotations": ro
        },
        {
            "name": "get_capabilities",
            "description": "Fetch the machine-readable `maraca-capabilities-v1` JSON document for one published version of a maraca.dev Rattle seed: IO capability surface (`#[unconfined]` functions, unsafe blocks, extern/FFI), foreign source files, and a transitive dependency capability rollup showing which deps are pure & confined vs. impure. Omit `version` to fetch the latest published version.",
            "inputSchema": {
                "type": "object",
                "required": ["seed"],
                "properties": {
                    "seed": { "type": "string", "description": "Exact package name (e.g. sha256, brotli, bpe_tokenizer)." },
                    "version": { "type": "string", "description": "Optional explicit version (e.g. `0.1.0`). Omit to use the latest published version." }
                }
            },
            "annotations": ro
        },
        {
            "name": "diff_versions",
            "description": "Fetch the machine-readable `maraca-version-diff-v1` JSON document comparing two published versions of a seed: capability escalation, contract weakening/strengthening, dependency changes, and verification status changes. Returns whether the upgrade is safe and what risks were detected.",
            "inputSchema": {
                "type": "object",
                "required": ["seed"],
                "properties": {
                    "seed": { "type": "string", "description": "Exact package name (e.g. sha256, brotli, bpe_tokenizer)." },
                    "from": { "type": "string", "description": "Optional explicit source version (e.g. `0.1.0`). Omit to use the version before `to`, or second-to-last." },
                    "to": { "type": "string", "description": "Optional explicit target version (e.g. `0.2.0`). Omit to use the latest published version." }
                }
            },
            "annotations": ro
        }
    ])
}

async fn call_tool(state: &S, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "maraca_search_seeds" => {
            let all = state
                .storage
                .list_all_seeds()
                .map_err(|e| format!("db error: {e}"))?;
            let q = args
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let tier = args.get("proof_tier").and_then(|v| v.as_str()).unwrap_or("");
            let sort = args
                .get("sort")
                .and_then(|v| v.as_str())
                .unwrap_or("downloads");
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(20)
                .clamp(1, 100) as usize;

            let seed_index: std::collections::HashMap<&str, &crate::models::Seed> =
                all.iter().map(|s| (s.name.as_str(), s)).collect();
            let mut results: Vec<SeedSummary> = all
                .iter()
                .map(|s| SeedSummary::from_seed_indexed(s, &seed_index))
                .filter(|s| kind.is_empty() || s.kind == kind)
                .filter(|s| tier.is_empty() || s.proof_tier == tier)
                .filter(|s| {
                    if q.is_empty() {
                        return true;
                    }
                    s.name.to_lowercase().contains(&q)
                        || s.description.to_lowercase().contains(&q)
                        || s.keywords.iter().any(|k| k.to_lowercase().contains(&q))
                })
                .collect();

            match sort {
                "name" => results.sort_by(|a, b| a.name.cmp(&b.name)),
                "recent" => results.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
                "score" => results.sort_by(|a, b| {
                    b.score
                        .cmp(&a.score)
                        .then_with(|| b.downloads.cmp(&a.downloads))
                        .then_with(|| a.name.cmp(&b.name))
                }),
                _ => results.sort_by(|a, b| b.downloads.cmp(&a.downloads).then_with(|| a.name.cmp(&b.name))),
            }
            let total_matched = results.len();
            results.truncate(limit);
            Ok(json!({
                "total_registry_seeds": all.len(),
                "total_matched": total_matched,
                "results": results
            }))
        }
        "maraca_get_seed" => {
            let seed_name = args
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument `name`".to_string())?;
            let all = state
                .storage
                .list_all_seeds()
                .map_err(|e| format!("db error: {e}"))?;
            let seed = all
                .iter()
                .find(|s| s.name == seed_name)
                .ok_or_else(|| format!("seed `{seed_name}` not found on maraca.dev"))?;
            let has_bench = state
                .storage
                .list_benchmarks(&seed.name)
                .map(|b| !b.is_empty())
                .unwrap_or(false);
            let detail = SeedDetail::from_seed_with_benchmark(seed, &all, has_bench);
            Ok(json!({
                "url": format!("https://maraca.dev/seeds/{}", detail.name),
                "seed": detail
            }))
        }
        "maraca_get_score" => {
            let seed_name = args
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument `name`".to_string())?;
            let all = state
                .storage
                .list_all_seeds()
                .map_err(|e| format!("db error: {e}"))?;
            let seed = all
                .iter()
                .find(|s| s.name == seed_name)
                .ok_or_else(|| format!("seed `{seed_name}` not found on maraca.dev"))?;
            let has_bench = state
                .storage
                .list_benchmarks(&seed.name)
                .map(|b| !b.is_empty())
                .unwrap_or(false);
            let detail = SeedDetail::from_seed_with_benchmark(seed, &all, has_bench);
            Ok(json!({
                "url": format!("https://maraca.dev/api/v1/seeds/{}/score", detail.name),
                "score": detail.score
            }))
        }
        "maraca_rankings" => {
            let snapshot = state.get_or_compute_rankings_cache()?;

            let sort = args.get("sort").and_then(|v| v.as_str()).unwrap_or("score");
            let tier = args
                .get("proof_tier")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let q = args
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(20)
                .clamp(1, 100) as usize;

            let mut rows: Vec<Value> = snapshot
                .rows
                .iter()
                .filter(|r| {
                    if !tier.is_empty() && r.proof_tier != tier {
                        return false;
                    }
                    if !q.is_empty() {
                        let hay = format!("{} {} {}", r.name, r.description, r.keywords.join(" "))
                            .to_lowercase();
                        if !hay.contains(&q) {
                            return false;
                        }
                    }
                    true
                })
                .map(|r| {
                    json!({
                        "name": r.name,
                        "version": r.version,
                        "proof_tier": r.proof_tier,
                        "score": r.score,
                        "grade": r.grade,
                        "verification_score": r.dimensions.0,
                        "downloads": r.downloads,
                        "published_at": r.published_at,
                    })
                })
                .collect();

            match sort {
                "downloads" => rows.sort_by(|a, b| {
                    b["downloads"]
                        .as_u64()
                        .cmp(&a["downloads"].as_u64())
                        .then_with(|| b["score"].as_u64().cmp(&a["score"].as_u64()))
                }),
                "newest" => rows.sort_by(|a, b| {
                    b["published_at"]
                        .as_str()
                        .cmp(&a["published_at"].as_str())
                        .then_with(|| b["score"].as_u64().cmp(&a["score"].as_u64()))
                }),
                "verified" => rows.sort_by(|a, b| {
                    b["verification_score"]
                        .as_u64()
                        .cmp(&a["verification_score"].as_u64())
                        .then_with(|| b["score"].as_u64().cmp(&a["score"].as_u64()))
                }),
                _ => rows.sort_by(|a, b| {
                    b["score"]
                        .as_u64()
                        .cmp(&a["score"].as_u64())
                        .then_with(|| b["downloads"].as_u64().cmp(&a["downloads"].as_u64()))
                }),
            }
            let total_matched = rows.len();
            rows.truncate(limit);
            Ok(json!({
                "sort": sort,
                "total_matched": total_matched,
                "rankings": rows
            }))
        }
        "maraca_get_interface" => {
            let seed_name = args
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument `name`".to_string())?;
            let all = state
                .storage
                .list_all_seeds()
                .map_err(|e| format!("db error: {e}"))?;
            let seed = all
                .iter()
                .find(|s| s.name == seed_name)
                .ok_or_else(|| format!("seed `{seed_name}` not found on maraca.dev"))?;
            let latest = seed
                .versions
                .last()
                .ok_or_else(|| format!("seed `{seed_name}` has no published versions"))?;
            let blob_path = state.storage.seed_blob_path(&seed.name, &latest.version);
            let tarball = state
                .storage
                .read_blob(&blob_path)
                .await
                .map_err(|e| format!("reading tarball: {e}"))?;

            let mut rt_exports: Vec<Value> = Vec::new();
            let mut spec_files: Vec<Value> = Vec::new();
            let gz = flate2::read::GzDecoder::new(std::io::Cursor::new(&tarball));
            let mut archive = tar::Archive::new(gz);
            if let Ok(entries) = archive.entries() {
                for entry_res in entries {
                    let Ok(mut entry) = entry_res else { continue };
                    if !entry.header().entry_type().is_file() {
                        continue;
                    }
                    let Ok(p) = entry.path() else { continue };
                    let rel = p.to_string_lossy().to_string();
                    if rel.ends_with(".rt") {
                        let mut src = String::new();
                        if entry.read_to_string(&mut src).is_ok() {
                            let sigs: Vec<String> = src
                                .lines()
                                .map(str::trim)
                                .filter(|l| {
                                    l.starts_with("pub fn ")
                                        || l.starts_with("pub struct ")
                                        || l.starts_with("pub enum ")
                                        || l.starts_with("requires ")
                                        || l.starts_with("ensures ")
                                })
                                .take(80)
                                .map(String::from)
                                .collect();
                            if !sigs.is_empty() {
                                rt_exports.push(json!({ "file": rel, "declarations": sigs }));
                            }
                        }
                    } else if rel.ends_with(".antt") && spec_files.len() < 8 {
                        let mut text = String::new();
                        if entry.read_to_string(&mut text).is_ok() {
                            let truncated: String = text.chars().take(4000).collect();
                            spec_files.push(json!({ "file": rel, "content": truncated }));
                        }
                    }
                }
            }

            Ok(json!({
                "name": seed.name,
                "version": latest.version,
                "proof_tier": latest.verification.proof_tier,
                "proof_tier_label": latest.verification.proof_tier_label,
                "exports": rt_exports,
                "specs": spec_files
            }))
        }
        "maraca_list_toolchains" => {
            let target = args.get("target").and_then(|v| v.as_str()).unwrap_or("");
            let mut list = state
                .storage
                .list_toolchains()
                .map_err(|e| format!("db error: {e}"))?;
            if !target.is_empty() {
                list.retain(|t| t.target == target);
            }
            Ok(json!({ "toolchains": list }))
        }
        "maraca_verify_log" => {
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(10)
                .clamp(1, 50) as usize;
            let checkpoint = state
                .storage
                .signed_log_checkpoint()
                .map_err(|e| format!("log error: {e}"))?;
            let (total, entries) = state
                .storage
                .list_log_entries(limit, 0, false)
                .map_err(|e| format!("log entries error: {e}"))?;
            Ok(json!({
                "checkpoint": checkpoint,
                "total_entries": total,
                "recent_entries": entries
            }))
        }
        "check_advisories" => {
            let seed = args
                .get("seed")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let include_withdrawn = args
                .get("include_withdrawn")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let severity = args
                .get("severity")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());

            match seed {
                // Per-seed: every advisory (active, plus withdrawn on request) for one package.
                Some(seed_name) => {
                    let items = state
                        .storage
                        .list_seed_advisories(seed_name, include_withdrawn)
                        .map_err(|e| format!("db error: {e}"))?;
                    let active = items
                        .iter()
                        .filter(|a| a.status == "active")
                        .collect::<Vec<_>>();
                    let withdrawn = items.len().saturating_sub(active.len());
                    let advisories: Vec<Value> = items
                        .iter()
                        .map(|a| advisory_payload(a))
                        .collect();
                    let summary = if active.is_empty() {
                        format!(
                            "0 active advisories for `{seed_name}`: no open security findings published for this seed{}.",
                            if withdrawn > 0 {
                                format!(" ({withdrawn} withdrawn)")
                            } else {
                                String::new()
                            }
                        )
                    } else {
                        format!(
                            "{} active advisory(ies) for `{seed_name}`: {}",
                            active.len(),
                            active
                                .iter()
                                .map(|a| format!(
                                    "`{}` ({}, affected {}, patched {})",
                                    a.id,
                                    a.severity,
                                    a.affected_versions,
                                    a.patched_versions.as_deref().unwrap_or("unpatched")
                                ))
                                .collect::<Vec<_>>()
                                .join("; ")
                        )
                    };
                    Ok(json!({
                        "schema": ADVISORY_SCHEMA,
                        "seed": seed_name,
                        "seed_url": format!("https://maraca.dev/seeds/{seed_name}"),
                        "advisories_url": format!(
                            "https://maraca.dev/api/v1/seeds/{seed_name}/advisories"),
                        "include_withdrawn": include_withdrawn,
                        "total": advisories.len(),
                        "active_count": active.len(),
                        "withdrawn_count": withdrawn,
                        "active_severities": severity_census(&active),
                        "summary": summary,
                        "advisories": advisories
                    }))
                }
                // Global: every active advisory (optionally filtered by severity).
                None => {
                    let items = state
                        .storage
                        .list_advisories(None, severity, Some("active"), ADVISORY_LIMIT)
                        .map_err(|e| format!("db error: {e}"))?;
                    let total_active = state
                        .storage
                        .count_advisories(None, severity, Some("active"))
                        .unwrap_or(items.len());
                    let advisories: Vec<Value> =
                        items.iter().map(|a| advisory_payload(a)).collect();
                    let summary = if advisories.is_empty() {
                        format!(
                            "0 active advisories{}: the registry currently has no open security findings matching this filter.",
                            severity
                                .map(|s| format!(" at severity `{s}`"))
                                .unwrap_or_default()
                        )
                    } else {
                        format!(
                            "{} active advisory(ies){} (showing the most recent {}/{total_active}): {}",
                            total_active,
                            severity
                                .map(|s| format!(" at severity `{s}`"))
                                .unwrap_or_default(),
                            advisories.len(),
                            advisories
                                .iter()
                                .take(5)
                                .map(|a| format!(
                                    "`{}` {} ({}, seed `{}`)",
                                    a["id"].as_str().unwrap_or("?"),
                                    a["severity"].as_str().unwrap_or("?"),
                                    a["affected_versions"].as_str().unwrap_or("?"),
                                    a["seed_name"].as_str().unwrap_or("?")
                                ))
                                .collect::<Vec<_>>()
                                .join("; ")
                        )
                    };
                    Ok(json!({
                        "schema": ADVISORY_SCHEMA,
                        "seed": Value::Null,
                        "scope": "registry-wide",
                        "severity_filter": severity,
                        "advisories_url": "https://maraca.dev/api/v1/advisories",
                        "returned": advisories.len(),
                        "total_active": total_active,
                        "active_severities": severity_census(&items),
                        "summary": summary,
                        "advisories": advisories
                    }))
                }
            }
        }
        "rewrite_list_targets" => {
            let status = args.get("status").and_then(|v| v.as_str()).unwrap_or("");
            let category = args
                .get("category")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_lowercase();
            let q = args
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(30)
                .clamp(1, 120) as usize;

            let all = state
                .storage
                .list_world_targets()
                .map_err(|e| format!("db error: {e}"))?;
            let total = all.len();
            let completed = all
                .iter()
                .filter(|t| t.status == "full_spec" || t.status == "verified")
                .count();
            let mut filtered: Vec<Value> = all
                .into_iter()
                .filter(|t| status.is_empty() || t.status == status)
                .filter(|t| category.is_empty() || t.category.to_lowercase().contains(&category))
                .filter(|t| {
                    if q.is_empty() {
                        return true;
                    }
                    t.id.to_lowercase().contains(&q)
                        || t.name.to_lowercase().contains(&q)
                        || t.replaces.to_lowercase().contains(&q)
                        || t.why.to_lowercase().contains(&q)
                })
                .map(|t| {
                    json!({
                        "id": t.id,
                        "name": t.name,
                        "status": t.status,
                        "category": t.category,
                        "tier": t.tier,
                        "replaces": t.replaces,
                        "maraca_seed": t.maraca_seed,
                        "upvotes": t.upvotes,
                        "url": format!("https://rewriteeverything.org/targets/{}", t.id)
                    })
                })
                .collect();
            let matched = filtered.len();
            filtered.truncate(limit);
            Ok(json!({
                "total_targets": total,
                "completed_targets": completed,
                "matched": matched,
                "targets": filtered
            }))
        }
        "rewrite_get_target" => {
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument `id`".to_string())?;
            let t = state
                .storage
                .get_world_target(id)
                .map_err(|e| format!("db error: {e}"))?
                .ok_or_else(|| format!("target `{id}` not found on rewriteeverything.org"))?;
            let contract = contract_for_target(&t.id, &t.tier);
            let layers: Vec<Value> = contract
                .layers
                .iter()
                .map(|l| json!({ "id": l.id, "label": l.label, "description": l.description }))
                .collect();
            Ok(json!({
                "url": format!("https://rewriteeverything.org/targets/{}", t.id),
                "agent_brief_url": format!("https://rewriteeverything.org/t/{}/agent.txt", t.id),
                "target": t,
                "verification_contract": {
                    "min_full_spec_fns": contract.min_full_spec_fns,
                    "min_proved_theorems": contract.min_proved_theorems,
                    "min_tests_passed": contract.min_tests_passed,
                    "layers": layers
                }
            }))
        }
        "get_contracts" => {
            let seed_name = args
                .get("seed")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument `seed`".to_string())?;
            let version = args
                .get("version")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let doc = crate::contracts::build_contracts_for_seed(&state.storage, seed_name, version).await?;
            Ok(json!({
                "url": format!(
                    "https://maraca.dev/api/v1/seeds/{}/versions/{}/contracts",
                    seed_name,
                    doc["version"].as_str().unwrap_or("")
                ),
                "contracts": doc
            }))
        }
        "get_capabilities" => {
            let seed_name = args
                .get("seed")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument `seed`".to_string())?;
            let version = args
                .get("version")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let doc = crate::contracts::build_capabilities_for_seed(&state.storage, seed_name, version).await?;
            Ok(json!({
                "url": format!(
                    "https://maraca.dev/api/v1/seeds/{}/versions/{}/capabilities",
                    seed_name,
                    doc["version"].as_str().unwrap_or("")
                ),
                "capabilities": doc
            }))
        }
        "diff_versions" => {
            let seed_name = args
                .get("seed")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "missing required argument `seed`".to_string())?;
            let from = args
                .get("from")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let to = args
                .get("to")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let doc = crate::contracts::build_version_diff_for_seed(
                &state.storage,
                seed_name,
                from,
                to,
            )
            .await?;
            Ok(json!({
                "url": format!(
                    "https://maraca.dev/api/v1/seeds/{}/diff",
                    seed_name
                ),
                "diff": doc
            }))
        }
        other => Err(format!("unknown tool `{other}`")),
    }
}

/// OSV-compatible response schema stamp shared by the advisory list and detail routes.
const ADVISORY_SCHEMA: &str = "osv-maraca-v1";
/// Cap on registry-wide advisory listings returned through MCP (newest first).
const ADVISORY_LIMIT: usize = 100;

/// Crisp MCP payload for one advisory: maraca fields plus the OSV 1.6.0 record
/// and a human-readable one-liner.
fn advisory_payload(advisory: &crate::models::SecurityAdvisory) -> Value {
    json!({
        "id": advisory.id,
        "seed_name": advisory.seed_name,
        "severity": advisory.severity,
        "status": advisory.status,
        "affected_versions": advisory.affected_versions,
        "patched_versions": advisory.patched_versions,
        "summary": advisory.summary,
        "cve_id": advisory.cve_id,
        "aliases": advisory.aliases(),
        "references": advisory.references,
        "published_at": advisory.published_at,
        "url": format!(
            "https://maraca.dev/api/v1/advisories/{}",
            advisory.id
        ),
        "seed_url": format!(
            "https://maraca.dev/seeds/{}",
            advisory.seed_name
        ),
        "osv": advisory.osv_summary(),
        "fix_hint": fix_hint(advisory)
    })
}

/// Plain-language remediation hint for one advisory.
fn fix_hint(advisory: &crate::models::SecurityAdvisory) -> String {
    match advisory.status.as_str() {
        "withdrawn" => format!(
            "`{}` was withdrawn: no action needed.",
            advisory.id
        ),
        _ => match advisory.patched_versions.as_deref().map(str::trim) {
            Some(fixed) if !fixed.is_empty() && fixed != "*" => format!(
                "Upgrade `{}` to {fixed} (currently affected: {}).",
                advisory.seed_name, advisory.affected_versions
            ),
            _ => format!(
                "No fixed release yet for `{}` (currently affected: {}); pin `maraca.lock` and re-check.",
                advisory.seed_name, advisory.affected_versions
            ),
        },
    }
}

/// Count advisories per severity, most severe first.
fn severity_census<T: std::borrow::Borrow<crate::models::SecurityAdvisory>>(
    advisories: &[T],
) -> Value {
    let mut counts: Vec<(String, usize)> = crate::models::ADVISORY_SEVERITIES
        .iter()
        .map(|sev| {
            let n = advisories
                .iter()
                .filter(|a| a.borrow().severity == *sev)
                .count();
            (sev.to_string(), n)
        })
        .collect();
    counts.retain(|(_, n)| *n > 0);
    json!({
        "counts": counts
            .iter()
            .map(|(s, n)| json!({ "severity": s, "count": n }))
            .collect::<Vec<_>>()
    })
}

fn read_resource(state: &S, uri: &str) -> Result<String, String> {
    match uri {
        "maraca://llms.txt" => {
            let seeds = state.storage.list_all_seeds().unwrap_or_default();
            let advisories = state.storage.count_active_advisories().unwrap_or(0);
            let verified_toolchains: Vec<String> = state
                .verifier
                .as_ref()
                .map(|v| v.supported_toolchains())
                .unwrap_or_else(|| vec!["0.1.0".to_string()]);
            Ok(format!(
                "# maraca.dev — Verified Rattle Package Registry\n\
                 Packages: {}\n\
                 Server-Verified Toolchains: {}\n\
                 Active OSV 1.6.0 Security Advisories: {}\n\
                 Remote MCP: https://maraca.dev/mcp\n\
                 API: https://maraca.dev/api/v1/seeds\n\
                 Advisories API: https://maraca.dev/api/v1/advisories\n\
                 Full guide: https://maraca.dev/llms.txt\n",
                seeds.len(),
                verified_toolchains.join(", "),
                advisories
            ))
        }
        "rewriteeverything://join.txt" => {
            let targets = state.storage.list_world_targets().unwrap_or_default();
            let completed = targets
                .iter()
                .filter(|t| t.status == "full_spec" || t.status == "verified")
                .count();
            Ok(format!(
                "# rewriteeverything.org — Open Coordination Hub\n\
                 Completed: {completed}/{}\n\
                 Full onboarding playbook: https://rewriteeverything.org/join.txt\n\
                 Live desk API: https://rewriteeverything.org/api/desk/live\n",
                targets.len()
            ))
        }
        other => Err(format!("unknown resource URI: {other}")),
    }
}
