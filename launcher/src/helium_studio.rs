//! Pre-Launch Helium Quick Studio (`horizon-extras.txt` + `helium-profiles/*.json`).
//! Caches instance state per `game_dir` so Home redraws perform zero per-frame disk I/O.
use super::*;
use crate::glass_ui::{self as ui, white};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use horizon_theme::glass::{fill, ink, radius};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const SHARE_PREFIX: &str = "HELIUM1:";
const CURRENT_SCHEMA: u32 = 1;
const DEFAULT_PROFILE: &str = "default";
const MAX_CODE_BYTES: usize = 256 * 1024;
const MAX_DECOMPRESSED_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct HeliumProfileDoc {
    schema_version: u32,
    name: String,
    #[serde(default)]
    pinned: Vec<String>,
    #[serde(default)]
    options: BTreeMap<String, String>,
    #[serde(default)]
    multi_options: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HeliumSnapshot {
    pub active_profile: String,
    pub profiles: Vec<String>,
    pub freelook: bool,
    pub hurt_zero: bool,
    pub attack_bar: bool,
    pub health_ind: bool,
    pub static_fov: bool,
    pub orbital_home: bool,
    pub drop_prev: bool,
    pub tnt_timer: bool,
    pub nick_hider: bool,
}

impl Default for HeliumSnapshot {
    fn default() -> Self {
        Self {
            active_profile: DEFAULT_PROFILE.to_owned(),
            profiles: vec![DEFAULT_PROFILE.to_owned()],
            freelook: true,
            hurt_zero: false,
            attack_bar: false,
            health_ind: false,
            static_fov: false,
            orbital_home: true,
            drop_prev: false,
            tnt_timer: false,
            nick_hider: false,
        }
    }
}

#[derive(Default)]
pub(super) struct HeliumStudio {
    game_dir: Option<PathBuf>,
    dirty: bool,
    pub snap: HeliumSnapshot,
    pub status: Option<(bool, String)>,
}

impl HeliumStudio {
    pub(super) fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub(super) fn sync(&mut self, game_dir: &Path) {
        if !self.dirty && self.game_dir.as_deref() == Some(game_dir) {
            return;
        }
        let raw = fs::read_to_string(game_dir.join("horizon-extras.txt")).unwrap_or_default();
        self.snap = parse_snapshot(&raw, &list_profiles(game_dir));
        if self.game_dir.as_deref() != Some(game_dir) {
            self.status = None;
        }
        self.game_dir = Some(game_dir.to_path_buf());
        self.dirty = false;
    }

    fn set_key(&mut self, game_dir: &Path, key: &str, value: &str) {
        let path = game_dir.join("horizon-extras.txt");
        let existing = fs::read_to_string(&path).unwrap_or_default();
        let next = upsert_extras_lines(&existing, &[(key, value)], &[]);
        if let Err(e) = horizon_platform::settings_file::write(&path, &next) {
            self.status = Some((
                true,
                trf("Could not save setting: {err}", &[("err", &e.to_string())]),
            ));
            return;
        }
        self.snap = parse_snapshot(&next, &list_profiles(game_dir));
        self.game_dir = Some(game_dir.to_path_buf());
        self.dirty = false;
        self.status = None;
    }

    fn cycle_profile(&mut self, game_dir: &Path) {
        self.sync(game_dir);
        let list = &self.snap.profiles;
        if list.len() <= 1 {
            self.status = Some((
                false,
                tr("Save custom profiles in Helium Studio (Right-Shift) or import a HELIUM1 code.")
                    .into(),
            ));
            return;
        }
        let idx = list
            .iter()
            .position(|p| p == &self.snap.active_profile)
            .unwrap_or(0);
        let target = list[(idx + 1) % list.len()].clone();
        if target == DEFAULT_PROFILE {
            self.set_key(game_dir, "activeProfile", DEFAULT_PROFILE);
            self.status = Some((
                false,
                trf("Active profile: {name}", &[("name", DEFAULT_PROFILE)]),
            ));
            return;
        }
        let file = game_dir
            .join("helium-profiles")
            .join(format!("{}.json", profile_slug(&target)));
        match fs::read_to_string(&file).and_then(|s| {
            serde_json::from_str::<HeliumProfileDoc>(&s)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        }) {
            Ok(doc) => match self.apply_doc(game_dir, &doc) {
                Ok(name) => {
                    let msg = trf("Switched profile to {name}.", &[("name", &name)]);
                    self.status = Some((false, msg));
                }
                Err(e) => self.status = Some((true, e)),
            },
            Err(_) => {
                self.set_key(game_dir, "activeProfile", &target);
            }
        }
    }

    fn copy_share_code(&mut self, game_dir: &Path) -> Option<String> {
        self.sync(game_dir);
        let raw = fs::read_to_string(game_dir.join("horizon-extras.txt")).unwrap_or_default();
        let doc = capture_from_extras(&self.snap.active_profile, &raw);
        match encode_share_code(&doc) {
            Ok(code) => {
                let msg = trf(
                    "Copied HELIUM1 profile code for {name}.",
                    &[("name", &doc.name)],
                );
                self.status = Some((false, msg));
                Some(code)
            }
            Err(e) => {
                self.status = Some((true, e));
                None
            }
        }
    }

    fn import_share_code(&mut self, game_dir: &Path, raw: &str) {
        match decode_share_code(raw).and_then(|doc| {
            save_profile_doc(game_dir, &doc)?;
            self.apply_doc(game_dir, &doc)
        }) {
            Ok(name) => {
                let msg = trf("Imported and applied profile {name}.", &[("name", &name)]);
                self.status = Some((false, msg));
            }
            Err(e) => {
                self.status = Some((true, e));
            }
        }
    }

    fn apply_doc(&mut self, game_dir: &Path, doc: &HeliumProfileDoc) -> Result<String, String> {
        let name = sanitize_display_name(&doc.name);
        let path = game_dir.join("horizon-extras.txt");
        let existing = fs::read_to_string(&path).unwrap_or_default();
        let mut pairs: Vec<(&str, String)> = Vec::with_capacity(doc.options.len() + 2);
        for (k, v) in &doc.options {
            pairs.push((k.as_str(), v.clone()));
        }
        pairs.push(("activeProfile", name.clone()));
        if !doc.pinned.is_empty() {
            pairs.push(("heliumPinned", doc.pinned.join(",")));
        }
        let borrowed: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let next = upsert_extras_lines(&existing, &borrowed, &doc.multi_options);
        horizon_platform::settings_file::write(&path, &next)
            .map_err(|e| format!("Failed to write horizon-extras.txt: {e}"))?;
        self.snap = parse_snapshot(&next, &list_profiles(game_dir));
        self.game_dir = Some(game_dir.to_path_buf());
        self.dirty = false;
        Ok(name)
    }
}

fn parse_bool_default(map: &BTreeMap<&str, &str>, key: &str, default: bool) -> bool {
    map.get(key)
        .and_then(|v| v.trim().parse::<bool>().ok())
        .unwrap_or(default)
}

fn parse_snapshot(raw: &str, profiles: &[String]) -> HeliumSnapshot {
    let mut map = BTreeMap::new();
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once(':') {
            map.insert(k.trim(), v.trim());
        }
    }
    let hurt_shake = map
        .get("hurtCamShake")
        .and_then(|v| v.parse::<u8>().ok())
        .unwrap_or(100);
    let active_profile = map
        .get("activeProfile")
        .map(|s| sanitize_display_name(s))
        .unwrap_or_else(|| DEFAULT_PROFILE.to_owned());
    HeliumSnapshot {
        active_profile,
        profiles: profiles.to_vec(),
        freelook: parse_bool_default(&map, "freelook", true),
        hurt_zero: hurt_shake == 0,
        attack_bar: parse_bool_default(&map, "attackIndicatorBar", false),
        health_ind: parse_bool_default(&map, "healthIndicator", false),
        static_fov: parse_bool_default(&map, "staticFov", false),
        orbital_home: parse_bool_default(&map, "orbitalHome", true),
        drop_prev: parse_bool_default(&map, "dropPrevention", false),
        tnt_timer: parse_bool_default(&map, "tntTimer", false),
        nick_hider: parse_bool_default(&map, "nickHider", false),
    }
}

fn upsert_extras_lines(
    existing: &str,
    updates: &[(&str, &str)],
    multi_hud_places: &[(String, String)],
) -> String {
    let replace_places = !multi_hud_places.is_empty();
    let mut out_lines: Vec<String> = Vec::new();
    let mut seen: Vec<bool> = vec![false; updates.len()];
    for line in existing.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((k, _)) = trimmed.split_once(':') {
            let k = k.trim();
            if replace_places && k == "hudPlace" {
                continue;
            }
            if let Some(pos) = updates.iter().position(|(uk, _)| *uk == k) {
                if !seen[pos] {
                    out_lines.push(format!("{}:{}", updates[pos].0, updates[pos].1));
                    seen[pos] = true;
                }
                continue;
            }
        }
        out_lines.push(line.to_owned());
    }
    for (i, (k, v)) in updates.iter().enumerate() {
        if !seen[i] {
            out_lines.push(format!("{k}:{v}"));
        }
    }
    for (k, v) in multi_hud_places {
        out_lines.push(format!("{k}:{v}"));
    }
    if out_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", out_lines.join("\n"))
    }
}

fn sanitize_display_name(raw: &str) -> String {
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

fn profile_slug(name: &str) -> String {
    let slug: String = sanitize_display_name(name)
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if slug.is_empty() {
        DEFAULT_PROFILE.to_owned()
    } else {
        slug
    }
}

fn list_profiles(game_dir: &Path) -> Vec<String> {
    let mut names = vec![DEFAULT_PROFILE.to_owned()];
    let Ok(entries) = fs::read_dir(game_dir.join("helium-profiles")) else {
        return names;
    };
    let mut custom = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_owned();
        if stem == DEFAULT_PROFILE || stem.is_empty() {
            continue;
        }
        let display = fs::read_to_string(&p)
            .ok()
            .and_then(|s| serde_json::from_str::<HeliumProfileDoc>(&s).ok())
            .map_or(stem, |d| sanitize_display_name(&d.name));
        if display != DEFAULT_PROFILE && !custom.contains(&display) {
            custom.push(display);
        }
    }
    custom.sort_by_key(|a| a.to_ascii_lowercase());
    names.extend(custom);
    names
}

fn save_profile_doc(game_dir: &Path, doc: &HeliumProfileDoc) -> Result<(), String> {
    let dir = game_dir.join("helium-profiles");
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create helium-profiles dir: {e}"))?;
    let path = dir.join(format!("{}.json", profile_slug(&doc.name)));
    let json = serde_json::to_string_pretty(doc)
        .map_err(|e| format!("Could not serialize Helium profile: {e}"))?;
    horizon_platform::settings_file::write(&path, &json)
        .map_err(|e| format!("Could not save Helium profile: {e}"))
}

fn capture_from_extras(name: &str, raw: &str) -> HeliumProfileDoc {
    let mut options = BTreeMap::new();
    let mut multi_options = Vec::new();
    let mut pinned = Vec::new();
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let k = k.trim();
            let v = v.trim();
            if k == "hudPlace" {
                multi_options.push((k.to_owned(), v.to_owned()));
            } else if k == "heliumPinned" {
                pinned = v
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
            } else if !k.is_empty() {
                options.insert(k.to_owned(), v.to_owned());
            }
        }
    }
    HeliumProfileDoc {
        schema_version: CURRENT_SCHEMA,
        name: sanitize_display_name(name),
        pinned,
        options,
        multi_options,
    }
}

fn encode_share_code(doc: &HeliumProfileDoc) -> Result<String, String> {
    let json =
        serde_json::to_vec(doc).map_err(|e| format!("Failed to serialize Helium profile: {e}"))?;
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

fn decode_share_code(raw: &str) -> Result<HeliumProfileDoc, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(tr("Copy a HELIUM1:... profile code first.").into());
    }
    if trimmed.starts_with('{') {
        if trimmed.len() > MAX_DECOMPRESSED_BYTES {
            return Err(tr("Profile JSON is too large.").into());
        }
        let parsed: HeliumProfileDoc = serde_json::from_str(trimmed).map_err(|e| {
            trf(
                "Invalid Helium profile JSON: {err}",
                &[("err", &e.to_string())],
            )
        })?;
        return validate_doc(parsed);
    }
    let body = trimmed
        .strip_prefix(SHARE_PREFIX)
        .ok_or_else(|| tr("Clipboard does not start with HELIUM1:.").to_string())?;
    if body.len() > MAX_CODE_BYTES {
        return Err(tr("Profile code exceeds maximum allowed length.").into());
    }
    let compressed = URL_SAFE_NO_PAD.decode(body.as_bytes()).map_err(|e| {
        trf(
            "Invalid base64 in Helium code: {err}",
            &[("err", &e.to_string())],
        )
    })?;
    let mut decoder = ZlibDecoder::new(compressed.as_slice());
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = decoder.read(&mut buf).map_err(|e| {
            trf(
                "Failed to decode Helium code: {err}",
                &[("err", &e.to_string())],
            )
        })?;
        if n == 0 {
            break;
        }
        if out.len() + n > MAX_DECOMPRESSED_BYTES {
            return Err(tr("Decompressed profile exceeds safety limit.").into());
        }
        out.extend_from_slice(&buf[..n]);
    }
    let parsed: HeliumProfileDoc = serde_json::from_slice(&out).map_err(|e| {
        trf(
            "Invalid Helium profile payload: {err}",
            &[("err", &e.to_string())],
        )
    })?;
    validate_doc(parsed)
}

fn validate_doc(mut doc: HeliumProfileDoc) -> Result<HeliumProfileDoc, String> {
    if doc.schema_version == 0 || doc.schema_version > CURRENT_SCHEMA {
        return Err(trf(
            "Unsupported Helium profile schema v{v}.",
            &[("v", &doc.schema_version.to_string())],
        ));
    }
    doc.name = sanitize_display_name(&doc.name);
    Ok(doc)
}

impl Launcher {
    /// Pre-Launch Helium Quick Studio card shown on Home above the instance tabs.
    /// Zero per-frame file I/O: reads `<game_dir>/horizon-extras.txt` only when dirty or switching instances.
    pub(crate) fn helium_studio_card(&mut self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let instance = self.selected_instance()?.clone();
        if instance.java.is_some() {
            return None;
        }
        let home = instance.home.clone();
        self.helium_studio.sync(&home);

        let t = self.theme;
        let accent = t.accent;
        let snap = self.helium_studio.snap.clone();
        let status = self.helium_studio.status.clone();

        let b_str = |b: bool| if b { "false" } else { "true" };
        let items: [(&'static str, &'static str, bool, &'static str, &'static str); 9] = [
            (
                "studio-freelook",
                "FreeLook (Z)",
                snap.freelook,
                "freelook",
                b_str(snap.freelook),
            ),
            (
                "studio-hurtcam",
                "0% Hurt Shake",
                snap.hurt_zero,
                "hurtCamShake",
                if snap.hurt_zero { "100" } else { "0" },
            ),
            (
                "studio-attack",
                "Attack Bar",
                snap.attack_bar,
                "attackIndicatorBar",
                b_str(snap.attack_bar),
            ),
            (
                "studio-health",
                "Health Ind.",
                snap.health_ind,
                "healthIndicator",
                b_str(snap.health_ind),
            ),
            (
                "studio-sfov",
                "Static FOV",
                snap.static_fov,
                "staticFov",
                b_str(snap.static_fov),
            ),
            (
                "studio-orbital",
                "Orbital Home",
                snap.orbital_home,
                "orbitalHome",
                b_str(snap.orbital_home),
            ),
            (
                "studio-drop",
                "Drop Guard",
                snap.drop_prev,
                "dropPrevention",
                b_str(snap.drop_prev),
            ),
            (
                "studio-tnt",
                "TNT Timer",
                snap.tnt_timer,
                "tntTimer",
                b_str(snap.tnt_timer),
            ),
            (
                "studio-nick",
                "Nick Hider",
                snap.nick_hider,
                "nickHider",
                b_str(snap.nick_hider),
            ),
        ];

        let mut pills = div().flex().flex_wrap().items_center().gap(px(6.));
        for (id, label, on, key, next_val) in items {
            let dir = home.clone();
            let chip = keyboard(
                div()
                    .id(id)
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(radius::CONTROL))
                    .cursor_pointer()
                    .border_1()
                    .when(on, |d| {
                        d.bg(accent.opacity(0.20))
                            .border_color(accent.opacity(0.75))
                    })
                    .when(!on, |d| d.bg(white(fill::BUTTON)).border_color(white(0.08)))
                    .hover(|s| s.opacity(0.90))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.helium_studio.set_key(&dir, key, next_val);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if on {
                                white(ink::FULL)
                            } else {
                                white(ink::BODY)
                            })
                            .child(div().size(px(6.)).rounded(px(99.)).bg(if on {
                                accent
                            } else {
                                white(0.28)
                            }))
                            .child(tr(label)),
                    ),
                &t,
            );
            pills = pills.child(chip);
        }

        let dir_cycle = home.clone();
        let dir_copy = home.clone();
        let dir_import = home;

        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(radius::CONTROL))
                    .bg(accent.opacity(0.18))
                    .border_1()
                    .border_color(accent.opacity(0.55))
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(white(ink::FULL))
                    .child(tr("HELIUM STUDIO")),
            )
            .child(keyboard(
                div()
                    .id("studio-profile-cycle")
                    .px(px(10.))
                    .py(px(4.))
                    .rounded(px(radius::CONTROL))
                    .bg(white(fill::BUTTON))
                    .border_1()
                    .border_color(white(0.10))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .text_color(white(ink::STRONG))
                    .hover(|s| s.opacity(0.88))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.helium_studio.cycle_profile(&dir_cycle);
                        cx.notify();
                    }))
                    .child(trf("Profile: {name}", &[("name", &snap.active_profile)])),
                &t,
            ))
            .child(div().flex_1())
            .child(
                button("studio-copy-code", "Copy HELIUM1:", Kind::Ghost, &t).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        if let Some(code) = this.helium_studio.copy_share_code(&dir_copy) {
                            copy_to_clipboard(cx, gpui::ClipboardItem::new_string(code));
                        }
                        cx.notify();
                    },
                )),
            )
            .child(
                button(
                    "studio-import-code",
                    "Import Clipboard",
                    Kind::Secondary,
                    &t,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let text = cx
                        .read_from_clipboard()
                        .and_then(|c| c.text())
                        .unwrap_or_default();
                    this.helium_studio.import_share_code(&dir_import, &text);
                    cx.notify();
                })),
            );

        let mut card = div()
            .id("helium-quick-studio")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .px(px(16.))
            .py(px(12.))
            .rounded(px(radius::LARGE))
            .bg(white(0.035))
            .border_1()
            .border_color(white(0.09))
            .child(header)
            .child(pills);

        if let Some((is_err, msg)) = status {
            card = card.child(
                div()
                    .text_size(px(12.))
                    .text_color(if is_err { ui::danger() } else { ui::live() })
                    .child(msg),
            );
        }

        Some(card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_code_round_trip_and_limits() {
        let mut opts = BTreeMap::new();
        opts.insert("freelook".into(), "true".into());
        opts.insert("hurtCamShake".into(), "0".into());
        opts.insert("orbitalHome".into(), "true".into());
        let doc = HeliumProfileDoc {
            schema_version: CURRENT_SCHEMA,
            name: "PvP Sweaty".into(),
            pinned: vec!["freelook".into(), "hurtcam".into()],
            options: opts,
            multi_options: vec![("hudPlace".into(), "fps,corner,,1.0".into())],
        };
        let code = encode_share_code(&doc).expect("encode share code");
        assert!(code.starts_with(SHARE_PREFIX));
        let back = decode_share_code(&code).expect("decode share code");
        assert_eq!(back, doc);

        assert!(decode_share_code("INVALID:abc").is_err());
        let huge = format!("{}{}", SHARE_PREFIX, "A".repeat(MAX_CODE_BYTES + 1));
        assert!(decode_share_code(&huge).is_err());
    }

    #[test]
    fn upsert_preserves_unrelated_extras_keys() {
        let raw = "noAi:true\nsplitscreen:true\nfrelook:false\nfreelook:false\nhudPlace:fps,0.1,0.1,1.0\n";
        let updated = upsert_extras_lines(
            raw,
            &[("freelook", "true"), ("hurtCamShake", "0")],
            &[("hudPlace".into(), "fps,0.2,0.2,1.25".into())],
        );
        assert!(updated.contains("noAi:true\n"));
        assert!(updated.contains("splitscreen:true\n"));
        assert!(updated.contains("freelook:true\n"));
        assert!(updated.contains("hurtCamShake:0\n"));
        assert!(updated.contains("hudPlace:fps,0.2,0.2,1.25\n"));
        assert!(!updated.contains("hudPlace:fps,0.1,0.1,1.0"));
    }
}
