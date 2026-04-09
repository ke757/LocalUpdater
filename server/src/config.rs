use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct ServerConfig {
    pub serve_dir: PathBuf,
    #[serde(default = "default_http_port")]
    pub http_port: u16,
    #[serde(default = "default_ssdp_enabled")]
    pub ssdp_enabled: bool,
}

fn default_http_port() -> u16 {
    8080
}

fn default_ssdp_enabled() -> bool {
    true
}

impl ServerConfig {
    pub fn load(path: &std::path::Path) -> Result<Self> {
        let content =
            std::fs::read_to_string(path).with_context(|| format!("Failed to read config: {}", path.display()))?;

        let config: ServerConfig =
            toml::from_str(&content).with_context(|| format!("Failed to parse config: {}", path.display()))?;

        Ok(config)
    }
}
