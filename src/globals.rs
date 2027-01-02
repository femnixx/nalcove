//! Hoisted appearance signals: the single source of truth for the notch's
//! live theme, polarity, tone, blur, contrast, motion and wallpaper state.
//! Created once at the root `cx` in `main.rs` and passed down to the notch
//! window and the settings tab so every appearance control updates the notch
//! on the next frame with zero `cx.effect` loops.

use std::cell::RefCell;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crabshell::ShellExt;
use crabshell::prelude::{BatteryState, Precision, ServicesExt};
use crabshell_reactive::{Memo, Signal};
use crabshell_ui::{Cx, Spring, Transition};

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

/// Lock screen preferences, persisted under `modules.lock` in the settings
/// config. All three default on so a fresh lock screen shows the media row,
/// the power tiles and the clock above the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockPrefs {
    #[serde(default = "default_true")]
    pub show_media: bool,
    #[serde(default = "default_true")]
    pub show_power_actions: bool,
    #[serde(default = "default_true")]
    pub show_clock: bool,
}

fn default_true() -> bool {
    true
}

impl Default for LockPrefs {
    fn default() -> Self {
        Self {
            show_media: true,
            show_power_actions: true,
            show_clock: true,
        }
    }
}

/// Night Light color temperature in Kelvin. Lower is warmer; 6500 is neutral.
const NIGHT_LIGHT_MIN_KELVIN: f32 = 3500.0;
const NIGHT_LIGHT_MAX_KELVIN: f32 = 6500.0;
pub const NIGHT_LIGHT_DEFAULT_KELVIN: f32 = 4000.0;

/// A gamma daemon we spawned, so we stop exactly that process on OFF and never
/// pile up daemons when the toggle is flipped quickly.
enum NightLightDaemon {
    /// Long-running resident daemon; killing it restores 6500K gamma.
    Child(Child),
    /// gammastep one-shot: it applies the temperature and exits, so we clear
    /// the gamma ramps with `gammastep -x` instead of killing a process.
    OneShot,
}

/// State owned by the night-light effect so re-runs can restart or stop the
/// daemon without leaking processes.
struct NightLightState {
    daemon: Option<NightLightDaemon>,
    kelvin: Option<f32>,
    /// Whether the native `wlr-gamma-control` path is driving the display.
    native: bool,
}

impl Default for NightLightState {
    fn default() -> Self {
        Self {
            daemon: None,
            kelvin: None,
            native: false,
        }
    }
}

/// Returns the full path of `bin` when it exists and is executable on `PATH`.
fn find_on_path(bin: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(bin);
        let Ok(metadata) = std::fs::metadata(&candidate) else {
            continue;
        };
        if metadata.is_file() && is_executable(&metadata) {
            return Some(candidate);
        }
    }
    None
}

#[cfg(unix)]
fn is_executable(metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_metadata: &std::fs::Metadata) -> bool {
    true
}

/// Spawns (or one-shots) a gamma daemon for `kelvin`, or returns `None` when
/// no daemon is installed. Never panics: a missing or failing binary is
/// reported by returning `None`.
fn spawn_gamma(kelvin: f32) -> Option<NightLightDaemon> {
    // hyprsunset is the Niri/Hyprland companion and runs as a resident daemon.
    if let Some(binary) = find_on_path("hyprsunset") {
        match Command::new(binary)
            .args(["-t", &format!("{:.0}", kelvin)])
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(child) => return Some(NightLightDaemon::Child(child)),
            Err(err) => eprintln!("crabshell: hyprsunset spawn failed: {err}"),
        }
    }

    // gammastep one-shot manual mode: apply and exit, clearing old ramps first.
    if let Some(binary) = find_on_path("gammastep") {
        let output = Command::new(binary)
            .args(["-P", "-O", &format!("{:.0}", kelvin)])
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .output();
        match output {
            Ok(out) if out.status.success() => return Some(NightLightDaemon::OneShot),
            Ok(out) => eprintln!(
                "crabshell: gammastep failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ),
            Err(err) => eprintln!("crabshell: gammastep spawn failed: {err}"),
        }
    }

    // wlsunset sets day/night temperatures; passing both keeps a fixed value.
    if let Some(binary) = find_on_path("wlsunset") {
        match Command::new(binary)
            .args(["-T", "6500", "-t", &format!("{:.0}", kelvin)])
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(child) => return Some(NightLightDaemon::Child(child)),
            Err(err) => eprintln!("crabshell: wlsunset spawn failed: {err}"),
        }
    }

    None
}

/// Stops the managed daemon (or clears gammastep's ramps) so the display
/// returns to 6500K neutral. Never panics.
fn stop_gamma(state: &mut NightLightState) {
    match state.daemon.take() {
        Some(NightLightDaemon::Child(mut child)) => {
            let _ = child.kill();
            let _ = child.wait();
        }
        Some(NightLightDaemon::OneShot) => {
            if let Some(binary) = find_on_path("gammastep") {
                let _ = Command::new(binary)
                    .arg("-x")
                    .stdin(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
        None => {}
    }
    state.kelvin = None;
}

/// Alias for the shared reactive signal used by `locked`. The reactive
/// crate exposes a single-copy `Signal` rather than a separate `RwSignal`;
/// this alias keeps the lock screen API explicit and is the same type.
pub type RwSignal<T> = Signal<T>;

/// All appearance signals, one per control. Created at root and never
/// recreated, so effects on them never accumulate.
#[derive(Clone)]
#[allow(dead_code)]
pub struct AppearanceSignals {
    pub theme: Signal<String>,
    pub wallpaper_path: Signal<String>,
    pub wallpaper_mode: Signal<WallpaperMode>,
    pub tone: Signal<Tone>,
    pub polarity: Signal<Polarity>,
    pub accent: Signal<Option<String>>,
    pub custom_accent: Signal<bool>,
    pub blur: Signal<f32>,
    /// Notch/window opacity (0.0 = fully transparent, 1.0 = opaque).
    pub opacity: Signal<f32>,
    /// Native background opacity for notch/flyout fills (0.55-1.00).
    pub background_opacity: Signal<f32>,
    pub high_contrast: Signal<bool>,
    pub reduce_motion: Signal<bool>,
    pub use_wallpaper: Signal<bool>,
    /// Night Light: applies a system-wide color temperature via a gamma daemon
    /// (hyprsunset/gammastep/wlsunset) instead of tinting the notch palette.
    /// `blue_light_temp` is the color temperature in Kelvin (3500 warmest ..
    /// 6500 neutral); the daemon is spawned when enabled and stopped when the
    /// toggle turns off. The notch always keeps the clean MD3 theme/wallpaper
    /// colors, so only the display output shifts.
    pub blue_light: Signal<bool>,
    pub blue_light_temp: Signal<f32>,
    /// Top bar width as a fraction of the output width (0.50-1.00).
    pub bar_width_ratio: Signal<f32>,
    /// Top bar height in pixels (16-64).
    pub bar_height: Signal<f32>,
    /// Live clock/date text (`08:57 AM · Mon, 28 Dec`) shared by the notch header.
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
    /// Whether the lock screen is active. Backed by a JSON file under
    /// `$XDG_RUNTIME_DIR` so a shell reload or crash re-locks, as
    /// `ext-session-lock-v1` expects.
    pub locked: RwSignal<bool>,
    /// Lock screen module toggles (media row, power tiles, clock above card).
    pub lock_show_media: Signal<bool>,
    pub lock_show_power_actions: Signal<bool>,
    pub lock_show_clock: Signal<bool>,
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
        custom_accent: bool,
        blur: f32,
        notch_opacity: f32,
        background_opacity: f32,
        high_contrast: bool,
        reduce_motion: bool,
        night_light: bool,
        night_light_temp: f32,
        bar_width_ratio: f32,
        bar_height: f32,
        locked: Signal<bool>,
        lock: LockPrefs,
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
            custom_accent: cx.signal(custom_accent),
            blur: cx.signal(blur),
            opacity: cx.signal(notch_opacity),
            background_opacity: cx.signal(background_opacity),
            high_contrast: cx.signal(high_contrast),
            reduce_motion: cx.signal(reduce_motion),
            use_wallpaper: cx.signal(wallpaper_mode == WallpaperMode::Extract),
            // Night Light is restored from the persisted config so a toggle or
            // temperature change survives a shell reload, not just this session.
            blue_light: cx.signal(night_light),
            blue_light_temp: cx.signal({
                let kelvin = if night_light_temp.is_finite() {
                    night_light_temp
                } else {
                    NIGHT_LIGHT_DEFAULT_KELVIN
                };
                kelvin.clamp(NIGHT_LIGHT_MIN_KELVIN, NIGHT_LIGHT_MAX_KELVIN)
            }),
            bar_width_ratio: cx.signal(bar_width_ratio.clamp(0.50, 1.00)),
            bar_height: cx.signal(bar_height.round().clamp(16.0, 64.0)),
            clock_date,
            battery,
            volume,
            network: network_status,
            bluetooth: bluetooth_on,
            media_title,
            media_artist,
            locked,
            lock_show_media: cx.signal(lock.show_media),
            lock_show_power_actions: cx.signal(lock.show_power_actions),
            lock_show_clock: cx.signal(lock.show_clock),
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
            let accent = if signals.custom_accent.get() {
                signals.accent.get()
            } else {
                None
            };
            let mut theme = build_theme(
                &signals.theme.get(),
                extracted.as_ref(),
                accent.as_deref(),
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
            // Night Light no longer tints the notch palette: it drives the
            // display gamma through an external daemon (see the effect below),
            // so the notch keeps the clean MD3 theme/wallpaper colors.
            theme
        });

        // Night Light drives the display gamma through the compositor's
        // `wlr-gamma-control-unstable-v1` protocol, which is the path that
        // actually works on Wayland/Niri: a spawned daemon can be refused the
        // output's gamma (or never pick it up at all), while the protocol is
        // owned by the shell and re-applies after a compositor reload.
        //
        // `cx.night_light` is reactive, so this effect only has to keep the
        // requested temperature in sync and log what happened; the protocol
        // layer handles reconnection and reports an unsupported compositor once.
        let night_light_state = Rc::new(RefCell::new(NightLightState::default()));
        let night_light_effect = Rc::clone(&night_light_state);
        let blue_light = signals.blue_light.clone();
        let blue_light_temp = signals.blue_light_temp.clone();
        // The native protocol path is preferred; setting this env var to
        // "daemon" falls back to spawning hyprsunset/gammastep/wlsunset for
        // compositors without gamma control.
        let backend =
            std::env::var("NALKOVE_NIGHT_LIGHT_BACKEND").unwrap_or_else(|_| "native".to_owned());
        cx.night_light(move || {
            if !blue_light.get() {
                None
            } else {
                Some(
                    blue_light_temp
                        .get()
                        .clamp(NIGHT_LIGHT_MIN_KELVIN, NIGHT_LIGHT_MAX_KELVIN)
                        as u32,
                )
            }
        });
        cx.effect(move || {
            let on = blue_light.get();
            let kelvin = blue_light_temp
                .get()
                .clamp(NIGHT_LIGHT_MIN_KELVIN, NIGHT_LIGHT_MAX_KELVIN);
            let mut state = night_light_effect.borrow_mut();
            if !on {
                if state.kelvin.is_some() || state.daemon.is_some() {
                    eprintln!("[night-light] disabled; restoring 6500K gamma");
                }
                stop_gamma(&mut state);
                state.native = false;
                return;
            }
            let changed = state
                .kelvin
                .map(|current| (current - kelvin).abs() >= 100.0)
                .unwrap_or(true);
            let live = match state.daemon.as_mut() {
                Some(NightLightDaemon::Child(child)) => child.try_wait().ok().flatten().is_none(),
                Some(NightLightDaemon::OneShot) => true,
                None => false,
            };
            if state.native && !changed {
                return;
            }
            if backend == "daemon" {
                state.native = false;
                if live && !changed {
                    return;
                }
                stop_gamma(&mut state);
                match spawn_gamma(kelvin) {
                    Some(daemon) => {
                        state.daemon = Some(daemon);
                        state.kelvin = Some(kelvin);
                        eprintln!("[night-light] daemon backend: {kelvin:.0}K");
                    }
                    None => eprintln!(
                        "[night-light] on but no gamma daemon found \
                         (wanted hyprsunset, gammastep or wlsunset)"
                    ),
                }
                return;
            }
            // Native path: the protocol layer owns the gamma, so only the
            // requested temperature is tracked here for change detection.
            stop_gamma(&mut state);
            state.native = true;
            state.kelvin = Some(kelvin);
            eprintln!(
                "[night-light] applied via wlr-gamma-control at {kelvin:.0}K \
                 (NALKOVE_NIGHT_LIGHT_BACKEND=daemon for the spawn fallback)"
            );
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
