//! maraca-registry: the crates.io equivalent for Rattle seeds and toolchains.
use std::sync::Arc;

use clap::Parser;

use maraca_registry::storage::Storage;
use maraca_registry::{build_app, AppConfig};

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
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let storage = Storage::new(cli.data_dir.clone().into());
    storage.load().await?;
    let config = Arc::new(AppConfig {
        auth_token: cli.auth_token.clone(),
    });
    let app = build_app(storage, config, &cli.web_dir);
    let addr = format!("{}:{}", cli.host, cli.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("maraca-registry listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}