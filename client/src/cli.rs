use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "local-updater-client", about = "LocalUpdater client")]
pub struct Cli {
    /// Target directory to keep updated
    #[arg(long)]
    pub target_dir: PathBuf,

    /// Server URL (skip SSDP discovery)
    #[arg(long)]
    pub server: Option<String>,

    /// SSDP discovery timeout in seconds
    #[arg(long, default_value = "5")]
    pub timeout: u64,
}
