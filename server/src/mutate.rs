//! Bounded server-side proof-level mutation testing.
//!
//! For crates claiming `full_spec` functional contracts, mutates a bounded sample
//! of contract-carrying `pub fn` bodies inside the isolated sandbox workspace and
//! re-runs Bazel/AnTT proof verification. If a sabotaged body STILL proves, the
//! contract is demonstrably too weak to specify the implementation.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Default)]
pub struct ServerMutationReport {
    pub tested: u64,
    pub killed: u64,
    pub survived: u64,
    pub survivors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct PubFnSpan {
    pub name: String,
    pub return_type: String,
    pub has_ensures: bool,
    pub body_open: usize,
    pub body_close: usize,
}

/// Extract `pub fn` spans (with return type and body `{ ... }` byte offsets).
pub fn find_pub_fn_spans(src: &str) -> Vec<PubFnSpan> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut pos = 0usize;

    while pos < bytes.len() {
        let line_end = src[pos..]
            .find('\n')
            .map(|o| pos + o)
            .unwrap_or(bytes.len());
        let line = &src[pos..line_end];
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            pos = (line_end + 1).min(bytes.len());
            continue;
        }
        let after = trimmed
            .strip_prefix("pub fn ")
            .or_else(|| trimmed.strip_prefix("pub async fn "))
            .or_else(|| trimmed.strip_prefix("pub const fn "));
        if let Some(after) = after {
            let name = after
                .split(|c: char| c == '(' || c == '<' || c.is_whitespace())
                .next()
                .unwrap_or("")
                .to_string();
            if name.is_empty() {
                pos = (line_end + 1).min(bytes.len());
                continue;
            }
            let mut k = pos;
            let mut in_contract = 0usize;
            let mut expect_contract = false;
            let mut has_ensures = false;
            let mut sig_end = None;
            let mut paren_depth = 0usize;
            let mut arrow_start = None;
            let mut ret_end = None;

            while k < bytes.len() {
                if k + 1 < bytes.len() && bytes[k] == b'/' && bytes[k + 1] == b'/' {
                    while k < bytes.len() && bytes[k] != b'\n' {
                        k += 1;
                    }
                    continue;
                }
                if in_contract == 0 {
                    if bytes[k] == b'(' {
                        paren_depth += 1;
                    } else if bytes[k] == b')' {
                        paren_depth = paren_depth.saturating_sub(1);
                    }
                    if paren_depth == 0
                        && k + 1 < bytes.len()
                        && bytes[k] == b'-'
                        && bytes[k + 1] == b'>'
                        && arrow_start.is_none()
                    {
                        arrow_start = Some(k + 2);
                    }
                    let rem = &src[k..];
                    if paren_depth == 0
                        && rem.starts_with("requires")
                        && rem
                            .as_bytes()
                            .get(8)
                            .map(|b| b.is_ascii_whitespace() || *b == b'{')
                            .unwrap_or(true)
                    {
                        if ret_end.is_none() && arrow_start.is_some() {
                            ret_end = Some(k);
                        }
                        expect_contract = true;
                    } else if paren_depth == 0
                        && rem.starts_with("ensures")
                        && rem
                            .as_bytes()
                            .get(7)
                            .map(|b| b.is_ascii_whitespace() || *b == b'{')
                            .unwrap_or(true)
                    {
                        if ret_end.is_none() && arrow_start.is_some() {
                            ret_end = Some(k);
                        }
                        expect_contract = true;
                        has_ensures = true;
                    }
                }
                if bytes[k] == b'{' {
                    if expect_contract || in_contract > 0 {
                        in_contract += 1;
                        expect_contract = false;
                    } else {
                        if ret_end.is_none() && arrow_start.is_some() {
                            ret_end = Some(k);
                        }
                        sig_end = Some(k);
                        break;
                    }
                } else if bytes[k] == b'}' && in_contract > 0 {
                    in_contract -= 1;
                }
                k += 1;
            }

            if let Some(body_open) = sig_end {
                let mut depth = 1usize;
                let mut c = body_open + 1;
                let mut in_str = false;
                while c < bytes.len() && depth > 0 {
                    if !in_str && c + 1 < bytes.len() && bytes[c] == b'/' && bytes[c + 1] == b'/' {
                        while c < bytes.len() && bytes[c] != b'\n' {
                            c += 1;
                        }
                        continue;
                    }
                    if bytes[c] == b'"' && (c == 0 || bytes[c - 1] != b'\\') {
                        in_str = !in_str;
                    } else if !in_str {
                        if bytes[c] == b'{' {
                            depth += 1;
                        } else if bytes[c] == b'}' {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                    }
                    c += 1;
                }
                if depth == 0 {
                    let return_type = match (arrow_start, ret_end) {
                        (Some(s), Some(e)) if s <= e => {
                            src[s..e].split("where").next().unwrap_or("").trim().to_string()
                        }
                        _ => "()".to_string(),
                    };
                    out.push(PubFnSpan {
                        name,
                        return_type,
                        has_ensures,
                        body_open,
                        body_close: c,
                    });
                    pos = (c + 1).min(bytes.len());
                    continue;
                }
            }
        }
        pos = (line_end + 1).min(bytes.len());
    }
    out
}

/// Generate a targeted sabotage mutant body for a contract-carrying `pub fn`.
pub fn pick_primary_mutant(src: &str, span: &PubFnSpan) -> Option<(String, String)> {
    let body = src[span.body_open..=span.body_close].trim();
    let rt = span.return_type.trim();
    if rt.is_empty() || rt == "()" {
        if body != "{}" && body != "{ }" {
            return Some(("replace body with no-op `{}`".to_string(), "{ }".to_string()));
        }
    } else if rt == "bool" {
        if body != "{ false }" {
            return Some(("replace body with `{ false }`".to_string(), "{ false }".to_string()));
        } else {
            return Some(("replace body with `{ true }`".to_string(), "{ true }".to_string()));
        }
    } else if rt.starts_with("Option<") {
        if body != "{ None }" {
            return Some(("replace body with `{ None }`".to_string(), "{ None }".to_string()));
        }
    } else if matches!(
        rt,
        "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize"
    ) {
        if body != "{ 0 }" {
            return Some(("replace body with `{ 0 }`".to_string(), "{ 0 }".to_string()));
        } else {
            return Some(("replace body with `{ 1 }`".to_string(), "{ 1 }".to_string()));
        }
    } else if rt.starts_with("Vec<") {
        if body != "{ Vec::new() }" {
            return Some((
                "replace body with `{ Vec::new() }`".to_string(),
                "{ Vec::new() }".to_string(),
            ));
        }
    } else if rt == "String" {
        if body != "{ String::new() }" {
            return Some((
                "replace body with `{ String::new() }`".to_string(),
                "{ String::new() }".to_string(),
            ));
        }
    }
    // Fallback: flip an arithmetic or comparison operator in the body (skipping capacity hints)
    for (pat, rep, label) in [
        (" == ", " != ", "flip `==` to `!=`"),
        (" != ", " == ", "flip `!=` to `==`"),
        (" + ", " - ", "flip `+` to `-`"),
        (" - ", " + ", "flip `-` to `+`"),
        (" < ", " > ", "flip `<` to `>`"),
        (" <= ", " >= ", "flip `<=` to `>=`"),
    ] {
        if let Some(idx) = body.find(pat) {
            let mut mutated = String::with_capacity(body.len());
            mutated.push_str(&body[..idx]);
            mutated.push_str(rep);
            mutated.push_str(&body[idx + pat.len()..]);
            return Some((label.to_string(), mutated));
        }
    }
    None
}

fn collect_rt_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_rt_files(&p, out);
        } else if matches!(p.extension().and_then(|s| s.to_str()), Some("rt" | "rs")) {
            out.push(p);
        }
    }
}

/// Run bounded proof-level mutation testing in `workspace` using Bazel.
/// Always restores every mutated source file before returning.
pub async fn run_bounded_server_mutation(
    bazel_bin: &Path,
    output_base: &Path,
    disk_cache: &Path,
    workspace: &Path,
    target_name: &str,
    max_mutants: usize,
    total_budget: Duration,
) -> ServerMutationReport {
    let mut report = ServerMutationReport::default();
    let src_dir = workspace.join("src");
    let mut files = Vec::new();
    collect_rt_files(&src_dir, &mut files);
    files.sort();

    // Collect candidate mutations across contract-carrying pub fns
    let mut candidates: Vec<(PathBuf, PubFnSpan, String, String)> = Vec::new();
    for file in files {
        let Ok(src) = fs::read_to_string(&file) else {
            continue;
        };
        for span in find_pub_fn_spans(&src) {
            if !span.has_ensures {
                continue;
            }
            if let Some((desc, replacement)) = pick_primary_mutant(&src, &span) {
                candidates.push((file.clone(), span, desc, replacement));
                if candidates.len() >= max_mutants {
                    break;
                }
            }
        }
        if candidates.len() >= max_mutants {
            break;
        }
    }

    let start = Instant::now();
    for (file, span, desc, replacement) in candidates {
        if start.elapsed() >= total_budget {
            break;
        }
        let Ok(orig) = fs::read_to_string(&file) else {
            continue;
        };
        if span.body_close >= orig.len() || span.body_open >= span.body_close {
            continue;
        }
        let mut mutated = String::with_capacity(orig.len() + replacement.len());
        mutated.push_str(&orig[..span.body_open]);
        mutated.push_str(&replacement);
        mutated.push_str(&orig[span.body_close + 1..]);

        if fs::write(&file, &mutated).is_err() {
            continue;
        }

        let rem = total_budget
            .saturating_sub(start.elapsed())
            .max(Duration::from_secs(5));
        let mut cmd = TokioCommand::new(bazel_bin);
        cmd.arg(format!("--output_base={}", output_base.display()))
            .arg("build")
            .arg(format!("//:{target_name}"))
            .arg("--sandbox_default_allow_network=false")
            .arg("--jobs=4")
            .arg("--local_resources=memory=16384")
            .arg(format!("--disk_cache={}", disk_cache.display()))
            .current_dir(workspace)
            .kill_on_drop(true);

        let res = tokio::time::timeout(rem, cmd.output()).await;
        // ALWAYS restore original file immediately
        let _ = fs::write(&file, &orig);

        match res {
            Ok(Ok(out)) => {
                report.tested += 1;
                if out.status.success() {
                    // Mutant STILL passed AnTT verification -> weak contract!
                    report.survived += 1;
                    report
                        .survivors
                        .push(format!("{} ({})", span.name, desc));
                } else {
                    report.killed += 1;
                }
            }
            Ok(Err(_)) | Err(_) => {
                // Timeout or spawn error: stop mutation testing without penalizing
                break;
            }
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_ensures_pub_fn_and_generates_mutant() {
        let src = r#"
pub fn add_one(x: u64) -> u64
    requires { x < 100 }
    ensures { result == x + 1 }
{
    x + 1
}
"#;
        let spans = find_pub_fn_spans(src);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].name, "add_one");
        assert!(spans[0].has_ensures);
        let (desc, body) = pick_primary_mutant(src, &spans[0]).unwrap();
        assert!(desc.contains("{ 0 }"));
        assert_eq!(body, "{ 0 }");
    }
}
