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
    #[serde(default)]
    pub version: Option<String>,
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

fn long_path_base(dir: &Path) -> std::path::PathBuf {
    let resolved = fs::canonicalize(dir).unwrap_or_else(|_| {
        std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf())
    });
    #[cfg(windows)]
    {
        let s = resolved.to_string_lossy();
        if !s.starts_with(r"\\?\") {
            return std::path::PathBuf::from(format!(r"\\?\{s}"));
        }
    }
    resolved
}

#[cfg(unix)]
fn available_disk_space(path: &Path) -> Result<u64, String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|e| format!("Invalid path {}: {e}", path.display()))?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if rc != 0 {
        return Err(format!(
            "Failed to query free disk space for {}: {}",
            path.display(),
            io::Error::last_os_error()
        ));
    }
    Ok((stat.f_bavail as u64).saturating_mul(stat.f_frsize as u64))
}

#[cfg(windows)]
fn available_disk_space(path: &Path) -> Result<u64, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    let mut free_bytes: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_bytes,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(format!(
            "Failed to query free disk space for {}: {}",
            path.display(),
            io::Error::last_os_error()
        ));
    }
    Ok(free_bytes)
}

#[cfg(not(any(unix, windows)))]
fn available_disk_space(_path: &Path) -> Result<u64, String> {
    Ok(u64::MAX)
}

fn ensure_free_space(dir: &Path, archive_size: u64) -> Result<(), String> {
    if archive_size == 0 {
        return Ok(());
    }
    let required = archive_size.saturating_mul(3);
    let available = available_disk_space(dir)?;
    if available < required {
        let need_mb = required.div_ceil(1024 * 1024);
        let avail_mb = available / (1024 * 1024);
        return Err(format!(
            "Not enough free disk space in {} (need at least {need_mb} MB for archive plus 2x extraction overhead, only {avail_mb} MB available). Free up disk space and retry.",
            dir.display()
        ));
    }
    Ok(())
}

fn verify_and_unpack(
    part_path: &Path,
    archive_path: &Path,
    resources_dir: &Path,
    manifest: &BundleManifest,
    total: u64,
    actual_sha256: &str,
) -> Result<(), String> {
    if let Some(expected_size) = manifest.size {
        if total != expected_size {
            let _ = fs::remove_file(part_path);
            return Err(format!(
                "Size mismatch for {}: expected {expected_size} bytes, got {total}",
                manifest.url
            ));
        }
    }
    if !actual_sha256.eq_ignore_ascii_case(&manifest.sha256) {
        let _ = fs::remove_file(part_path);
        return Err(format!(
            "SHA-256 mismatch for {}: expected {}, got {actual_sha256}",
            manifest.url, manifest.sha256
        ));
    }

    fs::rename(part_path, archive_path)
        .map_err(|e| format!("Failed to finalize {}: {e}", archive_path.display()))?;

    let file = File::open(archive_path)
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
    let extract_base = long_path_base(resources_dir);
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
        let dst = extract_base.join(&rel);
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
    let _ = fs::remove_file(archive_path);
    Ok(())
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
    if let Some(expected_size) = manifest.size {
        ensure_free_space(resources_dir, expected_size)?;
    }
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
    if manifest.size.is_none() {
        if let Some(len) = resp
            .header("Content-Length")
            .and_then(|v| v.parse::<u64>().ok())
        {
            ensure_free_space(resources_dir, len)?;
        }
    }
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

    let actual_sha256: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    verify_and_unpack(
        &part_path,
        &archive_path,
        resources_dir,
        &manifest,
        total,
        &actual_sha256,
    )?;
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

    #[test]
    fn free_space_check_rejects_insufficient_space() {
        let tmp = tempfile::tempdir().unwrap();
        let err = ensure_free_space(tmp.path(), u64::MAX / 2).unwrap_err();
        assert!(
            err.contains("Not enough free disk space"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn corrupt_stream_aborts_and_deletes_partial() {
        let tmp = tempfile::tempdir().unwrap();
        let part = tmp.path().join(".bundle.tar.zst.part");
        let archive = tmp.path().join(".bundle.tar.zst");
        fs::write(&part, b"corrupt zstd bytes").unwrap();

        let manifest = BundleManifest {
            version: Some("26.4.1".into()),
            url: "https://example.invalid/26.4.1.tar.zst".into(),
            sha256: "0000000000000000000000000000000000000000000000000000000000000000".into(),
            size: Some(18),
        };
        let actual = sha256_hex(&part).unwrap();
        let err = verify_and_unpack(&part, &archive, tmp.path(), &manifest, 18, &actual)
            .unwrap_err();
        assert!(err.contains("SHA-256 mismatch"), "unexpected error: {err}");
        assert!(!part.exists(), "partial file should be deleted on mismatch");
        assert!(!archive.exists(), "archive should not exist on mismatch");
    }
}
