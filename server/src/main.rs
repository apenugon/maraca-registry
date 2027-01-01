//! maraca-registry: the crates.io equivalent for Rattle seeds and toolchains.
use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;

use maraca_registry::storage::Storage;
use maraca_registry::verifier::ServerVerifier;
use maraca_registry::{build_app_with_verifier, build_world_app, AppConfig};

#[derive(Parser, Debug, Clone)]
#[command(name = "maraca-registry", about = "Rattle seed & toolchain registry")]
pub struct Cli {
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,
    #[arg(long, default_value_t = 8787)]
    pub port: u16,
    /// Optional dedicated port for standalone rewriteeverything.com site (e.g. 8788).
    #[arg(long)]
    pub world_port: Option<u16>,
    /// Static web dist directory for standalone rewriteeverything.com site.
    #[arg(long, default_value = "./web-world/dist")]
    pub world_web_dir: String,
    #[arg(long, default_value = "./data")]
    pub data_dir: String,
    #[arg(long, default_value = "./web/dist")]
    pub web_dir: String,
    /// If set, PUT endpoints require `Authorization: Bearer <token>`.
    #[arg(long)]
    pub auth_token: Option<String>,
    /// Path to the server's trusted Rattle toolchain dir for sandboxed server-side proof verification.
    #[arg(long)]
    pub rattle_dir: Option<PathBuf>,
    /// Path to the `bazel` binary for sandboxed server-side proof verification.
    #[arg(long, default_value = "bazel")]
    pub bazel_bin: PathBuf,
    /// Hard wall-clock timeout in seconds for each server-side seed verification.
    #[arg(long, default_value_t = 120)]
    pub verify_timeout_secs: u64,
    /// Optional extra `cargo-rattle` verification toolchain(s) in `VERSION=DIR` format
    /// (e.g. `0.1.0-preview.4=/path/to/rattle-x86_64-linux`). Repeatable.
    #[arg(long = "cargo-rattle-toolchain")]
    pub cargo_rattle_toolchains: Vec<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let storage = Storage::new(cli.data_dir.clone().into());
    storage.load().await?;
    let verifier = match &cli.rattle_dir {
        Some(rattle_dir) => {
            let work_root = PathBuf::from(&cli.data_dir).join("verifier-sandbox");
            let mut extra_tcs: Vec<(String, PathBuf)> = Vec::new();
            for spec in &cli.cargo_rattle_toolchains {
                let Some((ver, dir)) = spec.split_once('=') else {
                    anyhow::bail!(
                        "invalid --cargo-rattle-toolchain `{spec}` (expected VERSION=DIR)"
                    );
                };
                extra_tcs.push((ver.trim().to_string(), PathBuf::from(dir.trim())));
            }
            let v = ServerVerifier::new_with_toolchains(
                rattle_dir.clone(),
                cli.bazel_bin.clone(),
                work_root,
                cli.verify_timeout_secs,
                &extra_tcs,
            )?;
            println!(
                "maraca-registry: sandboxed server-side verifier enabled (rattle={}, toolchains=[{}], timeout={}s)",
                v.compiler_sha256.chars().take(12).collect::<String>(),
                v.supported_toolchains().join(", "),
                v.timeout_secs
            );
            Some(v)
        }
        None => {
            eprintln!("maraca-registry: warning: --rattle-dir not set; server-side proof verification disabled");
            None
        }
    };
    let config = Arc::new(AppConfig {
        auth_token: cli.auth_token.clone(),
    });
    let app = build_app_with_verifier(storage.clone(), config.clone(), verifier, &cli.web_dir);
    let addr = format!("{}:{}", cli.host, cli.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("maraca-registry listening on http://{addr}");

    if let Some(world_port) = cli.world_port {
        let world_app = build_world_app(storage, config, &cli.world_web_dir);
        let world_addr = format!("{}:{}", cli.host, world_port);
        let world_listener = tokio::net::TcpListener::bind(&world_addr).await?;
        println!("rewriteeverything.com site listening on http://{world_addr}");
        tokio::try_join!(
            axum::serve(listener, app),
            axum::serve(world_listener, world_app),
        )?;
    } else {
        axum::serve(listener, app).await?;
    }
    Ok(())
}
