use anyhow::{bail, Context, Result};
use common::manifest::ServerManifest;
use futures_util::StreamExt;
use std::path::Path;
use tokio::io::AsyncWriteExt;

/// Fetch the remote manifest from the server.
pub async fn fetch_manifest(base_url: &str) -> Result<ServerManifest> {
    let url = format!("{}/manifest.json", base_url);
    println!("[HTTP] Fetching manifest from {url}");

    let resp = reqwest::get(&url)
        .await
        .with_context(|| format!("Failed to fetch manifest from {url}"))?;

    if !resp.status().is_success() {
        bail!("Server returned {} for {url}", resp.status());
    }

    let manifest: ServerManifest = resp
        .json()
        .await
        .context("Failed to deserialize server manifest")?;

    Ok(manifest)
}

/// Download a file from the server with streaming, atomic replacement, and hash verification.
///
/// The file is first downloaded to `{dest}.tmp`, then verified against `expected_hash`,
/// and finally renamed to `dest`.
pub async fn download_file(
    base_url: &str,
    relative_path: &str,
    dest: &Path,
    expected_hash: &str,
) -> Result<()> {
    let url = format!("{}/files/{}", base_url, relative_path);

    // Create parent directories
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .with_context(|| format!("Failed to create directories for {}", dest.display()))?;
    }

    let tmp_path = dest.with_extension("tmp");

    // Stream download to temp file
    let resp = reqwest::get(&url)
        .await
        .with_context(|| format!("Failed to download {url}"))?;

    if !resp.status().is_success() {
        bail!("Server returned {} for {url}", resp.status());
    }

    let mut file = tokio::fs::File::create(&tmp_path)
        .await
        .with_context(|| format!("Failed to create temp file {}", tmp_path.display()))?;

    let mut stream = resp.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("Error reading response body")?;
        file.write_all(&chunk)
            .await
            .context("Error writing to temp file")?;
    }

    file.flush().await?;
    drop(file);

    // Verify hash
    let actual_hash = crate::hash::hash_file(&tmp_path).await?;
    if actual_hash != expected_hash {
        // Clean up temp file
        let _ = tokio::fs::remove_file(&tmp_path).await;
        bail!(
            "Hash mismatch for {relative_path}: expected {expected_hash}, got {actual_hash}"
        );
    }

    // Atomic replace
    tokio::fs::rename(&tmp_path, dest)
        .await
        .with_context(|| format!("Failed to rename {} -> {}", tmp_path.display(), dest.display()))?;

    Ok(())
}
