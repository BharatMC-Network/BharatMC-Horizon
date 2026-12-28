//! Safe self-update staging and next-start exe swap:
//! 1. Download to `<exe>.new[.exe].part`.
//! 2. Verify `SHA256SUMS.sig` against `OFFLINE_KEYS` (via `trusted_keys_for`) and SHA-256 of `.part`
//!    against `SHA256SUMS`, then rename to `<exe>.new[.exe]`.
//! 3. On next start, re-verify `.new`, rename running exe aside to `.old`, rename `.new` into place,
//!    relaunch, and delete `.old` on the new process's start.
//! Any verification failure deletes the partial/staged file, keeps the running exe, and surfaces
//! a single-line error.

use horizon_release_sign::{PublicKey, Sha256};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Serialize, Deserialize)]
struct SwapProof {
    tag: String,
    asset: String,
    sums: String,
    sig: String,
}

fn suffixed_exe_path(exe: &Path, tag: &str) -> PathBuf {
    let parent = exe.parent().unwrap_or_else(|| Path::new("."));
    let stem = exe
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("horizon-launcher");
    match exe.extension().and_then(|e| e.to_str()) {
        Some(ext) if !ext.is_empty() => parent.join(format!("{stem}.{tag}.{ext}")),
        _ => parent.join(format!("{stem}.{tag}")),
    }
}

pub fn new_exe_path(exe: &Path) -> PathBuf {
    suffixed_exe_path(exe, "new")
}

pub fn part_exe_path(exe: &Path) -> PathBuf {
    let mut os = new_exe_path(exe).into_os_string();
    os.push(".part");
    PathBuf::from(os)
}

pub fn old_exe_path(exe: &Path) -> PathBuf {
    suffixed_exe_path(exe, "old")
}

pub fn proof_path(exe: &Path) -> PathBuf {
    let mut os = new_exe_path(exe).into_os_string();
    os.push(".proof.json");
    PathBuf::from(os)
}

pub fn tried_path(exe: &Path) -> PathBuf {
    let mut os = new_exe_path(exe).into_os_string();
    os.push(".tried");
    PathBuf::from(os)
}

/// Clears `.tried` after a successful start (e.g. after first paint) and retries best-effort
/// cleanup of `.old`.
pub fn clear_tried_marker(exe: &Path) {
    let _ = fs::remove_file(tried_path(exe));
    let _ = fs::remove_file(old_exe_path(exe));
}

fn one_line(msg: impl ToString) -> String {
    msg.to_string()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| one_line(e))?;
    let mut hasher = Sha256::default();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| one_line(e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.hex())
}

fn verify_file_against_proof(
    path: &Path,
    tag: &str,
    asset: &str,
    sums: &[u8],
    sig: &str,
    keys: &[PublicKey],
) -> Result<(), String> {
    let entries = horizon_release_sign::verify(tag, sums, sig, keys).map_err(one_line)?;
    let expected = entries
        .into_iter()
        .find_map(|(name, hex)| (name == asset).then_some(hex))
        .ok_or_else(|| format!("{asset} missing from signed SHA256SUMS for {tag}"))?;
    let actual = sha256_file(path)?;
    horizon_release_sign::check(asset, &expected, &actual).map_err(one_line)
}

/// Stages `bytes` to `.new[.exe].part`, verifies signature (`keys`) and SHA-256 (`sums`), and
/// atomically renames to `.new[.exe]` with its proof sidecar. On any error, deletes `.part` and
/// returns a single-line error.
pub fn stage(
    exe: &Path,
    tag: &str,
    asset: &str,
    bytes: &[u8],
    sums: &[u8],
    sig: &str,
    keys: &[PublicKey],
) -> Result<PathBuf, String> {
    let part = part_exe_path(exe);
    let new_path = new_exe_path(exe);
    let proof = proof_path(exe);
    let cleanup = || {
        let _ = fs::remove_file(&part);
    };
    if let Err(e) = fs::write(&part, bytes) {
        cleanup();
        return Err(one_line(format!("Failed to write {}: {e}", part.display())));
    }
    if let Err(e) = verify_file_against_proof(&part, tag, asset, sums, sig, keys) {
        cleanup();
        return Err(e);
    }
    let proof_json = serde_json::to_vec(&SwapProof {
        tag: tag.to_owned(),
        asset: asset.to_owned(),
        sums: String::from_utf8_lossy(sums).into_owned(),
        sig: sig.to_owned(),
    })
    .map_err(one_line)?;
    if let Err(e) = fs::write(&proof, proof_json) {
        cleanup();
        return Err(one_line(format!("Failed to write proof: {e}")));
    }
    if let Err(e) = fs::rename(&part, &new_path) {
        cleanup();
        let _ = fs::remove_file(&proof);
        return Err(one_line(format!("Failed to rename staged update: {e}")));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&new_path, fs::Permissions::from_mode(0o755));
    }
    Ok(new_path)
}

/// Cleans up `.old` from a prior swap; if `.new` exists and verifies against `keys`, renames the
/// running `exe` aside to `.old`, moves `.new` into `exe`, and returns `Ok(Some(exe))` so the
/// caller can relaunch. On verification failure, deletes `.new` + proof, keeps `exe`, and returns
/// a single-line error.
pub fn prepare_swap_on_startup(exe: &Path, keys: &[PublicKey]) -> Result<Option<PathBuf>, String> {
    let old = old_exe_path(exe);
    let _ = fs::remove_file(&old);

    let new_path = new_exe_path(exe);
    let proof = proof_path(exe);
    if !new_path.exists() {
        return Ok(None);
    }

    let drop_staged = || {
        let _ = fs::remove_file(&new_path);
        let _ = fs::remove_file(&proof);
    };

    let proof_bytes = match fs::read(&proof) {
        Ok(b) => b,
        Err(e) => {
            drop_staged();
            return Err(one_line(format!("Staged update proof missing: {e}")));
        }
    };
    let parsed: SwapProof = match serde_json::from_slice(&proof_bytes) {
        Ok(p) => p,
        Err(e) => {
            drop_staged();
            return Err(one_line(format!("Staged update proof invalid: {e}")));
        }
    };
    if let Err(e) = verify_file_against_proof(
        &new_path,
        &parsed.tag,
        &parsed.asset,
        parsed.sums.as_bytes(),
        &parsed.sig,
        keys,
    ) {
        drop_staged();
        return Err(e);
    }

    if let Err(e) = fs::rename(exe, &old) {
        return Err(one_line(format!("Could not move current exe aside: {e}")));
    }
    if let Err(e) = fs::rename(&new_path, exe) {
        let _ = fs::rename(&old, exe);
        drop_staged();
        return Err(one_line(format!("Could not move new exe into place: {e}")));
    }
    let _ = fs::remove_file(&proof);
    if let Err(e) = fs::write(tried_path(exe), b"1") {
        let _ = fs::rename(exe, &new_path);
        let _ = fs::rename(&old, exe);
        return Err(one_line(format!("Could not write .tried marker: {e}")));
    }
    Ok(Some(exe.to_path_buf()))
}

/// Relaunches `exe` with the current process's arguments. If the swapped binary exits non-zero
/// while `.tried` still exists, restores `.old` over `exe`, deletes `.new` and `.tried`,
/// relaunches once, and surfaces `"update failed, rolled back"`.
pub fn relaunch(exe: &Path) -> Result<i32, String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let status = Command::new(exe)
        .args(&args)
        .status()
        .map_err(|e| one_line(format!("Failed to relaunch {}: {e}", exe.display())))?;
    if !status.success() && tried_path(exe).exists() {
        let old = old_exe_path(exe);
        let _ = fs::remove_file(new_exe_path(exe));
        let _ = fs::remove_file(tried_path(exe));
        if old.exists() {
            let failed = suffixed_exe_path(exe, "failed");
            let _ = fs::remove_file(&failed);
            let _ = fs::rename(exe, &failed);
            if fs::rename(&old, exe).is_ok() {
                let _ = fs::remove_file(&failed);
                eprintln!("update failed, rolled back");
                let retry = Command::new(exe).args(&args).status();
                return Ok(retry.map(|s| s.code().unwrap_or(1)).unwrap_or(1));
            }
        }
        eprintln!("update failed, rolled back");
        return Ok(status.code().unwrap_or(1));
    }
    Ok(status.code().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_release_sign::{sha256_hex, sums_file, SigningKey};

    #[test]
    fn windows_and_unix_paths_match_spec() {
        let win = Path::new("C:/app/horizon-launcher.exe");
        assert_eq!(
            new_exe_path(win),
            Path::new("C:/app/horizon-launcher.new.exe")
        );
        assert_eq!(
            part_exe_path(win),
            Path::new("C:/app/horizon-launcher.new.exe.part")
        );
        assert_eq!(
            old_exe_path(win),
            Path::new("C:/app/horizon-launcher.old.exe")
        );

        let unix = Path::new("/app/horizon-launcher");
        assert_eq!(new_exe_path(unix), Path::new("/app/horizon-launcher.new"));
        assert_eq!(
            part_exe_path(unix),
            Path::new("/app/horizon-launcher.new.part")
        );
        assert_eq!(old_exe_path(unix), Path::new("/app/horizon-launcher.old"));
    }

    #[test]
    fn stage_rejects_corrupt_or_upstream_signed_and_deletes_partial() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("horizon-launcher.exe");
        fs::write(&exe, b"old-exe").unwrap();

        let (our_key, _) = SigningKey::generate().unwrap();
        let (upstream_key, _) = SigningKey::generate().unwrap();
        let keys = [our_key.public()];
        let asset = "horizon-launcher.exe";
        let payload = b"new-exe-v9.9.9";
        let sums = sums_file(&[(asset.to_owned(), sha256_hex(payload))]);

        // Upstream-signed fails and removes .part.
        let upstream_sig = upstream_key.sign("launcher@0.2.150", sums.as_bytes());
        let err = stage(
            &exe,
            "launcher@0.2.150",
            asset,
            payload,
            sums.as_bytes(),
            &upstream_sig,
            &keys,
        )
        .unwrap_err();
        assert!(!err.contains('\n'), "{err}");
        assert!(!part_exe_path(&exe).exists());
        assert!(!new_exe_path(&exe).exists());

        // Corrupted SHA256SUMS fails and removes .part.
        let bad_sums = sums_file(&[(asset.to_owned(), "00".repeat(32))]);
        let bad_sig = our_key.sign("v9.9.9", bad_sums.as_bytes());
        let err = stage(
            &exe,
            "v9.9.9",
            asset,
            payload,
            bad_sums.as_bytes(),
            &bad_sig,
            &keys,
        )
        .unwrap_err();
        assert!(!err.contains('\n'), "{err}");
        assert!(!part_exe_path(&exe).exists());

        // Valid v9.9.9 stages .new and swaps on startup.
        let good_sig = our_key.sign("v9.9.9", sums.as_bytes());
        stage(
            &exe,
            "v9.9.9",
            asset,
            payload,
            sums.as_bytes(),
            &good_sig,
            &keys,
        )
        .unwrap();
        assert!(new_exe_path(&exe).exists());
        assert!(!part_exe_path(&exe).exists());

        let swapped = prepare_swap_on_startup(&exe, &keys).unwrap();
        assert_eq!(swapped.as_deref(), Some(exe.as_path()));
        assert_eq!(fs::read(&exe).unwrap(), payload);
        assert!(old_exe_path(&exe).exists());
        assert!(tried_path(&exe).exists());

        // Successful start clears .tried and deletes .old.
        clear_tried_marker(&exe);
        assert!(!tried_path(&exe).exists());
        assert!(!old_exe_path(&exe).exists());
    }

    #[cfg(unix)]
    #[test]
    fn non_zero_exit_with_tried_marker_rolls_back_to_old_exe() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("horizon-launcher");
        let old_script = b"#!/bin/sh\necho 'horizon-launcher 1.0.0'\nexit 0\n";
        let bad_new_script = b"#!/bin/sh\nexit 1\n";
        fs::write(&exe, old_script).unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();

        let (our_key, _) = SigningKey::generate().unwrap();
        let keys = [our_key.public()];
        let asset = "horizon-launcher";
        let sums = sums_file(&[(asset.to_owned(), sha256_hex(bad_new_script))]);
        let sig = our_key.sign("v9.9.9", sums.as_bytes());
        stage(
            &exe,
            "v9.9.9",
            asset,
            bad_new_script,
            sums.as_bytes(),
            &sig,
            &keys,
        )
        .unwrap();

        let swapped = prepare_swap_on_startup(&exe, &keys).unwrap().unwrap();
        assert!(tried_path(&exe).exists());
        let code = relaunch(&swapped).unwrap();
        assert_eq!(code, 0);
        assert!(!tried_path(&exe).exists());
        assert!(!new_exe_path(&exe).exists());
        assert_eq!(fs::read(&exe).unwrap(), old_script);
    }
}
