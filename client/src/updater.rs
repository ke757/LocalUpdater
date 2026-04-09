use anyhow::{Context, Result};
use common::manifest::{
    FileAction, LocalManifest,
};
use std::collections::HashMap;
use std::path::Path;

use crate::downloader;

pub struct UpdateSummary {
    pub downloaded: u32,
    pub skipped: u32,
    pub removed: u32,
}

/// Perform a differential update against the remote server.
pub async fn perform_update(base_url: &str, target_dir: &Path) -> Result<UpdateSummary> {
    // 1. Fetch remote manifest
    let server_manifest = downloader::fetch_manifest(base_url).await?;
    println!(
        "[UPDATE] Server manifest version: {}",
        server_manifest.version
    );

    // 2. Load local manifest (or default)
    let local_manifest = load_local_manifest(target_dir).await;
    println!(
        "[UPDATE] Local manifest version: {}",
        local_manifest.version
    );

    // 3. Version check
    let needs_update = common::manifest::should_update(&local_manifest.version, &server_manifest.version)
        .with_context(|| {
            format!(
                "Failed to compare versions: local={}, server={}",
                local_manifest.version, server_manifest.version
            )
        })?;

    if !needs_update {
        println!("[UPDATE] Already up to date ({})", local_manifest.version);
        return Ok(UpdateSummary {
            downloaded: 0,
            skipped: 0,
            removed: 0,
        });
    }

    println!(
        "[UPDATE] Updating {} -> {}",
        local_manifest.version, server_manifest.version
    );

    // 4. Build local file hash map for quick lookup
    let local_files: HashMap<&str, &str> = local_manifest
        .files
        .iter()
        .map(|e| (e.path.as_str(), e.hash.as_str()))
        .collect();

    // 5. Process each entry in server manifest
    let mut downloaded = 0u32;
    let mut skipped = 0u32;
    let mut removed = 0u32;

    for entry in &server_manifest.files {
        let action = entry.effective_action();
        let full_path = target_dir.join(&entry.path);

        match action {
            FileAction::Cp => {
                // Check if local hash matches
                if let Some(local_hash) = local_files.get(entry.path.as_str()) {
                    if *local_hash == entry.hash {
                        println!("  [SKIP] {}", entry.path);
                        skipped += 1;
                        continue;
                    }
                }

                println!("  [DOWNLOAD] {}", entry.path);
                downloader::download_file(base_url, &entry.path, &full_path, &entry.hash)
                    .await
                    .with_context(|| format!("Failed to update file: {}", entry.path))?;
                downloaded += 1;
            }
            FileAction::Rm => {
                if full_path.exists() {
                    println!("  [REMOVE] {}", entry.path);
                    tokio::fs::remove_file(&full_path)
                        .await
                        .with_context(|| format!("Failed to remove file: {}", entry.path))?;
                    removed += 1;
                } else {
                    println!("  [SKIP-RM] {} (not found)", entry.path);
                }
            }
        }
    }

    // 6. Save updated local manifest (convert from server manifest, stripping actions)
    let new_local: LocalManifest = server_manifest.into();
    let json = serde_json::to_string_pretty(&new_local).context("Failed to serialize local manifest")?;

    let manifest_path = target_dir.join("manifest.json");
    let tmp_path = manifest_path.with_extension("json.tmp");

    tokio::fs::write(&tmp_path, json.as_bytes())
        .await
        .context("Failed to write local manifest")?;
    tokio::fs::rename(&tmp_path, &manifest_path)
        .await
        .context("Failed to finalize local manifest")?;

    println!(
        "[UPDATE] Complete: {} downloaded, {} skipped, {} removed",
        downloaded, skipped, removed
    );

    Ok(UpdateSummary {
        downloaded,
        skipped,
        removed,
    })
}

/// Load local manifest from target_dir. Returns a default "0.0.0" manifest if not found.
async fn load_local_manifest(target_dir: &Path) -> LocalManifest {
    let path = target_dir.join("manifest.json");

    match tokio::fs::read_to_string(&path).await {
        Ok(content) => match serde_json::from_str::<LocalManifest>(&content) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("[WARN] Failed to parse local manifest: {e}");
                default_manifest()
            }
        },
        Err(_) => {
            println!("[UPDATE] No local manifest found, treating as fresh install");
            default_manifest()
        }
    }
}

fn default_manifest() -> LocalManifest {
    LocalManifest {
        version: "0.0.0".into(),
        files: vec![],
    }
}
