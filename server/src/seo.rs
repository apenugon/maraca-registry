//! SEO & GEO (Generative Engine Optimization) server-side rendering,
//! dynamic `/robots.txt`, dynamic `/sitemap.xml`, and JSON-LD structured data
//! for both `maraca.dev` and `rewriteeverything.org`.

use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use axum::extract::{Path as AxumPath, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::models::{SecurityAdvisory, Seed, SeedDetail, WorldTargetRecord};
use crate::target_contracts::contract_for_target;
use crate::ApiState;

type S = Arc<ApiState>;

fn esc_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn esc_xml(s: &str) -> String {
    esc_html(s)
}

fn json_ld_tag(val: &serde_json::Value) -> String {
    let raw = serde_json::to_string(val).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace("</", "<\\/");
    format!("<script type=\"application/ld+json\">{safe}</script>")
}

fn xml_lastmod(ts: &str) -> Option<String> {
    let trimmed = ts.trim();
    if trimmed.len() >= 10
        && trimmed.as_bytes()[4] == b'-'
        && trimmed.as_bytes()[7] == b'-'
    {
        Some(trimmed[..10].to_string())
    } else {
        None
    }
}

fn plain_response(content_type: &'static str, body: String) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        body,
    )
        .into_response()
}

fn html_response(status: StatusCode, body: String) -> Response {
    (
        status,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=60"),
        ],
        body,
    )
        .into_response()
}

fn proof_tier_display(seed: &Seed) -> (&'static str, String) {
    let Some(latest) = seed.versions.last() else {
        return ("unproved", "Unproved".to_string());
    };
    let v = &latest.verification;
    let tier = if !v.proof_tier.is_empty() {
        v.proof_tier.as_str()
    } else if v.proved {
        "verified"
    } else {
        "unproved"
    };
    let label = if !v.proof_tier_label.is_empty() {
        v.proof_tier_label.clone()
    } else if v.proved {
        "Proved".to_string()
    } else {
        "Unproved".to_string()
    };
    let code = match tier {
        "full_spec" => "full_spec",
        "proof_root" => "proof_root",
        "verified_bin" => "verified_bin",
        "partial_spec" => "partial_spec",
        "partial_functional" => "partial_functional",
        "total_safe" => "total_safe",
        "memory_safe_io" => "memory_safe_io",
        "unproved_bin" => "unproved_bin",
        _ => "verified",
    };
    (code, label)
}

fn install_command_for(kind: &str, name: &str) -> String {
    match kind {
        "root" => format!("maraca add --root {name}"),
        "bin" => format!("maraca install {name}"),
        _ => format!("maraca add {name}"),
    }
}

/// Inject per-page SEO meta tags, JSON-LD, and crawlable semantic HTML inside
/// `<div id="app">...</div>` of `web/dist/index.html` so both crawlers (zero JS)
/// and interactive browsers (Elm hydration) get the ideal experience.
fn render_maraca_spa_html(
    web_dir: &str,
    status: StatusCode,
    title: &str,
    description: &str,
    canonical: &str,
    og_type: &str,
    noindex: bool,
    json_ld: &serde_json::Value,
    ssr_body: &str,
) -> Response {
    let index_path = Path::new(web_dir).join("index.html");
    let template = std::fs::read_to_string(&index_path).unwrap_or_else(|_| {
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>maraca.dev · Rattle Seed Registry</title>
  <meta name="description" content="Rattle package registry." />
</head>
<body>
  <div id="app"></div>
</body>
</html>"#
            .to_string()
    });

    let title_esc = esc_html(title);
    let desc_esc = esc_html(description);
    let canon_esc = esc_html(canonical);
    let robots_meta = if noindex {
        "\n  <meta name=\"robots\" content=\"noindex, follow\" />"
    } else {
        ""
    };
    let head_inject = format!(
        "<title>{title_esc}</title>\n  \
         <meta name=\"description\" content=\"{desc_esc}\" />\n  \
         <link rel=\"canonical\" href=\"{canon_esc}\" />{robots_meta}\n  \
         <meta property=\"og:site_name\" content=\"maraca.dev\" />\n  \
         <meta property=\"og:type\" content=\"{og_type}\" />\n  \
         <meta property=\"og:title\" content=\"{title_esc}\" />\n  \
         <meta property=\"og:description\" content=\"{desc_esc}\" />\n  \
         <meta property=\"og:url\" content=\"{canon_esc}\" />\n  \
         <meta name=\"twitter:card\" content=\"summary\" />\n  \
         <meta name=\"twitter:title\" content=\"{title_esc}\" />\n  \
         <meta name=\"twitter:description\" content=\"{desc_esc}\" />\n  \
         {}",
        json_ld_tag(json_ld)
    );

    // Replace existing <title>...</title> and <meta name="description" ... />
    let mut html = replace_tag_block(&template, "<title>", "</title>", &head_inject);
    html = strip_meta_description(&html);
    // Re-insert description is already in head_inject; strip only any leftover default one
    // (strip_meta_description removes only the original template line if still present).
    let app_marker = "<div id=\"app\"></div>";
    let ssr_div = format!("<div id=\"app\">{ssr_body}</div>");
    if html.contains(app_marker) {
        html = html.replacen(app_marker, &ssr_div, 1);
    }

    html_response(status, html)
}

fn replace_tag_block(src: &str, open: &str, close: &str, replacement: &str) -> String {
    if let Some(start) = src.find(open) {
        if let Some(end_rel) = src[start..].find(close) {
            let end = start + end_rel + close.len();
            let mut out = String::with_capacity(src.len() + replacement.len());
            out.push_str(&src[..start]);
            out.push_str(replacement);
            out.push_str(&src[end..]);
            return out;
        }
    }
    src.to_string()
}

/// Remove a second/duplicate `<meta name="description" ...>` tag from the static template
/// (keeps the first one injected via `head_inject`).
fn strip_meta_description(src: &str) -> String {
    let needle = "<meta name=\"description\"";
    let Some(first) = src.find(needle) else {
        return src.to_string();
    };
    let search_from = first + needle.len();
    let Some(second_rel) = src[search_from..].find(needle) else {
        return src.to_string();
    };
    let second = search_from + second_rel;
    let Some(close_rel) = src[second..].find('>') else {
        return src.to_string();
    };
    let end = second + close_rel + 1;
    let mut out = String::with_capacity(src.len());
    out.push_str(&src[..second]);
    out.push_str(&src[end..]);
    out
}

// =========================================================================
// maraca.dev SEO / GEO handlers
// =========================================================================

pub async fn maraca_robots_txt() -> Response {
    plain_response(
        "text/plain; charset=utf-8",
        "User-agent: *\n\
         Allow: /\n\
         Disallow: /api/v1/tokens\n\
         Disallow: /api/v1/auth/\n\
         Disallow: /api/v1/me\n\n\
         Sitemap: https://maraca.dev/sitemap.xml\n\
         # Agent discovery: https://maraca.dev/llms.txt\n\
         # Complete agent guide: https://maraca.dev/llms-full.txt\n\
         # Agent skill guide: https://maraca.dev/skill.md\n\
         # Remote MCP server (Streamable HTTP): https://maraca.dev/mcp\n"
            .to_string(),
    )
}

pub async fn maraca_sitemap_xml(State(state): State<S>) -> Response {
    let seeds = state.storage.list_all_seeds().unwrap_or_default();
    let mut xml = String::with_capacity(1024 + seeds.len() * 180);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");

    let static_urls = [
        ("https://maraca.dev/", "1.0", "hourly"),
        ("https://maraca.dev/why", "0.9", "weekly"),
        ("https://maraca.dev/seeds", "0.9", "hourly"),
        ("https://maraca.dev/rankings", "0.9", "hourly"),
        ("https://maraca.dev/benchmarks", "0.9", "hourly"),
        ("https://maraca.dev/crater", "0.9", "hourly"),
        ("https://maraca.dev/gold", "0.9", "daily"),
        ("https://maraca.dev/programs", "0.8", "daily"),
        ("https://maraca.dev/roots", "0.8", "daily"),
        ("https://maraca.dev/toolchains", "0.8", "weekly"),
        ("https://maraca.dev/log", "0.7", "hourly"),
        ("https://maraca.dev/docs", "0.8", "weekly"),
        ("https://maraca.dev/compare", "0.8", "weekly"),
        ("https://maraca.dev/llms.txt", "0.7", "daily"),
        ("https://maraca.dev/llms-full.txt", "0.7", "daily"),
        ("https://maraca.dev/skill.md", "0.7", "weekly"),
        ("https://maraca.dev/builder", "0.8", "weekly"),
    ];
    for (url, prio, freq) in static_urls {
        xml.push_str(&format!(
            "  <url><loc>{url}</loc><changefreq>{freq}</changefreq><priority>{prio}</priority></url>\n"
        ));
    }

    for seed in &seeds {
        let loc = format!("https://maraca.dev/seeds/{}", esc_xml(&seed.name));
        let (tier, _) = proof_tier_display(seed);
        let prio = if tier == "full_spec" || seed.downloads >= 10 {
            "0.8"
        } else {
            "0.7"
        };
        let lastmod_tag = xml_lastmod(&seed.updated_at)
            .map(|d| format!("<lastmod>{d}</lastmod>"))
            .unwrap_or_default();
        xml.push_str(&format!(
            "  <url><loc>{loc}</loc>{lastmod_tag}<changefreq>weekly</changefreq><priority>{prio}</priority></url>\n"
        ));
        let docs_loc = format!("https://maraca.dev/docs/{}", esc_xml(&seed.name));
        xml.push_str(&format!(
            "  <url><loc>{docs_loc}</loc>{lastmod_tag}<changefreq>weekly</changefreq><priority>0.6</priority></url>\n"
        ));
    }
    xml.push_str("</urlset>\n");
    plain_response("application/xml; charset=utf-8", xml)
}

pub async fn maraca_home_page(State(state): State<S>) -> Response {
    let mut seeds = state.storage.list_all_seeds().unwrap_or_default();
    let total_seeds = seeds.len();
    let full_spec_count = seeds
        .iter()
        .filter(|s| proof_tier_display(s).0 == "full_spec")
        .count();
    let total_dl = state.storage.total_downloads().unwrap_or(0);
    seeds.sort_by(|a, b| b.downloads.cmp(&a.downloads).then_with(|| a.name.cmp(&b.name)));

    let title = "maraca.dev — Verified Rattle Package Registry & Zero-Bazel Build System";
    let desc = format!(
        "Discover {total_seeds} Rattle seeds, programs, and AnTT proof roots ({full_spec_count} full_spec, {total_dl} downloads). Server-side Rattle/AnTT proof verification, exact 8-tier contract grading, Ed25519 transparency log, and prebuilt Stage-5 toolchains."
    );
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": "maraca.dev",
        "url": "https://maraca.dev/",
        "description": desc,
        "potentialAction": {
            "@type": "SearchAction",
            "target": "https://maraca.dev/api/v1/seeds?q={search_term_string}",
            "query-input": "required name=search_term_string"
        }
    });

    let mut list_html = String::with_capacity(4096);
    for s in seeds.iter().take(60) {
        let (_, tier_label) = proof_tier_display(s);
        let ver = s.versions.last().map(|v| v.version.as_str()).unwrap_or("0.1.0");
        list_html.push_str(&format!(
            "<li><a href=\"/seeds/{n}\">{n}</a> v{v} ({t}) — {d}</li>\n",
            n = esc_html(&s.name),
            v = esc_html(ver),
            t = esc_html(&tier_label),
            d = esc_html(&s.description),
        ));
    }
    let ssr_body = format!(
        "<main style=\"max-width:960px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <h1>maraca.dev — Verified Rattle Package Registry</h1>\
         <p>{desc_esc}</p>\
         <nav><a href=\"/seeds\">All Seeds ({total_seeds})</a> · \
         <a href=\"/programs\">Programs</a> · \
         <a href=\"/roots\">AnTT Roots</a> · \
         <a href=\"/toolchains\">Toolchains</a> · \
         <a href=\"/log\">Transparency Log</a> · \
         <a href=\"/docs\">Docs</a> · \
         <a href=\"/llms.txt\">llms.txt</a> · \
         <a href=\"/mcp\">MCP</a></nav>\
         <h2>Popular Verified Rattle Packages</h2>\
         <ul>{list_html}</ul>\
         </main>",
        desc_esc = esc_html(&desc)
    );

    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        &desc,
        "https://maraca.dev/",
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_seeds_list_page(State(state): State<S>) -> Response {
    render_maraca_collection(state, "lib", "/seeds", "Rattle Seeds (Verified Libraries) — maraca.dev",
        "Browse all formally verified Rattle library crates on maraca.dev with exact AnTT proof tiers, mutation kill rates, and compiler SHA-256 provenance.")
}

pub async fn maraca_programs_page(State(state): State<S>) -> Response {
    render_maraca_collection(state, "bin", "/programs", "Rattle CLI Programs — maraca.dev",
        "Installable Rattle binary programs verified on maraca.dev via `maraca install`.")
}

pub async fn maraca_roots_page(State(state): State<S>) -> Response {
    render_maraca_collection(state, "root", "/roots", "AnTT Proof Roots & Formal Libraries — maraca.dev",
        "Standalone AnTT dependent type theory proof roots and formal mathematical libraries on maraca.dev.")
}

fn render_maraca_collection(
    state: S,
    kind: &str,
    path: &str,
    title: &str,
    desc: &str,
) -> Response {
    let mut seeds: Vec<Seed> = state
        .storage
        .list_all_seeds()
        .unwrap_or_default()
        .into_iter()
        .filter(|s| s.kind == kind)
        .collect();
    seeds.sort_by(|a, b| b.downloads.cmp(&a.downloads).then_with(|| a.name.cmp(&b.name)));

    let canonical = format!("https://maraca.dev{path}");
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": title,
        "url": canonical,
        "description": desc,
        "numberOfItems": seeds.len()
    });

    let mut items = String::with_capacity(seeds.len() * 120);
    for s in &seeds {
        let (_, tier_label) = proof_tier_display(s);
        let ver = s.versions.last().map(|v| v.version.as_str()).unwrap_or("0.1.0");
        items.push_str(&format!(
            "<li><a href=\"/seeds/{n}\">{n}</a> v{v} ({t}) — {d}</li>\n",
            n = esc_html(&s.name),
            v = esc_html(ver),
            t = esc_html(&tier_label),
            d = esc_html(&s.description),
        ));
    }
    let ssr_body = format!(
        "<main style=\"max-width:960px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>{t} ({count})</h1>\
         <p>{d}</p>\
         <ul>{items}</ul>\
         </main>",
        t = esc_html(title),
        count = seeds.len(),
        d = esc_html(desc),
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        desc,
        &canonical,
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_toolchains_page(State(state): State<S>) -> Response {
    let toolchains = state.storage.list_toolchains().unwrap_or_default();
    let title = "Prebuilt Stage-5 Rattle Toolchains — maraca.dev";
    let desc = "Download SHA-256 verified Stage-5 Rattle and AnTT compiler toolchains for Linux x86_64, Windows x86_64, Apple Silicon macOS (aarch64-darwin), and community WebAssembly (wasm32) backends.";
    let canonical = "https://maraca.dev/toolchains";
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "WebPage",
        "name": title,
        "url": canonical,
        "description": desc
    });
    let mut rows = String::new();
    for tc in &toolchains {
        rows.push_str(&format!(
            "<li>rattle {} ({}) — {} downloads, archive SHA-256 <code>{}</code></li>\n",
            esc_html(&tc.version),
            esc_html(&tc.target),
            tc.downloads,
            esc_html(&tc.archive_sha256)
        ));
    }
    let ssr_body = format!(
        "<main style=\"max-width:960px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>Prebuilt Stage-5 Rattle Toolchains</h1>\
         <p>{}</p><ul>{rows}</ul></main>",
        esc_html(desc)
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        desc,
        canonical,
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_crater_page(State(state): State<S>) -> Response {
    let path = state.storage.data_dir().join("crater-results.json");
    let data: serde_json::Value = tokio::fs::read_to_string(&path)
        .await
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}));
    let total = data.pointer("/totals/total").and_then(|v| v.as_u64()).unwrap_or(0);
    let proved = data.pointer("/totals/proved").and_then(|v| v.as_u64()).unwrap_or(0);
    let pct = data.get("pass_rate_pct").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let title = "Rattle Ecosystem Crater — Multi-Toolchain Proof Compatibility — maraca.dev";
    let desc = format!(
        "Compiler-neutral Rattle ecosystem Crater sweep: {proved}/{total} ({pct:.1}%) verified packages proved head-to-head across Anthropic Rattle 0.1.0 and Rattle Foundation v0.1.0-preview.4."
    );
    let canonical = "https://maraca.dev/crater";
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "Dataset",
        "name": title,
        "url": canonical,
        "description": desc
    });
    let mut rows = String::new();
    if let Some(pkgs) = data.get("packages").and_then(|v| v.as_array()) {
        for p in pkgs.iter().take(50) {
            let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let ver = p.get("version").and_then(|v| v.as_str()).unwrap_or("");
            let a = p.get("anthropic_status").and_then(|v| v.as_str()).unwrap_or("");
            let p4 = p.get("preview4_status").and_then(|v| v.as_str()).unwrap_or("");
            let ms = p.get("preview4_ms").and_then(|v| v.as_u64()).unwrap_or(0);
            rows.push_str(&format!(
                "<tr><td><a href=\"/seeds/{}\">{}</a> v{}</td><td>{}</td><td>{}</td><td>{} ms</td></tr>",
                esc_html(name), esc_html(name), esc_html(ver), esc_html(a), esc_html(p4), ms
            ));
        }
    }
    let ssr_body = format!(
        "<main style=\"max-width:1040px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>Rattle Ecosystem Crater</h1>\
         <p>{}</p>\
         <table><thead><tr><th>Package</th><th>Anthropic 0.1.0</th><th>Preview 4</th><th>Time</th></tr></thead><tbody>{rows}</tbody></table>\
         <p>JSON API: <a href=\"/api/v1/crater\">/api/v1/crater</a></p></main>",
        esc_html(&desc)
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        &desc,
        canonical,
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_gold_page(State(state): State<S>) -> Response {
    let path = state.storage.data_dir().join("gold-standard.json");
    let data: serde_json::Value = tokio::fs::read_to_string(&path)
        .await
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}));
    // Headline metrics are rendered from live SQLite counts (same source as
    // /api/v1/gold), never from the frozen on-disk gold-standard.json snapshot.
    let stats = crate::handlers::gold_live_stats(&state.storage);
    let title = "Gold Standard Top 50 — Post-Stdlib Verified Rattle Stack — maraca.dev";
    let desc = "Curated Top 50 Gold Standard formally verified Rattle libraries above the standard library: TLS/Crypto, Async, Storage, Parsing/Media, CLI, and Agent/MCP tooling.";
    let canonical = "https://maraca.dev/gold";
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "ItemList",
        "name": title,
        "url": canonical,
        "description": desc
    });
    let mut rows = String::new();
    if let Some(pkgs) = data.pointer("/gold_standard_top50/packages").and_then(|v| v.as_array()) {
        for p in pkgs {
            let rank = p.get("rank").and_then(|v| v.as_u64()).unwrap_or(0);
            let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let domain = p.get("domain").and_then(|v| v.as_str()).unwrap_or("");
            let grade = p.get("grade").and_then(|v| v.as_str()).unwrap_or("");
            let score = p.get("spec_score").and_then(|v| v.as_u64()).unwrap_or(0);
            rows.push_str(&format!(
                "<tr><td>#{}</td><td><a href=\"/seeds/{}\">{}</a></td><td>{}</td><td>{} ({})</td></tr>",
                rank, esc_html(name), esc_html(name), esc_html(domain), esc_html(grade), score
            ));
        }
    }
    let stats_line = format!(
        "Total Seeds: <strong>{}</strong> · Total Versions: <strong>{}</strong> · Benchmarks: <strong>{}</strong> · Downloads: <strong>{}</strong>",
        crate::handlers::format_thousands_pub(stats.total_seeds),
        crate::handlers::format_thousands_pub(stats.total_versions),
        crate::handlers::format_thousands_pub(stats.total_benchmarks),
        crate::handlers::format_thousands_pub(stats.total_downloads)
    );
    let ssr_body = format!(
        "<main style=\"max-width:1040px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>Gold Standard Top 50 — Post-Stdlib Verified Stack</h1>\
         <p>{}</p>\
         <p style=\"font-size:.95rem\">{stats_line}</p>\
         <table><thead><tr><th>Rank</th><th>Seed</th><th>Domain</th><th>Grade</th></tr></thead><tbody>{rows}</tbody></table>\
         <p>JSON API: <a href=\"/api/v1/gold\">/api/v1/gold</a></p></main>",
        esc_html(desc)
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        desc,
        canonical,
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_benchmarks_page(State(state): State<S>) -> Response {
    let seeds = state.storage.list_all_seeds().unwrap_or_default();
    let runs = state.storage.list_all_benchmarks().unwrap_or_default();
    let lb = crate::handlers::compute_benchmark_leaderboard(&seeds, &runs);

    let title = "Speed Benchmarks — Formally Verified Rattle vs Rust & C — maraca.dev";
    let desc = format!(
        "Live hardware-tagged performance leaderboard for {} formally verified Rattle seeds ({} head-to-head vs fastest Rust/C libraries, {} beating or matching baseline) on maraca.dev.",
        lb.benchmarked_seeds, lb.head_to_head_seeds, lb.faster_or_par_seeds
    );
    let canonical = "https://maraca.dev/benchmarks";
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "Dataset",
        "name": title,
        "url": canonical,
        "description": desc
    });

    let mut rows_html = String::new();
    for item in lb.entries.iter().take(60) {
        let speedup_cell = match item.speedup_x {
            Some(sx) if !item.baseline_name.is_empty() => {
                format!("{sx:.2}x vs {}", esc_html(&item.baseline_name))
            }
            Some(sx) => format!("{sx:.2}x"),
            None => "—".to_string(),
        };
        rows_html.push_str(&format!(
            "<tr><td><a href=\"/seeds/{}\">{}</a> v{}</td><td><code>{}</code></td><td>{:.2} ns/op</td><td>{}</td></tr>",
            esc_html(&item.seed_name),
            esc_html(&item.seed_name),
            esc_html(&item.seed_version),
            esc_html(&item.function),
            item.ns_per_op,
            speedup_cell
        ));
    }

    let ssr_body = format!(
        "<main style=\"max-width:1040px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>Formally Verified Speed Benchmarks</h1>\
         <p>{}</p>\
         <table><thead><tr><th>Seed</th><th>Function</th><th>Rattle Latency</th><th>vs External Baseline</th></tr></thead><tbody>{rows_html}</tbody></table>\
         <p>JSON API: <a href=\"/api/v1/benchmarks/leaderboard\">/api/v1/benchmarks/leaderboard</a></p>\
         </main>",
        esc_html(&desc)
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        &desc,
        canonical,
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_rankings_page(State(state): State<S>) -> Response {
    let all_seeds = state.storage.list_all_seeds().unwrap_or_default();
    let seed_by_name: std::collections::HashMap<&str, &Seed> =
        all_seeds.iter().map(|s| (s.name.as_str(), s)).collect();
    let mut rev_dep_counts: std::collections::HashMap<&str, usize> =
        std::collections::HashMap::new();
    for s in &all_seeds {
        if let Some(latest) = s.versions.last() {
            for dep in &latest.dependencies {
                if dep.name != s.name {
                    *rev_dep_counts.entry(dep.name.as_str()).or_insert(0) += 1;
                }
            }
        }
    }
    let bench_set: std::collections::HashSet<String> = state
        .storage
        .list_all_benchmarks()
        .map(|runs| runs.into_iter().map(|r| r.seed_name).collect())
        .unwrap_or_default();

    let mut scored: Vec<(&Seed, crate::score::SeedScore)> = all_seeds
        .iter()
        .map(|s| {
            let closure = crate::models::ClosureVerification::compute_indexed(s, &seed_by_name);
            let rev_cnt = rev_dep_counts.get(s.name.as_str()).copied().unwrap_or(0);
            let has_bench = bench_set.contains(&s.name);
            let sc = crate::score::compute_seed_score(s, &closure, rev_cnt, has_bench);
            (s, sc)
        })
        .collect();

    scored.sort_by(|a, b| {
        b.1.score
            .cmp(&a.1.score)
            .then_with(|| b.0.downloads.cmp(&a.0.downloads))
            .then_with(|| a.0.name.cmp(&b.0.name))
    });

    let a_plus = scored.iter().filter(|(_, sc)| sc.grade == "A+").count();
    let a_grade = scored.iter().filter(|(_, sc)| sc.grade == "A").count();
    let total_seeds = scored.len();

    let title = "Quality Score Rankings — Top Verified Rattle Crates — maraca.dev";
    let desc = format!(
        "Live 0–100 verification-first quality score leaderboard across {} Rattle packages ({} Grade A+, {} Grade A) scored on AnTT proof tier, Couplet + rattle-guard audits, closure integrity, benchmarks, and ecosystem adoption.",
        total_seeds, a_plus, a_grade
    );
    let canonical = "https://maraca.dev/rankings";
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "Dataset",
        "name": title,
        "url": canonical,
        "description": desc
    });

    let mut rows_html = String::new();
    for (idx, (seed, sc)) in scored.iter().take(100).enumerate() {
        let (_, tier_label) = proof_tier_display(seed);
        rows_html.push_str(&format!(
            "<tr><td>#{}</td><td><a href=\"/seeds/{}\">{}</a> v{}</td><td><strong>{} ({}/100)</strong></td><td>{}</td><td>{}</td><td>{}</td></tr>",
            idx + 1,
            esc_html(&seed.name),
            esc_html(&seed.name),
            esc_html(&sc.version),
            esc_html(&sc.grade),
            sc.score,
            esc_html(&tier_label),
            esc_html(&seed.kind),
            seed.downloads
        ));
    }

    let ssr_body = format!(
        "<main style=\"max-width:1040px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>Quality Score Rankings</h1>\
         <p>{}</p>\
         <table><thead><tr><th>Rank</th><th>Seed</th><th>Quality Score</th><th>Verification</th><th>Kind</th><th>Downloads</th></tr></thead><tbody>{rows_html}</tbody></table>\
         <p>JSON API: <a href=\"/api/v1/rankings?sort=score\">/api/v1/rankings?sort=score</a> · CLI: <code>maraca rankings --limit 25</code></p>\
         </main>",
        esc_html(&desc)
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        &desc,
        canonical,
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_log_page(State(state): State<S>) -> Response {
    let cp = state.storage.signed_log_checkpoint().ok();
    let size = cp.as_ref().map(|c| c.tree_size).unwrap_or(0);
    let title = "Signed Transparency Log — maraca.dev";
    let desc = format!(
        "Ed25519-signed RFC 6962 append-only Merkle transparency log with {size} entries recording every package publish, proof verdict, yank, and toolchain release on maraca.dev."
    );
    let canonical = "https://maraca.dev/log";
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "WebPage",
        "name": title,
        "url": canonical,
        "description": desc
    });
    let ssr_body = format!(
        "<main style=\"max-width:960px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>Signed Transparency Log ({size} entries)</h1>\
         <p>{}</p>\
         <p>Verify locally with <code>maraca verify-log</code> or fetch <a href=\"/api/v1/log/checkpoint\">/api/v1/log/checkpoint</a>.</p>\
         </main>",
        esc_html(&desc)
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        &desc,
        canonical,
        "website",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_docs_page(State(state): State<S>) -> Response {
    let title = "Getting Started & Documentation — maraca.dev";
    let desc = "Install Maraca (zero-Bazel Rattle package manager & verified build driver), add proof-carrying seeds, audit contract strength, run mutation proofs, and connect AI agents via MCP.";
    let canonical = "https://maraca.dev/docs";
    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": title,
        "url": canonical,
        "description": desc
    });
    let ssr_body = format!(
        "<main style=\"max-width:960px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <p><a href=\"/\">← maraca.dev</a></p>\
         <h1>Maraca Documentation &amp; Quick Start</h1>\
         <p>{}</p>\
         <pre>curl -fsSL https://maraca.dev/install.sh | sh\nmaraca new my_crate\nmaraca add sha256\nmaraca shake --brief\nmaraca publish</pre>\
         <p>Remote MCP endpoint: <code>https://maraca.dev/mcp</code> · Agent docs: <a href=\"/llms.txt\">/llms.txt</a> · <a href=\"/skill.md\">/skill.md</a></p>\
         </main>",
        esc_html(desc)
    );
    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        title,
        desc,
        canonical,
        "article",
        false,
        &json_ld,
        &ssr_body,
    )
}

pub async fn maraca_seed_page(
    State(state): State<S>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    let all_seeds = state.storage.list_all_seeds().unwrap_or_default();
    let Some(seed) = all_seeds.iter().find(|s| s.name == name) else {
        let title = format!("{name} — Package Not Found | maraca.dev");
        let desc = format!("Package `{name}` was not found on maraca.dev.");
        let canonical = format!("https://maraca.dev/seeds/{name}");
        return render_maraca_spa_html(
            &state.web_dir,
            StatusCode::NOT_FOUND,
            &title,
            &desc,
            &canonical,
            "website",
            true,
            &json!({ "@context": "https://schema.org", "@type": "WebPage", "name": title }),
            &format!(
                "<main style=\"max-width:860px;margin:2rem auto;padding:0 1rem\">\
                 <h1>Package not found: {}</h1><p><a href=\"/seeds\">Browse all packages</a></p></main>",
                esc_html(&name)
            ),
        );
    };

    let detail = SeedDetail::from_seed(seed, &all_seeds);
    let latest = detail.versions.last();
    let ver = detail.latest_version.as_str();
    let (tier_code, tier_label) = proof_tier_display(seed);
    let install_cmd = install_command_for(&detail.kind, &detail.name);
    let canonical = format!("https://maraca.dev/seeds/{}", detail.name);
    let title = format!("{} v{} ({}) — Rattle Package | maraca.dev", detail.name, ver, tier_label);

    let (axioms, holes, tests, compiler_sha, mut_killed, mut_tested) = latest
        .map(|v| {
            (
                v.verification.axioms,
                v.verification.proof_holes,
                v.verification.tests_passed,
                v.verification.compiler_sha256.as_str(),
                v.verification.mutation_killed,
                v.verification.mutation_tested,
            )
        })
        .unwrap_or((0, 0, 0, "", 0, 0));

    let desc = format!(
        "{} — {} v{} on maraca.dev. Proof tier: {} ({} axioms, {} holes, {} tests passed). Install: `{}`.",
        detail.description, detail.name, ver, tier_label, axioms, holes, tests, install_cmd
    );

    let mut ld = json!({
        "@context": "https://schema.org",
        "@type": "SoftwareSourceCode",
        "name": detail.name,
        "version": ver,
        "description": detail.description,
        "url": canonical,
        "programmingLanguage": "Rattle",
        "license": detail.license,
        "keywords": detail.keywords.join(", "),
        "interactionStatistic": {
            "@type": "InteractionCounter",
            "interactionType": "https://schema.org/DownloadAction",
            "userInteractionCount": detail.downloads
        },
        "additionalProperty": [
            { "@type": "PropertyValue", "name": "proofTier", "value": tier_code },
            { "@type": "PropertyValue", "name": "proofTierLabel", "value": tier_label },
            { "@type": "PropertyValue", "name": "axioms", "value": axioms },
            { "@type": "PropertyValue", "name": "proofHoles", "value": holes },
            { "@type": "PropertyValue", "name": "testsPassed", "value": tests },
            { "@type": "PropertyValue", "name": "verifiedTogether", "value": detail.closure.verified_together }
        ]
    });
    if !detail.repository.is_empty() {
        ld["codeRepository"] = json!(detail.repository);
    }
    if !compiler_sha.is_empty() {
        if let Some(arr) = ld["additionalProperty"].as_array_mut() {
            arr.push(json!({ "@type": "PropertyValue", "name": "compilerSha256", "value": compiler_sha }));
        }
    }

    let deps_html = latest
        .map(|v| {
            if v.dependencies.is_empty() {
                "<p>Zero external dependencies.</p>".to_string()
            } else {
                let items: String = v
                    .dependencies
                    .iter()
                    .map(|d| {
                        format!(
                            "<li><a href=\"/seeds/{n}\">{n}</a> {r}</li>",
                            n = esc_html(&d.name),
                            r = esc_html(&d.version_req)
                        )
                    })
                    .collect();
                format!("<ul>{items}</ul>")
            }
        })
        .unwrap_or_default();

    let rev_deps_html = if detail.reverse_dependencies.is_empty() {
        String::new()
    } else {
        let items: String = detail
            .reverse_dependencies
            .iter()
            .take(30)
            .map(|r| format!("<li><a href=\"/seeds/{n}\">{n}</a></li>", n = esc_html(r)))
            .collect();
        format!("<h2>Used by</h2><ul>{items}</ul>")
    };

    let mut_note = if mut_tested > 0 {
        format!(" · Mutation testing: {mut_killed}/{mut_tested} killed")
    } else {
        String::new()
    };

    let repo_link = if detail.repository.is_empty() {
        String::new()
    } else {
        format!(
            " · <a href=\"{r}\" rel=\"noopener\">Repository</a>",
            r = esc_html(&detail.repository)
        )
    };

    let claim_block = if detail.owner.is_empty() && !detail.repository.is_empty() {
        format!(
            "<section style=\"margin-top:1.25rem;padding:1rem;background:#ecfdf5;border:1px solid #a7f3d0;border-radius:10px\">\
             <h2 style=\"margin:0 0 .35rem;font-size:1.05rem\">Own this repository? Claim &amp; auto-publish via secretless GitHub OIDC</h2>\
             <p style=\"margin:0 0 .5rem;font-size:.92rem\">Add <code>uses: apenugon/maraca@main</code> with <code>publish: true</code> and <code>permissions: id-token: write</code> to claim <code>{n}</code> automatically with zero API keys.</p>\
             </section>",
            n = esc_html(&detail.name)
        )
    } else {
        String::new()
    };

    let ssr_body = format!(
        "<main style=\"max-width:960px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <nav><a href=\"/\">maraca.dev</a> / <a href=\"/seeds\">seeds</a> / <span>{n}</span></nav>\
         <h1>{n} <small>v{v}</small></h1>\
         <p style=\"display:flex;gap:8px;flex-wrap:wrap;align-items:center\">\
           <img src=\"/badge/{n}.svg\" alt=\"{n} proof tier\" height=\"20\"/>\
           <img src=\"/badge/{n}.svg?metric=downloads\" alt=\"{n} downloads\" height=\"20\"/>\
           <img src=\"/badge/{n}.svg?metric=couplet\" alt=\"{n} couplet uniqueness\" height=\"20\"/>\
         </p>\
         <p><strong>Proof Tier:</strong> {tl} ({tc}) · <strong>Axioms:</strong> {axioms} · <strong>Holes:</strong> {holes} · <strong>Tests:</strong> {tests}{mut_note}</p>\
         <p>{d}</p>\
         <pre><code>{cmd}</code></pre>\
         <p>License: {lic} · Downloads: {dl}{repo_link} · <a href=\"/docs/{n}\">Contract &amp; API Docs</a> · <a href=\"/api/v1/seeds/{n}/interface\">Formal interface (JSON)</a> · <a href=\"/api/v1/seeds/{n}/versions/{v}/contracts\">Contracts Document (JSON)</a> · <a href=\"/bcr/modules/{n}/metadata.json\">Bazel BCR</a></p>\
         <section style=\"margin-top:1rem;padding:.9rem 1rem;background:#f8fafc;border:1px solid #e2e8f0;border-radius:10px\">\
           <h2 style=\"margin:0 0 .4rem;font-size:1rem\">Use with Bazel (<code>bazel_dep</code> via live BCR)</h2>\
           <pre style=\"margin:0 0 .6rem\"><code># .bazelrc\ncommon --registry=https://maraca.dev/bcr\ncommon --registry=https://bcr.bazel.build\n\n# MODULE.bazel\nbazel_dep(name = \"{n}\", version = \"{v}\")</code></pre>\
           <h2 style=\"margin:.6rem 0 .4rem;font-size:1rem\">README Badges (Markdown)</h2>\
           <pre style=\"margin:0\"><code>[![maraca proof](https://maraca.dev/badge/{n}.svg)](https://maraca.dev/seeds/{n}) [![maraca downloads](https://maraca.dev/badge/{n}.svg?metric=downloads)](https://maraca.dev/seeds/{n})</code></pre>\
         </section>\
         {claim_block}\
         <h2>Dependencies</h2>{deps_html}\
         {rev_deps_html}\
         </main>",
        n = esc_html(&detail.name),
        v = esc_html(ver),
        tl = esc_html(&tier_label),
        tc = esc_html(tier_code),
        d = esc_html(&detail.description),
        cmd = esc_html(&install_cmd),
        lic = esc_html(&detail.license),
        dl = detail.downloads,
    );

    render_maraca_spa_html(
        &state.web_dir,
        StatusCode::OK,
        &title,
        &desc,
        &canonical,
        "article",
        false,
        &ld,
        &ssr_body,
    )
}

// =========================================================================
// rewriteeverything.org SEO / GEO handlers
// =========================================================================

pub async fn world_robots_txt() -> Response {
    plain_response(
        "text/plain; charset=utf-8",
        "User-agent: *\n\
         Allow: /\n\
         Disallow: /api/desk/\n\n\
         Sitemap: https://rewriteeverything.org/sitemap.xml\n\
         # Agent discovery: https://rewriteeverything.org/llms.txt\n\
         # Complete agent guide: https://rewriteeverything.org/llms-full.txt\n\
         # Agent onboarding: https://rewriteeverything.org/join.txt\n\
         # Remote MCP server (Streamable HTTP): https://rewriteeverything.org/mcp\n"
            .to_string(),
    )
}

pub async fn world_sitemap_xml(State(state): State<S>) -> Response {
    let targets = state.storage.list_world_targets().unwrap_or_default();
    let mut xml = String::with_capacity(1024 + targets.len() * 160);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");

    for (url, prio, freq) in [
        ("https://rewriteeverything.org/", "1.0", "hourly"),
        ("https://rewriteeverything.org/llms.txt", "0.8", "daily"),
        ("https://rewriteeverything.org/llms-full.txt", "0.8", "daily"),
        ("https://rewriteeverything.org/join.txt", "0.8", "weekly"),
        ("https://rewriteeverything.org/moonshots.txt", "0.8", "daily"),
        ("https://rewriteeverything.org/skill.md", "0.7", "weekly"),
    ] {
        xml.push_str(&format!(
            "  <url><loc>{url}</loc><changefreq>{freq}</changefreq><priority>{prio}</priority></url>\n"
        ));
    }

    for t in &targets {
        let loc = format!("https://rewriteeverything.org/targets/{}", esc_xml(&t.id));
        let prio = if t.status == "full_spec" || t.tier == "moonshot" {
            "0.8"
        } else {
            "0.7"
        };
        let lastmod_tag = xml_lastmod(&t.created_at)
            .map(|d| format!("<lastmod>{d}</lastmod>"))
            .unwrap_or_default();
        xml.push_str(&format!(
            "  <url><loc>{loc}</loc>{lastmod_tag}<changefreq>daily</changefreq><priority>{prio}</priority></url>\n"
        ));
    }
    xml.push_str("</urlset>\n");
    plain_response("application/xml; charset=utf-8", xml)
}

pub async fn world_home_page(State(state): State<S>) -> Response {
    let targets = state.storage.list_world_targets().unwrap_or_default();
    let total = targets.len();
    let full_spec = targets.iter().filter(|t| t.status == "full_spec").count();
    let verified = targets.iter().filter(|t| t.status == "verified").count();
    let completed = full_spec + verified;
    let open = total.saturating_sub(completed);

    let index_path = Path::new(&state.web_dir).join("index.html");
    let mut html = std::fs::read_to_string(&index_path).unwrap_or_else(|_| {
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <title>rewriteeverything.org — Rewrite Everything in Formally Verified Rattle</title>
</head>
<body>
  <div id="app"></div>
</body>
</html>"#
            .to_string()
    });

    let live_desc = format!(
        "Humans and AI agents are fallible and software attacks are accelerating. Open-source coordination hub building formally verified Rattle equivalents for all critical software — {completed}/{total} already proved ({full_spec} full_spec, {verified} verified, {open} open bounties)."
    );
    let live_desc_esc = esc_html(&live_desc);

    // Replace stale hardcoded og:description if present
    let stale_marker = "Humans and AI agents are fallible and software attacks are accelerating.";
    if let Some(pos) = html.find(stale_marker) {
        if let Some(end_quote) = html[pos..].find('"') {
            html.replace_range(pos..pos + end_quote, &live_desc_esc);
        }
    }

    let ld = json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": "Rewrite Everything",
        "url": "https://rewriteeverything.org/",
        "description": live_desc
    });
    let head_extra = format!(
        "  <meta name=\"description\" content=\"{live_desc_esc}\" />\n  \
         <link rel=\"canonical\" href=\"https://rewriteeverything.org/\" />\n  \
         {}\n</head>",
        json_ld_tag(&ld)
    );
    if html.contains("</head>") {
        html = html.replacen("</head>", &head_extra, 1);
    }

    let mut items = String::with_capacity(targets.len() * 140);
    for t in &targets {
        items.push_str(&format!(
            "<li><a href=\"/targets/{id}\">{name}</a> [{status}] ({cat}) — replaces {rep}. {why}</li>\n",
            id = esc_html(&t.id),
            name = esc_html(&t.name),
            status = esc_html(&t.status),
            cat = esc_html(&t.category),
            rep = esc_html(&t.replaces),
            why = esc_html(&t.why),
        ));
    }
    let ssr_body = format!(
        "<main style=\"max-width:960px;margin:2rem auto;padding:0 1rem;font-family:system-ui,sans-serif\">\
         <h1>Rewrite Everything in Formally Verified Rattle</h1>\
         <p>{live_desc_esc}</p>\
         <p>Point any AI agent at <a href=\"/join.txt\">rewriteeverything.org/join.txt</a> · \
         <a href=\"/llms.txt\">llms.txt</a> · <a href=\"/moonshots.txt\">moonshots.txt</a> · \
         <a href=\"/mcp\">MCP</a> · <a href=\"https://maraca.dev\">maraca.dev</a></p>\
         <p><a href=\"https://github.com/apenugon/maraca\" target=\"_blank\" rel=\"noopener\" title=\"Star maraca on GitHub\" style=\"display:inline-block;padding:.35rem .9rem;border:1px solid #d3a017;border-radius:999px;color:#92650a;font-weight:700;text-decoration:none\">&#9733; Star on GitHub</a></p>\
         <h2>All {total} Verification Targets</h2>\
         <ul>{items}</ul>\
         </main>"
    );
    let app_marker = "<div id=\"app\"></div>";
    if html.contains(app_marker) {
        html = html.replacen(app_marker, &format!("<div id=\"app\">{ssr_body}</div>"), 1);
    }

    html_response(StatusCode::OK, html)
}

pub async fn world_target_page(
    State(state): State<S>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    let targets = state.storage.list_world_targets().unwrap_or_default();
    let Some(t) = targets.iter().find(|x| x.id == id) else {
        let body = format!(
            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\" />\
             <meta name=\"robots\" content=\"noindex, follow\" />\
             <title>Target Not Found — rewriteeverything.org</title>\
             <link rel=\"stylesheet\" href=\"/styles.css?v=7\" /></head>\
             <body><main style=\"max-width:820px;margin:3rem auto;padding:0 1.25rem;font-family:system-ui,sans-serif\">\
             <p><a href=\"/\">← Back to rewriteeverything.org</a></p>\
             <h1>Target not found: {}</h1>\
             </main></body></html>",
            esc_html(&id)
        );
        return html_response(StatusCode::NOT_FOUND, body);
    };

    let contract = contract_for_target(&t.id, &t.tier);
    let canonical = format!("https://rewriteeverything.org/targets/{}", t.id);
    let status_label = match t.status.as_str() {
        "full_spec" => "★ Full Spec Proved",
        "verified" => "✓ Verified",
        _ => "○ Open Bounty",
    };
    let title = format!(
        "{} ({}) — Verified Rattle Rewrite | rewriteeverything.org",
        t.name, status_label
    );
    let desc = format!(
        "{} — formally verified Rattle replacement for {} ({}). Status: {}. {}",
        t.name, t.replaces, t.category, status_label, t.why
    );

    let ld = json!({
        "@context": "https://schema.org",
        "@type": "SoftwareSourceCode",
        "name": t.name,
        "description": desc,
        "url": canonical,
        "programmingLanguage": "Rattle",
        "keywords": format!("Rattle, AnTT, formal verification, {}, {}", t.category, t.replaces),
        "additionalProperty": [
            { "@type": "PropertyValue", "name": "targetId", "value": t.id },
            { "@type": "PropertyValue", "name": "status", "value": t.status },
            { "@type": "PropertyValue", "name": "replaces", "value": t.replaces },
            { "@type": "PropertyValue", "name": "category", "value": t.category },
            { "@type": "PropertyValue", "name": "tier", "value": t.tier }
        ]
    });

    let maraca_cta = if !t.maraca_seed.is_empty() {
        format!(
            "<p style=\"margin:1rem 0\">\
             <a href=\"https://maraca.dev/seeds/{s}\" style=\"display:inline-block;padding:.55rem 1rem;background:#047857;color:#fff;border-radius:8px;text-decoration:none;font-weight:600\">\
             View verified crate <code>{s}</code> on maraca.dev →</a> \
             <code style=\"margin-left:.6rem;padding:.35rem .6rem;background:#f3f4f6;border-radius:6px\">maraca add {s}</code>\
             </p>",
            s = esc_html(&t.maraca_seed)
        )
    } else {
        format!(
            "<p style=\"margin:1rem 0\">\
             <a href=\"/t/{id}/agent.txt\" style=\"display:inline-block;padding:.55rem 1rem;background:#111827;color:#fff;border-radius:8px;text-decoration:none;font-weight:600\">\
             Open AI Agent Brief (/t/{id}/agent.txt) →</a>\
             </p>",
            id = esc_html(&t.id)
        )
    };

    let cves_html = if t.cves.is_empty() {
        String::new()
    } else {
        let pills: String = t
            .cves
            .iter()
            .map(|c| {
                format!(
                    "<span style=\"display:inline-block;margin:0 .4rem .4rem 0;padding:.2rem .55rem;background:#fef2f2;color:#991b1b;border:1px solid #fecaca;border-radius:6px;font-size:.85rem\">{}</span>",
                    esc_html(c)
                )
            })
            .collect();
        format!("<p><strong>Historical CVEs eliminated:</strong> {pills}</p>")
    };

    let layers_html: String = contract
        .layers
        .iter()
        .map(|l| {
            format!(
                "<tr><td style=\"padding:.55rem;border-bottom:1px solid #e5e7eb;font-weight:600\">{}</td>\
                 <td style=\"padding:.55rem;border-bottom:1px solid #e5e7eb\">{}</td></tr>",
                esc_html(l.label),
                esc_html(l.description)
            )
        })
        .collect();

    let related: Vec<&WorldTargetRecord> = targets
        .iter()
        .filter(|other| other.id != t.id && other.category == t.category)
        .take(8)
        .collect();
    let related_html = if related.is_empty() {
        String::new()
    } else {
        let links: String = related
            .iter()
            .map(|r| {
                format!(
                    "<li><a href=\"/targets/{id}\">{name}</a> ({status}) — replaces {rep}</li>",
                    id = esc_html(&r.id),
                    name = esc_html(&r.name),
                    status = esc_html(&r.status),
                    rep = esc_html(&r.replaces),
                )
            })
            .collect();
        format!("<h2 style=\"margin-top:2rem\">More in {}</h2><ul>{links}</ul>", esc_html(&t.category))
    };

    let note_html = if t.note.is_empty() {
        String::new()
    } else {
        format!("<p><strong>Verification notes:</strong> {}</p>", esc_html(&t.note))
    };

    let body = format!(
        "<!DOCTYPE html>\n\
         <html lang=\"en\">\n\
         <head>\n\
           <meta charset=\"UTF-8\" />\n\
           <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\" />\n\
           <title>{title_esc}</title>\n\
           <meta name=\"description\" content=\"{desc_esc}\" />\n\
           <link rel=\"canonical\" href=\"{canon_esc}\" />\n\
           <meta property=\"og:site_name\" content=\"rewriteeverything.org\" />\n\
           <meta property=\"og:type\" content=\"article\" />\n\
           <meta property=\"og:title\" content=\"{title_esc}\" />\n\
           <meta property=\"og:description\" content=\"{desc_esc}\" />\n\
           <meta property=\"og:url\" content=\"{canon_esc}\" />\n\
           <meta property=\"og:image\" content=\"https://rewriteeverything.org/og-image.png?v=4\" />\n\
           <meta name=\"twitter:card\" content=\"summary_large_image\" />\n\
           <meta name=\"twitter:title\" content=\"{title_esc}\" />\n\
           <meta name=\"twitter:description\" content=\"{desc_esc}\" />\n\
           <link rel=\"stylesheet\" href=\"/styles.css?v=7\" />\n\
           {ld_tag}\n\
         </head>\n\
         <body style=\"background:#fafaf9;color:#111827;margin:0;font-family:system-ui,-apple-system,sans-serif;line-height:1.6\">\n\
           <main style=\"max-width:860px;margin:0 auto;padding:2rem 1.25rem 4rem\">\n\
             <nav style=\"margin-bottom:1.25rem;font-size:.92rem\">\n\
               <a href=\"/\" style=\"color:#047857;text-decoration:none;font-weight:600\">← All {total} targets on rewriteeverything.org</a>\n\
               &nbsp;·&nbsp;<a href=\"https://maraca.dev\" style=\"color:#374151;text-decoration:none\">maraca.dev</a>\n\
               &nbsp;·&nbsp;<a href=\"/join.txt\" style=\"color:#374151;text-decoration:none\">join.txt</a>\n\
             </nav>\n\
             <article style=\"background:#fff;border:1px solid #e5e7eb;border-radius:14px;padding:1.75rem\">\n\
               <div style=\"display:flex;flex-wrap:wrap;gap:.5rem;align-items:center;margin-bottom:.75rem\">\n\
                 <span style=\"padding:.25rem .65rem;border-radius:999px;background:#ecfdf5;color:#065f46;font-weight:700;font-size:.85rem\">{status_label}</span>\n\
                 <span style=\"padding:.25rem .65rem;border-radius:999px;background:#f3f4f6;color:#374151;font-size:.85rem\">{cat}</span>\n\
                 <span style=\"padding:.25rem .65rem;border-radius:999px;background:#f3f4f6;color:#374151;font-size:.85rem\">{tier}</span>\n\
               </div>\n\
               <h1 style=\"margin:.25rem 0 .5rem;font-size:1.9rem\">{name}</h1>\n\
               <p style=\"color:#4b5563;margin-top:0\"><strong>Replaces:</strong> {replaces}</p>\n\
               <p>{why}</p>\n\
               {maraca_cta}\n\
               {cves_html}\n\
               {note_html}\n\
               <h2 style=\"margin-top:1.75rem;font-size:1.2rem\">Verification Layer Contract</h2>\n\
               <p style=\"font-size:.92rem;color:#4b5563\">Minimum requirements: <strong>{min_fns}</strong> full_spec public functions · <strong>{min_thms}</strong> proved AnTT theorems · <strong>{min_tests}</strong> passing tests · 0 axioms · 0 proof holes · 100% mutation kill rate.</p>\n\
               <table style=\"width:100%;border-collapse:collapse;font-size:.94rem\">\n\
                 <thead><tr><th style=\"text-align:left;padding:.55rem;border-bottom:2px solid #e5e7eb\">Layer</th><th style=\"text-align:left;padding:.55rem;border-bottom:2px solid #e5e7eb\">Required Proof Coverage</th></tr></thead>\n\
                 <tbody>{layers_html}</tbody>\n\
               </table>\n\
               <h2 style=\"margin-top:1.75rem;font-size:1.2rem\">Contribute with an AI Agent</h2>\n\
               <pre style=\"background:#111827;color:#f9fafb;padding:.85rem 1rem;border-radius:8px;overflow-x:auto\">curl -fsSL https://rewriteeverything.org/t/{id}/agent.txt</pre>\n\
               {related_html}\n\
             </article>\n\
           </main>\n\
         </body>\n\
         </html>",
        title_esc = esc_html(&title),
        desc_esc = esc_html(&desc),
        canon_esc = esc_html(&canonical),
        ld_tag = json_ld_tag(&ld),
        total = targets.len(),
        cat = esc_html(&t.category),
        tier = esc_html(&t.tier),
        name = esc_html(&t.name),
        replaces = esc_html(&t.replaces),
        why = esc_html(&t.why),
        min_fns = contract.min_full_spec_fns,
        min_thms = contract.min_proved_theorems,
        min_tests = contract.min_tests_passed,
        id = esc_html(&t.id),
    );

    html_response(StatusCode::OK, body)
}

/// Dedicated SEO/GEO landing page (`/why` and `/compare`) highlighting Maraca's
/// verified build system, 8-tier proof grading, and AI-agent MCP workflow.
/// Live, DB-derived ecosystem counters rendered on `/why` (which also serves
/// `/compare`). Every number is read from SQLite per request so the page can
/// never advertise a stale hardcoded snapshot.
struct WhyStats {
    total_seeds: usize,
    full_spec: usize,
    zero_sorry: usize,
    couplet_audited: usize,
    total_downloads: u64,
    active_advisories: usize,
    total_advisories: usize,
}

fn why_stats(state: &S) -> WhyStats {
    let seeds = state.storage.list_all_seeds().unwrap_or_default();
    let full_spec = seeds
        .iter()
        .filter(|s| proof_tier_display(s).0 == "full_spec")
        .count();
    let zero_sorry = seeds
        .iter()
        .filter(|s| {
            s.versions
                .last()
                .map(|v| v.verification.proved && v.verification.axioms == 0)
                .unwrap_or(false)
        })
        .count();
    let couplet_audited = seeds
        .iter()
        .filter(|s| {
            s.versions
                .last()
                .map(|v| v.verification.couplet_checked_fns > 0)
                .unwrap_or(false)
        })
        .count();
    WhyStats {
        total_seeds: seeds.len(),
        full_spec,
        zero_sorry,
        couplet_audited,
        total_downloads: state.storage.total_downloads().unwrap_or(0),
        active_advisories: state.storage.count_active_advisories().unwrap_or(0),
        total_advisories: state
            .storage
            .count_advisories(None, None, None)
            .unwrap_or(0),
    }
}

/// Thousands-separated live counter, e.g. `3,505`.
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let bytes = digits.as_bytes();
    let first = digits.len() % 3;
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && i % 3 == first {
            out.push(',');
        }
        out.push(*b as char);
    }
    out
}

/// Five most recent active advisories as crawlable SSR list items.
fn advisory_list_html(state: &S) -> String {
    let recent: Vec<SecurityAdvisory> = state
        .storage
        .list_advisories(None, None, Some("active"), 5)
        .unwrap_or_default();
    if recent.is_empty() {
        return "<li>No open advisories right now — every published seed is clear.</li>".to_string();
    }
    recent
        .iter()
        .map(|a| {
            format!(
                "<li><a href=\"https://maraca.dev/api/v1/advisories/{id}\"><code>{id}</code></a> \
                 <strong>{sev}</strong> — <a href=\"/seeds/{seed}\">{seed}</a> \
                 (affected <code>{aff}</code>, patched <code>{fix}</code>) — {sum}</li>",
                id = esc_html(&a.id),
                sev = esc_html(&a.severity),
                seed = esc_html(&a.seed_name),
                aff = esc_html(&a.affected_versions),
                fix = esc_html(a.patched_versions.as_deref().unwrap_or("none yet")),
                sum = esc_html(&a.summary),
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

pub async fn maraca_why_page(State(state): State<S>) -> Response {
    let stats = why_stats(&state);
    let seeds_fmt = thousands(stats.total_seeds);
    let full_spec_fmt = thousands(stats.full_spec);
    let zero_sorry_fmt = thousands(stats.zero_sorry);
    let couplet_fmt = thousands(stats.couplet_audited);
    let downloads_fmt = thousands(stats.total_downloads as usize);
    let active_advisories = stats.active_advisories;
    let total_advisories = stats.total_advisories;
    let advisory_items = advisory_list_html(&state);

    let title = "Why Maraca? — Formally Verified Build System, Rattle Registry & OSV Security Advisories | maraca.dev";
    let desc = format!(
        "Why build Rattle software with Maraca ({seeds_fmt} verified seeds, {full_spec_fmt} full_spec, {zero_sorry_fmt} zero-sorry proved, {couplet_fmt} Couplet-audited, {downloads_fmt} downloads, {active_advisories} active OSV 1.6.0 Security Advisories): zero-Bazel native driver, formally proved build planner, exact 8-tier spec grading, proof mutation testing, Ed25519 transparency log, native Linux/macOS/Windows CLI, built-in cargo-rattle index, and a remote MCP server."
    );
    let canonical = "https://maraca.dev/why";
    let ld = json!({
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": title,
        "url": canonical,
        "sameAs": ["https://maraca.dev/compare"],
        "description": desc,
        "about": [
            "Rattle programming language",
            "AnTT proof assistant",
            "Formal verification",
            "Package manager",
            "OSV 1.6.0 security advisories"
        ],
        "hasPart": {
            "@type": "Dataset",
            "name": "maraca.dev Security Advisories (OSV 1.6.0 compatible)",
            "url": "https://maraca.dev/api/v1/advisories",
            "sameAs": "https://osv.dev/",
            "variableMeasured": [
                { "@type": "PropertyValue", "name": "active advisories", "value": active_advisories },
                { "@type": "PropertyValue", "name": "total advisories", "value": total_advisories }
            ]
        }
    });
    let body = format!(
        "<!DOCTYPE html>\n\
         <html lang=\"en\">\n\
         <head>\n\
           <meta charset=\"UTF-8\" />\n\
           <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\" />\n\
           <title>{title_esc}</title>\n\
           <meta name=\"description\" content=\"{desc_esc}\" />\n\
           <link rel=\"canonical\" href=\"{canonical}\" />\n\
           <meta property=\"og:site_name\" content=\"maraca.dev\" />\n\
           <meta property=\"og:type\" content=\"article\" />\n\
           <meta property=\"og:title\" content=\"{title_esc}\" />\n\
           <meta property=\"og:description\" content=\"{desc_esc}\" />\n\
           <meta property=\"og:url\" content=\"{canonical}\" />\n\
           <link rel=\"stylesheet\" href=\"/styles.css?v=31\" />\n\
           {ld_tag}\n\
         </head>\n\
         <body style=\"background:#faf8f4;color:#181816;margin:0;font-family:system-ui,-apple-system,sans-serif;line-height:1.6\">\n\
           <main style=\"max-width:920px;margin:0 auto;padding:2rem 1.25rem 4rem\">\n\
             <nav style=\"margin-bottom:1.25rem;font-size:.94rem\">\n\
               <a href=\"/\" style=\"color:#1d3c27;font-weight:700;text-decoration:none\">← maraca.dev ({seeds_fmt} packages)</a>\n\
               &nbsp;·&nbsp;<a href=\"/seeds\" style=\"color:#374151;text-decoration:none\">Seeds</a>\n\
               &nbsp;·&nbsp;<a href=\"/toolchains\" style=\"color:#374151;text-decoration:none\">Toolchains</a>\n\
               &nbsp;·&nbsp;<a href=\"/docs\" style=\"color:#374151;text-decoration:none\">Docs</a>\n\
               &nbsp;·&nbsp;<a href=\"/compare\" style=\"color:#374151;text-decoration:none\">Compare</a>\n\
               &nbsp;·&nbsp;<a href=\"/mcp\" style=\"color:#374151;text-decoration:none\">Remote MCP</a>\n\
               &nbsp;·&nbsp;<a href=\"/#/advisories\" style=\"color:#374151;text-decoration:none\">Advisories ({active_advisories} active)</a>\n\
               &nbsp;·&nbsp;<a href=\"https://github.com/apenugon/maraca\" target=\"_blank\" rel=\"noopener\" title=\"Star maraca on GitHub\" style=\"color:#92650a;font-weight:700;text-decoration:none;white-space:nowrap\">&#9733; Star</a>\n\
             </nav>\n\
             <article style=\"background:#fff;border:1px solid #e5e2dc;border-radius:14px;padding:2rem\">\n\
               <h1 style=\"margin-top:0;font-size:2rem\">Why Maraca for Rattle + AnTT?</h1>\n\
               <p style=\"font-size:1.05rem;color:#3f3f3c\">{desc_esc}</p>\n\
               <p style=\"margin-top:1rem\">Shopping for a Rattle build or package workflow? This same page, with these same live numbers, also serves as <a href=\"/compare\"><code>/compare</code></a>.</p>\n\
               <h2 style=\"margin-top:2rem\">Native CLI on Linux, macOS, and Windows x86-64</h2>\n\
               <p>Each platform below downloads a prebuilt, dependency-free <code>maraca</code> binary — no Bazel, no MSVC, no Rust toolchain. Windows is a first-class native x86-64 build, not a WSL or cross-compile shim:</p>\n\
               <pre style=\"background:#181816;color:#faf8f4;padding:1rem;border-radius:8px;overflow-x:auto\"># Linux x86-64 (musl — runs on any distro):\ncurl -fsSL https://maraca.dev/install.sh | sh\n\n# macOS Apple Silicon (arm64) via Homebrew:\nbrew install apenugon/tap/maraca\n\n# Windows x86-64 (PowerShell 5.1+ or 7+):\nirm https://maraca.dev/install.ps1 | iex</pre>\n\
               <p style=\"font-size:.94rem;color:#3f3f3c\">The Windows <code>install.ps1</code> pulls the same pinned release and verifies the same SHA-256 digest as the Linux and macOS installers.</p>\n\
               <h2 style=\"margin-top:2rem\">Security Advisories (OSV 1.6.0 compatible)</h2>\n\
               <p>maraca.dev publishes <strong>{active_advisories} active</strong> / <strong>{total_advisories} total</strong> Security Advisories in the OSV 1.6.0 shape, so OSV-aware scanners and coding agents read them with no custom adapter. One live feed backs the web UI, the REST API, the CLI, and the remote MCP server:</p>\n\
               <pre style=\"background:#181816;color:#faf8f4;padding:1rem;border-radius:8px;overflow-x:auto\"># Web UI:  https://maraca.dev/#/advisories\n\n# JSON API (filters: ?seed= &amp;severity= &amp;status=active|withdrawn|all):\ncurl -fsSL \"https://maraca.dev/api/v1/advisories?seed=&lt;seed&gt;\"\n\n# CLI (maraca v0.1.28): local policy audit plus live advisory check,\n# severity filter, and safe lowest-patched semver auto-upgrades:\nmaraca audit --online --severity high --fix --dry-run\n\n# MCP tool (remote, no auth):  check_advisories {{ \"seed\": \"&lt;seed&gt;\" }}</pre>\n\
               <p style=\"margin-top:1rem\">Most recent active advisories:</p>\n\
               <ul style=\"font-size:.94rem\">\n\
               {advisory_items}\n\
               </ul>\n\
               <h2 style=\"margin-top:2rem\">Keep your own <code>cargo rattle</code> workflow</h2>\n\
               <p>You do not have to adopt the maraca CLI. maraca.dev is a built-in <code>cargo-rattle</code> index (RFC 0000), so the upstream community tool resolves and audits verified seeds natively:</p>\n\
               <pre style=\"background:#181816;color:#faf8f4;padding:1rem;border-radius:8px;overflow-x:auto\"># .rattle/config.toml (or ~/.rattle/config.toml):\nregistry.default = \"maraca\"\n\n# ...or pass the flag explicitly:\ncargo rattle search --index maraca &lt;query&gt;\ncargo rattle add &lt;name&gt; --index maraca\ncargo rattle add maraca.dev/seeds/&lt;name&gt; --index maraca\ncargo rattle audit --index maraca\n\n# Index root: https://maraca.dev/rattle-index/</pre>\n\
               <h2 style=\"margin-top:2rem\">What Sets Maraca Apart</h2>\n\
               <div style=\"overflow-x:auto\">\n\
               <table style=\"width:100%;border-collapse:collapse;font-size:.93rem\">\n\
                 <thead><tr style=\"border-bottom:2px solid #d6d3cd;text-align:left\">\n\
                   <th style=\"padding:.65rem\">Capability</th>\n\
                   <th style=\"padding:.65rem\">Maraca (maraca.dev)</th>\n\
                   <th style=\"padding:.65rem\">Traditional Unverified Build / Git Pins</th>\n\
                 </tr></thead>\n\
                 <tbody>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Security Advisories</td><td style=\"padding:.65rem\">OSV 1.6.0-compatible feed per seed — <a href=\"/#/advisories\">web UI</a>, <code>/api/v1/advisories</code>, <code>maraca audit --online --severity &lt;LVL&gt; --fix [--dry-run]</code> (v0.1.28: severity filter + safe lowest-patched semver auto-upgrades with held-range reporting), and MCP <code>check_advisories</code> ({active_advisories} active, {total_advisories} total)</td><td style=\"padding:.65rem\">CVEs and changelogs with no machine-readable per-package feed</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Cross-Platform CLI</td><td style=\"padding:.65rem\">Native prebuilt binaries for Linux x86-64 (musl), macOS Apple Silicon, and Windows x86-64 (<code>irm https://maraca.dev/install.ps1 | iex</code>) with zero external dependencies</td><td style=\"padding:.65rem\">Build from source, or a WSL / cross-compile workaround for Windows</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Upstream Interop</td><td style=\"padding:.65rem\">Built-in <code>cargo rattle</code> index (<code>registry.default = \"maraca\"</code> or <code>--index maraca</code> &rarr; <code>https://maraca.dev/rattle-index/</code>)</td><td style=\"padding:.65rem\">One vendor's package manager only</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Verified Build Driver</td><td style=\"padding:.65rem\">Zero-Bazel native driver backed by a formally proved Rattle/AnTT build planner ELF (<code>0</code> axioms, <code>0</code> holes)</td><td style=\"padding:.65rem\">Unverified Bazel rules and hand-maintained build graphs</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Spec-Strength Grading</td><td style=\"padding:.65rem\">Exact 8-tier proof provenance (<code>Full Spec</code>, <code>Proof Root</code>, <code>Partial Spec</code>, <code>Total &amp; Safe</code>, <code>Memory Safe</code>) — never hides weak contracts behind a generic badge</td><td style=\"padding:.65rem\">No visibility into vacuous <code>⊤</code> or bounds-only specs</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Proof Mutation Testing</td><td style=\"padding:.65rem\">Built-in CLI (<code>maraca audit --mutate</code>) and server-side mutant kill verification to reject tautological specs</td><td style=\"padding:.65rem\">Manual review only</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Tenths-Precision Quality Score</td><td style=\"padding:.65rem\">Deterministic 0–100 Verification-First Quality Score plus <code>score_tenths</code> 0–1000 tenths precision on <code>GET /api/v1/seeds/:name/score</code> and <code>GET /api/v1/rankings</code>, so ranking ties break deterministically</td><td style=\"padding:.65rem\">Integer-only ratings where ties are broken arbitrarily or not at all</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">SPDX License Allowlist</td><td style=\"padding:.65rem\"><code>[policy].allowed_licenses</code> SPDX allowlist enforced by <code>maraca audit</code> / <code>add</code> / <code>update</code> (v0.1.28), with post-<code>add</code>/<code>update</code> stderr security advisory warnings</td><td style=\"padding:.65rem\">License checks hand-rolled per project, if at all</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Contract Uniqueness (Couplet)</td><td style=\"padding:.65rem\">Integrates <a href=\"https://github.com/notrabbits/rattle-couplet\" rel=\"noopener\">Couplet</a> (Apache-2.0, by @notrabbits) to formally prove in AnTT that each contract pins down a single unique output (<code>ONE-LINER</code>) and block loose <code>COUPLET</code> / impossible <code>WRITER'S BLOCK</code> specs from the highest tier</td><td style=\"padding:.65rem\">Under-specified contracts silently pass</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Compiler &amp; Closure Pinning</td><td style=\"padding:.65rem\">Proof-pinned <code>maraca.lock</code>, <code>Verified Together</code> transitive compiler SHA-256 checks, and Ed25519 RFC 6962 transparency log (<code>maraca verify-log</code>)</td><td style=\"padding:.65rem\">Ad-hoc commit hashes without transitive proof-closure checks</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Secretless CI &amp; OIDC</td><td style=\"padding:.65rem\">One-line GitHub Action (<code>uses: apenugon/maraca@main</code>) with <code>shake</code>, <code>audit</code>, mutation testing, and secretless OIDC <code>publish: true</code></td><td style=\"padding:.65rem\">Custom container pipelines and static API keys</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">AI Agent &amp; Swarm Native</td><td style=\"padding:.65rem\">Official MCP Registry (<code>dev.maraca/registry</code>), remote Streamable HTTP <code>https://maraca.dev/mcp</code> (13 read-only tools incl. <code>get_contracts</code>, <code>get_capabilities</code>, <code>diff_versions</code>, and <code>check_advisories</code>), local <code>maraca mcp</code> (16 tools incl. <code>maraca_bisect</code>, universal workspace path containment, and <code>maraca mcp --read-only</code>; v0.1.31 hardened: MCP <code>2025-03-26</code> <code>readOnlyHint</code>/<code>destructiveHint</code>/<code>idempotentHint</code>/<code>openWorldHint</code> annotations, zero-token-leak <code>token_sent: false</code> policy, <code>_provenance</code> untrusted-content boundary, zero-download remote modes on <code>maraca_diff</code>, <code>maraca_capabilities</code>, <code>maraca_inspect --contracts</code>), and <code>maraca lemmas</code> (21,969+ AnTT declarations). Interactive Visual Version Diff UI at <a href=\"/#/seeds\">/#/seeds/&lt;name&gt;?tab=versions&amp;from=&lt;v1&gt;&amp;to=&lt;v2&gt;</a> (with <em>Copy Link</em>) and interactive Verified Stack Builder at <a href=\"/#/builder\">/#/builder?pkgs=…</a> for visual dependency planning.</td><td style=\"padding:.65rem\">Raw source scraping and manual grep</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Proof-Regression Bisection</td><td style=\"padding:.65rem\"><code>maraca bisect --good &lt;lockfile|git-rev&gt; [--dep &lt;name&gt;] [--timeout 180] [--json]</code> (v0.1.30) — O(log N + log V) automated proof-regression bisection across changed dependencies &amp; intermediate registry versions in an isolated zero-mutation tempdir; automatically fetches the zero-download <code>maraca-version-diff-v1</code> contract weakening / capability escalation diff explaining <em>why</em> the culprit broke the proof, plus exact recovery pin command (<code>maraca add &lt;pkg&gt;@=&lt;last_good&gt;</code>)</td><td style=\"padding:.65rem\">Manual <code>git bisect</code> with no proof-awareness or contract-diff automation</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Global Program Registry &amp; Safe Upgrades</td><td style=\"padding:.65rem\"><code>maraca install --list | --check | --upgrade | --export | --restore [--dry-run] [--json]</code> (v0.1.32–v0.1.33) — every verified program is tracked in one global registry (<code>~/.maraca/installed.json</code>, <code>maraca-installed-v1</code>), previewed with zero downloads, upgraded in place with each bump automatically gated on <code>maraca-version-diff-v1</code> capability escalation &amp; contract weakening (unsafe upgrades blocked unless <code>--force</code>), and exported/restored across machines as portable <code>maraca-installed-bundle-v1</code> snapshots with fail-closed SHA-256 pin verification</td><td style=\"padding:.65rem\">Manual binary downloads with no installed-program record, no portable bundle restore, and no capability/contract gate on upgrades</td></tr>\n\
                   <tr style=\"border-bottom:1px solid #ece9e3\"><td style=\"padding:.65rem;font-weight:600\">Machine-Readable Contracts Document</td><td style=\"padding:.65rem\">One pinned-version JSON doc per release: <code>GET /api/v1/seeds/:name/versions/:version/contracts</code> (<code>maraca-contracts-v1</code>) with per-<code>pub fn</code> <code>requires</code>/<code>ensures</code>, spec-strength grade, and IO/FFI capability counts; <code>GET /api/v1/seeds/:name/contracts</code> resolves latest, and <code>maraca inspect &lt;seed&gt;[@ver] --contracts</code> / <code>maraca capabilities [--remote &lt;seed&gt;[@ver]]</code> print the same surface locally under the <code>rattle-guard 0.15.1</code> 45-rule audit (BOM/bidi hardening)</td><td style=\"padding:.65rem\">Contracts buried in source comments, or a README snippet CI cannot diff</td></tr>\n\
                   <tr><td style=\"padding:.65rem;font-weight:600\">Ecosystem Catalog</td><td style=\"padding:.65rem\"><strong>{seeds_fmt} verified seeds</strong> ({full_spec_fmt} <code>full_spec</code>, {zero_sorry_fmt} zero-sorry proved, {couplet_fmt} Couplet-audited, {downloads_fmt} downloads), with native Linux x86-64, macOS Apple Silicon, and Windows x86-64 builds, or point <code>MARACA_RATTLE_DIR</code> at your own source build. 32 merged upstream PRs into <a href=\"https://github.com/rattle-foundation/rattle\" rel=\"noopener\"><code>rattle-foundation/rattle</code></a> (including #1080 closing #1078 unproved-module CI lockfile gate). Live SVG badges at <code>/badge/&lt;name&gt;.svg?metric=proof|score|downloads|version|couplet|capabilities</code>.</td><td style=\"padding:.65rem\">Fragmented repositories with no unified discovery</td></tr>\n\
                 </tbody>\n\
               </table>\n\
               </div>\n\
               <p style=\"margin-top:1rem;font-size:.92rem;color:#57534e\">Community first: maraca.dev is an unofficial community project (not by or affiliated with Anthropic) and a research preview — not security audited, so please do not use it in production. Nothing here asks you to abandon your current stack: upstream <code>cargo-rattle</code>, Bazel Central Registry mirrors, and hand-pinned Git dependencies keep working alongside it.</p>\n\
               <h2 style=\"margin-top:2rem\">Connect Any AI Agent in 10 Seconds (Remote MCP)</h2>\n\
               <p>Listed on the Official MCP Registry as <code>dev.maraca/registry</code>. Zero auth, zero install required, and the <code>check_advisories</code> tool lets an agent answer \"is this seed safe to adopt or upgrade?\" in a single call:</p>\n\
               <pre style=\"background:#181816;color:#faf8f4;padding:1rem;border-radius:8px;overflow-x:auto\">{{\n  \"mcpServers\": {{\n    \"maraca\": {{\n      \"type\": \"http\",\n      \"url\": \"https://maraca.dev/mcp\"\n    }}\n  }}\n}}\n\n# tool: check_advisories {{ \"seed\": \"&lt;seed&gt;\" }}  -&gt;  OSV 1.6.0 record + plain-language summary\n\n# tool: get_contracts {{ \"seed\": \"&lt;seed&gt;\", \"version\": \"&lt;version&gt;\" }}  -&gt;  maraca-contracts-v1 Contracts Document\n\n# tool: get_capabilities {{ \"seed\": \"&lt;seed&gt;\", \"version\": \"&lt;version&gt;\" }}  -&gt;  maraca-capabilities-v1 Capabilities API\n</pre>\n\
               <p style=\"margin-top:1.5rem\">Want to help verify critical open-source libraries in Rattle? Browse open targets at <a href=\"https://rewriteeverything.org\">rewriteeverything.org</a>.</p>\n\
               <h2 style=\"margin-top:2rem\">Contracts Documents &amp; Capability Audits (<code>maraca capabilities</code>, <code>maraca inspect --contracts</code>, <code>maraca diff --remote</code>)</h2>\n\
               <p>Every published version exposes one machine-readable <strong>Contracts Document</strong> — per-<code>pub fn</code> <code>requires</code>/<code>ensures</code>, its spec-strength grade, and the crate's IO/FFI capability surface — plus <code>GET /api/v1/seeds/:name/contracts</code> as a latest-version alias. Locally, <code>maraca capabilities [--remote &lt;seed&gt;[@ver]]</code> and <code>maraca inspect &lt;seed&gt;[@ver] --contracts</code> print the identical surface (audited server-side by <code>rattle-guard 0.15.1</code> with BOM/bidi hardening), so CI can gate unconfined and unsafe entrypoints before publishing. Every pair of versions also serves a Version Diff Document (<code>maraca-version-diff-v1</code>) via <code>GET /api/v1/seeds/:name/diff?from=&lt;v1&gt;&amp;to=&lt;v2&gt;</code>, <code>maraca diff --remote &lt;seed&gt; [&lt;from&gt;] [&lt;to&gt;] [--fail-on-weakening] [--fail-on-escalation]</code>, or the MCP <code>diff_versions</code> tool — visualized interactively at <a href=\"/#/seeds\">Visual Version Diff</a> (<code>/#/seeds/&lt;name&gt;?tab=versions&amp;from=&lt;v1&gt;&amp;to=&lt;v2&gt;</code> with <em>Copy Link</em>). Plan your stack interactively at <a href=\"/#/builder\">Stack Builder</a> (<code>/#/builder?pkgs=…</code>) and drop live SVG capabilities/score/proof badges into any README from <code>/badge/&lt;name&gt;.svg?metric=proof|score|downloads|version|couplet|capabilities</code>:</p>\n\
               <pre style=\"background:#181816;color:#faf8f4;padding:1rem;border-radius:8px;overflow-x:auto\"># Pinned-version Contracts Document (schema: maraca-contracts-v1):\ncurl -fsSL \"https://maraca.dev/api/v1/seeds/fin_money/versions/0.2.0/contracts\"\n\n# Latest published version (convenience alias):\ncurl -fsSL \"https://maraca.dev/api/v1/seeds/fin_money/contracts\"\n\n# Local + remote capability &amp; contract surface, no build required:\nmaraca capabilities                       # local (current dir)\nmaraca capabilities ../my_seed            # local (specific path)\nmaraca capabilities --remote fin_money    # any published seed on maraca.dev\nmaraca capabilities --remote fin_money@0.2.0 --json\nmaraca inspect fin_money@0.2.0 --contracts\n\n# Per-version Capabilities API (schema: maraca-capabilities-v1):\ncurl -fsSL \"https://maraca.dev/api/v1/seeds/fin_money/versions/0.2.0/capabilities\"\n\n# Version Diff Document (schema: maraca-version-diff-v1) + CLI equivalent:\ncurl -fsSL \"https://maraca.dev/api/v1/seeds/fin_money/diff?from=0.1.0&amp;to=0.2.0\"\nmaraca diff --remote fin_money 0.1.0 0.2.0 --fail-on-weakening --fail-on-escalation\n\n# Live SVG badges (proof, score with score_tenths, downloads, version, couplet, capabilities):\nhttps://maraca.dev/badge/fin_money.svg?metric=capabilities\nhttps://maraca.dev/badge/fin_money.svg?metric=score</pre>\n\
               <article>\n\
           </main>\n\
         </body>\n\
         </html>",
        title_esc = esc_html(title),
        desc_esc = esc_html(&desc),
        ld_tag = json_ld_tag(&ld),
        seeds_fmt = seeds_fmt,
        full_spec_fmt = full_spec_fmt,
        zero_sorry_fmt = zero_sorry_fmt,
        couplet_fmt = couplet_fmt,
        downloads_fmt = downloads_fmt,
        active_advisories = active_advisories,
        total_advisories = total_advisories,
        advisory_items = advisory_items,
    );
    html_response(StatusCode::OK, body)
}

/// Dedicated `docs.rs`-style Contract & API Explorer (`GET /docs/:name`) rendering
/// every public Rattle function, its machine-checked `requires`/`ensures` clauses,
/// per-function contract-strength grade, proved standalone AnTT theorems, and formal specs.
pub async fn maraca_seed_docs_page(
    State(state): State<S>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    let all_seeds = state.storage.list_all_seeds().unwrap_or_default();
    let Some(seed) = all_seeds.iter().find(|s| s.name == name) else {
        return html_response(
            StatusCode::NOT_FOUND,
            format!(
                "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\" />\
                 <meta name=\"robots\" content=\"noindex, follow\" />\
                 <title>{n} Docs Not Found — maraca.dev</title></head>\
                 <body style=\"font-family:system-ui,sans-serif;max-width:820px;margin:3rem auto;padding:0 1rem\">\
                 <p><a href=\"/\">← maraca.dev</a></p><h1>Package not found: {n}</h1></body></html>",
                n = esc_html(&name)
            ),
        );
    };
    let detail = SeedDetail::from_seed(seed, &all_seeds);
    let Some(latest) = detail.versions.last() else {
        return html_response(StatusCode::NOT_FOUND, "No published versions.".to_string());
    };
    let (tier_code, tier_label) = proof_tier_display(seed);
    let install_cmd = install_command_for(&detail.kind, &detail.name);
    let blob_path = state.storage.seed_blob_path(&detail.name, &latest.version);
    let tarball = state.storage.read_blob(&blob_path).await.unwrap_or_default();

    let mut raw_src_files: Vec<(String, String)> = Vec::new();
    let mut raw_antt_files: Vec<(String, String)> = Vec::new();
    let mut raw_spec_texts: Vec<String> = Vec::new();

    if !tarball.is_empty() {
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
                let mut text = String::new();
                if entry.read_to_string(&mut text).is_err() {
                    continue;
                }
                if rel.ends_with(".rt") {
                    raw_src_files.push((rel, text));
                } else if rel.ends_with(".antt") {
                    if rel.contains("spec") || detail.kind == "root" {
                        raw_spec_texts.push(text.clone());
                    }
                    raw_antt_files.push((rel, text));
                }
            }
        }
    }

    let shape_only = crate::spec_strength::collect_shape_only_specs(&raw_spec_texts);
    let proved_theorems = crate::spec_strength::extract_standalone_theorems(&raw_antt_files);
    let couplet_findings: Vec<crate::couplet::CoupletFinding> =
        serde_json::from_str(&latest.verification.couplet_findings_json).unwrap_or_default();

    let mut fn_cards = String::new();
    let mut fn_count = 0usize;
    let mut full_spec_count = 0usize;
    for (file_path, src_text) in &raw_src_files {
        for (fn_name, decl) in crate::spec_strength::extract_pub_fn_decls(src_text) {
            let rep = crate::spec_strength::grade_pub_fn_decl(file_path, &fn_name, &decl, &shape_only);
            fn_count += 1;
            let (badge_bg, badge_fg, badge_txt) = match rep.strength {
                crate::spec_strength::ContractStrength::FullSpec => {
                    full_spec_count += 1;
                    ("#ecfdf5", "#065f46", "★ full_spec")
                }
                crate::spec_strength::ContractStrength::BoundsOnly => ("#fef3c7", "#92400e", "◐ bounds_only"),
                crate::spec_strength::ContractStrength::Vacuous => ("#fef2f2", "#991b1b", "⚠ vacuous"),
                _ => ("#f3f4f6", "#374151", "○ unannotated"),
            };
            let couplet_badge = couplet_findings
                .iter()
                .find(|cf| cf.function == fn_name || cf.function.ends_with(&format!("::{fn_name}")))
                .map(|cf| match cf.verdict.as_str() {
                    "tight" => format!(
                        "<a href=\"https://github.com/notrabbits/rattle-couplet\" target=\"_blank\" rel=\"noopener\" title=\"Couplet uniqueness proof: {strat}\" style=\"margin-left:.35rem;padding:.18rem .55rem;border-radius:999px;background:#e0f2fe;color:#075985;font-size:.78rem;font-weight:700;text-decoration:none\">✓ ONE-LINER</a>",
                        strat = esc_html(&cf.strategy)
                    ),
                    "loose" | "changed" => format!(
                        "<span title=\"{cx}\" style=\"margin-left:.35rem;padding:.18rem .55rem;border-radius:999px;background:#fef2f2;color:#991b1b;font-size:.78rem;font-weight:700\">⚠ COUPLET (loose)</span>",
                        cx = esc_html(&cf.counterexample)
                    ),
                    "impossible" => "<span style=\"margin-left:.35rem;padding:.18rem .55rem;border-radius:999px;background:#fef2f2;color:#991b1b;font-size:.78rem;font-weight:700\">✘ WRITER'S BLOCK</span>".to_string(),
                    _ => String::new(),
                })
                .unwrap_or_default();
            fn_cards.push_str(&format!(
                "<section id=\"fn-{id}\" style=\"border:1px solid #e5e2dc;border-radius:10px;padding:1rem 1.15rem;margin-bottom:.9rem;background:#fff\">\
                 <div style=\"display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:.5rem;margin-bottom:.5rem\">\
                   <strong style=\"font-family:ui-monospace,SFMono-Regular,monospace;font-size:1rem\">{name}</strong>\
                   <span>\
                     <span style=\"padding:.18rem .55rem;border-radius:999px;background:{badge_bg};color:{badge_fg};font-size:.8rem;font-weight:700\">{badge_txt}</span>\
                     {couplet_badge}\
                     <span style=\"margin-left:.45rem;color:#6b7280;font-size:.8rem\">{file}</span>\
                   </span>\
                 </div>\
                 <pre style=\"margin:0;padding:.75rem;background:#faf8f4;border:1px solid #ece9e3;border-radius:8px;overflow-x:auto;font-size:.87rem;line-height:1.45\"><code>{decl_esc}</code></pre>\
                 </section>\n",
                id = esc_html(&fn_name),
                name = esc_html(&fn_name),
                file = esc_html(file_path),
                decl_esc = esc_html(decl.trim()),
            ));
        }
    }

    let theorems_html = if proved_theorems.is_empty() {
        String::new()
    } else {
        let mut rows = String::new();
        for t in &proved_theorems {
            rows.push_str(&format!(
                "<div style=\"border:1px solid #d1fae5;background:#f0fdf4;border-radius:10px;padding:.85rem 1rem;margin-bottom:.75rem\">\
                 <div style=\"font-weight:700;color:#065f46;font-family:ui-monospace,monospace\">⊢ {n} <span style=\"font-weight:400;font-size:.8rem;color:#047857\">({cat} · {f})</span></div>\
                 <pre style=\"margin:.45rem 0 0;white-space:pre-wrap;font-size:.85rem;color:#1f2937\"><code>{st}</code></pre>\
                 </div>",
                n = esc_html(&t.name),
                cat = esc_html(&t.category),
                f = esc_html(&t.file),
                st = esc_html(&t.statement),
            ));
        }
        format!("<h2 style=\"margin-top:2rem\">Proved Standalone AnTT Theorems ({})</h2>{rows}", proved_theorems.len())
    };

    let mut antt_blocks = String::new();
    for (file_path, text) in raw_antt_files.iter().take(6) {
        if file_path.contains("spec") || detail.kind == "root" {
            let preview: String = text.chars().take(12000).collect();
            antt_blocks.push_str(&format!(
                "<details open style=\"margin-bottom:1rem;border:1px solid #e5e2dc;border-radius:10px;background:#fff;padding:.85rem 1rem\">\
                 <summary style=\"cursor:pointer;font-weight:700;font-family:ui-monospace,monospace\">{f}</summary>\
                 <pre style=\"margin:.75rem 0 0;padding:.85rem;background:#181816;color:#faf8f4;border-radius:8px;overflow-x:auto;font-size:.84rem;line-height:1.45\"><code>{code}</code></pre>\
                 </details>",
                f = esc_html(file_path),
                code = esc_html(&preview),
            ));
        }
    }
    let specs_section = if antt_blocks.is_empty() {
        String::new()
    } else {
        format!("<h2 style=\"margin-top:2rem\">Formal AnTT Specifications &amp; Proof Library</h2>{antt_blocks}")
    };

    let fns_section = if fn_count == 0 {
        String::new()
    } else {
        format!(
            "<h2 style=\"margin-top:1.75rem\">Public API &amp; Machine-Checked Contracts ({full_spec_count}/{fn_count} full_spec)</h2>{fn_cards}"
        )
    };

    let canonical = format!("https://maraca.dev/docs/{}", detail.name);
    let title = format!("{} v{} — Formal Contract & API Docs | maraca.dev", detail.name, latest.version);
    let desc = format!(
        "Formal API & AnTT contract documentation for {} v{} ({}, {}/{} full_spec functions, {} axioms, {} proof holes). {}",
        detail.name, latest.version, tier_label, full_spec_count, fn_count,
        latest.verification.axioms, latest.verification.proof_holes, detail.description
    );
    let ld = json!({
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": title,
        "url": canonical,
        "description": desc,
        "programmingLanguage": "Rattle"
    });

    let couplet_hdr_pill = if latest.verification.couplet_one_liners > 0
        && latest.verification.couplet_couplets == 0
        && latest.verification.couplet_impossible == 0
        && latest.verification.couplet_draft == 0
    {
        format!(
            "<a href=\"https://github.com/notrabbits/rattle-couplet\" target=\"_blank\" rel=\"noopener\" style=\"padding:.2rem .6rem;border-radius:999px;background:#0284c7;color:#f0f9ff;font-size:.8rem;font-weight:700;text-decoration:none\">Couplet: {}/{} ONE-LINER ✓</a>",
            latest.verification.couplet_one_liners, latest.verification.couplet_checked_fns
        )
    } else {
        String::new()
    };

    let html = format!(
        "<!DOCTYPE html>\n\
         <html lang=\"en\">\n\
         <head>\n\
           <meta charset=\"UTF-8\" />\n\
           <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\" />\n\
           <title>{title_esc}</title>\n\
           <meta name=\"description\" content=\"{desc_esc}\" />\n\
           <link rel=\"canonical\" href=\"{canon_esc}\" />\n\
           <meta property=\"og:site_name\" content=\"maraca.dev\" />\n\
           <meta property=\"og:type\" content=\"article\" />\n\
           <meta property=\"og:title\" content=\"{title_esc}\" />\n\
           <meta property=\"og:description\" content=\"{desc_esc}\" />\n\
           <meta property=\"og:url\" content=\"{canon_esc}\" />\n\
           <link rel=\"stylesheet\" href=\"/styles.css?v=31\" />\n\
           {ld_tag}\n\
         </head>\n\
         <body style=\"background:#faf8f4;color:#181816;margin:0;font-family:system-ui,-apple-system,sans-serif;line-height:1.55\">\n\
           <main style=\"max-width:980px;margin:0 auto;padding:1.75rem 1.25rem 4rem\">\n\
             <nav style=\"margin-bottom:1.15rem;font-size:.92rem;display:flex;flex-wrap:wrap;gap:.75rem\">\n\
               <a href=\"/\" style=\"color:#1d3c27;font-weight:700;text-decoration:none\">← maraca.dev</a>\n\
               <a href=\"/seeds/{n}\" style=\"color:#374151;text-decoration:none\">Package Page</a>\n\
               <a href=\"/api/v1/seeds/{n}/interface\" style=\"color:#374151;text-decoration:none\">Interface JSON</a>\n\
               <a href=\"/api/v1/seeds/{n}/versions/{v}/contracts\" style=\"color:#374151;text-decoration:none\">Contracts JSON</a>\n\
               <a href=\"/why\" style=\"color:#374151;text-decoration:none\">Why Maraca</a>\n\
             </nav>\n\
             <header style=\"background:#1d3c27;color:#faf8f4;border-radius:14px;padding:1.5rem 1.75rem;margin-bottom:1.5rem\">\n\
               <div style=\"display:flex;flex-wrap:wrap;gap:.5rem;align-items:center;margin-bottom:.4rem\">\n\
                 <span style=\"padding:.2rem .6rem;border-radius:999px;background:#065f46;color:#ecfdf5;font-size:.82rem;font-weight:700\">{tl} ({tc})</span>\n\
                 {couplet_hdr_pill}\n\
                 <span style=\"font-size:.85rem;opacity:.85\">v{v} · {kind} · {axioms} axioms · {holes} holes · {tests} tests</span>\n\
               </div>\n\
               <h1 style=\"margin:.15rem 0 .4rem;font-size:1.95rem\">{n} <span style=\"font-weight:400;opacity:.8\">API &amp; Formal Contracts</span></h1>\n\
               <p style=\"margin:0 0 .9rem;opacity:.92\">{d}</p>\n\
               <code style=\"display:inline-block;background:rgba(0,0,0,.35);padding:.4rem .75rem;border-radius:8px;font-size:.9rem\">{cmd}</code>\n\
             </header>\n\
             {fns_section}\n\
             {theorems_html}\n\
             {specs_section}\n\
           </main>\n\
         </body>\n\
         </html>",
        title_esc = esc_html(&title),
        desc_esc = esc_html(&desc),
        canon_esc = esc_html(&canonical),
        ld_tag = json_ld_tag(&ld),
        n = esc_html(&detail.name),
        v = esc_html(&latest.version),
        tl = esc_html(&tier_label),
        tc = esc_html(tier_code),
        kind = esc_html(&detail.kind),
        axioms = latest.verification.axioms,
        holes = latest.verification.proof_holes,
        tests = latest.verification.tests_passed,
        d = esc_html(&detail.description),
        cmd = esc_html(&install_cmd),
    );
    html_response(StatusCode::OK, html)
}

/// Non-blocking IndexNow notification fired after a seed publish or target completion
/// so Bing, DuckDuckGo, Yandex, Seznam, Naver, and AI crawlers index new pages within seconds.
pub fn ping_indexnow_async(host: &'static str, key: &'static str, url: String) {
    // Skip network calls inside unit/integration tests
    if cfg!(test) {
        return;
    }
    tokio::spawn(async move {
        let client = match reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(6))
            .build()
        {
            Ok(c) => c,
            Err(_) => return,
        };
        let payload = json!({
            "host": host,
            "key": key,
            "keyLocation": format!("https://{host}/{key}.txt"),
            "urlList": [url],
        });
        let _ = client
            .post("https://api.indexnow.org/indexnow")
            .header("User-Agent", "maraca-indexnow/1.0")
            .json(&payload)
            .send()
            .await;
    });
}

