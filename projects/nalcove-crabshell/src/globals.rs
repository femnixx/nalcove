//! Hoisted appearance signals: the single source of truth for the notch's
//! live theme, polarity, tone, blur, contrast, motion and wallpaper state.
//! Created once at the root `cx` in `main.rs` and passed down to the notch
//! window and the settings tab so every appearance control updates the notch
//! on the next frame with zero `cx.effect` loops.

use std::path::PathBuf;

use crabshell::prelude::{BatteryState, Precision, ServicesExt};
use crabshell_reactive::{Memo, Signal};
use crabshell_ui::{Color, Cx, Spring, Transition};

use crate::theme::{
    Palette, Polarity, Theme, Tone, WallpaperMode, build_theme, spring as base_spring,
};

/// `~/.config/notch-niri/wallpaper`: the path last applied by the wallpaper
/// tab or by `swww`/`swaybg` directly. The settings wallpaper-path field
/// binds to this so it always reflects the live desktop background.
fn wallpaper_state_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| format!("{}/.config", h.display()).into()))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("notch-niri/wallpaper")
}

/// Reads the persisted wallpaper path, if any.
fn persisted_wallpaper_path() -> String {
    match std::fs::read_to_string(wallpaper_state_path()) {
        Ok(text) => text.trim().to_owned(),
        Err(_) => String::new(),
    }
}

/// Writes the wallpaper path so the wallpaper tab and the daemon see it.
pub(crate) fn persist_wallpaper_path(path: &str) {
    if let Some(parent) = wallpaper_state_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(wallpaper_state_path(), path);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum ShellMode {
    #[default]
    Notch,
    Bar,
    Taskbar,
}

/// All appearance signals, one per control. Created at root and never
/// recreated, so effects on them never accumulate.
#[derive(Clone)]
pub struct AppearanceSignals {
    pub theme: Signal<String>,
    pub wallpaper_path: Signal<String>,
    pub wallpaper_mode: Signal<WallpaperMode>,
    pub tone: Signal<Tone>,
    pub polarity: Signal<Polarity>,
    pub accent: Signal<Option<String>>,
    pub blur: Signal<f32>,
    /// Notch/window opacity (0.0 = fully transparent, 1.0 = opaque).
    pub opacity: Signal<f32>,
    /// Native background opacity for notch/bar/taskbar/flyout fills (0.55-1.00).
    pub background_opacity: Signal<f32>,
    /// Active shell layout mode.
    pub shell_mode: Signal<ShellMode>,
    pub high_contrast: Signal<bool>,
    pub reduce_motion: Signal<bool>,
    pub use_wallpaper: Signal<bool>,
    /// Blue light protection: reduces blue channel to shift the notch toward
    /// a warmer amber tone at night. `blue_light_temp` is the intensity (0-1).
    pub blue_light: Signal<bool>,
    pub blue_light_temp: Signal<f32>,
    /// Live clock text (`%H:%M`) shared by the notch header and floating bars.
    /// Live clock/date text (`08:57 AM · Mon, 28 Dec`) for the Bar.
    pub clock_date: Memo<String>,
    /// Battery percentage and charging state.
    pub battery: Memo<(u32, bool)>,
    /// Default output volume percent (0-100).
    pub volume: Memo<f32>,
    /// Live Wi-Fi status text.
    pub network: Memo<String>,
    /// Whether the Bluetooth adapter is powered.
    pub bluetooth: Memo<bool>,
    /// Active MPRIS track title, or "Nothing playing".
    pub media_title: Memo<String>,
    /// Active MPRIS primary artist, or an empty string.
    pub media_artist: Memo<String>,
}

/// The root appearance handle: every signal plus the derived `Theme` memo
/// and wallpaper-palette memo. Cloneable so it can be passed into every
/// per-output window and the settings tab.
#[derive(Clone)]
pub struct AppearanceGlobals {
    pub signals: AppearanceSignals,
    /// Derived reactively: changes whenever theme, wallpaper palette, tone,
    /// polarity, accent, blur, high_contrast or reduce_motion changes.
    pub current_theme: Memo<Theme>,
    /// The extracted wallpaper palette (or `None`), cached by
    /// `wallpaper_palette`'s disk cache so the image is not re-decoded on
    /// every re-render.
    #[allow(dead_code)]
    pub wallpaper_palette: Memo<Option<Palette>>,
}

impl AppearanceGlobals {
    /// Creates all appearance signals from the persisted config, seeding the
    /// wallpaper path from the live desktop wallpaper when no path is set.
    pub fn new(
        cx: &Cx,
        theme: &str,
        wallpaper_path: &str,
        wallpaper_mode: WallpaperMode,
        tone: Tone,
        polarity: Polarity,
        accent: Option<&str>,
        blur: f32,
        notch_opacity: f32,
        background_opacity: f32,
        shell_mode: ShellMode,
        high_contrast: bool,
        reduce_motion: bool,
    ) -> Self {
        let wallpaper_path = if wallpaper_path.is_empty() {
            persisted_wallpaper_path()
        } else {
            wallpaper_path.to_owned()
        };

        let clock = cx.clock(Precision::Minute);
        let clock_date = {
            let clock = clock.clone();
            cx.memo(move || clock.with(|c| c.strftime("%I:%M %p · %a, %-d %b").to_string()))
        };

        let upower = cx.upower();
        let battery_device = upower.display_device();
        let battery = cx.memo(move || {
            battery_device.with(|device| match device {
                Some(device) if device.present => (
                    device.percent.round().clamp(0.0, 100.0) as u32,
                    device.state == BatteryState::Charging,
                ),
                _ => (80, false),
            })
        });

        let audio = cx.audio();
        let output = audio.default_sink();
        let volume = cx.memo(move || {
            output.with(|sink| {
                sink.as_ref()
                    .map_or(50.0, |sink| sink.volume_percent as f32)
            })
        });

        let network = cx.network();
        let wifi_networks = network.wifi_networks();
        let wifi_enabled = network.wifi_enabled();
        let network_status = cx.memo(move || {
            if !wifi_enabled.get() {
                return "Wi-Fi Off".to_string();
            }
            wifi_networks
                .get()
                .iter()
                .find(|network| network.connected)
                .map(|network| network.ssid.clone())
                .unwrap_or_else(|| "No Wi-Fi".to_string())
        });

        let bluetooth = cx.bluetooth();
        let adapters = bluetooth.adapters();
        let bluetooth_on = cx.memo(move || {
            adapters
                .get()
                .first()
                .is_some_and(|adapter| adapter.powered)
        });

        let mpris = cx.mpris();
        let players = mpris.players();
        let media_title = {
            let players = players.clone();
            cx.memo(move || {
                players.with(|list| {
                    crate::tabs::media::select_display_player(list)
                        .map(|player| player.title.clone())
                        .filter(|title| !title.is_empty())
                        .unwrap_or_else(|| "Nothing playing".to_string())
                })
            })
        };
        let media_artist = {
            let players = players.clone();
            cx.memo(move || {
                players.with(|list| {
                    crate::tabs::media::select_display_player(list)
                        .and_then(|player| player.artists.first().cloned())
                        .unwrap_or_default()
                })
            })
        };

        let signals = AppearanceSignals {
            theme: cx.signal(theme.to_owned()),
            wallpaper_path: cx.signal(wallpaper_path),
            wallpaper_mode: cx.signal(wallpaper_mode),
            tone: cx.signal(tone),
            polarity: cx.signal(polarity),
            accent: cx.signal(accent.map(|s| s.to_owned())),
            blur: cx.signal(blur),
            opacity: cx.signal(notch_opacity),
            background_opacity: cx.signal(background_opacity),
            shell_mode: cx.signal(shell_mode),
            high_contrast: cx.signal(high_contrast),
            reduce_motion: cx.signal(reduce_motion),
            use_wallpaper: cx.signal(wallpaper_mode == WallpaperMode::Extract),
            blue_light: cx.signal(false),
            blue_light_temp: cx.signal(0.5),
            clock_date,
            battery,
            volume,
            network: network_status,
            bluetooth: bluetooth_on,
            media_title,
            media_artist,
        };

        let wallpaper_palette = cx.memo(move || {
            if signals.wallpaper_mode.get() == WallpaperMode::Extract
                && !signals.wallpaper_path.get().is_empty()
            {
                crate::theme::wallpaper_palette(std::path::Path::new(&signals.wallpaper_path.get()))
            } else {
                None
            }
        });

        let current_theme = cx.memo(move || {
            let extracted = wallpaper_palette.get();
            let mut theme = build_theme(
                &signals.theme.get(),
                extracted.as_ref(),
                signals.accent.get().as_deref(),
                signals.tone.get(),
                signals.polarity.get(),
                signals.high_contrast.get(),
            );
            theme.reduced_motion = signals.reduce_motion.get();
            theme.blur = signals.blur.get();
            // Native background opacity. High contrast is applied as a floor
            // inside the theme so the fill can never drop below 0.95.
            theme.background_opacity = signals.background_opacity.get();
            theme.notch_opacity = signals.opacity.get();
            // Blue light protection: when enabled, shift the palette toward a
            // warmer amber tone by reducing blue and lifting red/green based
            // on intensity (0 = off, 1 = strong amber).
            if signals.blue_light.get() {
                let intensity = signals.blue_light_temp.get().clamp(0.0, 1.0);
                let p = &mut theme.palette;
                let shift = |c: Color, i: f32| {
                    let r = (c.r as f32 * (1.0 + i * 0.3)).min(255.0) as u8;
                    let g = (c.g as f32 * (1.0 - i * 0.15)).max(0.0) as u8;
                    let b = (c.b as f32 * (1.0 - i * 0.6)).max(0.0) as u8;
                    Color::rgb(r, g, b)
                };
                p.bg = shift(p.bg, intensity);
                p.surface = shift(p.surface, intensity);
                p.surface_alt = shift(p.surface_alt, intensity);
                p.border = shift(p.border, intensity * 0.5);
            }
            theme
        });

        AppearanceGlobals {
            signals,
            current_theme,
            wallpaper_palette,
        }
    }

    /// A spring that snaps immediately when `reduce_motion` is on, otherwise
    /// the default bouncy spring from `theme::spring()`.
    pub fn spring(&self) -> Spring {
        if self.signals.reduce_motion.get() {
            Spring::new(5000.0, 1.0)
        } else {
            base_spring()
        }
    }

    /// A transition that is instant when `reduce_motion` is on.
    #[allow(dead_code)]
    pub fn transition(&self, ms: u32) -> Transition {
        if self.signals.reduce_motion.get() {
            Transition::new(0)
        } else {
            Transition::new(ms)
        }
    }

    /// Whether the wallpaper palette is overriding manual theme/accent.
    #[allow(dead_code)]
    pub fn wallpaper_overrides(&self) -> bool {
        self.signals.use_wallpaper.get()
    }
}
