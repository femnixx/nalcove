//! Hoisted appearance signals: the single source of truth for the notch's
//! live theme, polarity, tone, blur, contrast, motion and wallpaper state.
//! Created once at the root `cx` in `main.rs` and passed down to the notch
//! window and the settings tab so every appearance control updates the notch
//! on the next frame with zero `cx.effect` loops.

use std::path::PathBuf;

use crabshell_reactive::{Memo, Signal};
use crabshell_ui::{Color, Cx, Spring, Transition};

use crate::theme::{build_theme, Palette, Polarity, Tone, Theme, WallpaperMode, spring as base_spring};

/// `~/.config/notch-niri/wallpaper`: the path last applied by the wallpaper
/// tab or by `swww`/`swaybg` directly. The settings wallpaper-path field
/// binds to this so it always reflects the live desktop background.
fn wallpaper_state_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|h| format!("{}/.config", h.display()).into())
        })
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
    pub high_contrast: Signal<bool>,
    pub reduce_motion: Signal<bool>,
    pub use_wallpaper: Signal<bool>,
    /// Blue light protection: reduces blue channel to shift the notch toward
    /// a warmer amber tone at night. `blue_light_temp` is the intensity (0-1).
    pub blue_light: Signal<bool>,
    pub blue_light_temp: Signal<f32>,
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
        high_contrast: bool,
        reduce_motion: bool,
    ) -> Self {
        let wallpaper_path = if wallpaper_path.is_empty() {
            persisted_wallpaper_path()
        } else {
            wallpaper_path.to_owned()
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
            high_contrast: cx.signal(high_contrast),
            reduce_motion: cx.signal(reduce_motion),
            use_wallpaper: cx.signal(wallpaper_mode == WallpaperMode::Extract),
            blue_light: cx.signal(false),
            blue_light_temp: cx.signal(0.5),
        };

        let wallpaper_palette = cx.memo(move || {
            if signals.wallpaper_mode.get() == WallpaperMode::Extract
                && !signals.wallpaper_path.get().is_empty()
            {
                crate::theme::wallpaper_palette(std::path::Path::new(
                    &signals.wallpaper_path.get(),
                ))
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
