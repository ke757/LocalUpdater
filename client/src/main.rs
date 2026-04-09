mod cli;
mod discovery;
mod downloader;
mod hash;
mod updater;

use anyhow::Result;
use clap::Parser;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    let args = cli::Cli::parse();

    // Ensure target directory exists
    tokio::fs::create_dir_all(&args.target_dir).await?;

    // Determine server URL
    let server_url = match args.server {
        Some(url) => url,
        None => {
            println!("[MAIN] Starting SSDP discovery...");
            discovery::discover_server(Duration::from_secs(args.timeout)).await?
        }
    };

    // Trim trailing slash
    let server_url = server_url.trim_end_matches('/').to_string();

    println!("[MAIN] Using server: {server_url}");

    // Perform update
    let summary = updater::perform_update(&server_url, &args.target_dir).await?;

    if summary.downloaded == 0 && summary.removed == 0 {
        println!("[MAIN] No changes applied.");
    } else {
        println!(
            "[MAIN] Done: {} downloaded, {} skipped, {} removed.",
            summary.downloaded, summary.skipped, summary.removed
        );
    }

    Ok(())
}
