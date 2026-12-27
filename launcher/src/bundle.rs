//! Prebuilt resource bundle (`bundle` feature): fetches `<base>/26.4.1.json` ->
//! `{ url, sha256, size }`, downloads and verifies the `.tar.zst` archive, and unpacks it
//! directly into the version's resources directory so Java and the jar pipeline are skipped.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const DEFAULT_BUNDLE_BASE: &str =
    "https://github.com/BharatMC-Network/BharatMC-Horizon/releases/download/resources";

#[derive(Debug, Deserialize)]
pub struct BundleManifest {
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub size: Option<u64>,
}

pub fn bundle_base() -> String {
    std::env::var("HORIZON_BUNDLE_URL")
        .ok()
        .map(|s| s.trim_end_matches('/').to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_BUNDLE_BASE.to_owned())
}

fn sha256_hex(path: &Path) -> Result<String, String> {
    let mut file =
        File::open(path).map_err(|e| format!("Failed to open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn safe_rel_path(path: &Path) -> bool {
    path.components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// Fetch `<base>/<version>.json`, download and SHA-256-verify the `.tar.zst` archive,
/// and unpack it into `resources_dir`.
pub fn fetch_and_unpack(
    base: &str,
    version: &str,
    resources_dir: &Path,
    cancel: &AtomicBool,
    log: &dyn Fn(String),
) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) {
        return Err("Cancelled".into());
    }
    let manifest_url = format!("{}/{version}.json", base.trim_end_matches('/'));
    log(format!(
        "Checking prebuilt resource bundle at {manifest_url}"
    ));
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(60))
        .timeout_connect(Duration::from_secs(10))
        .build();
    let resp = agent
        .get(&manifest_url)
        .call()
        .map_err(|e| format!("Failed to fetch bundle manifest {manifest_url}: {e}"))?;
    let manifest: BundleManifest = serde_json::from_reader(resp.into_reader())
        .map_err(|e| format!("Invalid bundle manifest {manifest_url}: {e}"))?;

    if cancel.load(Ordering::Acquire) {
        return Err("Cancelled".into());
    }
    fs::create_dir_all(resources_dir)
        .map_err(|e| format!("Failed to create {}: {e}", resources_dir.display()))?;
    let part_path = resources_dir.join(".bundle.tar.zst.part");
    let archive_path = resources_dir.join(".bundle.tar.zst");

    log(format!(
        "Downloading prebuilt resource bundle from {}",
        manifest.url
    ));
    let resp = agent
        .get(&manifest.url)
        .call()
        .map_err(|e| format!("Failed to download bundle {}: {e}", manifest.url))?;
    let mut reader = resp.into_reader();
    let mut out = File::create(&part_path)
        .map_err(|e| format!("Failed to create {}: {e}", part_path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        if cancel.load(Ordering::Acquire) {
            let _ = fs::remove_file(&part_path);
            return Err("Cancelled".into());
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Failed reading bundle {}: {e}", manifest.url))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("Failed writing {}: {e}", part_path.display()))?;
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    out.flush()
        .map_err(|e| format!("Failed flushing {}: {e}", part_path.display()))?;
    drop(out);

    if let Some(expected_size) = manifest.size {
        if total != expected_size {
            let _ = fs::remove_file(&part_path);
            return Err(format!(
                "Size mismatch for {}: expected {expected_size} bytes, got {total}",
                manifest.url
            ));
        }
    }
    let actual_sha256: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if !actual_sha256.eq_ignore_ascii_case(&manifest.sha256) {
        let _ = fs::remove_file(&part_path);
        return Err(format!(
            "SHA-256 mismatch for {}: expected {}, got {actual_sha256}",
            manifest.url, manifest.sha256
        ));
    }

    fs::rename(&part_path, &archive_path)
        .map_err(|e| format!("Failed to finalize {}: {e}", archive_path.display()))?;

    let file = File::open(&archive_path)
        .map_err(|e| format!("Failed to open {}: {e}", archive_path.display()))?;
    let decoder = zstd::stream::read::Decoder::new(file).map_err(|e| {
        format!(
            "Failed to initialize zstd decoder for {}: {e}",
            manifest.url
        )
    })?;
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|e| format!("Failed reading tar entries from {}: {e}", manifest.url))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("Corrupt tar entry in {}: {e}", manifest.url))?;
        let rel = entry
            .path()
            .map_err(|e| format!("Invalid path in {}: {e}", manifest.url))?
            .into_owned();
        if !safe_rel_path(&rel) {
            return Err(format!(
                "Unsafe path {:?} in bundle {}",
                rel.display(),
                manifest.url
            ));
        }
        let dst = resources_dir.join(&rel);
        if entry.header().entry_type().is_dir() {
            fs::create_dir_all(&dst)
                .map_err(|e| format!("Failed to create {}: {e}", dst.display()))?;
        } else if entry.header().entry_type().is_file() {
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
            }
            let mut out = File::create(&dst)
                .map_err(|e| format!("Failed to create {}: {e}", dst.display()))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Failed to extract {}: {e}", dst.display()))?;
        }
    }
    let _ = fs::remove_file(&archive_path);
    let _ = sha256_hex; // keep helper available for tests
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_unsafe_bundle_paths() {
        assert!(safe_rel_path(Path::new("assets/minecraft/lang/en_us.json")));
        assert!(!safe_rel_path(Path::new("../escape")));
        assert!(!safe_rel_path(Path::new("/abs/path")));
    }
}
