mod config;
mod hash;
mod http;
mod ssdp;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "local-updater-server", about = "LocalUpdater file server")]
struct Cli {
    /// Path to configuration file
    #[arg(long, default_value = "config.toml")]
    config: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let cfg = config::ServerConfig::load(&cli.config)?;

    // Validate serve_dir
    if !cfg.serve_dir.exists() {
        anyhow::bail!("serve_dir does not exist: {}", cfg.serve_dir.display());
    }

    let manifest_path = cfg.serve_dir.join("manifest.json");
    if !manifest_path.exists() {
        eprintln!(
            "[WARN] manifest.json not found in serve_dir: {}",
            cfg.serve_dir.display()
        );
    }

    let cfg = Arc::new(cfg);

    // Start SSDP responder in a background thread
    if cfg.ssdp_enabled {
        ssdp::start_ssdp_responder(cfg.http_port);
    }

    // Start HTTP server (blocks the main thread)
    http::start_http_server(cfg);

    Ok(())
}
