use super::*;

// Windows' process-entry stack is only 1 MiB. Keep the entire launcher, including CLI
// dispatch, on an explicitly sized stack instead of constructing startup frames there.
// GPUI initializes OLE, creates windows and pumps their messages on this same thread:
// no COM or GUI state is constructed on the entry thread that waits for it.
// 16 MiB is a generous reserve, sixteen times the 1 MiB default that the startup regression
// test constrains the entry thread to; Windows commits a thread stack only as it grows.
#[cfg(windows)]
pub(super) fn run() {
    let launcher = std::thread::Builder::new()
        .name("launcher".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(run_launcher)
        .unwrap_or_else(|error| {
            eprintln!(
                "{}",
                trf(
                    "Could not start the launcher: {error}",
                    &[("error", &error.to_string())],
                )
            );
            std::process::exit(1);
        });
    if let Err(payload) = launcher.join() {
        std::panic::resume_unwind(payload);
    }
}

// In particular, AppKit must stay on macOS's original main thread.
#[cfg(not(windows))]
pub(super) fn run() {
    run_launcher();
}

/// The bundled faces, which every window of the launcher's sets its text in.
pub(super) fn add_fonts(cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(horizon_theme::fonts::GEIST_MONO),
            Cow::Borrowed(horizon_theme::fonts::BRICOLAGE_REGULAR),
            Cow::Borrowed(horizon_theme::fonts::BRICOLAGE_MEDIUM),
            Cow::Borrowed(horizon_theme::fonts::BRICOLAGE_SEMIBOLD),
            Cow::Borrowed(horizon_theme::fonts::BRICOLAGE_BOLD),
            Cow::Borrowed(horizon_theme::fonts::BRICOLAGE_DISPLAY_BOLD),
            Cow::Borrowed(horizon_theme::fonts::BRICOLAGE_DISPLAY_SEMIBOLD),
            Cow::Borrowed(horizon_theme::fonts::BRICOLAGE_HEADING_SEMIBOLD),
            Cow::Borrowed(horizon_theme::fonts::GEIST_REGULAR),
            Cow::Borrowed(horizon_theme::fonts::GEIST_MEDIUM),
            Cow::Borrowed(horizon_theme::fonts::GEIST_SEMIBOLD),
        ])
        .expect("bundled fonts");
}

/// CLI and MCP start cleanup before their command; a window schedules it on a worker instead.
pub(super) fn cleanup_updates() {
    if std::env::args().any(|a| a == "--check-manifest") {
        let args: Vec<String> = std::env::args().collect();
        let Some(pos) = args.iter().position(|a| a == "--check-manifest") else {
            std::process::exit(2);
        };
        let (Some(path), Some(client_sha1)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Usage: --check-manifest <path> <client_sha1>");
            std::process::exit(2);
        };
        let bytes = std::fs::read(path).unwrap_or_else(|e| {
            eprintln!("Failed to read {path}: {e}");
            std::process::exit(1);
        });
        let pins = horizon_launcher::sources::Pins {
            version: "26.4.1".into(),
            client_sha1: client_sha1.clone(),
            manifests: vec!["0".repeat(40)],
        };
        if horizon_launcher::sources::manifest_matches_pin(&pins, &bytes) {
            println!("Manifest pin accepted: {path}");
            std::process::exit(0);
        } else {
            eprintln!("{path} is not the pinned 26.4.1 version file");
            std::process::exit(1);
        }
    }
    #[cfg(windows)]
    backend::remove_replaced_binaries();
    backend::cleanup_launcher_updates();
}

/// GPUI draws once inside `open_window`, before the platform presents anything. Let the first
/// platform frame present that scene, then start the worker on the following frame callback.
pub(super) fn after_first_frame(window: &mut Window, work: impl FnOnce() + Send + 'static) {
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |_, cx| {
            cx.background_spawn(async move { work() }).detach();
        });
    });
}

fn run_launcher() {
    // First, before any other thread reads the environment.
    horizon_launcher::update_handoff::take_min_restarted_env();
    if let Some(code) = backend::prepare_job::worker() {
        std::process::exit(code);
    }
    horizon_platform::mod_package::holder::retain_capability();
    if let Some(code) = native_mods::internals_rustc_wrapper() {
        std::process::exit(code);
    }
    if let Err(error) = console::attach_for_cli() {
        eprintln!(
            "{}",
            trf(
                "Could not restore the launcher's terminal streams: {error}",
                &[("error", &error.to_string())],
            )
        );
        std::process::exit(1);
    }
    // Windows setup: `setup --quiet` / `uninstall --quiet` run here without a window, and never
    // reach the CLI parser below (so neither the MCP tools nor the completions list them).
    if std::env::args().any(|a| a == "--print-home-state") {
        let accounts = Accounts::load();
        let active = accounts.active_player();
        let has_offline = matches!(active, Some(horizon_launcher::account::Player::Offline(_)));
        let owner = if has_offline { Some(true) } else { Some(false) };
        let press = play_press(true, owner, false);
        let cta = crate::glass_home::home_cta_state(active.as_ref(), press, owner);
        let topbar = match crate::frame::topbar_account_widget(active) {
            crate::frame::TopbarAccountWidget::MicrosoftSignedIn => "Microsoft".to_owned(),
            crate::frame::TopbarAccountWidget::OfflinePlayer { label, .. } => {
                format!("Offline:{label}")
            }
            crate::frame::TopbarAccountWidget::SignedOut { label, .. } => {
                format!("SignedOut:{label}")
            }
        };
        let title = titlebar::options()
            .title
            .map(|s| s.to_string())
            .unwrap_or_default();
        let links = backend::Links::default();
        let newest_release_tag = backend::releases()
            .ok()
            .and_then(|r| r.into_iter().next().map(|x| x.tag));
        let msa_configured = horizon_launcher::account::client_id().is_some();
        let accounts_microsoft_note = if msa_configured {
            "ready"
        } else {
            "Not configured in this build"
        };
        let header_has_sign_in = matches!(
            crate::frame::topbar_account_widget(active),
            crate::frame::TopbarAccountWidget::SignedOut { .. }
        );
        println!(
            "{}",
            serde_json::json!({
                "version": backend::VERSION,
                "title": title,
                "topbar": topbar,
                "cta": cta,
                "msa_configured": msa_configured,
                "accounts_microsoft_note": accounts_microsoft_note,
                "header_has_sign_in": header_has_sign_in,
                "newest_release_tag": newest_release_tag,
                "official_server": links.official_server,
                "links": {
                    "website": links.website,
                    "discord": links.discord,
                    "docs": links.docs,
                    "sponsor": links.sponsor,
                    "mods": links.mods,
                    "github": links.github,
                },
            })
        );
        std::process::exit(0);
    }
    #[cfg(feature = "stub-dist")]
    let swap_keys: Vec<horizon_release_sign::PublicKey> =
        if let Ok(pub_b64) = std::env::var("HORIZON_STUB_PUBKEY") {
            horizon_release_sign::parse_keys(&pub_b64).unwrap_or_default()
        } else {
            horizon_release_sign::trusted_keys_for(backend::REPO)
        };
    #[cfg(not(feature = "stub-dist"))]
    let swap_keys = horizon_release_sign::trusted_keys_for(backend::REPO);

    if let Ok(exe) = std::env::current_exe() {
        match horizon_launcher::safe_swap::prepare_swap_on_startup(&exe, &swap_keys) {
            Ok(Some(swapped)) => {
                let code = horizon_launcher::safe_swap::relaunch(&swapped).unwrap_or(1);
                std::process::exit(code);
            }
            Ok(None) => {}
            Err(err) => eprintln!("Update swap skipped: {err}"),
        }
    }

    #[cfg(feature = "stub-dist")]
    if std::env::args().any(|a| a == "--stage-safe-swap") {
        let exe = std::env::current_exe().unwrap_or_else(|e| {
            eprintln!("current_exe failed: {e}");
            std::process::exit(2);
        });
        let tag = std::env::var("HORIZON_STUB_SWAP_TAG").unwrap_or_default();
        let asset = std::env::var("HORIZON_STUB_SWAP_ASSET").unwrap_or_default();
        let bin_path = std::env::var("HORIZON_STUB_SWAP_BIN").unwrap_or_default();
        let sums = std::env::var("HORIZON_STUB_SWAP_SUMS").unwrap_or_default();
        let sig = std::env::var("HORIZON_STUB_SWAP_SIG").unwrap_or_default();
        let bytes = std::fs::read(&bin_path).unwrap_or_else(|e| {
            eprintln!("read stub bin failed: {e}");
            std::process::exit(2);
        });
        match horizon_launcher::safe_swap::stage(
            &exe,
            &tag,
            &asset,
            &bytes,
            sums.as_bytes(),
            &sig,
            &swap_keys,
        ) {
            Ok(path) => {
                println!(
                    "{}",
                    serde_json::json!({"staged": path.display().to_string()})
                );
                std::process::exit(0);
            }
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
    }

    #[cfg(feature = "stub-dist")]
    if std::env::args().any(|a| a == "--print-updates-state") {
        let mut settings = horizon_launcher::backend::Settings::load();
        let now = backend::now_unix_secs();
        let disabled = backend::update_check_disabled();
        let due = !disabled && backend::update_check_due(settings.last_update_check, now);
        let (launcher_update, horizon_update, fetched) = if due {
            let raw = std::env::var("HORIZON_STUB_DIST").unwrap_or_else(|e| {
                eprintln!("HORIZON_STUB_DIST missing: {e}");
                std::process::exit(2);
            });
            let list: horizon_release_sign::dist::Releases = serde_json::from_str(&raw)
                .unwrap_or_else(|e| {
                    eprintln!("Invalid HORIZON_STUB_DIST JSON: {e}");
                    std::process::exit(2);
                });
            let updates = backend::updates_from_releases(&list);
            settings.last_update_check = Some(now);
            let _ = settings.save();
            (
                updates.launcher.as_ref().map(|r| r.tag.clone()),
                updates.horizon.as_ref().map(|r| r.tag.clone()),
                true,
            )
        } else {
            (None, None, false)
        };
        println!(
            "{}",
            serde_json::json!({
                "version": backend::VERSION,
                "fetched": fetched,
                "launcher_update": launcher_update,
                "horizon_update": horizon_update,
            })
        );
        std::process::exit(0);
    }
    if std::env::args().any(|a| a == "--check-manifest") {
        let args: Vec<String> = std::env::args().collect();
        let Some(pos) = args.iter().position(|a| a == "--check-manifest") else {
            std::process::exit(2);
        };
        let (Some(path), Some(client_sha1)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Usage: --check-manifest <path> <client_sha1>");
            std::process::exit(2);
        };
        let bytes = std::fs::read(path).unwrap_or_else(|e| {
            eprintln!("Failed to read {path}: {e}");
            std::process::exit(1);
        });
        let pins = horizon_launcher::sources::Pins {
            version: "26.4.1".into(),
            client_sha1: client_sha1.clone(),
            manifests: vec!["0".repeat(40)],
        };
        if horizon_launcher::sources::manifest_matches_pin(&pins, &bytes) {
            println!("Manifest pin accepted: {path}");
            std::process::exit(0);
        } else {
            eprintln!("{path} is not the pinned 26.4.1 version file");
            std::process::exit(1);
        }
    }
    #[cfg(windows)]
    if let Some(code) = horizon_launcher::installer::run_quiet() {
        std::process::exit(code);
    }
    if let Some(worker) = horizon_launcher::relocation::Worker::from_args() {
        let code = if worker.restarts() {
            move_window::run(worker)
        } else {
            worker.run_and_finish(|_| {}, &std::sync::atomic::AtomicBool::new(false))
        };
        std::process::exit(code);
    }
    // A broken location must still open a window: startup() falls back to the default
    // folders and records the error, which Settings shows with Retry and Use the default folder.
    // It keeps the migration lease for the life of the process.
    let _location_error = horizon_launcher::data_location::startup();
    perf::process_started();
    backend::exe_path();
    if let Some(code) = horizon_launcher::update_handoff::run() {
        std::process::exit(code);
    }
    // What the launcher downloads goes through the player's proxy, if they set one: the parts
    // that build their own agents (`horizon-port-pack`) are told before anything starts.
    let settings = horizon_launcher::backend::Settings::load();
    horizon_launcher::proxy::announce(settings.proxy.clone(), settings.custom_cert_path.clone());

    // The setup wizard and `horizon-launcher.exe uninstall` (what Control Panel runs) are windows,
    // not CLI commands: asked of the CLI parser first, `uninstall` was refused as an unknown
    // subcommand, with the error going to the console that Control Panel's start doesn't have.
    if std::env::args().any(|a| a == "--check-manifest") {
        let args: Vec<String> = std::env::args().collect();
        let Some(pos) = args.iter().position(|a| a == "--check-manifest") else {
            std::process::exit(2);
        };
        let (Some(path), Some(client_sha1)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Usage: --check-manifest <path> <client_sha1>");
            std::process::exit(2);
        };
        let bytes = std::fs::read(path).unwrap_or_else(|e| {
            eprintln!("Failed to read {path}: {e}");
            std::process::exit(1);
        });
        let pins = horizon_launcher::sources::Pins {
            version: "26.4.1".into(),
            client_sha1: client_sha1.clone(),
            manifests: vec!["0".repeat(40)],
        };
        if horizon_launcher::sources::manifest_matches_pin(&pins, &bytes) {
            println!("Manifest pin accepted: {path}");
            std::process::exit(0);
        } else {
            eprintln!("{path} is not the pinned 26.4.1 version file");
            std::process::exit(1);
        }
    }
    #[cfg(windows)]
    let setup_window = horizon_launcher::installer::window_mode();
    #[cfg(not(windows))]
    let setup_window: Option<horizon_launcher::setup_args::Mode> = None;
    if setup_window.is_none() {
        if let Some(code) = cli::run() {
            std::process::exit(code);
        }
        // No subcommand, even with global flags: this is a desktop launch. CLI operations
        // opt in separately so reading the log never appends to it.
        horizon_launcher::launcher_log::start();
        horizon_launcher::launcher_log::info("Opening the launcher window");
        horizon_launcher::held_update::finish_started();
    }
    // Steam's Game Mode: a scale for its screen, not the one gamescope's made-up monitor size
    // gives. After the CLI/compiler-wrapper exits above, so those non-GUI invocations never
    // probe X11, and still before GPUI reads the environment.
    crate::gamescope::set_scale();
    // The GPU's texture limit, which caps the pictures made from disk (`picture_cache`).
    horizon_launcher::pictures::probe_gpu_limit();
    gpui_platform::application()
        .with_assets(blocks::Assets)
        // `move`: the closure owns `setup_window`; `run` wants it to outlive this frame.
        .run(move |cx: &mut App| {
            add_fonts(cx);
            cx.bind_keys(key_bindings());
            cx.on_action(|_: &Quit, cx| shut_down(cx));
            cx.on_action(|_: &OpenDiscord, cx| cx.open_url(&backend::Links::default().discord));
            cx.on_action(|_: &OpenWebsite, cx| cx.open_url(&backend::Links::default().website));
            cx.on_action(|_: &OpenWiki, cx| cx.open_url(&backend::Links::default().docs));
            cx.on_action(|_: &OpenStore, cx| cx.open_url(&backend::Links::default().sponsor));
            // The key press is being handled inside the window, so the window can only be
            // removed once that update has finished.
            cx.on_action(|_: &CloseWindow, cx| {
                cx.defer(|cx| {
                    for window in cx.windows() {
                        let _ = window.update(cx, |_, window, _| window.remove_window());
                    }
                })
            });
            cx.set_menus(menus());
            // The setup exe (and `horizon-launcher.exe uninstall`) opens its own window instead.
            if std::env::args().any(|a| a == "--check-manifest") {
        let args: Vec<String> = std::env::args().collect();
        let Some(pos) = args.iter().position(|a| a == "--check-manifest") else {
            std::process::exit(2);
        };
        let (Some(path), Some(client_sha1)) = (args.get(pos + 1), args.get(pos + 2)) else {
            eprintln!("Usage: --check-manifest <path> <client_sha1>");
            std::process::exit(2);
        };
        let bytes = std::fs::read(path).unwrap_or_else(|e| {
            eprintln!("Failed to read {path}: {e}");
            std::process::exit(1);
        });
        let pins = horizon_launcher::sources::Pins {
            version: "26.4.1".into(),
            client_sha1: client_sha1.clone(),
            manifests: vec!["0".repeat(40)],
        };
        if horizon_launcher::sources::manifest_matches_pin(&pins, &bytes) {
            println!("Manifest pin accepted: {path}");
            std::process::exit(0);
        } else {
            eprintln!("{path} is not the pinned 26.4.1 version file");
            std::process::exit(1);
        }
    }
    #[cfg(windows)]
            if let Some(mode) = setup_window {
                setup_page::open(mode, cx);
                return;
            }
            #[cfg(not(windows))]
            let _ = setup_window;
            // On a gamescope screen the window fits what its scale leaves (gamescope.rs);
            // elsewhere these are the sizes it always opened at.
            let (window, least) = crate::gamescope::window_sizes();
            let bounds = Bounds::centered(None, size(px(window.0), px(window.1)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(least.0), px(least.1))),
                    titlebar: Some(titlebar::options()),
                    #[cfg(target_os = "linux")]
                    window_decorations: Some(gpui::WindowDecorations::Client),
                    app_id: Some("horizon-launcher".into()),
                    // GPUI draws a window without focus at most every 33 ms to save energy. A
                    // benchmark's window often starts without it (KDE keeps focus from windows
                    // a background process opens), and it measures drawing, not that limit.
                    inactive_frame_interval: if perf::Bench::wanted() {
                        None
                    } else {
                        WindowOptions::default().inactive_frame_interval
                    },
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| crate::window_root::Shell::new(window, cx)),
            )
            .expect("window");
            cx.on_window_closed(|cx, _| shut_down(cx)).detach();
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::after_first_frame;
    use gpui::{AppContext, TestAppContext};

    #[gpui::test]
    fn cleanup_waits_until_after_the_first_platform_frame(cx: &mut TestAppContext) {
        let scratch = tempfile::tempdir().unwrap();
        let retired = scratch.path().join("retired-launcher");
        std::fs::write(&retired, b"old launcher").unwrap();
        let cleanup_target = retired.clone();
        let window = cx.add_window(move |window, _| {
            after_first_frame(window, move || {
                std::fs::remove_file(cleanup_target).unwrap();
            });
            gpui::EmptyView
        });
        cx.run_until_parked();
        assert!(retired.exists(), "opening the window must not run cleanup");

        // Test windows have no platform frame loop; deliver each batch of frame callbacks by hand.
        let next_frame = |cx: &mut TestAppContext| {
            cx.update_window(window.into(), |_, window, cx| {
                window.simulate_next_frame(cx);
            })
            .unwrap();
            cx.run_until_parked();
        };
        next_frame(cx);
        assert!(retired.exists(), "the first frame must precede cleanup");

        next_frame(cx);
        assert!(!retired.exists(), "cleanup must run after the first frame");

        // Later frames must leave newly created files alone: startup cleanup only runs once.
        std::fs::write(&retired, b"keep").unwrap();
        next_frame(cx);
        assert_eq!(std::fs::read(&retired).unwrap(), b"keep");
    }
}
