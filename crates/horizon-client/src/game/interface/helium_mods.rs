//! Feather/Dawn-style Right-Shift mod menu overlay for Helium Client (`Screen::HeliumMods`).
//! Uses `horizon_client::ui_theme::Ui` in resolution-independent dp and directly drives
//! built-in PvP/HUD/utility settings (`self.settings.extras.pvp`, `self.settings`, hitboxes,
//! fullbright, zoom, time changer).
use super::{Game, Screen};
use horizon_client::hud::HudBatch;
use horizon_client::pvp::ViewTime;
use horizon_client::ui_theme::{Face, Ui};
use winit::keyboard::KeyCode;

const PANEL_W: f32 = 780.0;
const PANEL_H: f32 = 562.0;
const PAD: f32 = 22.0;
const HEADER_H: f32 = 48.0;
const TABS_Y: f32 = 62.0;
const GRID_TOP: f32 = 98.0;
const COLS: usize = 4;
const CARD_GAP: f32 = 8.0;
const CARD_H: f32 = 38.0;
const FOOTER_H: f32 = 42.0;

const C_SCRIM: u32 = 0xAA_03_07_11;
const C_PANEL: u32 = 0xF5_07_11_20;
const C_CARD: u32 = 0xFF_0D_1B_30;
const C_CARD_HOVER: u32 = 0xFF_14_29_47;
const C_CARD_ON: u32 = 0xFF_10_2A_46;
const C_ACCENT: u32 = 0xFF_38_BD_F8;
const C_ON_ACCENT: u32 = 0xFF_04_13_22;
const C_BORDER: u32 = 0x55_38_BD_F8;
const C_BORDER_DIM: u32 = 0x26_E2_E8_F0;
const C_INK: u32 = 0xFF_F1_F5_F9;
const C_MUTED: u32 = 0xFF_94_A3_B8;
const C_OFF_PILL: u32 = 0xFF_1E_29_3B;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::game) enum Tab {
    #[default]
    All,
    Hud,
    Pvp,
    Visual,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::All, Tab::Hud, Tab::Pvp, Tab::Visual];

    fn label(self) -> &'static str {
        match self {
            Tab::All => "All Mods",
            Tab::Hud => "HUD",
            Tab::Pvp => "PvP & Movement",
            Tab::Visual => "Visual & World",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ModId {
    Fps,
    Ping,
    Coords,
    Keystrokes,
    Cps,
    Armour,
    Effects,
    HeldItem,
    Combo,
    Reach,
    Speed,
    Clock,
    ServerAddr,
    HudBoxes,
    AppleSkin,
    ShieldStatus,
    ToggleSprint,
    ToggleSneak,
    Freelook,
    LegacyPose,
    LegacyRules,
    Crosshair,
    HitColor,
    Hitboxes,
    SneakSnap,
    Fullbright,
    OptiZoom,
    ClearWater,
    ClearLava,
    LowFire,
    ShieldSize,
    TotemSize,
    NumericEnchants,
    TimeChanger,
    WeatherChanger,
    CompactChat,
}

struct ModEntry {
    id: ModId,
    name: &'static str,
    tab: Tab,
}

const fn entry(id: ModId, name: &'static str, tab: Tab) -> ModEntry {
    ModEntry { id, name, tab }
}

const MODS: &[ModEntry] = &[
    entry(ModId::Fps, "FPS Counter", Tab::Hud),
    entry(ModId::Ping, "Ping Display", Tab::Hud),
    entry(ModId::Coords, "Coordinates", Tab::Hud),
    entry(ModId::Keystrokes, "Keystrokes", Tab::Hud),
    entry(ModId::Cps, "CPS Counter", Tab::Hud),
    entry(ModId::Armour, "Armor Status", Tab::Hud),
    entry(ModId::Effects, "Potion Effects", Tab::Hud),
    entry(ModId::HeldItem, "Held Count", Tab::Hud),
    entry(ModId::Combo, "Combo Counter", Tab::Hud),
    entry(ModId::Reach, "Reach Display", Tab::Hud),
    entry(ModId::Speed, "Speedometer", Tab::Hud),
    entry(ModId::Clock, "Clock", Tab::Hud),
    entry(ModId::ServerAddr, "Server IP", Tab::Hud),
    entry(ModId::HudBoxes, "HUD Boxes", Tab::Hud),
    entry(ModId::AppleSkin, "AppleSkin HUD", Tab::Hud),
    entry(ModId::ShieldStatus, "Shield Status", Tab::Hud),
    entry(ModId::ToggleSprint, "Toggle Sprint", Tab::Pvp),
    entry(ModId::ToggleSneak, "Toggle Sneak", Tab::Pvp),
    entry(ModId::Freelook, "Freelook (Alt)", Tab::Pvp),
    entry(ModId::LegacyPose, "1.8 Swing & Block", Tab::Pvp),
    entry(ModId::LegacyRules, "1.8 Combat Rules", Tab::Pvp),
    entry(ModId::Crosshair, "Custom Crosshair", Tab::Pvp),
    entry(ModId::HitColor, "Hit Color", Tab::Pvp),
    entry(ModId::Hitboxes, "Hitboxes (F3+B)", Tab::Pvp),
    entry(ModId::SneakSnap, "1.8 Sneak Snap", Tab::Pvp),
    entry(ModId::Fullbright, "Fullbright", Tab::Visual),
    entry(ModId::OptiZoom, "Zoom (C+Scroll)", Tab::Visual),
    entry(ModId::ClearWater, "Clear Water", Tab::Visual),
    entry(ModId::ClearLava, "Clear Lava", Tab::Visual),
    entry(ModId::LowFire, "Low Fire (50%)", Tab::Visual),
    entry(ModId::ShieldSize, "Shield Size (60%)", Tab::Visual),
    entry(ModId::TotemSize, "Totem Size (50%)", Tab::Visual),
    entry(ModId::NumericEnchants, "Numeric Enchants", Tab::Visual),
    entry(ModId::TimeChanger, "Time Changer", Tab::Visual),
    entry(ModId::WeatherChanger, "Weather Changer", Tab::Visual),
    entry(ModId::CompactChat, "Compact Chat", Tab::Visual),
];

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn contains(self, (cx, cy): (f32, f32)) -> bool {
        cx >= self.x && cx < self.x + self.w && cy >= self.y && cy < self.y + self.h
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

struct PanelGeo {
    px: f32,
    py: f32,
    pw: f32,
    ph: f32,
    edit_hud: Rect,
    close: Rect,
    reset: Rect,
    tabs: [(Tab, Rect); 4],
    cards: Vec<(&'static ModEntry, Rect)>,
}

fn panel_geometry(w: f32, h: f32, tab: Tab) -> PanelGeo {
    let pw = PANEL_W.min(w - 24.0).max(320.0);
    let ph = PANEL_H.min(h - 24.0).max(260.0);
    let px = ((w - pw) * 0.5).floor();
    let py = ((h - ph) * 0.5).floor();

    let close = rect(px + pw - PAD - 28.0, py + 16.0, 28.0, 26.0);
    let edit_hud = rect(close.x - 8.0 - 94.0, py + 16.0, 94.0, 26.0);
    let reset = rect(px + pw - PAD - 88.0, py + ph - FOOTER_H + 8.0, 88.0, 24.0);

    let mut tx = px + PAD;
    let tab_widths = [84.0, 62.0, 124.0, 114.0];
    let tabs = std::array::from_fn(|i| {
        let tw = tab_widths[i];
        let r = rect(tx, py + TABS_Y, tw, 26.0);
        tx += tw + 8.0;
        (Tab::ALL[i], r)
    });

    let inner_w = pw - 2.0 * PAD;
    let card_w = ((inner_w - (COLS as f32 - 1.0) * CARD_GAP) / COLS as f32).floor();
    let mut cards = Vec::new();
    let mut idx = 0usize;
    for item in MODS {
        if tab != Tab::All && item.tab != tab {
            continue;
        }
        let col = idx % COLS;
        let row = idx / COLS;
        let cx = px + PAD + col as f32 * (card_w + CARD_GAP);
        let cy = py + GRID_TOP + row as f32 * (CARD_H + CARD_GAP);
        if cy + CARD_H <= py + ph - FOOTER_H - 4.0 {
            cards.push((item, rect(cx, cy, card_w, CARD_H)));
        }
        idx += 1;
    }

    PanelGeo {
        px,
        py,
        pw,
        ph,
        edit_hud,
        close,
        reset,
        tabs,
        cards,
    }
}

fn time_label(t: Option<ViewTime>) -> &'static str {
    match t {
        None => "WORLD",
        Some(ViewTime::Morning) => "MORNING",
        Some(ViewTime::Noon) => "NOON",
        Some(ViewTime::Sunset) => "SUNSET",
        Some(ViewTime::Midnight) => "NIGHT",
    }
}

fn next_view_time(t: Option<ViewTime>) -> Option<ViewTime> {
    match t {
        None => Some(ViewTime::Morning),
        Some(ViewTime::Morning) => Some(ViewTime::Noon),
        Some(ViewTime::Noon) => Some(ViewTime::Sunset),
        Some(ViewTime::Sunset) => Some(ViewTime::Midnight),
        Some(ViewTime::Midnight) => None,
    }
}

fn weather_label(w: Option<horizon_client::pvp::ViewWeather>) -> &'static str {
    use horizon_client::pvp::ViewWeather;
    match w {
        None => "WORLD",
        Some(ViewWeather::Clear) => "CLEAR",
        Some(ViewWeather::Rain) => "RAIN",
        Some(ViewWeather::Thunder) => "STORM",
    }
}

fn next_view_weather(
    w: Option<horizon_client::pvp::ViewWeather>,
) -> Option<horizon_client::pvp::ViewWeather> {
    use horizon_client::pvp::ViewWeather;
    match w {
        None => Some(ViewWeather::Clear),
        Some(ViewWeather::Clear) => Some(ViewWeather::Rain),
        Some(ViewWeather::Rain) => Some(ViewWeather::Thunder),
        Some(ViewWeather::Thunder) => None,
    }
}

impl Game<'_> {
    /// True when the built-in OptiZoom key (`C`) is active during live gameplay.
    pub(super) fn helium_zoom_active(&self) -> bool {
        !self.pvp.helium_zoom_off
            && self.screen == Screen::Playing
            && !self.screen_over_playing()
            && self.player.is_some()
            && self.physical_keys.contains(&KeyCode::KeyC)
    }

    pub(super) fn open_helium_mods(&mut self) {
        if self.player.is_none() || self.title.is_some() {
            return;
        }
        self.set_screen(Screen::HeliumMods);
        if self.screen != Screen::HeliumMods {
            return;
        }
        self.native_input.mappings.release_all();
        self.keys.clear();
        self.left = false;
        self.right = false;
        self.mining = None;
        self.capture(false);
    }

    pub(super) fn close_helium_mods(&mut self) {
        self.settings.save(&Self::options_path());
        self.set_screen(Screen::Playing);
        if self.screen == Screen::Playing {
            self.capture(true);
        }
    }

    fn mod_status(&self, id: ModId) -> (bool, &'static str) {
        let pvp = &self.settings.extras.pvp;
        let on_off = |on: bool| (on, if on { "ON" } else { "OFF" });
        match id {
            ModId::Fps => on_off(pvp.hud.fps),
            ModId::Ping => on_off(pvp.hud.ping),
            ModId::Coords => on_off(pvp.hud.coords),
            ModId::Keystrokes => on_off(pvp.hud.keys),
            ModId::Cps => on_off(pvp.hud.cps),
            ModId::Armour => on_off(pvp.hud.armour),
            ModId::Effects => on_off(pvp.hud.effects),
            ModId::HeldItem => on_off(pvp.hud.held),
            ModId::Combo => on_off(pvp.hud.combo),
            ModId::Reach => on_off(pvp.hud.reach),
            ModId::Speed => on_off(pvp.hud.speed),
            ModId::Clock => on_off(pvp.hud.clock),
            ModId::ServerAddr => on_off(pvp.hud.server),
            ModId::HudBoxes => on_off(pvp.hud.background),
            ModId::AppleSkin => on_off(pvp.hud.apple_skin),
            ModId::ShieldStatus => on_off(pvp.hud.shield),
            ModId::ToggleSprint => on_off(self.settings.toggle_sprint),
            ModId::ToggleSneak => on_off(self.settings.toggle_crouch),
            ModId::Freelook => on_off(self.pvp.freelook_enabled),
            ModId::LegacyPose => on_off(pvp.combat.legacy),
            ModId::LegacyRules => on_off(pvp.combat.rules),
            ModId::Crosshair => on_off(pvp.crosshair.custom),
            ModId::HitColor => on_off(pvp.hit.custom),
            ModId::Hitboxes => on_off(self.debug_entries.enabled(
                "entity_hitboxes",
                self.debug,
                self.reduced_debug_info(),
            )),
            ModId::SneakSnap => on_off(pvp.tweaks.sneak_snap),
            ModId::Fullbright => on_off(self.fullbright()),
            ModId::OptiZoom => on_off(!self.pvp.helium_zoom_off),
            ModId::ClearWater => on_off(pvp.tweaks.clear_water),
            ModId::ClearLava => on_off(pvp.tweaks.clear_lava),
            ModId::LowFire => on_off(pvp.tweaks.fire_lower > 0),
            ModId::ShieldSize => on_off(pvp.tweaks.shield_size < 100),
            ModId::TotemSize => on_off(pvp.tweaks.totem_size < 100),
            ModId::NumericEnchants => on_off(pvp.tweaks.numeric_enchants),
            ModId::TimeChanger => (pvp.tweaks.time.is_some(), time_label(pvp.tweaks.time)),
            ModId::WeatherChanger => (
                pvp.tweaks.weather.is_some(),
                weather_label(pvp.tweaks.weather),
            ),
            ModId::CompactChat => on_off(pvp.chat.compact),
        }
    }

    fn toggle_mod(&mut self, id: ModId) {
        match id {
            ModId::Fps => self.settings.extras.pvp.hud.fps = !self.settings.extras.pvp.hud.fps,
            ModId::Ping => self.settings.extras.pvp.hud.ping = !self.settings.extras.pvp.hud.ping,
            ModId::Coords => {
                self.settings.extras.pvp.hud.coords = !self.settings.extras.pvp.hud.coords;
            }
            ModId::Keystrokes => {
                self.settings.extras.pvp.hud.keys = !self.settings.extras.pvp.hud.keys;
            }
            ModId::Cps => self.settings.extras.pvp.hud.cps = !self.settings.extras.pvp.hud.cps,
            ModId::Armour => {
                self.settings.extras.pvp.hud.armour = !self.settings.extras.pvp.hud.armour;
            }
            ModId::Effects => {
                self.settings.extras.pvp.hud.effects = !self.settings.extras.pvp.hud.effects;
            }
            ModId::HeldItem => {
                self.settings.extras.pvp.hud.held = !self.settings.extras.pvp.hud.held;
            }
            ModId::Combo => {
                self.settings.extras.pvp.hud.combo = !self.settings.extras.pvp.hud.combo;
            }
            ModId::Reach => {
                self.settings.extras.pvp.hud.reach = !self.settings.extras.pvp.hud.reach;
            }
            ModId::Speed => {
                self.settings.extras.pvp.hud.speed = !self.settings.extras.pvp.hud.speed;
            }
            ModId::Clock => {
                self.settings.extras.pvp.hud.clock = !self.settings.extras.pvp.hud.clock;
            }
            ModId::ServerAddr => {
                self.settings.extras.pvp.hud.server = !self.settings.extras.pvp.hud.server;
            }
            ModId::HudBoxes => {
                self.settings.extras.pvp.hud.background = !self.settings.extras.pvp.hud.background;
            }
            ModId::AppleSkin => {
                self.settings.extras.pvp.hud.apple_skin = !self.settings.extras.pvp.hud.apple_skin;
            }
            ModId::ShieldStatus => {
                self.settings.extras.pvp.hud.shield = !self.settings.extras.pvp.hud.shield;
            }
            ModId::ToggleSprint => self.settings.toggle_sprint = !self.settings.toggle_sprint,
            ModId::ToggleSneak => self.settings.toggle_crouch = !self.settings.toggle_crouch,
            ModId::Freelook => {
                self.pvp.freelook_enabled = !self.pvp.freelook_enabled;
                if !self.pvp.freelook_enabled {
                    self.pvp.freelook_yaw = None;
                    self.pvp.freelook_pitch = None;
                }
            }
            ModId::LegacyPose => {
                self.settings.extras.pvp.combat.legacy = !self.settings.extras.pvp.combat.legacy;
            }
            ModId::LegacyRules => {
                self.settings.extras.pvp.combat.rules = !self.settings.extras.pvp.combat.rules;
            }
            ModId::Crosshair => {
                self.settings.extras.pvp.crosshair.custom =
                    !self.settings.extras.pvp.crosshair.custom;
            }
            ModId::HitColor => {
                self.settings.extras.pvp.hit.custom = !self.settings.extras.pvp.hit.custom;
            }
            ModId::Hitboxes => {
                let _ = self.debug_entries.toggle_status("entity_hitboxes", self.debug);
            }
            ModId::SneakSnap => {
                self.settings.extras.pvp.tweaks.sneak_snap =
                    !self.settings.extras.pvp.tweaks.sneak_snap;
            }
            ModId::Fullbright => {
                let on = !self.fullbright();
                let _ = self.set_fullbright(on);
            }
            ModId::OptiZoom => self.pvp.helium_zoom_off = !self.pvp.helium_zoom_off,
            ModId::ClearWater => {
                self.settings.extras.pvp.tweaks.clear_water =
                    !self.settings.extras.pvp.tweaks.clear_water;
            }
            ModId::ClearLava => {
                self.settings.extras.pvp.tweaks.clear_lava =
                    !self.settings.extras.pvp.tweaks.clear_lava;
            }
            ModId::LowFire => {
                self.settings.extras.pvp.tweaks.fire_lower =
                    if self.settings.extras.pvp.tweaks.fire_lower > 0 {
                        0
                    } else {
                        50
                    };
            }
            ModId::ShieldSize => {
                self.settings.extras.pvp.tweaks.shield_size =
                    if self.settings.extras.pvp.tweaks.shield_size < 100 {
                        100
                    } else {
                        60
                    };
            }
            ModId::TotemSize => {
                self.settings.extras.pvp.tweaks.totem_size =
                    if self.settings.extras.pvp.tweaks.totem_size < 100 {
                        100
                    } else {
                        50
                    };
            }
            ModId::NumericEnchants => {
                self.settings.extras.pvp.tweaks.numeric_enchants =
                    !self.settings.extras.pvp.tweaks.numeric_enchants;
            }
            ModId::TimeChanger => {
                self.settings.extras.pvp.tweaks.time =
                    next_view_time(self.settings.extras.pvp.tweaks.time);
            }
            ModId::WeatherChanger => {
                self.settings.extras.pvp.tweaks.weather =
                    next_view_weather(self.settings.extras.pvp.tweaks.weather);
            }
            ModId::CompactChat => {
                self.settings.extras.pvp.chat.compact = !self.settings.extras.pvp.chat.compact;
            }
        }
        self.settings.save(&Self::options_path());
    }

    pub(super) fn draw_helium_mods(&mut self, batch: &mut HudBatch) {
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Background);
        let tab = self.pvp.helium_mods_tab;
        let player_tag = self
            .options
            .player_name
            .clone()
            .unwrap_or_else(|| "Offline".into());
        let statuses: Vec<(bool, &'static str)> =
            MODS.iter().map(|m| self.mod_status(m.id)).collect();
        let mut status_by_id = std::collections::HashMap::with_capacity(MODS.len());
        for (item, st) in MODS.iter().zip(statuses) {
            status_by_id.insert(item.name, st);
        }

        let mut ui = Ui::new(&self.gui.atlas, batch, self.cursor.input());
        let geo = panel_geometry(ui.w, ui.h, tab);
        ui.rounded(0.0, 0.0, ui.w, ui.h, 0.0, C_SCRIM);
        ui.rounded(geo.px, geo.py, geo.pw, geo.ph, 14.0, C_PANEL);
        ui.border(geo.px, geo.py, geo.pw, geo.ph, 14.0, C_BORDER);

        ui.rounded(geo.px + PAD, geo.py + 15.0, 28.0, 28.0, 8.0, C_ACCENT);
        ui.text_centered(
            Face::SemiBold,
            13.0,
            geo.px + PAD + 14.0,
            geo.py + 21.0,
            C_ON_ACCENT,
            "He",
        );
        ui.text(
            Face::SemiBold,
            16.0,
            geo.px + PAD + 38.0,
            geo.py + 17.0,
            C_INK,
            "HELIUM MODS",
        );
        ui.text(
            Face::Mono,
            10.5,
            geo.px + PAD + 148.0,
            geo.py + 22.0,
            C_MUTED,
            &format!("Player: {player_tag}"),
        );

        let edit_bg = if geo.edit_hud.contains(ui.cursor) {
            C_CARD_HOVER
        } else {
            C_OFF_PILL
        };
        ui.rounded(
            geo.edit_hud.x,
            geo.edit_hud.y,
            geo.edit_hud.w,
            geo.edit_hud.h,
            7.0,
            edit_bg,
        );
        ui.border(
            geo.edit_hud.x,
            geo.edit_hud.y,
            geo.edit_hud.w,
            geo.edit_hud.h,
            7.0,
            C_BORDER,
        );
        ui.text_centered(
            Face::Medium,
            11.5,
            geo.edit_hud.x + geo.edit_hud.w * 0.5,
            geo.edit_hud.y + 6.0,
            C_INK,
            "Edit HUD",
        );

        let close_bg = if geo.close.contains(ui.cursor) {
            C_CARD_HOVER
        } else {
            C_OFF_PILL
        };
        ui.rounded(geo.close.x, geo.close.y, geo.close.w, geo.close.h, 7.0, close_bg);
        ui.text_centered(
            Face::SemiBold,
            12.0,
            geo.close.x + geo.close.w * 0.5,
            geo.close.y + 5.0,
            C_INK,
            "X",
        );

        for (t, r) in geo.tabs {
            let active = t == tab;
            let bg = if active {
                C_ACCENT
            } else if r.contains(ui.cursor) {
                C_CARD_HOVER
            } else {
                C_CARD
            };
            let fg = if active { C_ON_ACCENT } else { C_INK };
            ui.rounded(r.x, r.y, r.w, r.h, 7.0, bg);
            ui.text_centered(Face::Medium, 11.5, r.x + r.w * 0.5, r.y + 6.0, fg, t.label());
        }

        for (item, r) in &geo.cards {
            let (on, badge) = status_by_id[item.name];
            let hov = r.contains(ui.cursor);
            let card_bg = if hov {
                C_CARD_HOVER
            } else if on {
                C_CARD_ON
            } else {
                C_CARD
            };
            ui.rounded(r.x, r.y, r.w, r.h, 9.0, card_bg);
            ui.border(
                r.x,
                r.y,
                r.w,
                r.h,
                9.0,
                if on { C_BORDER } else { C_BORDER_DIM },
            );
            ui.text(Face::Medium, 11.0, r.x + 10.0, r.y + 5.0, C_INK, item.name);
            let pw = (ui.measure(Face::Mono, 9.0, badge) + 12.0).max(38.0);
            let px = r.x + r.w - pw - 8.0;
            let py = r.y + r.h - 18.0;
            ui.rounded(px, py, pw, 14.0, 4.0, if on { C_ACCENT } else { C_OFF_PILL });
            ui.text_centered(
                Face::Mono,
                9.0,
                px + pw * 0.5,
                py + 1.5,
                if on { C_ON_ACCENT } else { C_MUTED },
                badge,
            );
        }

        ui.text(
            Face::Regular,
            10.5,
            geo.px + PAD,
            geo.py + geo.ph - FOOTER_H + 13.0,
            C_MUTED,
            "Press Right Shift or Esc to return  •  Drag HUD widgets with Edit HUD  •  Hold C to Zoom",
        );
        let reset_bg = if geo.reset.contains(ui.cursor) {
            C_CARD_HOVER
        } else {
            C_OFF_PILL
        };
        ui.rounded(geo.reset.x, geo.reset.y, geo.reset.w, geo.reset.h, 7.0, reset_bg);
        ui.text_centered(
            Face::Medium,
            11.0,
            geo.reset.x + geo.reset.w * 0.5,
            geo.reset.y + 5.0,
            C_INK,
            "Reset Mods",
        );

        ui.finish();
        self.draw_screen_phase(batch, horizon_client::screen_draw::RenderPhase::Foreground);
    }

    pub(super) fn helium_mods_click(&mut self) {
        let Some(metrics) = self.pointer_metrics() else {
            return;
        };
        let scale = metrics.scale;
        let pw = metrics.width * scale;
        let ph = metrics.height * scale;
        let density = (pw / 1040.0).min(ph / 700.0).clamp(1.0, 4.0);
        let (uw, uh) = (pw / density, ph / density);
        let raw_cursor = self.cursor.input();
        let cursor = (raw_cursor.0 * scale / density, raw_cursor.1 * scale / density);
        let geo = panel_geometry(uw, uh, self.pvp.helium_mods_tab);

        if geo.close.contains(cursor) {
            self.audio.play_button_click();
            self.close_helium_mods();
            return;
        }
        if geo.edit_hud.contains(cursor) {
            self.audio.play_button_click();
            self.open_hud_editor(false);
            return;
        }
        if geo.reset.contains(cursor) {
            self.audio.play_button_click();
            self.settings.extras.pvp = Default::default();
            self.pvp.helium_zoom_off = false;
            self.pvp.helium_zoom_factor = 4.0;
            self.pvp.freelook_enabled = false;
            self.pvp.freelook_yaw = None;
            self.pvp.freelook_pitch = None;
            self.settings.save(&Self::options_path());
            return;
        }
        for (t, r) in geo.tabs {
            if r.contains(cursor) {
                self.audio.play_button_click();
                self.pvp.helium_mods_tab = t;
                return;
            }
        }
        for (item, r) in geo.cards {
            if r.contains(cursor) {
                self.audio.play_button_click();
                self.toggle_mod(item.id);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helium_mod_cards_stay_inside_panel_without_overlap() {
        for tab in Tab::ALL {
            let geo = panel_geometry(1040.0, 700.0, tab);
            assert!(!geo.cards.is_empty(), "tab {tab:?} should show cards");
            if tab == Tab::All {
                assert_eq!(geo.cards.len(), MODS.len(), "all cards must fit cleanly");
            }
            for (i, (_, a)) in geo.cards.iter().enumerate() {
                assert!(a.x >= geo.px && a.x + a.w <= geo.px + geo.pw);
                assert!(a.y >= geo.py + HEADER_H && a.y + a.h <= geo.py + geo.ph - FOOTER_H);
                for (_, b) in &geo.cards[i + 1..] {
                    let apart = a.x + a.w <= b.x
                        || b.x + b.w <= a.x
                        || a.y + a.h <= b.y
                        || b.y + b.h <= a.y;
                    assert!(apart, "overlapping cards on {tab:?}");
                }
            }
        }
    }

    #[test]
    fn view_time_cycles_cleanly_back_to_world() {
        let mut t = None;
        for _ in 0..5 {
            t = next_view_time(t);
        }
        assert_eq!(t, None);
    }
}
