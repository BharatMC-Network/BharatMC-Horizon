//! Portable client-side Helium profiles (`<game_dir>/helium-profiles/<name>.json`) and
//! compact `HELIUM1:` share codes for exporting/importing settings, keybinds, pins, and HUD layouts.

use crate::pvp::Pvp;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

pub const SHARE_PREFIX: &str = "HELIUM1:";
pub const CURRENT_SCHEMA: u32 = 1;
pub const DEFAULT_PROFILE: &str = "default";
const MAX_CODE_BYTES: usize = 256 * 1024;
const MAX_DECOMPRESSED_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeliumProfile {
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub pinned: Vec<String>,
    #[serde(default)]
    pub options: BTreeMap<String, String>,
    /// Stored as `Vec<(String, String)>` for keys that repeat (`hudPlace:*`) so every widget
    /// position and scale survives round-trips verbatim.
    #[serde(default)]
    pub multi_options: Vec<(String, String)>,
}

impl HeliumProfile {
    /// Captures all PvP/HUD/camera/keybind settings from live state into a portable snapshot.
    pub fn capture(
        name: impl Into<String>,
        pvp: &Pvp,
        toggle_sprint: bool,
        toggle_crouch: bool,
        pinned: &[String],
    ) -> Self {
        let mut raw = String::with_capacity(2048);
        pvp.serialize(&mut raw);
        let mut options = BTreeMap::new();
        let mut multi_options = Vec::new();
        for line in raw.lines() {
            if let Some((k, v)) = line.split_once(':') {
                if k == "hudPlace" {
                    multi_options.push((k.to_owned(), v.to_owned()));
                } else {
                    options.insert(k.to_owned(), v.to_owned());
                }
            }
        }
        options.insert("toggleSprint".into(), toggle_sprint.to_string());
        options.insert("toggleCrouch".into(), toggle_crouch.to_string());
        Self {
            schema_version: CURRENT_SCHEMA,
            name: sanitize_display_name(&name.into()),
            pinned: pinned.to_vec(),
            options,
            multi_options,
        }
    }

    /// Applies this profile onto `pvp`, `toggle_sprint`, and `toggle_crouch`, returning the
    /// pinned module IDs cleanly.
    pub fn apply(&self, pvp: &mut Pvp, toggle_sprint: &mut bool, toggle_crouch: &mut bool) {
        let mut fresh = Pvp::default();
        for (k, v) in &self.options {
            match k.as_str() {
                "toggleSprint" => {
                    if let Ok(b) = v.parse::<bool>() {
                        *toggle_sprint = b;
                    }
                }
                "toggleCrouch" => {
                    if let Ok(b) = v.parse::<bool>() {
                        *toggle_crouch = b;
                    }
                }
                _ => {
                    let _ = fresh.parse_line(k, v);
                }
            }
        }
        for (k, v) in &self.multi_options {
            let _ = fresh.parse_line(k, v);
        }
        fresh.active_profile = sanitize_display_name(&self.name);
        if !self.pinned.is_empty() {
            fresh.pinned = self.pinned.clone();
        }
        *pvp = fresh;
    }

    /// Encodes this profile into a compact URL-safe `HELIUM1:<base64>` string.
    pub fn encode_share_code(&self) -> Result<String, String> {
        let json = serde_json::to_vec(self)
            .map_err(|e| format!("Failed to serialize Helium profile: {e}"))?;
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&json)
            .map_err(|e| format!("Failed to compress Helium profile: {e}"))?;
        let compressed = encoder
            .finish()
            .map_err(|e| format!("Failed to finalize Helium profile: {e}"))?;
        Ok(format!(
            "{SHARE_PREFIX}{}",
            URL_SAFE_NO_PAD.encode(compressed)
        ))
    }

    /// Decodes a `HELIUM1:...` share code or raw profile JSON cleanly with bounded allocation.
    pub fn decode_share_code(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("Paste a HELIUM1:... profile code first.".into());
        }
        if trimmed.starts_with('{') {
            if trimmed.len() > MAX_DECOMPRESSED_BYTES {
                return Err("Profile JSON is too large.".into());
            }
            let parsed: Self = serde_json::from_str(trimmed)
                .map_err(|e| format!("Invalid Helium profile JSON: {e}"))?;
            return parsed.validate();
        }
        let body = trimmed
            .strip_prefix(SHARE_PREFIX)
            .ok_or_else(|| "Code must start with HELIUM1: or be profile JSON.".to_owned())?;
        if body.len() > MAX_CODE_BYTES {
            return Err("Profile code exceeds maximum allowed length.".into());
        }
        let compressed = URL_SAFE_NO_PAD
            .decode(body.as_bytes())
            .map_err(|e| format!("Invalid base64 in Helium profile code: {e}"))?;
        let mut decoder = ZlibDecoder::new(compressed.as_slice());
        let mut out = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = decoder
                .read(&mut buf)
                .map_err(|e| format!("Failed to decompress Helium profile code: {e}"))?;
            if n == 0 {
                break;
            }
            if out.len() + n > MAX_DECOMPRESSED_BYTES {
                return Err("Decompressed profile exceeds safety limit.".into());
            }
            out.extend_from_slice(&buf[..n]);
        }
        let parsed: Self = serde_json::from_slice(&out)
            .map_err(|e| format!("Invalid Helium profile payload: {e}"))?;
        parsed.validate()
    }

    fn validate(mut self) -> Result<Self, String> {
        if self.schema_version == 0 || self.schema_version > CURRENT_SCHEMA {
            return Err(format!(
                "Unsupported Helium profile schema v{}.",
                self.schema_version
            ));
        }
        self.name = sanitize_display_name(&self.name);
        Ok(self)
    }
}

pub fn profiles_dir(game_dir: &Path) -> PathBuf {
    game_dir.join("helium-profiles")
}

pub fn sanitize_display_name(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(28)
        .collect();
    if cleaned.trim().is_empty() {
        DEFAULT_PROFILE.to_owned()
    } else {
        cleaned.trim().to_owned()
    }
}

pub fn profile_slug(name: &str) -> String {
    let slug: String = sanitize_display_name(name)
        .chars()
        .map(|c| if c == ' ' { '-' } else { c })
        .collect::<String>()
        .to_ascii_lowercase();
    if slug.is_empty() {
        DEFAULT_PROFILE.to_owned()
    } else {
        slug
    }
}

pub fn list_profiles(game_dir: &Path) -> Vec<String> {
    let dir = profiles_dir(game_dir);
    let mut names = vec![DEFAULT_PROFILE.to_owned()];
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json")
                && let Ok(text) = fs::read_to_string(&p)
                && let Ok(prof) = serde_json::from_str::<HeliumProfile>(&text)
            {
                let display = sanitize_display_name(&prof.name);
                if !names.iter().any(|n| n.eq_ignore_ascii_case(&display)) {
                    names.push(display);
                }
            }
        }
    }
    names
}

pub fn save_profile(game_dir: &Path, profile: &HeliumProfile) -> Result<PathBuf, String> {
    let dir = profiles_dir(game_dir);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create profiles directory: {e}"))?;
    let path = dir.join(format!("{}.json", profile_slug(&profile.name)));
    let json = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Failed to encode profile JSON: {e}"))?;
    horizon_core::settings_file::write(&path, &json)
        .map_err(|e| format!("Failed to save profile {}: {e}", path.display()))?;
    Ok(path)
}

pub fn load_profile(game_dir: &Path, name: &str) -> Result<HeliumProfile, String> {
    let dir = profiles_dir(game_dir);
    let direct = dir.join(format!("{}.json", profile_slug(name)));
    let text = fs::read_to_string(&direct)
        .map_err(|e| format!("Could not read profile '{name}': {e}"))?;
    serde_json::from_str::<HeliumProfile>(&text)
        .map_err(|e| format!("Corrupt profile '{name}': {e}"))?
        .validate()
}

pub fn delete_profile(game_dir: &Path, name: &str) -> Result<(), String> {
    let slug = profile_slug(name);
    if slug == DEFAULT_PROFILE {
        return Err("Cannot delete the default profile.".into());
    }
    let path = profiles_dir(game_dir).join(format!("{slug}.json"));
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|e| format!("Failed to delete profile '{name}': {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pvp_hud::{Place, WidgetId};

    #[test]
    fn share_code_round_trip_preserves_hud_binds_and_pins() {
        let mut pvp = Pvp::default();
        pvp.freelook_key = "key.keyboard.v".into();
        pvp.freelook_toggle = true;
        pvp.tweaks.hurt_cam_shake = 0;
        pvp.tweaks.health_indicator = true;
        pvp.tweaks.attack_indicator_bar = true;
        pvp.hud.fps = true;
        *pvp.layout.get_mut(WidgetId::Fps) = Place {
            at: Some((0.25, 0.15)),
            scale: 150,
        };
        let pinned = vec!["freelook".into(), "hurtcam".into()];

        let prof = HeliumProfile::capture("PvP Ranked", &pvp, true, false, &pinned);
        let code = prof.encode_share_code().expect("encode profile");
        assert!(code.starts_with(SHARE_PREFIX));

        let decoded = HeliumProfile::decode_share_code(&code).expect("decode profile");
        assert_eq!(decoded.name, "PvP Ranked");
        assert_eq!(decoded.pinned, pinned);

        let mut target = Pvp::default();
        let (mut sprint, mut crouch) = (false, true);
        decoded.apply(&mut target, &mut sprint, &mut crouch);
        assert!(sprint);
        assert!(!crouch);
        assert_eq!(target.active_profile, "PvP Ranked");
        assert_eq!(target.freelook_key, "key.keyboard.v");
        assert!(target.freelook_toggle);
        assert_eq!(target.tweaks.hurt_cam_shake, 0);
        assert!(target.tweaks.health_indicator);
        assert!(target.tweaks.attack_indicator_bar);
        assert!(target.hud.fps);
        assert_eq!(
            target.layout.get(WidgetId::Fps),
            Place {
                at: Some((0.25, 0.15)),
                scale: 150,
            }
        );
    }

    #[test]
    fn decode_rejects_bad_prefix_and_garbage() {
        assert!(HeliumProfile::decode_share_code("").is_err());
        assert!(HeliumProfile::decode_share_code("DAWN1:abc").is_err());
        assert!(HeliumProfile::decode_share_code("HELIUM1:not_valid_zlib!!!").is_err());
    }

    #[test]
    fn save_list_and_delete_profiles_respects_default_guard() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-profiles-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let prof = HeliumProfile::capture("UHC Duel", &Pvp::default(), true, false, &[]);
        save_profile(&dir, &prof).expect("save profile");
        let list = list_profiles(&dir);
        assert!(list.contains(&"default".to_owned()));
        assert!(list.contains(&"UHC Duel".to_owned()));
        let loaded = load_profile(&dir, "UHC Duel").expect("load saved");
        assert_eq!(loaded.name, "UHC Duel");
        assert!(delete_profile(&dir, "default").is_err());
        delete_profile(&dir, "UHC Duel").expect("delete custom profile");
        assert!(!list_profiles(&dir).contains(&"UHC Duel".to_owned()));
        let _ = fs::remove_dir_all(&dir);
    }
}
