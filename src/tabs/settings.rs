//! Settings tab: strict M3 card layout inside the expanded hub.
//!
//! The outer container is transparent so the notch background shows
//! through; the left category card and right settings card use the active
//! theme palette (`surface`, `border`, `accent`, ...). Every row is
//! a 48px row with a 40x22 pill switch. Config changes are written atomically
//! to `~/.config/nalcove/settings.json`; the legacy `settings.txt` format is
//! migrated on load. The header seeds from [`saved_theme`] and updates its
//! reactive theme when appearance toggles change.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use crate::globals::{AppearanceSignals, LockPrefs};
use crate::ui::{
    m3_card, m3_card_compact, m3_dropdown, m3_row_title, m3_slider, m3_subtitle, m3_switch,
    m3_title,
};
use crabshell::ShellExt;
use crabshell_reactive::{Memo, Signal};
use crabshell_ui::Adjust;
use crabshell_ui::prelude::*;
use crabshell_ui::{ScrollView, TextInput};
use serde::{Deserialize, Serialize};

use crate::shell::TabLayout;
use crate::theme::{
    // Geometry used by the card layout.
    CARD_PADDING,
    DEFAULT_THEME,
    PANE_GAP,
    Polarity,
    RADIUS_MD,
    RADIUS_PILL,
    RADIUS_SM,
    Theme,
    Tone,
    WallpaperMode,
    atomic_write,
    build_theme,
    icon,
    palette_by_id,
    palettes,
    safe_palette,
    type_body_small,
    type_title_medium,
    wallpaper_palette,
};

pub const CONFIG_VERSION: u32 = 2;

// ---------------------------------------------------------------------------
// Config schema
// ---------------------------------------------------------------------------

fn default_version() -> u32 {
    CONFIG_VERSION
}

fn default_theme() -> String {
    DEFAULT_THEME.to_owned()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub general: GeneralSettings,
    #[serde(default)]
    pub appearance: AppearanceSettings,
    #[serde(default)]
    pub modules: ModuleSettings,
    #[serde(default)]
    pub keybinds: KeybindSettings,
    #[serde(default)]
    pub about: AboutSettings,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            version: CONFIG_VERSION,
            general: GeneralSettings::default(),
            appearance: AppearanceSettings::default(),
            modules: ModuleSettings::default(),
            keybinds: KeybindSettings::default(),
            about: AboutSettings::default(),
        }
    }
}

fn default_auto_collapse_delay_ms() -> u32 {
    500
}

fn default_smart_auto_close() -> bool {
    true
}

fn default_auto_close_delay_ms() -> u64 {
    450
}

fn default_keep_open_while_typing() -> bool {
    true
}

fn default_keep_open_during_drag() -> bool {
    true
}

fn default_close_on_app_launch() -> bool {
    true
}

fn default_window_layer() -> WindowLayer {
    WindowLayer::Overlay
}

fn default_true_bool() -> bool {
    true
}

fn default_default_peek_tab() -> String {
    "Nook".to_owned()
}

fn default_visible_hub_tabs() -> Vec<String> {
    vec![
        "Home".to_owned(),
        "Shelf".to_owned(),
        "Timer".to_owned(),
        "Apps".to_owned(),
        "System".to_owned(),
        "Monitor".to_owned(),
        "Network".to_owned(),
        "Bluetooth".to_owned(),
        "Power".to_owned(),
        "Weather".to_owned(),
        "Wallpaper".to_owned(),
        "Notifs".to_owned(),
        "Settings".to_owned(),
    ]
}

const HUB_TABS: &[&str] = &[
    "Home",
    "Media",
    "Shelf",
    "Notes",
    "Calendar",
    "Audio",
    "Timer",
    "Apps",
    "Wallpaper",
    "System",
    "Monitor",
    "Clipboard",
    "Bluetooth",
    "Network",
    "Power",
    "Notifs",
    "Weather",
    "Settings",
];

const DEFAULT_PEEK_OPTIONS: &[(&str, &str)] = &[
    ("Nook", "Nook"),
    ("Home", "Home"),
    ("Shelf", "Shelf"),
    ("Timer", "Timer"),
    ("Apps", "Apps"),
    ("System", "System"),
    ("Monitor", "Monitor"),
    ("Network", "Network"),
    ("Bluetooth", "Bluetooth"),
    ("Power", "Power"),
    ("Weather", "Weather"),
    ("Wallpaper", "Wallpaper"),
    ("Notifs", "Notifs"),
    ("Settings", "Settings"),
];

const ACCENT_CHOICES: &[&str] = &[
    "#89b4fa", "#c4a7e7", "#f38ba8", "#f9e2af", "#a6e3a1", "#88c0d0", "#fabd2f", "#7aa2f7",
    "#e0af68", "#9ece6a", "#ff5555", "#00ffff",
];

fn default_hover_trigger() -> String {
    "hover".to_owned()
}

fn default_hover_delay_ms() -> u32 {
    300
}

fn default_click_outside() -> String {
    "collapse_to_peek".to_owned()
}

fn default_wheel_scroll() -> String {
    "disabled".to_owned()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowLayer {
    Overlay,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ShellStyle {
    #[default]
    Notch,
    Bar,
    Compact,
    Minimal,
    Edge,
}
impl Default for WindowLayer {
    fn default() -> Self {
        WindowLayer::Overlay
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeneralSettings {
    #[serde(default)]
    pub auto_collapse: bool,
    #[serde(default)]
    pub do_not_disturb: bool,
    #[serde(default)]
    pub pin_on_open: bool,
    #[serde(default)]
    pub blurry_bg: bool,
    #[serde(default)]
    pub compact_chips: bool,
    #[serde(default)]
    pub show_seconds: bool,
    #[serde(default = "default_auto_collapse_delay_ms")]
    pub auto_collapse_delay_ms: u32,
    #[serde(default)]
    pub clock_24h: bool,
    #[serde(default = "default_default_peek_tab")]
    pub default_peek_tab: String,
    #[serde(default = "default_smart_auto_close")]
    pub smart_auto_close: bool,
    #[serde(default = "default_auto_close_delay_ms")]
    pub auto_close_delay_ms: u64,
    #[serde(default = "default_keep_open_while_typing")]
    pub keep_open_while_typing: bool,
    #[serde(default = "default_keep_open_during_drag")]
    pub keep_open_during_drag: bool,
    #[serde(default = "default_close_on_app_launch")]
    pub close_on_app_launch: bool,
    #[serde(default = "default_window_layer")]
    pub window_layer: WindowLayer,
    #[serde(default)]
    pub hide_on_fullscreen: bool,
    #[serde(default)]
    pub exclusive_zone: bool,
    #[serde(default)]
    pub top_margin_px: i32,
    #[serde(default)]
    pub shell_style: ShellStyle,
    // Optional satellite surfaces (NoctShell-style). Defaults keep pure Notch mode.
    #[serde(default = "default_true_bool")]
    pub osd_enabled: bool,
    #[serde(default)]
    pub control_center_enabled: bool,
    #[serde(default)]
    pub launcher_enabled: bool,
    #[serde(default)]
    pub wallpaper_strip_enabled: bool,
    /// Full-width concave top bar (end-4 style): media info, workspace pills,
    /// clock and system tray. Opt-in so notch-only configs stay intact.
    #[serde(default)]
    pub bar_enabled: bool,
    /// Opt-in taskbar switcher pill inside the bar (open windows, click to focus).
    #[serde(default)]
    pub bar_taskbar_switcher: bool,
    /// Compact bar labels: tighter truncation so noisy badges/emojis never
    /// overflow the islands.
    #[serde(default)]
    pub bar_compact_labels: bool,
    /// Concave corner scoop radius (logical px) for the edge-anchored bar's
    /// "vampire ear" fillets. Clamped to 0..=24 at use time.
    #[serde(default = "default_concave_radius")]
    pub concave_radius: f32,
    /// How island cards attach to the bar backing: `float` (detached M3
    /// islands), `attached` (fused to the concave strip) or `none`.
    #[serde(default = "default_card_attach_mode")]
    pub card_attach_mode: String,
    /// Clicking the centre clock/date anchor expands the notch hub alongside
    /// the bar overview panel.
    #[serde(default = "default_true_bool")]
    pub expand_notch_on_click: bool,
    /// Optional widget satellites around the bar. Off keeps the bar focused
    /// on its three clusters.
    #[serde(default)]
    pub bar_widgets_enabled: bool,
    #[serde(default)]
    pub notch_outputs: HashMap<String, bool>,
}

fn default_concave_radius() -> f32 {
    14.0
}

fn default_card_attach_mode() -> String {
    "float".to_owned()
}

impl Default for GeneralSettings {
    fn default() -> Self {
        GeneralSettings {
            auto_collapse: false,
            do_not_disturb: false,
            pin_on_open: false,
            blurry_bg: false,
            compact_chips: false,
            show_seconds: false,
            auto_collapse_delay_ms: default_auto_collapse_delay_ms(),
            clock_24h: false,
            default_peek_tab: default_default_peek_tab(),
            smart_auto_close: default_smart_auto_close(),
            auto_close_delay_ms: default_auto_close_delay_ms(),
            keep_open_while_typing: default_keep_open_while_typing(),
            keep_open_during_drag: default_keep_open_during_drag(),
            close_on_app_launch: default_close_on_app_launch(),
            window_layer: default_window_layer(),
            hide_on_fullscreen: false,
            exclusive_zone: false,
            top_margin_px: 0,
            shell_style: ShellStyle::Notch,
            osd_enabled: true,
            control_center_enabled: false,
            launcher_enabled: false,
            wallpaper_strip_enabled: false,
            bar_enabled: false,
            bar_taskbar_switcher: false,
            bar_compact_labels: false,
            concave_radius: default_concave_radius(),
            card_attach_mode: default_card_attach_mode(),
            expand_notch_on_click: true,
            bar_widgets_enabled: false,
            notch_outputs: HashMap::new(),
        }
    }
}

fn default_wallpaper_mode() -> WallpaperMode {
    WallpaperMode::Preset
}

fn default_notch_opacity() -> f32 {
    0.86
}

fn default_background_opacity() -> f32 {
    0.86
}

/// Neutral color temperature (6500K) used when Night Light is disabled.
fn default_night_light_temp() -> f32 {
    4000.0
}

/// Value written to `appearance.blur` when "Blurry background" is on.
/// This is no longer a compositor blur radius: Niri blurs only the backdrop
/// behind a layer surface (the wallpaper), so a blur region read as a flat grey
/// slab and clipped the window underneath. `theme.blur > 0` now flags native
/// translucency instead — see `theme::shell_opacity`, which lowers the fill's
/// alpha so the real desktop shows through. `0.0` turns the effect off.
pub const BLURRY_BG_RADIUS: f32 = 24.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppearanceSettings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub wallpaper_path: String,
    #[serde(default = "default_wallpaper_mode")]
    pub wallpaper_mode: WallpaperMode,
    #[serde(default)]
    pub tone: Tone,
    #[serde(default)]
    pub polarity: Polarity,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub custom_accent: bool,
    #[serde(default)]
    pub high_contrast: bool,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub blur: f32,
    #[serde(default = "default_notch_opacity")]
    pub notch_opacity: f32,
    #[serde(default = "default_background_opacity")]
    pub background_opacity: f32,
    /// Night Light: warm the whole screen through the compositor gamma.
    #[serde(default)]
    pub night_light: bool,
    /// Night Light color temperature in Kelvin (3500-6500, lower = warmer).
    #[serde(default = "default_night_light_temp")]
    pub night_light_temp: f32,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        AppearanceSettings {
            theme: DEFAULT_THEME.to_owned(),
            wallpaper_path: String::new(),
            wallpaper_mode: WallpaperMode::Preset,
            tone: Tone::Auto,
            polarity: Polarity::Normal,
            accent: None,
            custom_accent: false,
            high_contrast: false,
            reduce_motion: false,
            blur: 0.0,
            notch_opacity: default_notch_opacity(),
            background_opacity: default_background_opacity(),
            night_light: false,
            night_light_temp: default_night_light_temp(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModuleSettings {
    #[serde(default)]
    pub hub: bool,
    #[serde(default)]
    pub peek: bool,
    #[serde(default)]
    pub notifications: bool,
    #[serde(default)]
    pub shelf: bool,
    #[serde(default = "default_visible_hub_tabs")]
    pub visible_hub_tabs: Vec<String>,
    /// Lock screen module toggles, persisted under `modules.lock`.
    #[serde(default)]
    pub lock: LockPrefs,
}

impl Default for ModuleSettings {
    fn default() -> Self {
        ModuleSettings {
            hub: false,
            peek: false,
            notifications: false,
            shelf: false,
            lock: LockPrefs::default(),
            visible_hub_tabs: default_visible_hub_tabs(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeybindSettings {
    #[serde(default)]
    pub click_outside_collapse: bool,
    #[serde(default)]
    pub hover_peek: bool,
    #[serde(default)]
    pub wheel_scrolls: bool,
    #[serde(default)]
    pub swipe_down: bool,
    #[serde(default = "default_hover_trigger")]
    pub hover_trigger: String,
    #[serde(default = "default_hover_delay_ms")]
    pub hover_delay_ms: u32,
    #[serde(default = "default_click_outside")]
    pub click_outside: String,
    #[serde(default = "default_wheel_scroll")]
    pub wheel_scroll: String,
}

impl Default for KeybindSettings {
    fn default() -> Self {
        KeybindSettings {
            click_outside_collapse: false,
            hover_peek: false,
            wheel_scrolls: false,
            swipe_down: false,
            hover_trigger: default_hover_trigger(),
            hover_delay_ms: default_hover_delay_ms(),
            click_outside: default_click_outside(),
            wheel_scroll: default_wheel_scroll(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AboutSettings {
    #[serde(default)]
    pub crash_reports: bool,
    #[serde(default)]
    pub usage_stats: bool,
    #[serde(default)]
    pub update_indicator: bool,
}

fn parse_bool(value: &str) -> bool {
    matches!(value.trim(), "1" | "true" | "yes" | "on")
}

/// Migrates the legacy `key=value` settings file. Unknown keys are ignored.
pub fn migrate_old_text(text: &str) -> Option<Config> {
    let mut cfg = Config::default();
    let mut saw_key = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        saw_key = true;
        let key = key.trim();
        let value = value.trim();
        match key {
            "auto_collapse" => cfg.general.auto_collapse = parse_bool(value),
            "do_not_disturb" => cfg.general.do_not_disturb = parse_bool(value),
            "pin_on_open" => cfg.general.pin_on_open = parse_bool(value),
            "blurry_bg" => cfg.general.blurry_bg = parse_bool(value),
            "compact_chips" => cfg.general.compact_chips = parse_bool(value),
            "show_seconds" => cfg.general.show_seconds = parse_bool(value),
            "auto_collapse_delay_ms" => {
                cfg.general.auto_collapse_delay_ms =
                    value.parse().unwrap_or(default_auto_collapse_delay_ms())
            }
            "clock_24h" => cfg.general.clock_24h = parse_bool(value),
            "default_peek_tab" => cfg.general.default_peek_tab = value.to_owned(),
            "smart_auto_close" => cfg.general.smart_auto_close = parse_bool(value),
            "auto_close_delay_ms" => {
                cfg.general.auto_close_delay_ms =
                    value.parse().unwrap_or(default_auto_close_delay_ms())
            }
            "keep_open_while_typing" => cfg.general.keep_open_while_typing = parse_bool(value),
            "keep_open_during_drag" => cfg.general.keep_open_during_drag = parse_bool(value),
            "close_on_app_launch" => cfg.general.close_on_app_launch = parse_bool(value),
            "window_layer" => {
                cfg.general.window_layer = match value {
                    "overlay" => WindowLayer::Overlay,
                    "top" => WindowLayer::Top,
                    "bottom" => WindowLayer::Bottom,
                    _ => WindowLayer::Overlay,
                }
            }
            "hide_on_fullscreen" => cfg.general.hide_on_fullscreen = parse_bool(value),
            "exclusive_zone" => cfg.general.exclusive_zone = parse_bool(value),
            "top_margin_px" => cfg.general.top_margin_px = value.parse().unwrap_or(0),
            "notch_opacity" => {
                cfg.appearance.notch_opacity = value.parse().unwrap_or(default_notch_opacity())
            }
            "background_opacity" => {
                cfg.appearance.background_opacity = value
                    .parse()
                    .unwrap_or(default_background_opacity())
                    .clamp(0.55, 1.0)
            }
            "hover_trigger" => cfg.keybinds.hover_trigger = value.to_owned(),
            "hover_delay_ms" => {
                cfg.keybinds.hover_delay_ms = value.parse().unwrap_or(default_hover_delay_ms())
            }
            "click_outside" => cfg.keybinds.click_outside = value.to_owned(),
            "wheel_scroll" => cfg.keybinds.wheel_scroll = value.to_owned(),
            "visible_hub_tabs" => {
                let tabs: Vec<String> = value
                    .split(',')
                    .map(|tab| tab.trim().to_owned())
                    .filter(|tab| !tab.is_empty())
                    .collect();
                if !tabs.is_empty() {
                    cfg.modules.visible_hub_tabs = tabs;
                }
            }
            _ => {}
        }
    }
    saw_key.then_some(cfg)
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(std::env::home_dir)
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("nalcove/settings.json")
}

/// Loads the JSON config, migrating a v1 file or a legacy text file. A broken
/// JSON file falls back to the text migration and then defaults.
pub fn load_config_at(path: &Path) -> Config {
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("[DEBUG] config read FAILED at {:?}: {:?}", path, std::fs::metadata(path).map(|m| m.len()));
        return Config::default();
    };
    let trimmed = text.trim_start();
    let mut cfg = if trimmed.starts_with('{') {
        match serde_json::from_str::<Config>(text.as_str()) {
            Ok(mut cfg) => {
                eprintln!("[DEBUG] config parsed OK: shell_style={:?} bar_enabled={} path={:?}", cfg.general.shell_style, cfg.general.bar_enabled, path);
                if cfg.version < CONFIG_VERSION {
                    cfg.version = CONFIG_VERSION;
                }
                cfg
            }
            Err(e) => {
                eprintln!("[DEBUG] config JSON parse failed: {e}");
                migrate_old_text(&text).unwrap_or_default()
            }
        }
    } else {
        migrate_old_text(&text).unwrap_or_default()
    };
    // `appearance.blur` is derived from the "Blurry background" toggle and
    // nothing else writes it, so re-derive it on every load. Stale configs
    // (or hand-edited files) can carry a non-zero blur with the toggle off;
    // `theme::shell_opacity` reads `blur > 0` as "frost enabled" and scales
    // every shell fill down to 62%, which made the whole shell look
    // transparent even at 100% background/notch opacity.
    cfg.appearance.blur = if cfg.general.blurry_bg {
        BLURRY_BG_RADIUS
    } else {
        0.0
    };
    cfg
}

pub fn load_config() -> Config {
    load_config_at(&config_path())
}

/// Writes the config atomically: a temp file in the same directory, `fsync`,
/// then rename over the target.
pub fn save_config_at(config: &Config, path: &Path) -> Result<(), String> {
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    atomic_write(path, text.as_bytes()).map_err(|e| e.to_string())
}

pub fn save_config(config: &Config) -> Result<(), String> {
    save_config_at(config, &config_path())
}

pub fn visible_hub_tabs() -> Vec<String> {
    load_config().modules.visible_hub_tabs
}

pub fn default_hub_tab() -> String {
    let configured = load_config().general.default_peek_tab;
    match configured.as_str() {
        "Nook" | "" => "Home".to_owned(),
        label
            if matches!(
                label,
                "Home"
                    | "Shelf"
                    | "Timer"
                    | "Apps"
                    | "System"
                    | "Monitor"
                    | "Network"
                    | "Bluetooth"
                    | "Power"
                    | "Weather"
                    | "Wallpaper"
                    | "Notifs"
                    | "Settings"
            ) =>
        {
            label.to_owned()
        }
        _ => "Home".to_owned(),
    }
}

// ---------------------------------------------------------------------------
// Theme resolution (the header seeds from this and live-updates on toggles).
// ---------------------------------------------------------------------------

fn resolve_theme(appearance: &AppearanceSettings) -> (Theme, Option<String>) {
    let extracted = if appearance.wallpaper_mode == WallpaperMode::Extract
        && !appearance.wallpaper_path.is_empty()
    {
        wallpaper_palette(Path::new(&appearance.wallpaper_path))
    } else {
        None
    };
    let warning = if appearance.wallpaper_mode == WallpaperMode::Extract {
        if appearance.wallpaper_path.is_empty() {
            Some("No wallpaper path; using preset".to_owned())
        } else if extracted.is_none() {
            Some("Wallpaper unreadable; using preset".to_owned())
        } else {
            None
        }
    } else {
        None
    };
    let theme = build_theme(
        &appearance.theme,
        extracted.as_ref(),
        appearance.accent.as_deref(),
        appearance.tone,
        appearance.polarity,
        appearance.high_contrast,
    );
    (theme, warning)
}

/// The theme persisted in the config, used to seed the shell so the header
/// does not fall back to the default after a collapse/reopen.
pub fn saved_theme() -> Theme {
    let config = load_config();
    resolve_theme(&config.appearance).0
}

// ---------------------------------------------------------------------------
// Catalog: five M3 categories, all rows are toggles.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub desc: &'static str,
    pub keywords: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub desc: &'static str,
    pub settings: &'static [Setting],
}

const GENERAL_SETTINGS: &[Setting] = &[
    Setting {
        key: "auto_collapse",
        label: "Auto-collapse hub",
        desc: "Close the expanded hub when you click away.",
        keywords: "collapse close hub peek idle",
    },
    Setting {
        key: "do_not_disturb",
        label: "Do Not Disturb",
        desc: "Suppress notification popups until dismissed.",
        keywords: "dnd notifications silence mute alerts",
    },
    Setting {
        key: "pin_on_open",
        label: "Pin peek on open",
        desc: "Keep the hover peek open instead of auto-closing.",
        keywords: "pin pushpin peek stay open",
    },
    Setting {
        key: "blurry_bg",
        label: "Blurry background",
        desc: "Make the notch and bar translucent so the real desktop shows through.",
        keywords: "blur blurriness background backdrop transparency glass opaque",
    },
    Setting {
        key: "bar_enabled",
        label: "Concave bar",
        desc: "Opt-in floating-island top bar: media, workspaces, clock and tray. Hides the notch pill.",
        keywords: "bar topbar end4 concave vampire ears tray clock media island",
    },
    Setting {
        key: "bar_taskbar_switcher",
        label: "Bar taskbar switcher",
        desc: "Adds an open-windows pill to the bar; click a window to focus it.",
        keywords: "bar taskbar switcher windows focus pill",
    },
    Setting {
        key: "bar_compact_labels",
        label: "Compact bar labels",
        desc: "Tighter truncation for bar labels so noisy badges never overflow the islands.",
        keywords: "bar compact labels truncate emoji badge",
    },
    Setting {
        key: "expand_notch_on_click",
        label: "Expand notch on bar click",
        desc: "Clicking the centre clock anchor opens the notch hub alongside the overview.",
        keywords: "bar notch expand click hub clock",
    },
    Setting {
        key: "bar_widgets_enabled",
        label: "Bar widget satellites",
        desc: "Optional widget cards around the bar; off keeps the bar focused on its clusters.",
        keywords: "bar widgets satellites optional cards telemetry",
    },
    Setting {
        key: "compact_chips",
        label: "Compact tab chips",
        desc: "Smaller tabs in the header row.",
        keywords: "compact header tabs chips density",
    },
    Setting {
        key: "show_seconds",
        label: "Show seconds in clock",
        desc: "Display seconds in the hub date/time.",
        keywords: "clock time seconds date",
    },
];

const APPEARANCE_SETTINGS: &[Setting] = &[
    Setting {
        key: "high_contrast",
        label: "High contrast",
        desc: "Maximize text and border contrast for busy wallpapers.",
        keywords: "contrast accessibility legible readable",
    },
    Setting {
        key: "reduce_motion",
        label: "Reduce motion",
        desc: "Disable decorative animations and spring motion.",
        keywords: "motion animation reduce accessibility",
    },
    Setting {
        key: "use_wallpaper",
        label: "Use wallpaper palette",
        desc: "Extract a palette from the wallpaper instead of the preset.",
        keywords: "wallpaper palette extract background theme",
    },
];

const MODULES_SETTINGS: &[Setting] = &[
    Setting {
        key: "modules_hub",
        label: "Enable hub modules",
        desc: "Show module cards in the expanded hub.",
        keywords: "modules hub cards enabled",
    },
    Setting {
        key: "modules_peek",
        label: "Enable peek modules",
        desc: "Show module content in the hover peek.",
        keywords: "modules peek hover enabled",
    },
    Setting {
        key: "modules_notifications",
        label: "Enable notification modules",
        desc: "Show notification modules in the hub.",
        keywords: "modules notifications enabled",
    },
    Setting {
        key: "modules_shelf",
        label: "Enable shelf modules",
        desc: "Show module content on the shelf.",
        keywords: "modules shelf enabled",
    },
    Setting {
        key: "lock_show_media",
        label: "Lock screen: show media controls",
        desc: "Show the MPRIS row and transport buttons on the lock screen.",
        keywords: "lock screen media mpris playback music art",
    },
    Setting {
        key: "lock_show_power_actions",
        label: "Lock screen: show power actions",
        desc: "Show Log Out, Suspend, Reboot and Shut Down tiles.",
        keywords: "lock screen power suspend reboot shutdown logout",
    },
    Setting {
        key: "lock_show_clock",
        label: "Lock screen: show clock above card",
        desc: "Show the time and date above the authentication card.",
        keywords: "lock screen clock time date greeting",
    },
];

const KEYBINDS_SETTINGS: &[Setting] = &[
    Setting {
        key: "keybind_click_outside",
        label: "Click outside collapses hub",
        desc: "Close the hub when clicking outside its bounds.",
        keywords: "click outside close dismiss behavior",
    },
    Setting {
        key: "keybind_hover_peek",
        label: "Hover peek",
        desc: "Show the hover peek after the delay.",
        keywords: "hover peek show delay behavior",
    },
    Setting {
        key: "keybind_wheel",
        label: "Mouse wheel scrolls hub",
        desc: "Route wheel events to the hub scroll.",
        keywords: "wheel scroll behavior mouse",
    },
    Setting {
        key: "keybind_swipe_down",
        label: "Swipe down opens hub",
        desc: "Open the hub from a downward swipe.",
        keywords: "swipe down open gesture behavior",
    },
];

const ABOUT_SETTINGS: &[Setting] = &[
    Setting {
        key: "about_crash_reports",
        label: "Show crash reports",
        desc: "Write crash reports to the config folder.",
        keywords: "crash reports diagnostics bugs",
    },
    Setting {
        key: "about_usage_stats",
        label: "Send usage stats",
        desc: "Send anonymous usage statistics.",
        keywords: "usage stats analytics telemetry",
    },
    Setting {
        key: "about_update_indicator",
        label: "Show update indicator",
        desc: "Show the update badge when an update is available.",
        keywords: "update badge indicator version",
    },
];

const CATEGORIES: &[Category] = &[
    Category {
        id: "general",
        label: "General",
        icon: "tune",
        desc: "Core hub behavior and notification control.",
        settings: GENERAL_SETTINGS,
    },
    Category {
        id: "appearance",
        label: "Appearance",
        icon: "palette",
        desc: "Contrast, motion and wallpaper palette mode.",
        settings: APPEARANCE_SETTINGS,
    },
    Category {
        id: "displays",
        label: "Displays",
        icon: "desktop_windows",
        desc: "Per-output control for where the notch appears.",
        settings: &[],
    },
    Category {
        id: "modules",
        label: "Modules",
        icon: "extension",
        desc: "Enable or disable hub modules.",
        settings: MODULES_SETTINGS,
    },
    Category {
        id: "keybinds",
        label: "Keybinds / Behavior",
        icon: "keyboard",
        desc: "Pointer, hover and swipe behavior.",
        settings: KEYBINDS_SETTINGS,
    },
    Category {
        id: "about",
        label: "About",
        icon: "info",
        desc: "nalcove-crabshell diagnostics and preferences.",
        settings: ABOUT_SETTINGS,
    },
];

fn setting_matches(setting: &Setting, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    setting.label.to_lowercase().contains(&query)
        || setting.desc.to_lowercase().contains(&query)
        || setting.keywords.to_lowercase().contains(&query)
}

#[allow(dead_code)]
fn setting_category(setting: &Setting) -> &'static str {
    match setting.key {
        "auto_collapse"
        | "do_not_disturb"
        | "pin_on_open"
        | "blurry_bg"
        | "compact_chips"
        | "show_seconds"
        | "clock_24h"
        | "default_peek_tab"
        | "auto_collapse_delay_ms"
        | "smart_auto_close"
        | "auto_close_delay_ms"
        | "keep_open_while_typing"
        | "keep_open_during_drag"
        | "close_on_app_launch"
        | "window_layer"
        | "hide_on_fullscreen"
        | "exclusive_zone"
        | "top_margin_px" => "general",
        "theme" | "accent" | "high_contrast" | "reduce_motion" | "use_wallpaper"
        | "wallpaper_path" | "tone" | "polarity" | "notch_opacity" | "background_opacity" => {
            "appearance"
        }
        "modules_hub"
        | "modules_peek"
        | "modules_notifications"
        | "modules_shelf"
        | "visible_hub_tabs" => "modules",
        "keybind_click_outside"
        | "keybind_hover_peek"
        | "keybind_wheel"
        | "keybind_swipe_down"
        | "hover_trigger"
        | "hover_delay_ms"
        | "click_outside"
        | "wheel_scroll" => "keybinds",
        "about_crash_reports" | "about_usage_stats" | "about_update_indicator" => "about",
        _ => "general",
    }
}

#[allow(dead_code)]
fn rows_for(category_id: &str, query: &str) -> Vec<Setting> {
    let query = query.trim();
    if query.is_empty() {
        let cat = active_category(category_id);
        return cat.settings.to_vec();
    }
    CATEGORIES
        .iter()
        .flat_map(|cat| cat.settings.iter())
        .filter(|setting| setting_matches(setting, query))
        .cloned()
        .collect()
}

fn search_rows(query: &str) -> Vec<(&'static Category, Setting)> {
    let query = query.trim();
    if query.is_empty() {
        let cat = active_category("general");
        return cat
            .settings
            .iter()
            .map(|setting| (cat, setting.clone()))
            .collect();
    }
    let mut rows = Vec::new();
    for cat in CATEGORIES {
        for setting in cat.settings {
            if setting_matches(setting, query) {
                rows.push((cat, setting.clone()));
            }
        }
    }
    rows
}

fn active_category(id: &str) -> &'static Category {
    CATEGORIES
        .iter()
        .find(|cat| cat.id == id)
        .unwrap_or(&CATEGORIES[0])
}

/// Single source of truth for row -> config field mapping. `Draft::set` uses
/// this and the unit test walks every catalog key through it.
fn apply_toggle(cfg: &mut Config, key: &str, value: bool) -> bool {
    match key {
        "auto_collapse" => cfg.general.auto_collapse = value,
        "do_not_disturb" => cfg.general.do_not_disturb = value,
        "pin_on_open" => cfg.general.pin_on_open = value,
        // "Blurry background" drives both the general flag and the blur radius
        // the shell surfaces read (theme.blur -> PanelWindow::blur), so the
        // toggle actually changes what is drawn instead of only recording a
        // preference.
        "blurry_bg" => {
            cfg.general.blurry_bg = value;
            cfg.appearance.blur = if value { BLURRY_BG_RADIUS } else { 0.0 };
        }
        "compact_chips" => cfg.general.compact_chips = value,
        "show_seconds" => cfg.general.show_seconds = value,
        "high_contrast" => cfg.appearance.high_contrast = value,
        "reduce_motion" => cfg.appearance.reduce_motion = value,
        "use_wallpaper" => {
            cfg.appearance.wallpaper_mode = if value {
                WallpaperMode::Extract
            } else {
                WallpaperMode::Preset
            }
        }
        "modules_hub" => cfg.modules.hub = value,
        "modules_peek" => cfg.modules.peek = value,
        "modules_notifications" => cfg.modules.notifications = value,
        "modules_shelf" => cfg.modules.shelf = value,
        "bar_enabled" => cfg.general.bar_enabled = value,
        "bar_taskbar_switcher" => cfg.general.bar_taskbar_switcher = value,
        "bar_compact_labels" => cfg.general.bar_compact_labels = value,
        "expand_notch_on_click" => cfg.general.expand_notch_on_click = value,
        "bar_widgets_enabled" => cfg.general.bar_widgets_enabled = value,
        "lock_show_media" => cfg.modules.lock.show_media = value,
        "lock_show_power_actions" => cfg.modules.lock.show_power_actions = value,
        "lock_show_clock" => cfg.modules.lock.show_clock = value,
        "keybind_click_outside" => cfg.keybinds.click_outside_collapse = value,
        "keybind_hover_peek" => cfg.keybinds.hover_peek = value,
        "keybind_wheel" => cfg.keybinds.wheel_scrolls = value,
        "keybind_swipe_down" => cfg.keybinds.swipe_down = value,
        "about_crash_reports" => cfg.about.crash_reports = value,
        "about_usage_stats" => cfg.about.usage_stats = value,
        "about_update_indicator" => cfg.about.update_indicator = value,
        "clock_24h" => cfg.general.clock_24h = value,
        "smart_auto_close" => cfg.general.smart_auto_close = value,
        "keep_open_while_typing" => cfg.general.keep_open_while_typing = value,
        "keep_open_during_drag" => cfg.general.keep_open_during_drag = value,
        "close_on_app_launch" => cfg.general.close_on_app_launch = value,
        "hide_on_fullscreen" => cfg.general.hide_on_fullscreen = value,
        "exclusive_zone" => cfg.general.exclusive_zone = value,
        "blue_light" => cfg.appearance.night_light = value,
        "hover_peek" => cfg.keybinds.hover_peek = value,
        "wheel_scrolls" => cfg.keybinds.wheel_scrolls = value,
        "click_outside_collapse" => cfg.keybinds.click_outside_collapse = value,
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------------------
// Live draft: one boolean signal per row, atomic config persistence.
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct GeneralSignals {
    auto_collapse: Signal<bool>,
    do_not_disturb: Signal<bool>,
    pin_on_open: Signal<bool>,
    blurry_bg: Signal<bool>,
    compact_chips: Signal<bool>,
    show_seconds: Signal<bool>,
    auto_collapse_delay_ms: Signal<u32>,
    clock_24h: Signal<bool>,
    default_peek_tab: Signal<String>,
    smart_auto_close: Signal<bool>,
    auto_close_delay_ms: Signal<u64>,
    keep_open_while_typing: Signal<bool>,
    keep_open_during_drag: Signal<bool>,
    close_on_app_launch: Signal<bool>,
    window_layer: Signal<WindowLayer>,
    hide_on_fullscreen: Signal<bool>,
    exclusive_zone: Signal<bool>,
    top_margin_px: Signal<i32>,
    shell_style: Signal<ShellStyle>,
    osd_enabled: Signal<bool>,
    control_center_enabled: Signal<bool>,
    launcher_enabled: Signal<bool>,
    wallpaper_strip_enabled: Signal<bool>,
    bar_enabled: Signal<bool>,
    bar_taskbar_switcher: Signal<bool>,
    bar_compact_labels: Signal<bool>,
    concave_radius: Signal<f32>,
    card_attach_mode: Signal<String>,
    expand_notch_on_click: Signal<bool>,
    bar_widgets_enabled: Signal<bool>,
    notch_outputs: Signal<HashMap<String, bool>>,
}

impl GeneralSignals {
    fn to_config(&self) -> GeneralSettings {
        GeneralSettings {
            auto_collapse: self.auto_collapse.get(),
            do_not_disturb: self.do_not_disturb.get(),
            pin_on_open: self.pin_on_open.get(),
            blurry_bg: self.blurry_bg.get(),
            compact_chips: self.compact_chips.get(),
            show_seconds: self.show_seconds.get(),
            auto_collapse_delay_ms: self.auto_collapse_delay_ms.get(),
            clock_24h: self.clock_24h.get(),
            default_peek_tab: self.default_peek_tab.get(),
            smart_auto_close: self.smart_auto_close.get(),
            auto_close_delay_ms: self.auto_close_delay_ms.get(),
            keep_open_while_typing: self.keep_open_while_typing.get(),
            keep_open_during_drag: self.keep_open_during_drag.get(),
            close_on_app_launch: self.close_on_app_launch.get(),
            window_layer: self.window_layer.get(),
            hide_on_fullscreen: self.hide_on_fullscreen.get(),
            exclusive_zone: self.exclusive_zone.get(),
            top_margin_px: self.top_margin_px.get(),
            shell_style: self.shell_style.get(),
            osd_enabled: self.osd_enabled.get(),
            control_center_enabled: self.control_center_enabled.get(),
            launcher_enabled: self.launcher_enabled.get(),
            wallpaper_strip_enabled: self.wallpaper_strip_enabled.get(),
            bar_enabled: self.bar_enabled.get(),
            bar_taskbar_switcher: self.bar_taskbar_switcher.get(),
            bar_compact_labels: self.bar_compact_labels.get(),
            concave_radius: self.concave_radius.get(),
            card_attach_mode: self.card_attach_mode.get(),
            expand_notch_on_click: self.expand_notch_on_click.get(),
            bar_widgets_enabled: self.bar_widgets_enabled.get(),
            notch_outputs: self.notch_outputs.get(),
        }
    }
}

#[derive(Clone)]
struct ModuleSignals {
    hub: Signal<bool>,
    peek: Signal<bool>,
    notifications: Signal<bool>,
    shelf: Signal<bool>,
    visible_hub_tabs: Signal<Vec<String>>,
}

impl ModuleSignals {
    fn to_config(&self) -> ModuleSettings {
        ModuleSettings {
            hub: self.hub.get(),
            peek: self.peek.get(),
            notifications: self.notifications.get(),
            shelf: self.shelf.get(),
            lock: LockPrefs::default(),
            visible_hub_tabs: self.visible_hub_tabs.get(),
        }
    }
}

#[derive(Clone)]
struct KeybindSignals {
    click_outside_collapse: Signal<bool>,
    hover_peek: Signal<bool>,
    wheel_scrolls: Signal<bool>,
    swipe_down: Signal<bool>,
    hover_trigger: Signal<String>,
    hover_delay_ms: Signal<u32>,
    click_outside: Signal<String>,
    wheel_scroll: Signal<String>,
}

impl KeybindSignals {
    fn to_config(&self) -> KeybindSettings {
        KeybindSettings {
            click_outside_collapse: self.click_outside_collapse.get(),
            hover_peek: self.hover_peek.get(),
            wheel_scrolls: self.wheel_scrolls.get(),
            swipe_down: self.swipe_down.get(),
            hover_trigger: self.hover_trigger.get(),
            hover_delay_ms: self.hover_delay_ms.get(),
            click_outside: self.click_outside.get(),
            wheel_scroll: self.wheel_scroll.get(),
        }
    }
}

#[derive(Clone)]
struct AboutSignals {
    crash_reports: Signal<bool>,
    usage_stats: Signal<bool>,
    update_indicator: Signal<bool>,
}

impl AboutSignals {
    fn to_config(&self) -> AboutSettings {
        AboutSettings {
            crash_reports: self.crash_reports.get(),
            usage_stats: self.usage_stats.get(),
            update_indicator: self.update_indicator.get(),
        }
    }
}

#[derive(Clone)]
struct Draft {
    general: GeneralSignals,
    appearance: AppearanceSignals,
    modules: ModuleSignals,
    lock_show_media: Signal<bool>,
    lock_show_power_actions: Signal<bool>,
    lock_show_clock: Signal<bool>,
    keybinds: KeybindSignals,
    about: AboutSignals,
    #[allow(dead_code)]
    current_theme: Memo<Theme>,
    /// Per-dropdown open state, keyed by setting key. Created once and reused
    /// across re-renders so a dropdown's open state is a global component that
    /// survives re-renders (search/filter/theme changes) rather than being reset.
    open_dropdowns: HashMap<String, Signal<bool>>,
    path: PathBuf,
}

impl Draft {
    fn new(
        cx: &crabshell_ui::Cx,
        config: Config,
        appearance: AppearanceSignals,
        current_theme: Memo<Theme>,
    ) -> Self {
        let general = GeneralSignals {
            auto_collapse: cx.signal(config.general.auto_collapse),
            do_not_disturb: cx.signal(config.general.do_not_disturb),
            pin_on_open: cx.signal(config.general.pin_on_open),
            blurry_bg: cx.signal(config.general.blurry_bg),
            compact_chips: cx.signal(config.general.compact_chips),
            show_seconds: cx.signal(config.general.show_seconds),
            auto_collapse_delay_ms: cx.signal(config.general.auto_collapse_delay_ms),
            clock_24h: cx.signal(config.general.clock_24h),
            default_peek_tab: cx.signal(config.general.default_peek_tab.clone()),
            smart_auto_close: cx.signal(config.general.smart_auto_close),
            auto_close_delay_ms: cx.signal(config.general.auto_close_delay_ms),
            keep_open_while_typing: cx.signal(config.general.keep_open_while_typing),
            keep_open_during_drag: cx.signal(config.general.keep_open_during_drag),
            close_on_app_launch: cx.signal(config.general.close_on_app_launch),
            window_layer: cx.signal(config.general.window_layer),
            hide_on_fullscreen: cx.signal(config.general.hide_on_fullscreen),
            exclusive_zone: cx.signal(config.general.exclusive_zone),
            top_margin_px: cx.signal(config.general.top_margin_px),
            shell_style: cx.signal(config.general.shell_style),
            osd_enabled: cx.signal(config.general.osd_enabled),
            control_center_enabled: cx.signal(config.general.control_center_enabled),
            launcher_enabled: cx.signal(config.general.launcher_enabled),
            wallpaper_strip_enabled: cx.signal(config.general.wallpaper_strip_enabled),
            bar_enabled: cx.signal(config.general.bar_enabled),
            bar_taskbar_switcher: cx.signal(config.general.bar_taskbar_switcher),
            bar_compact_labels: cx.signal(config.general.bar_compact_labels),
            concave_radius: cx.signal(config.general.concave_radius),
            card_attach_mode: cx.signal(config.general.card_attach_mode),
            expand_notch_on_click: cx.signal(config.general.expand_notch_on_click),
            bar_widgets_enabled: cx.signal(config.general.bar_widgets_enabled),
            notch_outputs: cx.signal(config.general.notch_outputs.clone()),
        };
        let modules = ModuleSignals {
            hub: cx.signal(config.modules.hub),
            peek: cx.signal(config.modules.peek),
            notifications: cx.signal(config.modules.notifications),
            shelf: cx.signal(config.modules.shelf),
            visible_hub_tabs: cx.signal(config.modules.visible_hub_tabs.clone()),
        };
        let lock_show_media = appearance.lock_show_media;
        let lock_show_power_actions = appearance.lock_show_power_actions;
        let lock_show_clock = appearance.lock_show_clock;
        let keybinds = KeybindSignals {
            click_outside_collapse: cx.signal(config.keybinds.click_outside_collapse),
            hover_peek: cx.signal(config.keybinds.hover_peek),
            wheel_scrolls: cx.signal(config.keybinds.wheel_scrolls),
            swipe_down: cx.signal(config.keybinds.swipe_down),
            hover_trigger: cx.signal(config.keybinds.hover_trigger.clone()),
            hover_delay_ms: cx.signal(config.keybinds.hover_delay_ms),
            click_outside: cx.signal(config.keybinds.click_outside.clone()),
            wheel_scroll: cx.signal(config.keybinds.wheel_scroll.clone()),
        };
        let about = AboutSignals {
            crash_reports: cx.signal(config.about.crash_reports),
            usage_stats: cx.signal(config.about.usage_stats),
            update_indicator: cx.signal(config.about.update_indicator),
        };
        Draft {
            general,
            appearance,
            modules,
            lock_show_media,
            lock_show_power_actions,
            lock_show_clock,
            keybinds,
            about,
            current_theme,
            open_dropdowns: HashMap::new(),
            path: config_path(),
        }
    }

    /// Get-or-create the open-state signal for a dropdown keyed by `key`.
    /// Created once in `Draft::new`'s lifetime and reused across re-renders, so
    /// the dropdown is a global component whose open state persists when the
    /// settings list re-renders (search/filter/theme changes).
    fn open_signal(&mut self, cx: &Cx, key: &str) -> Signal<bool> {
        if let Some(open) = self.open_dropdowns.get(key) {
            return *open;
        }
        let open = cx.signal(false);
        self.open_dropdowns.insert(key.to_owned(), open);
        open
    }

    fn snapshot(&self) -> Config {
        let mut modules = self.modules.to_config();
        modules.lock = LockPrefs {
            show_media: self.lock_show_media.get(),
            show_power_actions: self.lock_show_power_actions.get(),
            show_clock: self.lock_show_clock.get(),
        };
        Config {
            version: CONFIG_VERSION,
            general: self.general.to_config(),
            appearance: AppearanceSettings {
                theme: self.appearance.theme.get(),
                wallpaper_path: self.appearance.wallpaper_path.get(),
                wallpaper_mode: self.appearance.wallpaper_mode.get(),
                tone: self.appearance.tone.get(),
                polarity: self.appearance.polarity.get(),
                accent: self.appearance.accent.get(),
                custom_accent: self.appearance.custom_accent.get(),
                blur: self.appearance.blur.get(),
                notch_opacity: self.appearance.opacity.get(),
                background_opacity: self.appearance.background_opacity.get(),
                night_light: self.appearance.blue_light.get(),
                night_light_temp: self.appearance.blue_light_temp.get(),
                high_contrast: self.appearance.high_contrast.get(),
                reduce_motion: self.appearance.reduce_motion.get(),
            },
            modules,
            keybinds: self.keybinds.to_config(),
            about: self.about.to_config(),
        }
    }

    fn signal(&self, key: &str) -> Signal<bool> {
        match key {
            "auto_collapse" => self.general.auto_collapse,
            "do_not_disturb" => self.general.do_not_disturb,
            "pin_on_open" => self.general.pin_on_open,
            "blurry_bg" => self.general.blurry_bg,
            "compact_chips" => self.general.compact_chips,
            "show_seconds" => self.general.show_seconds,
            "high_contrast" => self.appearance.high_contrast,
            "reduce_motion" => self.appearance.reduce_motion,
            "use_wallpaper" => self.appearance.use_wallpaper,
            "modules_hub" => self.modules.hub,
            "modules_peek" => self.modules.peek,
            "modules_notifications" => self.modules.notifications,
            "modules_shelf" => self.modules.shelf,
            "bar_enabled" => self.general.bar_enabled,
            "bar_taskbar_switcher" => self.general.bar_taskbar_switcher,
            "bar_compact_labels" => self.general.bar_compact_labels,
            "expand_notch_on_click" => self.general.expand_notch_on_click,
            "bar_widgets_enabled" => self.general.bar_widgets_enabled,
            "lock_show_media" => self.lock_show_media,
            "lock_show_power_actions" => self.lock_show_power_actions,
            "lock_show_clock" => self.lock_show_clock,
            "keybind_click_outside" => self.keybinds.click_outside_collapse,
            "keybind_hover_peek" => self.keybinds.hover_peek,
            "keybind_wheel" => self.keybinds.wheel_scrolls,
            "keybind_swipe_down" => self.keybinds.swipe_down,
            "about_crash_reports" => self.about.crash_reports,
            "about_usage_stats" => self.about.usage_stats,
            "about_update_indicator" => self.about.update_indicator,
            "clock_24h" => self.general.clock_24h,
            "smart_auto_close" => self.general.smart_auto_close,
            "keep_open_while_typing" => self.general.keep_open_while_typing,
            "keep_open_during_drag" => self.general.keep_open_during_drag,
            "close_on_app_launch" => self.general.close_on_app_launch,
            "hide_on_fullscreen" => self.general.hide_on_fullscreen,
            "exclusive_zone" => self.general.exclusive_zone,
            "blue_light" => self.appearance.blue_light,
            "hover_peek" => self.keybinds.hover_peek,
            "wheel_scrolls" => self.keybinds.wheel_scrolls,
            "click_outside_collapse" => self.keybinds.click_outside_collapse,
            _ => self.general.auto_collapse,
        }
    }

    fn sync_from_config(&self, cfg: &Config) {
        self.general.auto_collapse.set(cfg.general.auto_collapse);
        self.general.do_not_disturb.set(cfg.general.do_not_disturb);
        self.general.pin_on_open.set(cfg.general.pin_on_open);
        self.general.blurry_bg.set(cfg.general.blurry_bg);
        self.general.compact_chips.set(cfg.general.compact_chips);
        self.general.show_seconds.set(cfg.general.show_seconds);
        self.general
            .auto_collapse_delay_ms
            .set(cfg.general.auto_collapse_delay_ms);
        self.general.clock_24h.set(cfg.general.clock_24h);
        self.general
            .default_peek_tab
            .set(cfg.general.default_peek_tab.clone());
        self.general
            .smart_auto_close
            .set(cfg.general.smart_auto_close);
        self.general
            .auto_close_delay_ms
            .set(cfg.general.auto_close_delay_ms);
        self.general
            .keep_open_while_typing
            .set(cfg.general.keep_open_while_typing);
        self.general
            .keep_open_during_drag
            .set(cfg.general.keep_open_during_drag);
        self.general
            .close_on_app_launch
            .set(cfg.general.close_on_app_launch);
        self.general.window_layer.set(cfg.general.window_layer);
        self.general
            .hide_on_fullscreen
            .set(cfg.general.hide_on_fullscreen);
        self.general.exclusive_zone.set(cfg.general.exclusive_zone);
        self.general.top_margin_px.set(cfg.general.top_margin_px);
        self.general
            .notch_outputs
            .set(cfg.general.notch_outputs.clone());
        self.general.bar_enabled.set(cfg.general.bar_enabled);
        self.general
            .bar_taskbar_switcher
            .set(cfg.general.bar_taskbar_switcher);
        self.general
            .bar_compact_labels
            .set(cfg.general.bar_compact_labels);
        self.general.concave_radius.set(cfg.general.concave_radius);
        self.general
            .card_attach_mode
            .set(cfg.general.card_attach_mode.clone());
        self.general
            .expand_notch_on_click
            .set(cfg.general.expand_notch_on_click);
        self.general
            .bar_widgets_enabled
            .set(cfg.general.bar_widgets_enabled);
        self.appearance
            .high_contrast
            .set(cfg.appearance.high_contrast);
        self.appearance
            .reduce_motion
            .set(cfg.appearance.reduce_motion);
        self.appearance.theme.set(cfg.appearance.theme.clone());
        self.appearance
            .wallpaper_path
            .set(cfg.appearance.wallpaper_path.clone());
        self.appearance
            .wallpaper_mode
            .set(cfg.appearance.wallpaper_mode);
        self.appearance.tone.set(cfg.appearance.tone);
        self.appearance.polarity.set(cfg.appearance.polarity);
        self.appearance.accent.set(cfg.appearance.accent.clone());
        self.appearance
            .custom_accent
            .set(cfg.appearance.custom_accent);
        self.appearance.opacity.set(cfg.appearance.notch_opacity);
        self.appearance
            .background_opacity
            .set(cfg.appearance.background_opacity);
        // Night Light and the blur radius are live appearance state: pushing
        // them back into the signals is what makes a saved toggle re-apply on
        // the next shell start (and on reset).
        self.appearance.blur.set(cfg.appearance.blur);
        self.appearance.blue_light.set(cfg.appearance.night_light);
        self.appearance
            .blue_light_temp
            .set(cfg.appearance.night_light_temp);
        self.appearance
            .use_wallpaper
            .set(cfg.appearance.wallpaper_mode == WallpaperMode::Extract);
        self.modules.hub.set(cfg.modules.hub);
        self.modules.peek.set(cfg.modules.peek);
        self.modules.notifications.set(cfg.modules.notifications);
        self.modules.shelf.set(cfg.modules.shelf);
        self.modules
            .visible_hub_tabs
            .set(cfg.modules.visible_hub_tabs.clone());
        self.lock_show_media.set(cfg.modules.lock.show_media);
        self.lock_show_power_actions
            .set(cfg.modules.lock.show_power_actions);
        self.lock_show_clock.set(cfg.modules.lock.show_clock);
        self.keybinds
            .click_outside_collapse
            .set(cfg.keybinds.click_outside_collapse);
        self.keybinds.hover_peek.set(cfg.keybinds.hover_peek);
        self.keybinds.wheel_scrolls.set(cfg.keybinds.wheel_scrolls);
        self.keybinds.swipe_down.set(cfg.keybinds.swipe_down);
        self.keybinds
            .hover_trigger
            .set(cfg.keybinds.hover_trigger.clone());
        self.keybinds
            .hover_delay_ms
            .set(cfg.keybinds.hover_delay_ms);
        self.keybinds
            .click_outside
            .set(cfg.keybinds.click_outside.clone());
        self.keybinds
            .wheel_scroll
            .set(cfg.keybinds.wheel_scroll.clone());
        self.about.crash_reports.set(cfg.about.crash_reports);
        self.about.usage_stats.set(cfg.about.usage_stats);
        self.about.update_indicator.set(cfg.about.update_indicator);
    }

    fn set(&self, key: &str, value: bool) {
        let mut cfg = self.snapshot();
        if !apply_toggle(&mut cfg, key, value) {
            eprintln!(
                "[settings] toggle '{}' has no config mapping; not saved",
                key
            );
            return;
        }
        self.sync_from_config(&cfg);
        if matches!(
            key,
            "high_contrast" | "reduce_motion" | "use_wallpaper" | "clock_24h"
        ) {
            // current_theme memo derives reactively from signals; no manual set needed.
        }
        if key == "blurry_bg" {
            // Make the visible effect explicit: this is native alpha over the
            // real desktop, not a compositor blur pass, so a user chasing a
            // "blur" that Niri only applies to the wallpaper can see what
            // actually changed.
            eprintln!(
                "[settings] blurry background {value} -> {}",
                if value {
                    format!(
                        "native translucency (theme.blur = {:.1}, fill alpha scaled to 62%)",
                        BLURRY_BG_RADIUS
                    )
                } else {
                    "opaque shell fills (theme.blur = 0.0)".to_owned()
                }
            );
        }
        eprintln!(
            "[settings] toggle {key} = {value}; saved to {}",
            self.path.display()
        );
        let _ = save_config_at(&cfg, &self.path);
    }

    fn update_appearance(&self, change: impl FnOnce(&mut AppearanceSettings)) {
        let mut cfg = self.snapshot();
        change(&mut cfg.appearance);
        self.sync_from_config(&cfg);
        eprintln!(
            "[settings] appearance updated: theme={} accent={} blur={:.1} night_light={} night_light_temp={:.0}K notch_opacity={:.2} bg_opacity={:.2}",
            cfg.appearance.theme,
            cfg.appearance.accent.as_deref().unwrap_or("default"),
            cfg.appearance.blur,
            cfg.appearance.night_light,
            cfg.appearance.night_light_temp,
            cfg.appearance.notch_opacity,
            cfg.appearance.background_opacity,
        );
        let _ = save_config_at(&cfg, &self.path);
    }

    fn set_theme(&self, theme: &str) {
        self.update_appearance(|appearance| {
            appearance.theme = theme.to_owned();
            appearance.wallpaper_mode = WallpaperMode::Preset;
            appearance.accent = None;
            appearance.custom_accent = false;
        });
        self.appearance.use_wallpaper.set(false);
    }

    fn set_accent(&self, accent: Option<String>) {
        self.update_appearance(|appearance| {
            appearance.accent = accent;
            appearance.custom_accent = appearance.accent.is_some();
        });
    }

    fn set_wallpaper_path(&self, path: String) {
        self.update_appearance(|appearance| appearance.wallpaper_path = path.clone());
        crate::globals::persist_wallpaper_path(&path);
        let _ = crate::tabs::wallpaper::apply_wallpaper(&path);
    }

    fn set_tone(&self, tone: Tone) {
        self.update_appearance(|appearance| appearance.tone = tone);
    }

    /// Persists the notch translucency slider. The signal is updated first so
    /// the change is live, then written to disk and logged.
    fn set_notch_opacity(&self, opacity: f32) {
        self.appearance.opacity.set(opacity);
        self.update_appearance(|appearance| {
            appearance.notch_opacity = opacity;
        });
        eprintln!("[settings] notch opacity = {opacity:.2}");
    }

    /// Persists the background translucency slider (see [`Draft::set_notch_opacity`]).
    fn set_background_opacity(&self, opacity: f32) {
        self.appearance.background_opacity.set(opacity);
        self.update_appearance(|appearance| {
            appearance.background_opacity = opacity;
        });
        eprintln!("[settings] background opacity = {opacity:.2}");
    }

    /// Persists the Night Light temperature slider (see [`Draft::set_notch_opacity`]).
    fn set_night_light_temp(&self, kelvin: f32) {
        self.appearance.blue_light_temp.set(kelvin);
        self.update_appearance(|appearance| {
            appearance.night_light_temp = kelvin;
        });
        eprintln!("[settings] night light temperature = {kelvin:.0}K");
    }

    fn set_polarity(&self, polarity: Polarity) {
        self.update_appearance(|appearance| appearance.polarity = polarity);
    }

    /// Writes `cfg` to disk and leaves a verifiable trace, so every control in
    /// this tab can be confirmed from the shell's stderr log.
    fn persist(&self, cfg: &Config, description: &str) {
        eprintln!("[settings] {description}; saved to {}", self.path.display());
        let _ = save_config_at(cfg, &self.path);
    }

    fn set_default_peek_tab(&self, tab: String) {
        let mut cfg = self.snapshot();
        cfg.general.default_peek_tab = tab.clone();
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("default peek tab = {tab}"));
    }

    fn set_auto_collapse_delay(&self, delay_ms: u32) {
        let mut cfg = self.snapshot();
        cfg.general.auto_collapse_delay_ms = delay_ms;
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("auto-collapse delay = {delay_ms}ms"));
    }

    fn set_window_layer(&self, layer: WindowLayer) {
        let mut cfg = self.snapshot();
        cfg.general.window_layer = layer;
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("window layer = {layer:?}"));
    }

    /// Persist a new shell layout and restart the shell so the selected mode
    /// is spawned fresh: the layout dispatch in `main.rs` reads
    /// `shell_style` at startup, so a restart is what actually swaps the
    /// running shell surface (bar vs notch pill).
    fn set_shell_style(&self, style: ShellStyle) {
        let mut cfg = self.snapshot();
        cfg.general.shell_style = style;
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("shell style = {style:?}"));
        restart_shell();
    }

    fn set_top_margin_px(&self, margin: i32) {
        let mut cfg = self.snapshot();
        cfg.general.top_margin_px = margin;
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("top margin = {margin}px"));
    }

    fn set_auto_close_delay_ms(&self, delay_ms: u64) {
        let mut cfg = self.snapshot();
        cfg.general.auto_close_delay_ms = delay_ms;
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("auto-close delay = {delay_ms}ms"));
    }

    fn set_visible_hub_tabs(&self, tabs: Vec<String>) {
        let mut cfg = self.snapshot();
        cfg.modules.visible_hub_tabs = tabs.clone();
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("visible hub tabs = {}", tabs.join(", ")));
    }

    fn toggle_visible_hub_tab(&self, tab: &str) {
        let mut tabs = self.modules.visible_hub_tabs.get();
        if let Some(pos) = tabs.iter().position(|current| current == tab) {
            tabs.remove(pos);
        } else {
            tabs.push(tab.to_owned());
        }
        self.set_visible_hub_tabs(tabs);
    }

    fn set_notch_output(&self, name: String, show: bool) {
        let mut cfg = self.snapshot();
        cfg.general.notch_outputs.insert(name.clone(), show);
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("notch output {name} = {show}"));
    }

    fn toggle_notch_output(&self, name: &str) {
        let outputs = self.general.notch_outputs.get();
        let currently_on = outputs.get(name).copied().unwrap_or(true);
        // Always allow turning a notch ON. Only block turning it OFF if it is the
        // last enabled notch — at least one notch must stay active.
        if !currently_on {
            self.set_notch_output(name.to_owned(), true);
            return;
        }
        let enabled_count = outputs.values().filter(|v| **v).count();
        if enabled_count <= 1 {
            return;
        }
        self.set_notch_output(name.to_owned(), false);
    }

    fn set_hover_trigger(&self, trigger: String) {
        let mut cfg = self.snapshot();
        cfg.keybinds.hover_trigger = trigger.clone();
        cfg.keybinds.hover_peek = trigger != "off" && cfg.keybinds.hover_delay_ms > 0;
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("hover trigger = {trigger}"));
    }

    fn set_hover_delay(&self, delay_ms: u32) {
        let mut cfg = self.snapshot();
        cfg.keybinds.hover_delay_ms = delay_ms;
        cfg.keybinds.hover_peek = cfg.keybinds.hover_trigger != "off" && delay_ms > 0;
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("hover delay = {delay_ms}ms"));
    }

    fn set_click_outside(&self, mode: String) {
        let mut cfg = self.snapshot();
        cfg.keybinds.click_outside = mode.clone();
        cfg.keybinds.click_outside_collapse = mode != "disabled";
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("click outside = {mode}"));
    }

    fn set_wheel_scroll(&self, mode: String) {
        let mut cfg = self.snapshot();
        cfg.keybinds.wheel_scroll = mode.clone();
        cfg.keybinds.wheel_scrolls = mode != "disabled";
        self.sync_from_config(&cfg);
        self.persist(&cfg, &format!("wheel scroll = {mode}"));
    }

    fn save(&self) {
        let cfg = self.snapshot();
        if self.path == config_path() {
            let _ = save_config(&cfg);
        } else {
            let _ = save_config_at(&cfg, &self.path);
        }
    }

    fn reset_all(&self) {
        let cfg = Config::default();
        self.sync_from_config(&cfg);
        self.appearance.use_wallpaper.set(false);
        let _ = save_config_at(&cfg, &self.path);
    }
}

// ---------------------------------------------------------------------------
// M3 widgets
// ---------------------------------------------------------------------------

fn category_pill(cat: Category, category: Signal<String>, theme_signal: Memo<Theme>) -> Button {
    Button::new(
        Row::new()
            .gap(4)
            .align(Align::Center)
            .child(Text::new(cat.icon).style(move || {
                let active = category.get() == cat.id;
                let t = theme_signal.get();
                Style::new().font(icon(12.0)).color(if active {
                    t.on_secondary_container()
                } else {
                    t.palette.text_muted
                })
            }))
            .child(Text::new(cat.label).style(move || {
                let active = category.get() == cat.id;
                let t = theme_signal.get();
                Style::new().font(type_body_small()).color(if active {
                    t.on_secondary_container()
                } else {
                    t.palette.text_muted
                })
            })),
    )
    .style(move || {
        let active = category.get() == cat.id;
        let t = theme_signal.get();
        Style::new()
            .width(186.0)
            .height(32.0)
            .padding(8, 8)
            .radius(RADIUS_PILL)
            .background(if active {
                t.secondary_container()
            } else {
                Color::rgba(0, 0, 0, 0)
            })
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(if active {
                t.on_secondary_container()
            } else {
                t.palette.text_muted
            })
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| category.set(cat.id.to_owned()))
}

fn toggle_button(draft: &Draft, theme_signal: Memo<Theme>, cx: &Cx, key: &'static str) -> Button {
    let signal = draft.signal(key);
    let draft = draft.clone();
    m3_switch(cx, theme_signal, signal, move |on| draft.set(key, on))
}

const SHELL_OPTIONS: &[(&str, &str)] = &[
    ("Notch", "notch"),
    ("Bar", "bar"),
    ("Compact", "compact"),
    ("Minimal", "minimal"),
    ("Edge", "edge"),
];

/// Relaunch this binary as a fresh shell instance and exit the current one.
/// Used after a shell-layout change so the selected mode is spawned from a
/// clean startup (the layout dispatch only runs at process start).
fn restart_shell() {
    eprintln!("[settings] restarting shell to apply the new layout");
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe)
            .args(std::env::args().skip(1))
            .spawn();
    }
    std::process::exit(0);
}

const TONE_OPTIONS: &[(&str, &str)] = &[("Auto", "auto"), ("Dark", "dark"), ("Light", "light")];

const POLARITY_OPTIONS: &[(&str, &str)] = &[("Normal", "normal"), ("Inverted", "inverted")];

const HOVER_TRIGGER_OPTIONS: &[(&str, &str)] =
    &[("Hover", "hover"), ("Click", "click"), ("Off", "off")];

const CLICK_OUTSIDE_OPTIONS: &[(&str, &str)] = &[
    ("Collapse to peek", "collapse_to_peek"),
    ("Collapse to pill", "collapse_to_pill"),
    ("Disabled", "disabled"),
];

const WHEEL_OPTIONS: &[(&str, &str)] = &[
    ("Disabled", "disabled"),
    ("Scroll hub", "scroll"),
    ("None", "none"),
];

fn option_label(options: &[(&'static str, &'static str)], value: &str) -> String {
    options
        .iter()
        .find(|(_, candidate)| *candidate == value)
        .map(|(label, _)| (*label).to_owned())
        .unwrap_or_else(|| value.to_owned())
}

/// Elevated M3 popup surface matching the global [`m3_dropdown`] menu.
fn popup_style(theme_signal: Memo<Theme>) -> Style {
    let t = theme_signal.get();
    Style::new()
        .background(t.surface_container_highest())
        .border(1.0, t.palette.border)
        .radius(16.0)
        .padding(6, 6)
}

/// Settings select control backed by the global [`m3_dropdown`] component so
/// its trigger, floating M3 menu, hover/selection states and popup lifetime
/// match every other dropdown in the shell.
fn select_button(
    cx: &Cx,
    current: impl Fn() -> String + Copy + 'static,
    options: &'static [(&'static str, &'static str)],
    on_select: impl Fn(&str) + 'static + Clone,
    theme_signal: Memo<Theme>,
    is_open: Signal<bool>,
) -> Column {
    m3_dropdown(
        cx,
        theme_signal,
        is_open,
        move || option_label(options, &current()),
        move || {
            options
                .iter()
                .map(|(label, value)| ((*value).to_owned(), (*label).to_owned()))
                .collect()
        },
        240.0,
        32.0,
        || type_body_small(),
        move |id| on_select(&id),
    )
}

fn swatch(hex: &'static str, size: f32, theme_signal: Memo<Theme>) -> Column {
    Column::new().style(move || {
        let palette = theme_signal.get().palette;
        Style::new()
            .width(size)
            .height(size)
            .radius(3.0)
            .background(Color::parse(hex).unwrap_or(palette.accent))
            .border(1.0, palette.border)
    })
}

/// Builds the Color Palette menu body. Selecting a theme closes the popover
/// through `is_open`, which the shared lifecycle below turns into an animated
/// dismissal; the menu never calls `close_popup` itself.
fn theme_menu(draft: &Draft, is_open: Signal<bool>, theme_signal: Memo<Theme>) -> Column {
    let current = draft.appearance.theme.get();
    let mut list = Column::new()
        .gap(2)
        .child(Text::new("Built-in themes").style(move || {
            let palette = theme_signal.get().palette;
            Style::new()
                .color(palette.text_muted)
                .font(type_body_small())
        }));
    let specs: Vec<_> = palettes().into_iter().collect();
    for (idx, spec) in specs.iter().enumerate() {
        let selected = current == spec.id;
        let id = spec.id;
        let name = spec.name;
        let draft = draft.clone();
        let is_open = is_open.clone();
        list = list.child(
            Button::new(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .child(swatch(spec.colors[0], 12.0, theme_signal))
                    .child(swatch(spec.colors[6], 12.0, theme_signal))
                    .child(swatch(spec.colors[4], 12.0, theme_signal))
                    .child(Text::new(name).style(move || {
                        let palette = theme_signal.get().palette;
                        Style::new()
                            .color(if selected {
                                palette.accent
                            } else {
                                palette.text
                            })
                            .font(type_body_small())
                    }))
                    .child(
                        Text::new(if selected { "\u{2713}" } else { "" }).style(move || {
                            let palette = theme_signal.get().palette;
                            Style::new().color(palette.accent).font(type_body_small())
                        }),
                    ),
            )
            .style(move || {
                let palette = theme_signal.get().palette;
                Style::new()
                    .width(260.0)
                    .height(30.0)
                    .padding(0, 10)
                    .radius(RADIUS_SM)
                    .background(if selected {
                        palette.surface_alt
                    } else {
                        palette.surface
                    })
                    .border(
                        1.0,
                        if selected {
                            palette.accent
                        } else {
                            palette.border
                        },
                    )
                    .color(if selected {
                        palette.accent
                    } else {
                        palette.text
                    })
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |cx| {
                let _ = cx;
                draft.set_theme(id);
                eprintln!("[settings] color palette set to {id} ({name})");
                is_open.set(false);
            }),
        );
        if idx + 1 < specs.len() {
            list = list.child(Column::new().style(move || {
                let palette = theme_signal.get().palette;
                Style::new()
                    .width(260.0)
                    .height(1.0)
                    .background(palette.border)
            }));
        }
    }
    Column::new().gap(2).child(list)
}

/// Builds the Accent menu body; selecting a swatch closes the popover via
/// `is_open` (see [`theme_menu`]).
fn accent_menu(draft: &Draft, is_open: Signal<bool>, theme_signal: Memo<Theme>) -> Column {
    let current = draft.appearance.accent.get();
    let mut grid = Column::new().gap(6);
    let chunks: Vec<&[&'static str]> = ACCENT_CHOICES.chunks(6).collect();
    for (idx, chunk) in chunks.iter().enumerate() {
        let mut row = Row::new().gap(6).align(Align::Center);
        for hex in *chunk {
            let hex = *hex;
            let selected = current.as_deref() == Some(hex);
            let draft = draft.clone();
            let is_open = is_open.clone();
            row = row.child(
                Button::new(
                    Column::new()
                        .style(move || {
                            let palette = theme_signal.get().palette;
                            Style::new()
                                .width(22.0)
                                .height(22.0)
                                .radius(6.0)
                                .background(Color::parse(hex).unwrap_or(palette.accent))
                                .border(
                                    2.0,
                                    if selected {
                                        palette.accent
                                    } else {
                                        palette.border
                                    },
                                )
                        })
                        .child(Text::new(if selected { "\u{2713}" } else { "" }).style(
                            move || {
                                let palette = theme_signal.get().palette;
                                Style::new().color(palette.text).font(type_body_small())
                            },
                        )),
                )
                .style(
                    Style::new()
                        .width(26.0)
                        .height(26.0)
                        .background(Color::rgba(0, 0, 0, 0))
                        .border(0.0, Color::rgba(0, 0, 0, 0)),
                )
                .cursor(CursorShape::Pointer)
                .on_click(move |_| {
                    draft.set_accent(Some(hex.to_owned()));
                    eprintln!("[settings] accent set to {hex}");
                    is_open.set(false);
                }),
            );
        }
        grid = grid.child(row);
        if idx + 1 < chunks.len() {
            grid = grid.child(Column::new().style(move || {
                let palette = theme_signal.get().palette;
                Style::new()
                    .width(160.0)
                    .height(1.0)
                    .background(palette.border)
            }));
        }
    }
    let default_selected = current.is_none();
    let draft = draft.clone();
    let is_open = is_open.clone();
    grid = grid.child(
        Row::new()
            .gap(6)
            .align(Align::Center)
            .child(
                Button::new(
                    Column::new()
                        .style(move || {
                            let palette = theme_signal.get().palette;
                            Style::new()
                                .width(22.0)
                                .height(22.0)
                                .radius(6.0)
                                .background(palette.surface_alt)
                                .border(
                                    2.0,
                                    if default_selected {
                                        palette.accent
                                    } else {
                                        palette.border
                                    },
                                )
                        })
                        .child(
                            Text::new(if default_selected { "\u{2713}" } else { "" }).style(
                                move || {
                                    let palette = theme_signal.get().palette;
                                    Style::new()
                                        .color(palette.text_muted)
                                        .font(type_body_small())
                                },
                            ),
                        ),
                )
                .style(
                    Style::new()
                        .width(26.0)
                        .height(26.0)
                        .background(Color::rgba(0, 0, 0, 0))
                        .border(0.0, Color::rgba(0, 0, 0, 0)),
                )
                .cursor(CursorShape::Pointer)
                .on_click(move |_| {
                    draft.set_accent(None);
                    eprintln!("[settings] accent reset to default");
                    is_open.set(false);
                }),
            )
            .child(Text::new("Default").style(move || {
                let palette = theme_signal.get().palette;
                Style::new()
                    .color(palette.text_muted)
                    .font(type_body_small())
            })),
    );
    Column::new().gap(6).child(grid)
}

/// Shared popover lifecycle for the Color Palette and Accent pickers.
///
/// Mirrors [`crate::ui::m3_dropdown`]: the trigger toggles `is_open`, an
/// effect dismisses the popup once the exit animation settles, and `on_close`
/// resets the open state and clears `notch::set_popups`. That last step is the
/// fix for the old trap — clicking outside used to leave the hub thinking a
/// popup was still open, so focus never returned to the shell.
fn attach_popover(
    button: Button,
    cx: &Cx,
    draft: &Draft,
    key: &'static str,
    theme_signal: Memo<Theme>,
    width: f32,
    max_height: f32,
    build: Rc<dyn Fn(&Draft, Signal<bool>, Memo<Theme>) -> Column + 'static>,
) -> Button {
    let mut draft = draft.clone();
    let is_open = draft.open_signal(cx, key);
    // Keeps a closing popup alive until its exit animation finishes and stops
    // a second popup opening while that exit is still playing.
    let popup_alive = cx.signal(false);
    let draft = draft.clone();
    button.on_click(move |cx| {
        if is_open.get() {
            eprintln!("[settings] {key} popover closed (trigger toggled)");
            is_open.set(false);
        } else if popup_alive.get_untracked() {
            // Still animating out: reverse in place instead of opening a second popup.
            is_open.set(true);
        } else {
            is_open.set(true);
            popup_alive.set(true);
            crate::notch::set_popups(true);
            eprintln!("[settings] {key} popover opened");
            let draft = draft.clone();
            let build = Rc::clone(&build);
            cx.open_popup(move |popup_cx| {
                let open_p = popup_cx.animate_from(
                    0.0_f32,
                    move || {
                        if is_open.get() { 1.0 } else { 0.0 }
                    },
                    crate::ui::dropdown_transition(theme_signal.get().reduced_motion),
                );
                let close_cx = popup_cx.clone();
                popup_cx.effect(move || {
                    if !is_open.get() && open_p.get() <= 0.002 {
                        close_cx.close_popup();
                    }
                });
                let menu = build(&draft, is_open.clone(), theme_signal);
                PopupWindow::new()
                    .style(move || popup_style(theme_signal))
                    .compositor_opacity(move || open_p.get().clamp(0.0, 1.0))
                    .adjustment(Adjust::FLIP | Adjust::SLIDE)
                    .on_close(move || {
                        is_open.set(false);
                        popup_alive.set(false);
                        crate::notch::set_popups(false);
                        eprintln!("[settings] {key} popover dismissed");
                    })
                    .child(
                        ScrollView::new(menu)
                            .style(Style::new().width(width).max_height(max_height).clip(false)),
                    )
            });
        }
    })
}

fn theme_control(draft: &Draft, theme_signal: Memo<Theme>) -> Button {
    let draft = draft.clone();
    let opacity_draft = draft.clone();
    let cursor_draft = draft.clone();
    let draft_enabled = draft.clone();
    Button::new(
        Row::new()
            .gap(6)
            .align(Align::Center)
            .child(Column::new().style(move || {
                let id = draft.appearance.theme.get();
                let palette = palette_by_id(&id)
                    .unwrap_or_else(|| palette_by_id(DEFAULT_THEME).unwrap_or_else(safe_palette));
                Style::new()
                    .width(12.0)
                    .height(12.0)
                    .radius(3.0)
                    .background(palette.accent)
                    .border(1.0, theme_signal.get().palette.border)
            }))
            .child(
                Text::new(move || {
                    palette_by_id(&draft.appearance.theme.get())
                        .map(|palette| palette.name)
                        .unwrap_or_else(|| DEFAULT_THEME.to_owned())
                })
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new().color(palette.text).font(type_body_small())
                }),
            ),
    )
    .style(move || {
        let palette = theme_signal.get().palette;
        Style::new()
            .width(240.0)
            .height(32.0)
            .padding(0, 10)
            .radius(RADIUS_SM)
            .background(palette.surface_alt)
            .border(1.0, palette.border)
            .color(palette.text)
            .opacity(if opacity_draft.appearance.use_wallpaper.get() {
                0.50
            } else {
                1.0
            })
    })
    .cursor(move || {
        if cursor_draft.appearance.use_wallpaper.get() {
            CursorShape::Default
        } else {
            CursorShape::Pointer
        }
    })
    .enabled(move || !draft_enabled.appearance.use_wallpaper.get())
}

/// Wires [`theme_control`]'s trigger to the shared popover lifecycle.
fn theme_control_with_popover(cx: &Cx, draft: &Draft, theme_signal: Memo<Theme>) -> Button {
    let button = theme_control(draft, theme_signal);
    attach_popover(
        button,
        cx,
        draft,
        "appearance.theme",
        theme_signal,
        276.0,
        320.0,
        Rc::new(theme_menu),
    )
}

fn accent_control(draft: &Draft, theme_signal: Memo<Theme>) -> Button {
    let draft = draft.clone();
    let opacity_draft = draft.clone();
    let cursor_draft = draft.clone();
    let draft_enabled = draft.clone();
    Button::new(
        Row::new()
            .gap(6)
            .align(Align::Center)
            .child(Column::new().style(move || {
                let accent = draft.appearance.accent.get();
                let color = match accent.as_deref() {
                    Some(hex) => {
                        Color::parse(hex).unwrap_or_else(|| theme_signal.get().palette.accent)
                    }
                    None => theme_signal.get().palette.accent,
                };
                Style::new()
                    .width(12.0)
                    .height(12.0)
                    .radius(3.0)
                    .background(color)
                    .border(1.0, theme_signal.get().palette.border)
            }))
            .child(
                Text::new(move || {
                    draft
                        .appearance
                        .accent
                        .get()
                        .map(|hex| format!("Accent {hex}"))
                        .unwrap_or_else(|| "Accent".to_owned())
                })
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new().color(palette.text).font(type_body_small())
                }),
            ),
    )
    .style(move || {
        let palette = theme_signal.get().palette;
        Style::new()
            .width(240.0)
            .height(32.0)
            .padding(0, 10)
            .radius(RADIUS_SM)
            .background(palette.surface_alt)
            .border(1.0, palette.border)
            .color(palette.text)
            .opacity(if opacity_draft.appearance.use_wallpaper.get() {
                0.50
            } else {
                1.0
            })
    })
    .cursor(move || {
        if cursor_draft.appearance.use_wallpaper.get() {
            CursorShape::Default
        } else {
            CursorShape::Pointer
        }
    })
    .enabled(move || !draft_enabled.appearance.use_wallpaper.get())
}

/// Wires [`accent_control`]'s trigger to the shared popover lifecycle.
fn accent_control_with_popover(cx: &Cx, draft: &Draft, theme_signal: Memo<Theme>) -> Button {
    let button = accent_control(draft, theme_signal);
    attach_popover(
        button,
        cx,
        draft,
        "appearance.accent",
        theme_signal,
        188.0,
        260.0,
        Rc::new(accent_menu),
    )
}

fn stepper_control(
    value: impl Fn() -> u32 + Copy + 'static,
    step: u32,
    min: u32,
    max: u32,
    set: impl Fn(u32) + 'static + Clone,
    theme_signal: Memo<Theme>,
) -> Row {
    let minus = {
        let set = set.clone();
        move |_: &crabshell_ui::Cx| {
            let next = value() as i64 - step as i64;
            set(next.clamp(min as i64, max as i64) as u32);
        }
    };
    let plus = {
        let set = set.clone();
        move |_: &crabshell_ui::Cx| {
            let next = value() as i64 + step as i64;
            set(next.clamp(min as i64, max as i64) as u32);
        }
    };
    Row::new()
        .gap(6)
        .align(Align::Center)
        .child(
            Button::new(Text::new("-"))
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(44.0)
                        .height(32.0)
                        .radius(RADIUS_SM)
                        .background(palette.surface_alt)
                        .border(1.0, palette.border)
                        .color(palette.text)
                })
                .cursor(CursorShape::Pointer)
                .on_click(minus),
        )
        .child(Text::new(move || format!("{} ms", value())).style(move || {
            let palette = theme_signal.get().palette;
            Style::new()
                .width(110.0)
                .color(palette.text)
                .font(type_body_small())
        }))
        .child(
            Button::new(Text::new("+"))
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(44.0)
                        .height(32.0)
                        .radius(RADIUS_SM)
                        .background(palette.surface_alt)
                        .border(1.0, palette.border)
                        .color(palette.text)
                })
                .cursor(CursorShape::Pointer)
                .on_click(plus),
        )
}

fn row_shell(
    title: &str,
    desc: &str,
    control: Box<dyn Widget>,
    row_w: f32,
    height: f32,
    theme_signal: Memo<Theme>,
) -> Row {
    Row::new()
        .gap(10)
        .align(Align::Center)
        .justify(Justify::SpaceBetween)
        .style(move || {
            let palette = theme_signal.get().palette;
            Style::new()
                .width(row_w)
                .height(height)
                .padding(10, 12)
                .radius(RADIUS_MD)
                .background(palette.surface_alt)
        })
        .child(
            Column::new()
                .gap(2)
                .style(Style::new().grow(1.0).min_width(0.0))
                .child(m3_row_title(theme_signal, title).max_lines(2))
                .child(
                    m3_subtitle(theme_signal, desc)
                        .max_lines(2)
                        .elide(Elide::End),
                ),
        )
        .child(control)
}

fn visible_tabs_control(draft: &Draft, theme_signal: Memo<Theme>) -> Column {
    let mut columns = Column::new().gap(6);
    for chunk in HUB_TABS.chunks(4) {
        let mut row = Row::new().gap(6).align(Align::Center);
        for tab in chunk {
            let tab = *tab;
            let draft = draft.clone();
            row = row.child(
                Button::new(Text::new(tab).style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .color(palette.text_muted)
                        .font(type_body_small())
                }))
                .style(move || {
                    let on = draft
                        .modules
                        .visible_hub_tabs
                        .get()
                        .iter()
                        .any(|current| current == tab);
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .height(28.0)
                        .padding(0, 10)
                        .radius(RADIUS_SM)
                        .background(if on {
                            palette.surface_alt
                        } else {
                            palette.surface
                        })
                        .border(1.0, if on { palette.accent } else { palette.border })
                        .color(if on {
                            palette.accent
                        } else {
                            palette.text_muted
                        })
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_| draft.toggle_visible_hub_tab(tab)),
            );
        }
        columns = columns.child(row);
    }
    columns
}

fn notch_outputs_control(draft: Draft, cx: &Cx, theme_signal: Memo<Theme>, row_w: f32) -> Column {
    let outputs = cx.outputs();
    let items = Column::new()
        .gap(4)
        .style(Style::new().width(row_w))
        .children_keyed(
            move || outputs.get(),
            |o| o.name.clone(),
            move |_cx, o| {
                let draft = draft.clone();
                let info = o.get();
                let name = info.name.clone();
                let label = name.clone();
                let lookup_text = name.clone();
                let lookup_style = name.clone();
                let lookup_text_style = lookup_text.clone();
                let lookup_text_cursor = lookup_text.clone();
                let lookup_text_enabled = lookup_text.clone();
                let click_name = name.clone();
                let desc = {
                    let mut d = info.description.clone();
                    if d.trim().is_empty() {
                        d = format!("{} {}", info.make, info.model);
                    }
                    let d = d.trim().to_owned();
                    if d.is_empty() {
                        format!("{}×{}", info.width, info.height)
                    } else {
                        d
                    }
                };
                let toggle = Button::new(
                    Text::new(move || {
                        let on = draft
                            .general
                            .notch_outputs
                            .get()
                            .get(&lookup_text)
                            .copied()
                            .unwrap_or(true);
                        if on { "On" } else { "Off" }.to_owned()
                    })
                    .style(move || {
                        let on = draft
                            .general
                            .notch_outputs
                            .get()
                            .get(&lookup_style)
                            .copied()
                            .unwrap_or(true);
                        let map = draft.general.notch_outputs.get();
                        let currently_on = map.get(&lookup_text_style).copied().unwrap_or(true);
                        let last = if !currently_on {
                            false
                        } else {
                            map.values().filter(|v| **v).count() <= 1
                        };
                        let palette = theme_signal.get().palette;
                        Style::new()
                            .width(64.0)
                            .height(28.0)
                            .padding(0, 10)
                            .radius(RADIUS_MD)
                            .background(if on { palette.accent } else { palette.surface })
                            .border(1.0, if on { palette.accent } else { palette.border })
                            .color(if on {
                                palette.accent_text
                            } else {
                                palette.text_muted
                            })
                            .font(type_body_small())
                            .opacity(if last { 0.45 } else { 1.0 })
                    }),
                )
                .cursor(move || {
                    let map = draft.general.notch_outputs.get();
                    let currently_on = map.get(&lookup_text_cursor).copied().unwrap_or(true);
                    let last = if !currently_on {
                        false
                    } else {
                        map.values().filter(|v| **v).count() <= 1
                    };
                    if last {
                        CursorShape::Default
                    } else {
                        CursorShape::Pointer
                    }
                })
                .enabled(move || {
                    let map = draft.general.notch_outputs.get();
                    let currently_on = map.get(&lookup_text_enabled).copied().unwrap_or(true);
                    if !currently_on {
                        true
                    } else {
                        map.values().filter(|v| **v).count() > 1
                    }
                })
                .on_click(move |_| draft.toggle_notch_output(&click_name));
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .justify(Justify::SpaceBetween)
                    .style(
                        Style::new()
                            .width(row_w)
                            .height(48.0)
                            .padding(0, 12)
                            .radius(RADIUS_MD)
                            .background(theme_signal.get().palette.surface_alt)
                            .border(1.0, theme_signal.get().palette.border),
                    )
                    .child(
                        Column::new()
                            .gap(1)
                            .style(Style::new().grow(1.0).min_width(0.0))
                            .child(Text::new(label).elide(Elide::End).style(move || {
                                let palette = theme_signal.get().palette;
                                Style::new().color(palette.text).font(type_body_small())
                            }))
                            .child(Text::new(desc.clone()).elide(Elide::End).style(move || {
                                let palette = theme_signal.get().palette;
                                Style::new()
                                    .color(palette.text_muted)
                                    .font(type_body_small())
                            })),
                    )
                    .child(toggle)
            },
        );
    Column::new()
        .gap(6)
        .style(Style::new().width(row_w))
        .child(items)
        .child_when(
            move || outputs.get().is_empty(),
            move |_| {
                Text::new("No outputs detected.").style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .color(palette.text_muted)
                        .font(type_body_small())
                })
            },
        )
}

fn wallpaper_path_control(draft: &Draft, theme_signal: Memo<Theme>) -> Row {
    let path = draft.appearance.wallpaper_path;
    let apply = draft.clone();
    Row::new()
        .gap(6)
        .align(Align::Center)
        .child(
            TextInput::new(path)
                .placeholder("/path/to/wallpaper.png")
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(250.0)
                        .height(32.0)
                        .padding(0, 10)
                        .background(palette.surface_alt)
                        .border(1.0, palette.border)
                        .color(palette.text)
                        .font(type_body_small())
                }),
        )
        .child(
            Button::new(Text::new("Apply"))
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(72.0)
                        .height(32.0)
                        .radius(RADIUS_SM)
                        .background(palette.surface_alt)
                        .border(1.0, palette.accent)
                        .color(palette.accent)
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_| {
                    let path = apply.appearance.wallpaper_path.get();
                    apply.set_wallpaper_path(path);
                }),
        )
}

fn background_opacity_control(cx: &Cx, draft: &Draft, theme_signal: Memo<Theme>) -> Row {
    let draft = draft.clone();
    let persist = draft.clone();
    // Effective floor: high contrast forces the fill to at least 0.95 for text
    // legibility. The slider still shows the user's 0.55-1.00 preference.
    let floor = if draft.appearance.high_contrast.get() {
        0.95
    } else {
        0.55
    };
    Row::new()
        .gap(8)
        .align(Align::Center)
        .child(m3_slider(
            cx,
            theme_signal,
            draft.appearance.background_opacity,
            floor,
            1.0,
            240.0,
            move |value| persist.set_background_opacity(value),
        ))
        .child(
            Text::new(move || format!("{:.0}%", draft.appearance.background_opacity.get() * 100.0))
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(56.0)
                        .color(palette.text_muted)
                        .font(type_body_small())
                }),
        )
}

fn opacity_control(cx: &Cx, draft: &Draft, theme_signal: Memo<Theme>) -> Row {
    let draft = draft.clone();
    let persist = draft.clone();
    Row::new()
        .gap(8)
        .align(Align::Center)
        .child(m3_slider(
            cx,
            theme_signal,
            draft.appearance.opacity,
            0.0,
            1.0,
            240.0,
            move |value| persist.set_notch_opacity(value),
        ))
        .child(
            Text::new(move || format!("{:.0}%", draft.appearance.opacity.get() * 100.0)).style(
                move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(56.0)
                        .color(palette.text_muted)
                        .font(type_body_small())
                },
            ),
        )
}

fn night_light_temp_control(cx: &Cx, draft: &Draft, theme_signal: Memo<Theme>) -> Row {
    let draft = draft.clone();
    let persist = draft.clone();
    Row::new()
        .gap(8)
        .align(Align::Center)
        .child(m3_slider(
            cx,
            theme_signal,
            draft.appearance.blue_light_temp,
            3500.0,
            6500.0,
            240.0,
            move |value| {
                // Quantize to 100K steps so the gamma change is applied at
                // discrete intervals instead of on every drag event.
                let kelvin = (value / 100.0).round() * 100.0;
                persist.set_night_light_temp(kelvin);
            },
        ))
        .child(
            Text::new(move || format!("{:.0}K", draft.appearance.blue_light_temp.get())).style(
                move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(64.0)
                        .color(palette.text_muted)
                        .font(type_body_small())
                },
            ),
        )
}

fn reset_confirm(draft: &Draft, status: Signal<String>, theme_signal: Memo<Theme>) -> PopupWindow {
    let draft = draft.clone();
    PopupWindow::new()
        .style(move || popup_style(theme_signal))
        .child(
            Column::new()
                .gap(10)
                .child(m3_title(theme_signal, "Reset all settings?"))
                .child(
                    m3_subtitle(
                        theme_signal,
                        "All settings return to defaults and the safe contrast palette.",
                    )
                    .max_lines(3),
                )
                .child(
                    Row::new()
                        .gap(8)
                        .align(Align::Center)
                        .justify(Justify::End)
                        .style(Style::new().width(360.0))
                        .child(
                            Button::new(Text::new("Cancel"))
                                .style(move || {
                                    let palette = theme_signal.get().palette;
                                    Style::new()
                                        .width(80.0)
                                        .height(32.0)
                                        .radius(RADIUS_SM)
                                        .background(palette.surface_alt)
                                        .border(1.0, palette.border)
                                        .color(palette.text)
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(|cx| {
                                    crate::notch::set_popups(false);
                                    cx.close_popup();
                                }),
                        )
                        .child(
                            Button::new(Text::new("Reset"))
                                .style(move || {
                                    let palette = theme_signal.get().palette;
                                    Style::new()
                                        .width(80.0)
                                        .height(32.0)
                                        .radius(RADIUS_SM)
                                        .background(palette.danger)
                                        .color(theme_signal.get().on_accent())
                                        .font(type_body_small())
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(move |cx| {
                                    draft.reset_all();
                                    status.set("Defaults restored".to_owned());
                                    crate::notch::set_popups(false);
                                    cx.close_popup();
                                }),
                        ),
                ),
        )
}

fn about_actions_control(
    draft: &Draft,
    status: Signal<String>,
    theme_signal: Memo<Theme>,
) -> Column {
    let draft = draft.clone();
    let restart_draft = draft.clone();
    let folder_draft = draft.clone();
    let reset_draft = draft.clone();
    let update_status = status;
    Column::new()
        .gap(8)
        .child(
            Text::new(move || {
                let cfg = draft.snapshot();
                format!(
                    "nalcove-crabshell {}
Config: {}
Theme: {}",
                    cfg.version,
                    config_path().display(),
                    palette_by_id(&cfg.appearance.theme)
                        .map(|palette| palette.name)
                        .unwrap_or_else(|| DEFAULT_THEME.to_owned())
                )
            })
            .style(move || {
                let palette = theme_signal.get().palette;
                Style::new()
                    .color(palette.text_muted)
                    .font(type_body_small())
            }),
        )
        .child(
            Column::new()
                .gap(6)
                .child(
                    Row::new()
                        .gap(6)
                        .child(
                            Button::new(Text::new("Restart shell"))
                                .style(move || {
                                    let palette = theme_signal.get().palette;
                                    Style::new()
                                        .height(32.0)
                                        .padding(0, 12)
                                        .radius(RADIUS_SM)
                                        .background(palette.surface_alt)
                                        .border(1.0, palette.border)
                                        .color(palette.text)
                                        .font(type_body_small())
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_| {
                                    let _ = Command::new("niri")
                                        .args(["msg", "action", "quit"])
                                        .spawn();
                                    restart_draft.save();
                                    status.set("Restart requested".to_owned());
                                }),
                        )
                        .child(
                            Button::new(Text::new("Open config folder"))
                                .style(move || {
                                    let palette = theme_signal.get().palette;
                                    Style::new()
                                        .height(32.0)
                                        .padding(0, 12)
                                        .radius(RADIUS_SM)
                                        .background(palette.surface_alt)
                                        .border(1.0, palette.border)
                                        .color(palette.text)
                                        .font(type_body_small())
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_| {
                                    let _ = Command::new("sh")
                                        .args([
                                            "-c",
                                            "xdg-open ~/.config/nalcove 2>/dev/null || true",
                                        ])
                                        .spawn();
                                    folder_draft.save();
                                    status.set("Config folder opened".to_owned());
                                }),
                        ),
                )
                .child(
                    Row::new()
                        .gap(6)
                        .child(
                            Button::new(Text::new("Reset defaults"))
                                .style(move || {
                                    let palette = theme_signal.get().palette;
                                    Style::new()
                                        .height(32.0)
                                        .padding(0, 12)
                                        .radius(RADIUS_SM)
                                        .background(palette.surface_alt)
                                        .border(1.0, palette.border)
                                        .color(palette.text)
                                        .font(type_body_small())
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(move |cx| {
                                    let draft = reset_draft.clone();
                                    crate::notch::set_popups(true);
                                    cx.open_popup(move |_| {
                                        reset_confirm(&draft, status, theme_signal)
                                    });
                                }),
                        )
                        .child(
                            Button::new(Text::new("Check updates"))
                                .style(move || {
                                    let palette = theme_signal.get().palette;
                                    Style::new()
                                        .height(32.0)
                                        .padding(0, 12)
                                        .radius(RADIUS_SM)
                                        .background(palette.surface_alt)
                                        .border(1.0, palette.border)
                                        .color(palette.text)
                                        .font(type_body_small())
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_| {
                                    update_status
                                        .set("Unavailable: update check is not wired".to_owned());
                                }),
                        ),
                ),
        )
}

#[derive(Clone, PartialEq)]
enum RowItem {
    Setting(Setting),
    Search(&'static Category, Setting),
    Custom(&'static str),
}

fn category_rows(cat: &'static Category) -> Vec<RowItem> {
    let mut rows: Vec<RowItem> = cat
        .settings
        .iter()
        .map(|setting| RowItem::Setting(setting.clone()))
        .collect();
    match cat.id {
        "general" => {
            rows.push(RowItem::Custom("general.delay"));
            rows.push(RowItem::Custom("general.clock_24h"));
            rows.push(RowItem::Custom("general.default_peek_tab"));
            rows.push(RowItem::Custom("general.smart_auto_close"));
            rows.push(RowItem::Custom("general.auto_close_delay"));
            rows.push(RowItem::Custom("general.keep_open_while_typing"));
            rows.push(RowItem::Custom("general.keep_open_during_drag"));
            rows.push(RowItem::Custom("general.close_on_app_launch"));
            rows.push(RowItem::Custom("general.window_layer"));
            rows.push(RowItem::Custom("general.shell_style"));
            rows.push(RowItem::Custom("general.hide_on_fullscreen"));
            rows.push(RowItem::Custom("general.exclusive_zone"));
            rows.push(RowItem::Custom("general.top_margin_px"));
        }
        "appearance" => {
            rows.push(RowItem::Custom("appearance.theme"));
            rows.push(RowItem::Custom("appearance.accent"));
            rows.push(RowItem::Custom("appearance.wallpaper_path"));
            rows.push(RowItem::Custom("appearance.tone"));
            rows.push(RowItem::Custom("appearance.polarity"));
            rows.push(RowItem::Custom("appearance.background_opacity"));
            rows.push(RowItem::Custom("appearance.notch_opacity"));
            rows.push(RowItem::Custom("appearance.blue_light"));
            rows.push(RowItem::Custom("appearance.blue_light_temp"));
        }
        "modules" => {
            rows.push(RowItem::Custom("modules.visible_tabs"));
            rows.push(RowItem::Custom("modules.lock_show_media"));
            rows.push(RowItem::Custom("modules.lock_show_power_actions"));
            rows.push(RowItem::Custom("modules.lock_show_clock"));
        }
        "displays" => rows.push(RowItem::Custom("displays.notch_outputs")),
        "keybinds" => {
            rows.push(RowItem::Custom("keybinds.hover_trigger"));
            rows.push(RowItem::Custom("keybinds.hover_delay"));
            rows.push(RowItem::Custom("keybinds.click_outside"));
            rows.push(RowItem::Custom("keybinds.wheel_scroll"));
        }
        "about" => rows.push(RowItem::Custom("about.actions")),
        _ => {}
    }
    rows
}

fn delay_pills_control(draft: &Draft, theme_signal: Memo<Theme>) -> Row {
    let options: [(u64, &str); 4] = [
        (0, "Instant 0ms"),
        (250, "Fast 250ms"),
        (450, "Normal 450ms"),
        (1000, "Relaxed 1000ms"),
    ];
    let mut row = Row::new().gap(6).align(Align::Center);
    for (ms, label) in options {
        let control_draft = draft.clone();
        row = row.child(
            Button::new(Text::new(label).style(Style::new().font(type_body_small())))
                .style(move || {
                    let selected = control_draft.general.auto_close_delay_ms.get() == ms;
                    let smart = control_draft.general.smart_auto_close.get();
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(136.0)
                        .height(28.0)
                        .padding(0, 10)
                        .radius(RADIUS_SM)
                        .background(if selected {
                            palette.surface_alt
                        } else {
                            palette.surface
                        })
                        .border(
                            1.0,
                            if selected {
                                palette.accent
                            } else {
                                palette.border
                            },
                        )
                        .color(if selected {
                            palette.accent
                        } else {
                            palette.text_muted
                        })
                        .opacity(if smart { 1.0 } else { 0.40 })
                })
                .enabled(move || control_draft.general.smart_auto_close.get())
                .cursor(CursorShape::Pointer)
                .on_click(move |_| control_draft.set_auto_close_delay_ms(ms)),
        );
    }
    row
}

fn layer_pills_control(draft: &Draft, theme_signal: Memo<Theme>) -> Row {
    let options: [(WindowLayer, &str); 3] = [
        (WindowLayer::Overlay, "Always on Top"),
        (WindowLayer::Top, "Normal"),
        (WindowLayer::Bottom, "Background"),
    ];
    let mut row = Row::new().gap(6).align(Align::Center);
    for (layer, label) in options {
        let control_draft = draft.clone();
        row = row.child(
            Button::new(Text::new(label).style(Style::new().font(type_body_small())))
                .style(move || {
                    let selected = control_draft.general.window_layer.get() == layer;
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(136.0)
                        .height(28.0)
                        .padding(0, 10)
                        .radius(RADIUS_SM)
                        .background(if selected {
                            palette.surface_alt
                        } else {
                            palette.surface
                        })
                        .border(
                            1.0,
                            if selected {
                                palette.accent
                            } else {
                                palette.border
                            },
                        )
                        .color(if selected {
                            palette.accent
                        } else {
                            palette.text_muted
                        })
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_| control_draft.set_window_layer(layer)),
        );
    }
    row
}

fn margin_pills_control(draft: &Draft, theme_signal: Memo<Theme>) -> Row {
    let options: [i32; 4] = [0, 4, 8, 12];
    let mut row = Row::new().gap(6).align(Align::Center);
    for margin in options {
        let control_draft = draft.clone();
        row = row.child(
            Button::new(
                Text::new(format!("{margin}px")).style(Style::new().font(type_body_small())),
            )
            .style(move || {
                let selected = control_draft.general.top_margin_px.get() == margin;
                let palette = theme_signal.get().palette;
                Style::new()
                    .width(72.0)
                    .height(28.0)
                    .padding(0, 10)
                    .radius(RADIUS_SM)
                    .background(if selected {
                        palette.surface_alt
                    } else {
                        palette.surface
                    })
                    .border(
                        1.0,
                        if selected {
                            palette.accent
                        } else {
                            palette.border
                        },
                    )
                    .color(if selected {
                        palette.accent
                    } else {
                        palette.text_muted
                    })
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| control_draft.set_top_margin_px(margin)),
        );
    }
    row
}

fn custom_row(
    draft: &Draft,
    status: Signal<String>,
    key: &str,
    row_w: f32,
    cx: &Cx,
    theme_signal: Memo<Theme>,
) -> Row {
    let mut draft = draft.clone();
    match key {
        "general.delay" => row_shell(
            "Auto-collapse delay",
            "Milliseconds to wait before the hub auto-collapses.",
            Box::new({
                let value_draft = draft.clone();
                let set_draft = draft.clone();
                stepper_control(
                    move || value_draft.general.auto_collapse_delay_ms.get(),
                    100,
                    0,
                    5000,
                    move |value| set_draft.set_auto_collapse_delay(value),
                    theme_signal,
                )
            }),
            row_w,
            72.0,
            theme_signal,
        ),
        "general.clock_24h" => row_shell(
            "24-hour clock",
            "Use 24-hour time in the hub and peek.",
            Box::new(toggle_button(&draft, theme_signal, cx, "clock_24h")),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.default_peek_tab" => row_shell(
            "Default peek tab",
            "Tab shown when the hub is first opened.",
            Box::new({
                let current_draft = draft.clone();
                let set_draft = draft.clone();
                let open = draft.open_signal(cx, "general.default_peek_tab");
                select_button(
                    cx,
                    move || current_draft.general.default_peek_tab.get(),
                    DEFAULT_PEEK_OPTIONS,
                    move |tab| set_draft.set_default_peek_tab(tab.to_owned()),
                    theme_signal,
                    open,
                )
            }),
            row_w,
            48.0,
            theme_signal,
        ),
        "appearance.theme" => row_shell(
            "Theme",
            "Built-in palette or wallpaper extraction.",
            Box::new(theme_control_with_popover(cx, &draft, theme_signal)),
            row_w,
            48.0,
            theme_signal,
        ),
        "appearance.accent" => row_shell(
            "Accent color",
            "Override the palette accent, or use the default.",
            Box::new(accent_control_with_popover(cx, &draft, theme_signal)),
            row_w,
            48.0,
            theme_signal,
        ),
        "appearance.wallpaper_path" => row_shell(
            "Wallpaper path",
            "Image used when extracting a wallpaper palette.",
            Box::new(wallpaper_path_control(&draft, theme_signal)),
            row_w,
            72.0,
            theme_signal,
        ),
        "appearance.tone" => row_shell(
            "Tone",
            "Force dark or light, or follow the wallpaper.",
            Box::new({
                let open = draft.open_signal(cx, "appearance.tone");
                select_button(
                    cx,
                    move || {
                        match draft.appearance.tone.get() {
                            Tone::Auto => "auto",
                            Tone::Dark => "dark",
                            Tone::Light => "light",
                        }
                        .to_owned()
                    },
                    TONE_OPTIONS,
                    move |value| {
                        let tone = match value {
                            "dark" => Tone::Dark,
                            "light" => Tone::Light,
                            _ => Tone::Auto,
                        };
                        draft.set_tone(tone);
                    },
                    theme_signal,
                    open,
                )
            }),
            row_w,
            48.0,
            theme_signal,
        ),
        "appearance.polarity" => row_shell(
            "Polarity",
            "Invert extracted surfaces while keeping the accent.",
            Box::new({
                let open = draft.open_signal(cx, "appearance.polarity");
                select_button(
                    cx,
                    move || {
                        match draft.appearance.polarity.get() {
                            Polarity::Normal => "normal",
                            Polarity::Inverted => "inverted",
                        }
                        .to_owned()
                    },
                    POLARITY_OPTIONS,
                    move |value| {
                        let polarity = if value == "inverted" {
                            Polarity::Inverted
                        } else {
                            Polarity::Normal
                        };
                        draft.set_polarity(polarity);
                    },
                    theme_signal,
                    open,
                )
            }),
            row_w,
            48.0,
            theme_signal,
        ),
        "appearance.background_opacity" => row_shell(
            "Background opacity",
            "Native per-pixel translucency for the shell background (no blur layer). High contrast clamps the floor to 95%.",
            Box::new(background_opacity_control(cx, &draft, theme_signal)),
            row_w,
            72.0,
            theme_signal,
        ),
        "appearance.notch_opacity" => row_shell(
            "Notch opacity",
            "Make the notch and its contents more or less transparent.",
            Box::new(opacity_control(cx, &draft, theme_signal)),
            row_w,
            72.0,
            theme_signal,
        ),
        "appearance.blue_light" => row_shell(
            "Night Light",
            "Warms the whole screen through the compositor gamma (wlr-gamma-control, with a hyprsunset/gammastep/wlsunset fallback). The notch keeps the clean MD3 theme.",
            Box::new(toggle_button(&draft, theme_signal, cx, "blue_light")),
            row_w,
            48.0,
            theme_signal,
        ),
        "appearance.blue_light_temp" => row_shell(
            "Night Light temperature",
            "Color temperature in Kelvin for the whole-screen gamma shift. Lower is warmer; 6500K is neutral.",
            Box::new(night_light_temp_control(cx, &draft, theme_signal)),
            row_w,
            72.0,
            theme_signal,
        ),
        "modules.visible_tabs" => row_shell(
            "Visible hub tabs",
            "Choose which tabs appear in the expanded hub.",
            Box::new(visible_tabs_control(&draft, theme_signal)),
            row_w,
            190.0,
            theme_signal,
        ),
        "modules.lock_show_media" => row_shell(
            "Lock screen: show media controls",
            "Show the MPRIS row and transport buttons on the lock screen.",
            Box::new(toggle_button(&draft, theme_signal, cx, "lock_show_media")),
            row_w,
            48.0,
            theme_signal,
        ),
        "modules.lock_show_power_actions" => row_shell(
            "Lock screen: show power actions",
            "Show Log Out, Suspend, Reboot and Shut Down tiles.",
            Box::new(toggle_button(
                &draft,
                theme_signal,
                cx,
                "lock_show_power_actions",
            )),
            row_w,
            48.0,
            theme_signal,
        ),
        "modules.lock_show_clock" => row_shell(
            "Lock screen: show clock above card",
            "Show the time and date above the authentication card.",
            Box::new(toggle_button(&draft, theme_signal, cx, "lock_show_clock")),
            row_w,
            48.0,
            theme_signal,
        ),
        "displays.notch_outputs" => Row::new()
            .gap(0)
            .align(Align::Start)
            .style(
                Style::new()
                    .width(row_w)
                    .padding(12, 12)
                    .radius(RADIUS_MD)
                    .background(theme_signal.get().palette.surface_alt)
                    .border(1.0, theme_signal.get().palette.border),
            )
            .child({
                let control = notch_outputs_control(draft.clone(), cx, theme_signal, row_w - 24.0);
                Column::new()
                    .gap(8)
                    .style(Style::new().width(row_w - 24.0).min_width(0.0))
                    .child(m3_row_title(theme_signal, "Notch per display"))
                    .child(m3_subtitle(
                        theme_signal,
                        "Choose which outputs show the notch. Hidden outputs never display it.",
                    ))
                    .child(control)
            }),
        "keybinds.hover_trigger" => row_shell(
            "Hover trigger",
            "What opens the hover peek.",
            Box::new({
                let open = draft.open_signal(cx, "keybinds.hover_trigger");
                select_button(
                    cx,
                    move || draft.keybinds.hover_trigger.get(),
                    HOVER_TRIGGER_OPTIONS,
                    move |value| draft.set_hover_trigger(value.to_owned()),
                    theme_signal,
                    open,
                )
            }),
            row_w,
            48.0,
            theme_signal,
        ),
        "keybinds.hover_delay" => row_shell(
            "Hover delay",
            "Milliseconds to wait before showing the hover peek.",
            Box::new({
                let value_draft = draft.clone();
                let set_draft = draft.clone();
                stepper_control(
                    move || value_draft.keybinds.hover_delay_ms.get(),
                    100,
                    0,
                    2000,
                    move |value| set_draft.set_hover_delay(value),
                    theme_signal,
                )
            }),
            row_w,
            72.0,
            theme_signal,
        ),
        "keybinds.click_outside" => row_shell(
            "Click outside",
            "What happens when the hub is clicked outside.",
            Box::new({
                let open = draft.open_signal(cx, "keybinds.click_outside");
                select_button(
                    cx,
                    move || draft.keybinds.click_outside.get(),
                    CLICK_OUTSIDE_OPTIONS,
                    move |value| draft.set_click_outside(value.to_owned()),
                    theme_signal,
                    open,
                )
            }),
            row_w,
            48.0,
            theme_signal,
        ),
        "keybinds.wheel_scroll" => row_shell(
            "Wheel scroll",
            "How mouse wheel events are routed.",
            Box::new({
                let open = draft.open_signal(cx, "keybinds.wheel_scroll");
                select_button(
                    cx,
                    move || draft.keybinds.wheel_scroll.get(),
                    WHEEL_OPTIONS,
                    move |value| draft.set_wheel_scroll(value.to_owned()),
                    theme_signal,
                    open,
                )
            }),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.smart_auto_close" => row_shell(
            "Smart auto-close",
            "Intelligently keep the hub open while typing, dragging, or pinned.",
            Box::new(toggle_button(&draft, theme_signal, cx, "smart_auto_close")),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.auto_close_delay" => row_shell(
            "Collapse delay",
            "Grace period before collapsing when the pointer leaves.",
            Box::new(delay_pills_control(&draft, theme_signal)),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.keep_open_while_typing" => row_shell(
            "Hold open while typing",
            "Stay expanded when a search or text field is focused.",
            Box::new(toggle_button(
                &draft,
                theme_signal,
                cx,
                "keep_open_while_typing",
            )),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.keep_open_during_drag" => row_shell(
            "Hold open during drag",
            "Stay expanded while dragging files or arranging displays.",
            Box::new(toggle_button(
                &draft,
                theme_signal,
                cx,
                "keep_open_during_drag",
            )),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.close_on_app_launch" => row_shell(
            "Collapse after app launch",
            "Return to pill immediately after opening an app.",
            Box::new(toggle_button(
                &draft,
                theme_signal,
                cx,
                "close_on_app_launch",
            )),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.window_layer" => row_shell(
            "Window layer",
            "Choose whether the notch stays above fullscreen windows or yields to them.",
            Box::new(layer_pills_control(&draft, theme_signal)),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.shell_style" => row_shell(
            "Shell layout",
            "Notch popup or a full-width top bar.",
            Box::new({
                let current_draft = draft.clone();
                let open = draft.open_signal(cx, "general.shell_style");
                select_button(
                    cx,
                    move || {
                        match current_draft.general.shell_style.get() {
                            ShellStyle::Bar => "bar",
                            ShellStyle::Compact => "compact",
                            ShellStyle::Minimal => "minimal",
                            ShellStyle::Edge => "edge",
                            ShellStyle::Notch => "notch",
                        }
                        .to_owned()
                    },
                    SHELL_OPTIONS,
                    move |value| {
                        let style = match value {
                            "bar" => ShellStyle::Bar,
                            "compact" => ShellStyle::Compact,
                            "minimal" => ShellStyle::Minimal,
                            "edge" => ShellStyle::Edge,
                            _ => ShellStyle::Notch,
                        };
                        current_draft.set_shell_style(style);
                    },
                    theme_signal,
                    open,
                )
            }),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.hide_on_fullscreen" => row_shell(
            "Yield to fullscreen apps",
            "Automatically hide behind fullscreen games and videos.",
            Box::new(toggle_button(
                &draft,
                theme_signal,
                cx,
                "hide_on_fullscreen",
            )),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.exclusive_zone" => row_shell(
            "Reserve top bar space",
            "Push tiled windows below the collapsed notch pill.",
            Box::new(toggle_button(&draft, theme_signal, cx, "exclusive_zone")),
            row_w,
            48.0,
            theme_signal,
        ),
        "general.top_margin_px" => row_shell(
            "Notch top margin",
            "Vertical offset from the top monitor edge.",
            Box::new(margin_pills_control(&draft, theme_signal)),
            row_w,
            48.0,
            theme_signal,
        ),
        "about.actions" => row_shell(
            "About",
            "Diagnostics, config location and shell actions.",
            Box::new(about_actions_control(&draft, status, theme_signal)),
            row_w,
            190.0,
            theme_signal,
        ),
        _ => row_shell(
            "Settings",
            "",
            Box::new(Column::new()),
            row_w,
            48.0,
            theme_signal,
        ),
    }
}

fn render_row(
    draft: &Draft,
    status: Signal<String>,
    row_w: f32,
    item: &RowItem,
    cx: &Cx,
    theme_signal: Memo<Theme>,
) -> Box<dyn Widget> {
    match item {
        RowItem::Setting(setting) => Box::new(setting_row_in(
            draft,
            None,
            setting,
            row_w,
            cx,
            theme_signal,
        )),
        RowItem::Search(cat, setting) => Box::new(setting_row_in(
            draft,
            Some(cat),
            setting,
            row_w,
            cx,
            theme_signal,
        )),
        RowItem::Custom(key) => Box::new(custom_row(draft, status, key, row_w, cx, theme_signal)),
    }
}

fn setting_row_in(
    draft: &Draft,
    category: Option<&'static Category>,
    setting: &Setting,
    row_w: f32,
    cx: &Cx,
    theme_signal: Memo<Theme>,
) -> Row {
    let toggle = toggle_button(draft, theme_signal, cx, setting.key);

    Row::new()
        .gap(8)
        .align(Align::Center)
        .justify(Justify::SpaceBetween)
        .style(move || {
            let palette = theme_signal.get().palette;
            Style::new()
                .width(row_w)
                .height(48.0)
                .padding(0, 12)
                .radius(RADIUS_MD)
                .background(palette.surface_alt)
        })
        .child(
            Column::new()
                .gap(2)
                .style(Style::new().grow(1.0).min_width(0.0))
                .child_when(
                    move || category.is_some(),
                    move |_| {
                        Text::new(
                            category
                                .map(|cat| cat.label)
                                .unwrap_or_default()
                                .to_uppercase(),
                        )
                        .style(move || {
                            let palette = theme_signal.get().palette;
                            Style::new().color(palette.accent).font(type_body_small())
                        })
                    },
                )
                .child(
                    m3_row_title(theme_signal, setting.label)
                        .max_lines(1)
                        .elide(Elide::End),
                )
                .child(
                    m3_subtitle(theme_signal, setting.desc)
                        .max_lines(2)
                        .elide(Elide::End),
                ),
        )
        .child(toggle)
}

// ---------------------------------------------------------------------------
// Tab
// ---------------------------------------------------------------------------

pub fn settings_tab(
    cx: &crabshell_ui::Cx,
    globals: crate::globals::AppearanceGlobals,
    layout: TabLayout,
) -> Column {
    let draft = Draft::new(
        cx,
        load_config(),
        globals.signals.clone(),
        globals.current_theme,
    );
    let status = cx.signal(String::from("Ready"));
    let save_draft = draft.clone();
    cx.effect(move || {
        let _ = save_draft.appearance.blur.get();
        let _ = save_draft.appearance.opacity.get();
        let _ = save_draft.general.auto_collapse_delay_ms.get();
        let _ = save_draft.keybinds.hover_delay_ms.get();
        save_draft.save();
    });
    let search = cx.signal(String::new());
    crate::notch::track_text(cx, search);
    let category = cx.signal(String::from("general"));
    let right_w = layout.content_width - 210.0 - PANE_GAP;
    let inner_w = right_w - CARD_PADDING * 2.0;
    let theme_signal = globals.current_theme;

    let left = m3_card_compact(theme_signal)
        .style(Style::new().width(210.0).height(layout.content_height))
        .gap(6)
        .child(
            TextInput::new(search)
                .placeholder("Search settings...")
                .style(move || {
                    let palette = theme_signal.get().palette;
                    Style::new()
                        .width(186.0)
                        .height(32.0)
                        .padding(0, 10)
                        .background(palette.surface_alt)
                        .border(1.0, palette.border)
                        .radius(RADIUS_SM)
                        .color(palette.text)
                        .font(type_body_small())
                }),
        )
        .child(Column::new().gap(6).children_keyed(
            move || CATEGORIES.to_vec(),
            |cat| cat.id.to_owned(),
            move |_cx, cat| category_pill(cat.get(), category, theme_signal),
        ));

    let right = m3_card(theme_signal)
        .style(Style::new().width(right_w).height(layout.content_height))
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(inner_w).height(36.0))
                .child(
                    Text::new(move || {
                        if search.get().trim().is_empty() {
                            active_category(&category.get()).icon.to_owned()
                        } else {
                            "search".to_owned()
                        }
                    })
                    .style(move || {
                        let palette = theme_signal.get().palette;
                        Style::new().font(icon(14.0)).color(palette.accent)
                    }),
                )
                .child(
                    Column::new()
                        .gap(0)
                        .style(Style::new().grow(1.0))
                        .child(
                            Text::new(move || {
                                if search.get().trim().is_empty() {
                                    active_category(&category.get()).label.to_owned()
                                } else {
                                    format!("Search \u{201c}{} \u{201d}", search.get())
                                }
                            })
                            .style(move || {
                                let palette = theme_signal.get().palette;
                                Style::new().color(palette.text).font(type_title_medium())
                            }),
                        )
                        .child(
                            Text::new(move || {
                                if search.get().trim().is_empty() {
                                    active_category(&category.get()).desc.to_owned()
                                } else {
                                    format!(
                                        "{} result(s) across all categories",
                                        search_rows(&search.get()).len()
                                    )
                                }
                            })
                            .style(move || {
                                let palette = theme_signal.get().palette;
                                Style::new()
                                    .color(palette.text_muted)
                                    .font(type_body_small())
                            }),
                        ),
                ),
        )
        .child(
            ScrollView::new(
                Column::new()
                    .style(Style::new().width(inner_w).padding_top(CARD_PADDING as u32))
                    .gap(6)
                    .children_keyed(
                        move || {
                            let query = search.get();
                            if query.trim().is_empty() {
                                category_rows(active_category(&category.get()))
                            } else {
                                search_rows(&query)
                                    .into_iter()
                                    .map(|(cat, setting)| RowItem::Search(cat, setting))
                                    .collect()
                            }
                        },
                        |item| match item {
                            RowItem::Setting(setting) => setting.key.to_owned(),
                            RowItem::Search(_, setting) => setting.key.to_owned(),
                            RowItem::Custom(key) => (*key).to_owned(),
                        },
                        move |_cx, item| {
                            let item = item.get();
                            let row_cx = _cx.clone();
                            render_row(&draft, status, inner_w, &item, &row_cx, theme_signal)
                        },
                    )
                    .child_when(
                        move || {
                            !search.get().trim().is_empty() && search_rows(&search.get()).is_empty()
                        },
                        move |_| {
                            Text::new("No settings match").style(move || {
                                let palette = theme_signal.get().palette;
                                Style::new()
                                    .color(palette.text_muted)
                                    .font(type_body_small())
                            })
                        },
                    ),
            )
            .style(Style::new().width(inner_w).grow(1.0).clip(true)),
        );

    Column::new()
        .style(move || {
            let t = theme_signal.get();
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height)
                .color(t.palette.text)
        })
        .child(
            Row::new()
                .gap(PANE_GAP as u32)
                .align(Align::Start)
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .height(layout.content_height),
                )
                .child(left)
                .child(right),
        )
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{
        contrast_ratio, ensure_contrast, extract_wallpaper_palette, palette_by_id, palettes,
        pick_text_on,
    };
    use std::fs::File;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nalcove-settings-{name}-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn catalog_has_six_m3_categories() {
        let ids: Vec<&str> = CATEGORIES.iter().map(|cat| cat.id).collect();
        assert_eq!(
            ids,
            [
                "general",
                "appearance",
                "displays",
                "modules",
                "keybinds",
                "about"
            ]
        );
        let labels: Vec<&str> = CATEGORIES.iter().map(|cat| cat.label).collect();
        assert_eq!(
            labels,
            [
                "General",
                "Appearance",
                "Displays",
                "Modules",
                "Keybinds / Behavior",
                "About"
            ]
        );
        let displays = CATEGORIES
            .iter()
            .find(|cat| cat.id == "displays")
            .expect("displays category");
        assert!(displays.settings.is_empty());
        assert!(
            category_rows(displays)
                .iter()
                .any(|row| matches!(row, RowItem::Custom(key) if *key == "displays.notch_outputs"))
        );
        assert!(GENERAL_SETTINGS.iter().any(|s| s.key == "auto_collapse"));
        assert!(GENERAL_SETTINGS.iter().any(|s| s.key == "do_not_disturb"));
        assert!(GENERAL_SETTINGS.iter().any(|s| s.key == "pin_on_open"));
        assert_eq!(MODULES_SETTINGS.len(), 7);
        assert_eq!(KEYBINDS_SETTINGS.len(), 4);
        assert_eq!(ABOUT_SETTINGS.len(), 3);
        let mut keys = Vec::new();
        for cat in CATEGORIES {
            for setting in cat.settings {
                assert!(!setting.key.is_empty());
                assert!(!setting.label.is_empty());
                assert!(!setting.desc.is_empty());
                keys.push(setting.key);
            }
        }
        keys.sort();
        keys.dedup();
        assert_eq!(
            keys.len(),
            CATEGORIES.iter().map(|c| c.settings.len()).sum::<usize>()
        );
    }

    #[test]
    fn notch_outputs_roundtrip_in_config() {
        let mut cfg = Config::default();
        assert!(cfg.general.notch_outputs.is_empty());
        cfg.general.notch_outputs.insert("DP-1".to_owned(), false);
        cfg.general.notch_outputs.insert("eDP-1".to_owned(), true);
        let json = serde_json::to_string(&cfg).unwrap();
        let back: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(back.general.notch_outputs.get("DP-1"), Some(&false));
        assert_eq!(back.general.notch_outputs.get("eDP-1"), Some(&true));
        // Older configs without the field default to empty (all outputs show).
        let legacy: Config = serde_json::from_str("{}").unwrap();
        assert!(legacy.general.notch_outputs.is_empty());
    }

    #[test]
    fn search_matches_labels_descriptions_and_keywords() {
        let setting = Setting {
            key: "x",
            label: "Auto-collapse hub",
            desc: "Close the expanded hub.",
            keywords: "collapse close idle",
        };
        assert!(setting_matches(&setting, "collapse"));
        assert!(setting_matches(&setting, "expanded hub"));
        assert!(setting_matches(&setting, "idle"));
        assert!(setting_matches(&setting, "   "));
        assert!(!setting_matches(&setting, "weather"));
        assert!(
            rows_for("general", "dnd")
                .iter()
                .any(|s| s.key == "do_not_disturb")
        );
        assert!(rows_for("general", "zzzz").is_empty());
    }

    #[test]
    fn new_fields_roundtrip_and_cross_category_search() {
        let mut cfg = Config::default();
        cfg.general.clock_24h = true;
        cfg.general.auto_collapse_delay_ms = 1250;
        cfg.general.default_peek_tab = "Shelf".to_owned();
        cfg.modules.visible_hub_tabs = vec!["Home".to_owned(), "Settings".to_owned()];
        cfg.keybinds.hover_trigger = "click".to_owned();
        cfg.keybinds.hover_delay_ms = 700;
        cfg.keybinds.click_outside = "collapse_to_pill".to_owned();
        cfg.keybinds.wheel_scroll = "scroll".to_owned();
        cfg.general.smart_auto_close = false;
        cfg.general.auto_close_delay_ms = 250;
        cfg.general.keep_open_while_typing = false;
        cfg.general.keep_open_during_drag = false;
        cfg.general.close_on_app_launch = false;
        cfg.general.window_layer = WindowLayer::Bottom;
        cfg.general.hide_on_fullscreen = true;
        cfg.general.exclusive_zone = true;
        cfg.general.top_margin_px = 8;

        let dir = temp_dir("new-fields");
        let path = dir.join("settings.json");
        save_config_at(&cfg, &path).unwrap();
        let loaded = load_config_at(&path);
        assert_eq!(loaded, cfg);
        assert_eq!(loaded.general.auto_collapse_delay_ms, 1250);
        assert_eq!(loaded.general.default_peek_tab, "Shelf");
        assert_eq!(loaded.modules.visible_hub_tabs, vec!["Home", "Settings"]);
        assert_eq!(loaded.keybinds.hover_trigger, "click");
        assert_eq!(loaded.keybinds.hover_delay_ms, 700);
        assert_eq!(loaded.keybinds.click_outside, "collapse_to_pill");
        assert_eq!(loaded.keybinds.wheel_scroll, "scroll");
        assert!(!loaded.general.smart_auto_close);
        assert_eq!(loaded.general.auto_close_delay_ms, 250);
        assert!(!loaded.general.keep_open_while_typing);
        assert!(!loaded.general.keep_open_during_drag);
        assert!(!loaded.general.close_on_app_launch);
        assert_eq!(loaded.general.window_layer, WindowLayer::Bottom);
        assert!(loaded.general.hide_on_fullscreen);
        assert!(loaded.general.exclusive_zone);
        assert_eq!(loaded.general.top_margin_px, 8);

        let defaults = Config::default();
        assert_eq!(defaults.general.auto_collapse_delay_ms, 500);
        assert!(!defaults.general.clock_24h);
        assert_eq!(defaults.general.default_peek_tab, "Nook");
        assert_eq!(defaults.modules.visible_hub_tabs.len(), 13);
        assert_eq!(defaults.keybinds.hover_trigger, "hover");
        assert_eq!(defaults.keybinds.hover_delay_ms, 300);
        assert_eq!(defaults.keybinds.click_outside, "collapse_to_peek");
        assert_eq!(defaults.keybinds.wheel_scroll, "disabled");
        assert!(defaults.general.smart_auto_close);
        assert_eq!(defaults.general.auto_close_delay_ms, 450);
        assert!(defaults.general.keep_open_while_typing);
        assert!(defaults.general.keep_open_during_drag);
        assert!(defaults.general.close_on_app_launch);
        assert_eq!(defaults.general.window_layer, WindowLayer::Overlay);
        assert!(!defaults.general.hide_on_fullscreen);
        assert!(!defaults.general.exclusive_zone);
        assert_eq!(defaults.general.top_margin_px, 0);

        assert!(apply_toggle(&mut cfg, "hide_on_fullscreen", true));
        assert!(cfg.general.hide_on_fullscreen);
        assert!(apply_toggle(&mut cfg, "exclusive_zone", true));
        assert!(cfg.general.exclusive_zone);

        assert!(apply_toggle(&mut cfg, "smart_auto_close", true));
        assert!(cfg.general.smart_auto_close);
        assert!(apply_toggle(&mut cfg, "keep_open_while_typing", true));
        assert!(cfg.general.keep_open_while_typing);
        assert!(apply_toggle(&mut cfg, "keep_open_during_drag", true));
        assert!(cfg.general.keep_open_during_drag);
        assert!(apply_toggle(&mut cfg, "close_on_app_launch", true));
        assert!(cfg.general.close_on_app_launch);
        assert!(apply_toggle(&mut cfg, "clock_24h", false));
        assert!(!cfg.general.clock_24h);
        assert!(apply_toggle(&mut cfg, "hover_peek", true));
        assert!(cfg.keybinds.hover_peek);
        assert!(apply_toggle(&mut cfg, "wheel_scrolls", true));
        assert!(cfg.keybinds.wheel_scrolls);

        assert_eq!(
            setting_category(&Setting {
                key: "clock_24h",
                label: "",
                desc: "",
                keywords: "",
            }),
            "general"
        );
        assert_eq!(
            setting_category(&Setting {
                key: "smart_auto_close",
                label: "",
                desc: "",
                keywords: "",
            }),
            "general"
        );
        assert_eq!(
            setting_category(&Setting {
                key: "window_layer",
                label: "",
                desc: "",
                keywords: "",
            }),
            "general"
        );
        assert_eq!(
            setting_category(&Setting {
                key: "top_margin_px",
                label: "",
                desc: "",
                keywords: "",
            }),
            "general"
        );
        assert_eq!(
            setting_category(&Setting {
                key: "auto_close_delay_ms",
                label: "",
                desc: "",
                keywords: "",
            }),
            "general"
        );
        assert_eq!(
            setting_category(&Setting {
                key: "visible_hub_tabs",
                label: "",
                desc: "",
                keywords: "",
            }),
            "modules"
        );
        assert!(
            rows_for("general", "wallpaper")
                .iter()
                .any(|setting| setting.key == "use_wallpaper")
        );
        assert!(rows_for("general", "zzzz").is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_json_gets_smart_defaults() {
        let dir = temp_dir("legacy-json");
        let path = dir.join("settings.json");
        std::fs::write(&path, r#"{"version":1,"general":{"auto_collapse":true}}"#).unwrap();
        let cfg = load_config_at(&path);
        assert_eq!(cfg.version, CONFIG_VERSION);
        assert!(cfg.general.smart_auto_close);
        assert_eq!(cfg.general.window_layer, WindowLayer::Overlay);
        assert!(!cfg.general.hide_on_fullscreen);
        assert!(!cfg.general.exclusive_zone);
        assert_eq!(cfg.general.top_margin_px, 0);
        assert_eq!(cfg.general.auto_close_delay_ms, 450);
        assert!(cfg.general.keep_open_while_typing);
        assert!(cfg.general.keep_open_during_drag);
        assert!(cfg.general.close_on_app_launch);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn every_catalog_key_is_a_config_toggle() {
        for cat in CATEGORIES {
            for setting in cat.settings {
                let mut cfg = Config::default();
                assert!(apply_toggle(&mut cfg, setting.key, true), "{}", setting.key);
                let on = cfg.clone();
                assert!(
                    apply_toggle(&mut cfg, setting.key, false),
                    "{}",
                    setting.key
                );
                let off = cfg.clone();
                assert_ne!(on, off, "{}", setting.key);
            }
        }
        let mut cfg = Config::default();
        apply_toggle(&mut cfg, "show_seconds", true);
        assert!(cfg.general.show_seconds);
        apply_toggle(&mut cfg, "use_wallpaper", true);
        assert_eq!(cfg.appearance.wallpaper_mode, WallpaperMode::Extract);
        apply_toggle(&mut cfg, "keybind_click_outside", true);
        assert!(cfg.keybinds.click_outside_collapse);
        apply_toggle(&mut cfg, "about_update_indicator", true);
        assert!(cfg.about.update_indicator);
    }

    #[test]
    fn lock_toggles_default_and_roundtrip() {
        let defaults = Config::default();
        assert!(defaults.modules.lock.show_media);
        assert!(defaults.modules.lock.show_power_actions);
        assert!(defaults.modules.lock.show_clock);

        let mut cfg = Config::default();
        cfg.modules.lock.show_media = false;
        cfg.modules.lock.show_power_actions = false;
        cfg.modules.lock.show_clock = false;
        let dir = temp_dir("lock-toggles");
        let path = dir.join("settings.json");
        save_config_at(&cfg, &path).unwrap();
        let loaded = load_config_at(&path);
        assert_eq!(loaded.modules.lock, cfg.modules.lock);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_roundtrip_and_migration() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("settings.json");
        let cfg = Config {
            version: 1,
            general: GeneralSettings {
                auto_collapse: true,
                do_not_disturb: false,
                pin_on_open: true,
                blurry_bg: false,
                compact_chips: true,
                show_seconds: false,
                ..Default::default()
            },
            appearance: AppearanceSettings {
                theme: "nord".to_owned(),
                wallpaper_path: "/tmp/wall.jpg".to_owned(),
                wallpaper_mode: WallpaperMode::Extract,
                tone: Tone::Dark,
                polarity: Polarity::Inverted,
                accent: Some("#ff8800".to_owned()),
                custom_accent: true,
                high_contrast: true,
                reduce_motion: true,
                blur: 3.0,
                notch_opacity: default_notch_opacity(),
                background_opacity: 0.86,
                night_light: true,
                night_light_temp: 4200.0,
            },
            modules: ModuleSettings {
                hub: true,
                peek: false,
                notifications: true,
                shelf: false,
                ..Default::default()
            },
            keybinds: KeybindSettings {
                click_outside_collapse: false,
                hover_peek: true,
                wheel_scrolls: true,
                swipe_down: false,
                ..Default::default()
            },
            about: AboutSettings {
                crash_reports: true,
                usage_stats: false,
                update_indicator: true,
            },
        };
        save_config_at(&cfg, &path).unwrap();
        let loaded = load_config_at(&path);
        assert_eq!(loaded.version, CONFIG_VERSION);
        assert_eq!(loaded.general, cfg.general);
        assert_eq!(loaded.appearance.theme, "nord");
        assert_eq!(loaded.appearance.wallpaper_mode, WallpaperMode::Extract);
        assert_eq!(loaded.modules, cfg.modules);
        assert_eq!(loaded.keybinds, cfg.keybinds);
        assert_eq!(loaded.about, cfg.about);
        let _ = std::fs::remove_dir_all(&dir);

        let dir = temp_dir("v1");
        let path = dir.join("v1.json");
        std::fs::write(&path, r#"{"version":1,"general":{"auto_collapse":true}}"#).unwrap();
        let migrated = load_config_at(&path);
        assert_eq!(migrated.version, CONFIG_VERSION);
        assert!(migrated.general.auto_collapse);
        assert!(!migrated.modules.hub);
        assert_eq!(migrated.appearance.theme, DEFAULT_THEME);
        let _ = std::fs::remove_dir_all(&dir);

        let dir = temp_dir("legacy");
        let path = dir.join("settings.txt");
        std::fs::write(
      &path,
      "auto_collapse=1\ndo_not_disturb=0\npin_on_open=1\nblurry_bg=0\ncompact_chips=1\nshow_seconds=1\nclock_24h=1\nauto_collapse_delay_ms=1200\ndefault_peek_tab=Shelf\nsmart_auto_close=0\nauto_close_delay_ms=250\nkeep_open_while_typing=0\nkeep_open_during_drag=1\nclose_on_app_launch=0\nwindow_layer=top\nhide_on_fullscreen=1\nexclusive_zone=1\ntop_margin_px=12\nhover_trigger=click\nhover_delay_ms=700\nclick_outside=collapse_to_pill\nwheel_scroll=scroll\nvisible_hub_tabs=Home,Settings\nfuture=1\n",
    )
    .unwrap();
        let legacy = load_config_at(&path);
        assert!(legacy.general.auto_collapse);
        assert!(!legacy.general.do_not_disturb);
        assert!(legacy.general.pin_on_open);
        assert!(!legacy.general.blurry_bg);
        assert!(legacy.general.compact_chips);
        assert!(legacy.general.show_seconds);
        assert!(legacy.general.clock_24h);
        assert_eq!(legacy.general.auto_collapse_delay_ms, 1200);
        assert_eq!(legacy.general.default_peek_tab, "Shelf");
        assert!(!legacy.general.smart_auto_close);
        assert_eq!(legacy.general.auto_close_delay_ms, 250);
        assert!(!legacy.general.keep_open_while_typing);
        assert!(legacy.general.keep_open_during_drag);
        assert!(!legacy.general.close_on_app_launch);
        assert_eq!(legacy.general.window_layer, WindowLayer::Top);
        assert!(legacy.general.hide_on_fullscreen);
        assert!(legacy.general.exclusive_zone);
        assert_eq!(legacy.general.top_margin_px, 12);
        assert_eq!(legacy.keybinds.hover_trigger, "click");
        assert_eq!(legacy.keybinds.hover_delay_ms, 700);
        assert_eq!(legacy.keybinds.click_outside, "collapse_to_pill");
        assert_eq!(legacy.keybinds.wheel_scroll, "scroll");
        assert_eq!(legacy.modules.visible_hub_tabs, vec!["Home", "Settings"]);
        assert!(!legacy.modules.hub);
        let _ = std::fs::remove_dir_all(&dir);

        let dir = temp_dir("broken");
        let path = dir.join("settings.json");
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(load_config_at(&path), Config::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn contrast_guards_keep_theme_text_legible() {
        for spec in palettes() {
            let palette = palette_by_id(spec.id).expect("palette");
            assert!(
                contrast_ratio(palette.text, palette.bg) >= 4.5,
                "{}",
                spec.id
            );
            assert!(
                contrast_ratio(palette.text_muted, palette.bg) >= 4.5,
                "{}",
                spec.id
            );
            assert!(
                contrast_ratio(palette.accent_text, palette.accent) >= 4.5,
                "{}",
                spec.id
            );
            let adjusted = ensure_contrast(palette.text_muted, palette.bg, 4.5);
            assert!(contrast_ratio(adjusted, palette.bg) >= 4.5);
            let _ = pick_text_on(palette.bg);
        }
    }

    #[test]
    fn png_wallpaper_decodes_and_extracts() {
        let dir = temp_dir("png");
        let path = dir.join("wallpaper.png");
        let mut rgba = Vec::new();
        for y in 0..8u8 {
            for x in 0..8u8 {
                if (x + y) % 2 == 0 {
                    rgba.extend_from_slice(&[20, 40, 60, 255]);
                } else {
                    rgba.extend_from_slice(&[230, 140, 40, 255]);
                }
            }
        }
        let file = File::create(&path).unwrap();
        let mut encoder = png::Encoder::new(file, 8, 8);
        encoder.set_color(png::ColorType::Rgba);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&rgba).unwrap();
        drop(writer);
        let palette = extract_wallpaper_palette(&path).expect("png decode");
        assert_eq!(palette.id, "wallpaper");
        assert!(contrast_ratio(palette.text, palette.bg) >= 4.5);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
