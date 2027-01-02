//! Android `NativeActivity` shared library entry point for Helium Launcher (`libhorizon_android.so`).
//!
//! The Kotlin/Compose launcher app (`android/app`) prepares the `26.4.1` resource bundle inside
//! `filesDir`, writes newline-separated launch arguments to `android-launch-args.txt`, and opens
//! `HeliumGameActivity` (`android.app.NativeActivity` in `:game`). Winit calls [`android_main`],
//! which wires paths and arguments and starts the Rust game loop.
#![deny(unsafe_op_in_unsafe_fn)]

use std::path::Path;

/// The game identity marker (`horizon_mod_package::game_identity::MARK`), kept as desktop builds do.
static GAME_IDENTITY: [u8; horizon_mod_package::game_identity::MARK.len()] =
    horizon_mod_package::game_identity::MARK;

/// Parses newline-delimited launch arguments written by the Android launcher UI and guarantees
/// `--resources`, `--home`, and `--game-dir` resolve inside `base_dir` when omitted.
pub fn build_launch_args(base_dir: &Path, raw_args_file: Option<&str>) -> Vec<String> {
    let mut args: Vec<String> = raw_args_file
        .into_iter()
        .flat_map(str::lines)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();

    let has_flag = |list: &[String], flag: &str| list.iter().any(|item| item == flag);

    if !has_flag(&args, "--resources") {
        args.push("--resources".to_owned());
        args.push(base_dir.join("resources").to_string_lossy().into_owned());
    }
    if !has_flag(&args, "--home") {
        args.push("--home".to_owned());
        args.push(base_dir.join("home").to_string_lossy().into_owned());
    }
    if !has_flag(&args, "--game-dir") {
        args.push("--game-dir".to_owned());
        args.push(base_dir.join("game").to_string_lossy().into_owned());
    }
    args
}

/// NativeActivity entry point called by `android-activity` via `winit`.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "Rust" fn android_main(app: winit::platform::android::activity::AndroidApp) {
    std::hint::black_box(&GAME_IDENTITY);
    let base_dir = app
        .internal_data_path()
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let game_dir = base_dir.join("game");
    let home_dir = base_dir.join("home");
    let resources_dir = base_dir.join("resources");

    for dir in [&base_dir, &game_dir, &home_dir, &resources_dir] {
        if let Err(err) = std::fs::create_dir_all(dir) {
            eprintln!("Helium Android: failed to create {}: {err}", dir.display());
        }
    }
    if let Err(err) = std::env::set_current_dir(&game_dir) {
        eprintln!(
            "Helium Android: failed to set cwd {}: {err}",
            game_dir.display()
        );
    }

    let args_path = base_dir.join("android-launch-args.txt");
    let raw_args = std::fs::read_to_string(&args_path).ok();
    let args = build_launch_args(&base_dir, raw_args.as_deref());

    horizon_client::entry::set_args(args);
    horizon_client::entry::set_android_app(app);
    horizon_game::give_menu_look();
    horizon_mod_host::register_platform();
    let startup = horizon_client::entry::prepare();
    horizon_mod_host::main_with(Vec::new(), &[], &[], startup);
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::build_launch_args;
    use std::path::Path;

    #[test]
    fn build_launch_args_adds_default_paths_when_missing() {
        let base = Path::new("/data/data/com.brdshado.helium/files");
        let args = build_launch_args(base, Some("--name\nPlayerOne\n--low-spec\n"));
        assert_eq!(args[0], "--name");
        assert_eq!(args[1], "PlayerOne");
        assert_eq!(args[2], "--low-spec");
        let expected = base.join("resources").to_string_lossy().into_owned();
        assert!(args.windows(2).any(|w| w == ["--resources", &expected]));
        assert!(args.iter().any(|a| a == "--home"));
        assert!(args.iter().any(|a| a == "--game-dir"));
    }

    #[test]
    fn build_launch_args_keeps_explicit_paths() {
        let base = Path::new("/tmp/helium");
        let args = build_launch_args(
            base,
            Some("--resources\n/custom/res\n--home\n/custom/home\n--game-dir\n/custom/game\n"),
        );
        assert_eq!(
            args,
            vec![
                "--resources",
                "/custom/res",
                "--home",
                "/custom/home",
                "--game-dir",
                "/custom/game",
            ]
        );
    }
}
