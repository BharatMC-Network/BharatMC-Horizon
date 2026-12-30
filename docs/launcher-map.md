# Helium Launcher & Client Map

Quick reference for locating launcher (`launcher/src/*`) and Helium client UI/PvP systems without scanning the workspace.

## 1. Launcher (`launcher/src/`)

| Area | Key files | Responsibility |
| --- | --- | --- |
| Entry & app state | `main.rs`, `lib.rs`, `frame.rs`, `window_root.rs`, `startup.rs`, `titlebar.rs` | Window setup (`Helium Launcher`), top chrome, navigation router, startup lifecycle |
| Home & Play flow | `home.rs`, `home_tabs.rs`, `glass_home.rs`, `glass_home_tabs.rs`, `glass_home_lists.rs`, `glass_home_mods.rs`, `glass_home_packs.rs`, `blocks_play.rs`, `launcher_play.rs`, `launch.rs`, `play_step.rs` | Main Play page, CTA (`Add username to play` / `Play`), instance tabs, launch pipeline |
| Accounts & Auth | `account.rs`, `glass_account.rs`, `owner_page.rs`, `switch_page.rs`, `profile_heads.rs`, `microsoft.rs`, `heads.rs`, `wardrobe.rs`, `wardrobe_page.rs` | Runtime hybrid `Player::Microsoft` / `Player::Offline`, account dropdown, manual offline add/rename/delete, UUID v3 offline derivation, optional MSA device-code flow |
| Provisioning & Bundles | `sources.rs`, `bundle.rs`, `mojang.rs`, `probe.rs`, `jars.rs`, `jar_launch.rs`, `java.rs`, `java_launch.rs`, `download_retry.rs`, `downloads.rs` | Mojang / BMCLAPI mirror manifest fetch + SHA-1 check, `resources-v2` `.tar.zst` bundle stream + SHA-256 verify, local `.minecraft` reuse, Java 25 lookup/Adoptium |
| Self-Update & Swap | `backend.rs`, `dist.rs`, `safe_swap.rs`, `update_handoff.rs`, `update_recovery.rs`, `held_update.rs`, `held_update_dialog.rs`, `notes_cache.rs` | `brdshado/Helium-Launcher` `v*` release checks (`HORIZON_NO_UPDATE=1` disables), Ed25519 signature check (`release-keys.txt`), atomic `.new.exe` swap + `.tried` rollback |
| Instances, Mods & Servers | `instances.rs`, `instances_mrpack.rs`, `instances_page.rs`, `instance_mods.rs`, `mods_page.rs`, `mods_project.rs`, `native_mods.rs`, `native_build.rs`, `native_cache.rs`, `server_list.rs`, `servers.rs`, `servers_page.rs`, `glass_servers.rs`, `glass_server_dialog.rs` | Instance management, native Rust mod discovery/builds, server list (`play.bharatmc.net`) |
| Settings, Themes & i18n | `glass_settings.rs`, `blocks_settings.rs`, `theme.rs`, `themes.rs`, `themes_page.rs`, `glass_palette.rs`, `i18n.rs`, `location_page.rs`, `launcher_log.rs`, `game_log.rs`, `bug_report.rs` | Settings UI, Helium Dark / theme palettes, `launcher/lang/*.json` i18n, logs & diagnostics |

## 2. Helium Client (`crates/horizon-client*`)

| Area | Key files | Responsibility |
| --- | --- | --- |
| Account Switcher (In-Game) | `crates/horizon-client/src/account_switcher.rs`, `crates/horizon-client/src/title/accounts.rs`, `crates/horizon-client/src/title/draw.rs`, `crates/horizon-client/src/game/interface/account_screen.rs`, `crates/horizon-client/src/game/interface/menus.rs` | Offline username switcher synced with launcher `accounts.json`, accessible from Title Screen (bottom-left) and Pause Menu |
| Right-Shift Mod Menu | `crates/horizon-client/src/game/interface/helium_mods.rs` | Feather/Dawn-style `Helium Mods` modal (`ShiftRight`) driving PvP, HUD, Freelook, Zoom, Visual & Chat toggles |
| PvP & HUD Widgets | `crates/horizon-client-render/src/pvp.rs`, `crates/horizon-pvp-hud/src/pvp_hud.rs`, `crates/horizon-client/src/game/entities/pvp.rs`, `crates/horizon-client/src/game/interface/hud_editor.rs` | Armor, Effects, Held Count, Ping, Coords, Server, Combo, FPS, CPS, Keystrokes, Clock, Reach, Speed, Shield Status; drag/scale HUD editor |
| AppleSkin & Shulker Tooltips | `crates/horizon-client/src/game/interface/hud.rs`, `crates/horizon-client/src/game/blocks/stations.rs`, `crates/horizon-client/src/item_tooltip.rs` | Hunger saturation overlay + held-food gain preview, food nutrition/saturation tooltip lines, container/shulker preview (`container_lines`) |
| Zoomify & Freelook | `crates/horizon-client/src/game/interface/extras.rs`, `crates/horizon-client/src/game/interface/perspective.rs`, `crates/horizon-client/src/game/interface/pointer_capture.rs`, `crates/horizon-client/src/game.rs` | Smooth `C` + mouse-wheel magnification (`zoom_now`), client-only `Left Alt` Freelook camera rotation without altering server yaw/pitch |
| Built-in Inventory & Movement | `extras/mods/inventory/src/lib.rs`, `crates/horizon-client-render/src/pvp.rs` | Built-in mouse-tweaks/sorting (`HorizonInventory`), Toggle Sprint/Sneak, `1.8` Swing/Block & Sneak Snap, Low Fire, Shield/Totem scale |

## 3. Useful Diagnostic Flags & Logs

- Launcher UI state dump: `horizon-launcher --print-home-state`
- Launcher log: `%APPDATA%/horizon-launcher/launcher.log` (Linux: `~/.local/share/horizon-launcher/launcher.log`)
- Game log: `<instance>/logs/latest.log`
- Local diagnostics without Rust installed: `.github/workflows/offline.yml` runs `fmt`, `test offline`, `server gate`, `client gate`, `build`, `build game`, `smoke`, `update gate`, and `verify`.
