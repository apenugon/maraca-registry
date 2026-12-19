//! maraca-registry: the crates.io equivalent for Rattle seeds and toolchains.
use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;

use maraca_registry::storage::Storage;
use maraca_registry::verifier::ServerVerifier;
use maraca_registry::{build_app_with_verifier, AppConfig};

#[derive(Parser, Debug, Clone)]
#[command(name = "maraca-registry", about = "Rattle seed & toolchain registry")]
pub struct Cli {
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,
    #[arg(long, default_value_t = 8787)]
    pub port: u16,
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
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let storage = Storage::new(cli.data_dir.clone().into());
    storage.load().await?;
    let verifier = match &cli.rattle_dir {
        Some(rattle_dir) => {
            let work_root = PathBuf::from(&cli.data_dir).join("verifier-sandbox");
            let v = ServerVerifier::new(
                rattle_dir.clone(),
                cli.bazel_bin.clone(),
                work_root,
                cli.verify_timeout_secs,
            )?;
            println!(
                "maraca-registry: sandboxed server-side verifier enabled (rattle={}, timeout={}s)",
                v.compiler_sha256.chars().take(12).collect::<String>(),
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
    let app = build_app_with_verifier(storage, config, verifier, &cli.web_dir);
    let addr = format!("{}:{}", cli.host, cli.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("maraca-registry listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
