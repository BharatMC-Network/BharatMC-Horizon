//! In-game & home-screen offline account storage shared between Helium Client and the launcher.
//! Reads and updates `horizon-player.txt`, `<game_dir>/horizon-accounts.json`, and (when present)
//! the launcher's `accounts.json` without touching global directories during isolated tests.
use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};

pub const FIELD_ID: crate::clipboard::FieldId = ("helium.account_switcher", 0);
pub const LOCAL_FILE: &str = "horizon-accounts.json";

/// Resolves the launcher home directory when `HORIZON_LAUNCHER_HOME` is set or an existing
/// `accounts.json` already lives in the default platform location.
pub fn launcher_home() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("HORIZON_LAUNCHER_HOME").filter(|s| !s.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let dir = default_launcher_dir()?;
    dir.join("accounts.json").is_file().then_some(dir)
}

fn default_launcher_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .filter(|s| !s.is_empty())
            .map(|p| PathBuf::from(p).join("horizon-launcher"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .filter(|s| !s.is_empty())
            .map(|p| PathBuf::from(p).join("Library/Application Support/horizon-launcher"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|s| !s.is_empty())
            .map(|p| PathBuf::from(p).join("horizon-launcher"))
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|s| !s.is_empty())
                    .map(|p| PathBuf::from(p).join(".local/share/horizon-launcher"))
            })
    }
}

/// Active offline username for startup menus and screens when `--name` wasn't passed.
pub fn resolve_active_name(game_dir: &Path, cli_override: Option<&str>) -> String {
    if let Some(name) = cli_override.filter(|n| crate::offline_name::is_valid(n)) {
        return name.to_owned();
    }
    resolve_active_name_in(game_dir, launcher_home().as_deref())
}

fn resolve_active_name_in(game_dir: &Path, launcher: Option<&Path>) -> String {
    if let Some(name) = launcher
        .map(|d| d.join("accounts.json"))
        .and_then(|p| read_selected_offline(&p))
    {
        return name;
    }
    if let Some(name) = crate::offline_name::kept(game_dir) {
        return name;
    }
    if let Some(name) = read_selected_offline(&game_dir.join(LOCAL_FILE)) {
        return name;
    }
    crate::offline_name::load_or_create(game_dir)
}

/// All saved offline usernames across launcher `accounts.json`, `<game_dir>/horizon-accounts.json`,
/// and `horizon-player.txt`, deduplicated case-insensitively with `active` included if valid.
pub fn load_accounts(game_dir: &Path, active: Option<&str>) -> Vec<String> {
    load_accounts_in(game_dir, launcher_home().as_deref(), active)
}

pub(crate) fn load_accounts_in(
    game_dir: &Path,
    launcher: Option<&Path>,
    active: Option<&str>,
) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(name) = active {
        push_unique(&mut out, name);
    }
    if let Some(lh) = launcher {
        let p = lh.join("accounts.json");
        if let Some(sel) = read_selected_offline(&p) {
            push_unique(&mut out, &sel);
        }
        for name in read_offline_list(&p) {
            push_unique(&mut out, &name);
        }
    }
    let local = game_dir.join(LOCAL_FILE);
    if let Some(sel) = read_selected_offline(&local) {
        push_unique(&mut out, &sel);
    }
    for name in read_offline_list(&local) {
        push_unique(&mut out, &name);
    }
    if let Some(kept) = crate::offline_name::kept(game_dir) {
        push_unique(&mut out, &kept);
    }
    out
}

/// Validates `raw` (`3..=16` bytes, `[A-Za-z0-9_]`), saves it to `horizon-player.txt`, and writes it
/// into local & launcher account files.
pub fn add_and_select(game_dir: &Path, raw: &str) -> Result<String, String> {
    add_and_select_in(game_dir, launcher_home().as_deref(), raw)
}

pub(crate) fn add_and_select_in(
    game_dir: &Path,
    launcher: Option<&Path>,
    raw: &str,
) -> Result<String, String> {
    let name = raw.trim();
    if !crate::offline_name::is_valid(name) {
        return Err("Use 3-16 characters (letters, numbers, _).".into());
    }
    save_player_txt(game_dir, name)?;
    let _ = upsert_accounts_json(&game_dir.join(LOCAL_FILE), name);
    if let Some(lh) = launcher {
        let path = lh.join("accounts.json");
        if path.is_file() || std::env::var_os("HORIZON_LAUNCHER_HOME").is_some() {
            let _ = upsert_accounts_json(&path, name);
        }
    }
    Ok(name.to_owned())
}

/// Removes an offline username (case-insensitively) from saved offline lists.
pub fn remove_name(game_dir: &Path, target: &str) {
    remove_name_in(game_dir, launcher_home().as_deref(), target);
}

pub(crate) fn remove_name_in(game_dir: &Path, launcher: Option<&Path>, target: &str) {
    let _ = remove_from_json(&game_dir.join(LOCAL_FILE), target);
    if let Some(lh) = launcher {
        let path = lh.join("accounts.json");
        if path.is_file() {
            let _ = remove_from_json(&path, target);
        }
    }
}

/// Generates a fresh `Player#####` name not currently in `existing`.
pub fn generate_fresh(existing: &[String]) -> String {
    let base = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    for attempt in 0u64..32 {
        let seed = base
            .wrapping_add(attempt.wrapping_mul(7919))
            ^ u64::from(std::process::id()).rotate_left(17);
        let candidate = crate::offline_name::generate(seed);
        if !existing
            .iter()
            .any(|n| n.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
    }
    crate::offline_name::generate(base)
}

/// Short 8-char prefix of the vanilla v3 offline UUID for `name`.
pub fn short_uuid(name: &str) -> String {
    let full = horizon_protocol::crypto::uuid_string(horizon_protocol::crypto::offline_uuid(name));
    full.chars().take(8).collect()
}

fn push_unique(out: &mut Vec<String>, candidate: &str) {
    if !crate::offline_name::is_valid(candidate) {
        return;
    }
    if !out.iter().any(|n| n.eq_ignore_ascii_case(candidate)) {
        out.push(candidate.to_owned());
    }
}

fn save_player_txt(game_dir: &Path, name: &str) -> Result<(), String> {
    if let Err(e) = fs::create_dir_all(game_dir) {
        return Err(format!("Could not prepare game folder: {e}"));
    }
    let path = game_dir.join(crate::offline_name::FILE);
    fs::write(&path, format!("name:{name}\n"))
        .map_err(|e| format!("Could not save {}: {e}", path.display()))
}

fn read_json_obj(path: &Path) -> Map<String, Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn write_json_obj(path: &Path, obj: &Map<String, Value>) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(&Value::Object(obj.clone()))?;
    fs::write(path, text)
}

fn read_selected_offline(path: &Path) -> Option<String> {
    let obj = read_json_obj(path);
    obj.get("selected_player")?
        .as_object()?
        .get("Offline")?
        .as_str()
        .filter(|n| crate::offline_name::is_valid(n))
        .map(str::to_owned)
}

fn read_offline_list(path: &Path) -> Vec<String> {
    let obj = read_json_obj(path);
    obj.get("offline")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|n| crate::offline_name::is_valid(n))
        .map(str::to_owned)
        .collect()
}

fn upsert_accounts_json(path: &Path, name: &str) -> std::io::Result<()> {
    let mut obj = read_json_obj(path);
    let mut list: Vec<Value> = obj
        .get("offline")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|v| v.as_str().is_some_and(|s| !s.eq_ignore_ascii_case(name)))
        .collect();
    list.push(Value::String(name.to_owned()));
    obj.insert("offline".into(), Value::Array(list));
    obj.insert("selected_player".into(), json!({ "Offline": name }));
    write_json_obj(path, &obj)
}

fn remove_from_json(path: &Path, target: &str) -> std::io::Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let mut obj = read_json_obj(path);
    if let Some(arr) = obj.get("offline").and_then(Value::as_array) {
        let filtered: Vec<Value> = arr
            .iter()
            .filter(|v| {
                v.as_str()
                    .is_some_and(|s| !s.eq_ignore_ascii_case(target))
            })
            .cloned()
            .collect();
        obj.insert("offline".into(), Value::Array(filtered));
    }
    let sel_matches = obj
        .get("selected_player")
        .and_then(Value::as_object)
        .and_then(|m| m.get("Offline"))
        .and_then(Value::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case(target));
    if sel_matches {
        obj.remove("selected_player");
    }
    write_json_obj(path, &obj)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "helium-acct-switcher-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn add_and_select_preserves_existing_accounts_json_fields() {
        let root = scratch("preserve");
        let game = root.join("game");
        let launcher = root.join("launcher");
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&launcher).unwrap();
        let acct_file = launcher.join("accounts.json");
        fs::write(
            &acct_file,
            r#"{"accounts":[],"selected":null,"offline":["OldName"],"looks":{"OldName":{"cape":"c"}}}"#,
        )
        .unwrap();

        let chosen = add_and_select_in(&game, Some(&launcher), "  Hero_42 ").unwrap();
        assert_eq!(chosen, "Hero_42");
        assert_eq!(
            crate::offline_name::kept(&game).as_deref(),
            Some("Hero_42")
        );

        let parsed: Value = serde_json::from_str(&fs::read_to_string(&acct_file).unwrap()).unwrap();
        assert_eq!(parsed["selected_player"]["Offline"], "Hero_42");
        assert_eq!(parsed["looks"]["OldName"]["cape"], "c");
        let list = load_accounts_in(&game, Some(&launcher), None);
        assert!(list.contains(&"OldName".to_owned()));
        assert!(list.contains(&"Hero_42".to_owned()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_invalid_names_and_removes_case_insensitively() {
        let root = scratch("remove");
        let game = root.join("game");
        let launcher = root.join("launcher");
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&launcher).unwrap();
        fs::write(launcher.join("accounts.json"), r#"{"offline":["Alice"]}"#).unwrap();

        assert!(add_and_select_in(&game, Some(&launcher), "ab").is_err());
        assert!(add_and_select_in(&game, Some(&launcher), "bad name").is_err());
        add_and_select_in(&game, Some(&launcher), "Bob").unwrap();

        remove_name_in(&game, Some(&launcher), "alice");
        let list = load_accounts_in(&game, Some(&launcher), None);
        assert!(!list.iter().any(|n| n.eq_ignore_ascii_case("alice")));
        assert!(list.iter().any(|n| n == "Bob"));
        let _ = fs::remove_dir_all(&root);
    }
}
