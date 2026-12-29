//! Theme constants, fonts and styles for the nalcove notch (ported from
//! `Theme.qml`). The lock screen consumes these tokens through
//! `lockscreen.rs`; this crate is notch + peek + lock.

#![allow(dead_code)]

use crabshell::prelude::*;

// ---- Core palette (glossy macOS dark) ----
pub const OBSIDIAN: Color = Color::hex("#0C0C0F");
pub const SURFACE: Color = Color::hex("#141418");
pub const SURFACE_LITE: Color = Color::hex("#1B1B20");
pub const CARD_LIFT: Color = Color::hex("#141419");
pub const TRACK: Color = Color::hex("#242429");
pub const RIM_LIGHT: Color = Color::hex("#3A3A42");
pub const TEXT: Color = Color::hex("#F2F2F5");
pub const ACCENT: Color = Color::hex("#A78BFA");
// Font Awesome glyph names used by mute toggles.
pub const ICON_SPEAKER: &str = "volume_up";
pub const ICON_SPEAKER_MUTED: &str = "volume_off";
pub const ICON_MICROPHONE: &str = "mic";
pub const ICON_MICROPHONE_MUTED: &str = "mic_off";

// ---- Geometry ----
pub const PILL_W: f32 = 290.0;
pub const PILL_H: f32 = 38.0;
pub const PEEK_W: f32 = 495.0;
pub const PEEK_H: f32 = 158.0;
// Peek (state 1) body layout: media column | calendar column, with the
// media title ellipsized so a long track title never runs into the calendar.
pub const PEEK_BODY_W: f32 = PEEK_W - 36.0;
pub const PEEK_MEDIA_W: f32 = 216.0;
pub const PEEK_CALENDAR_W: f32 = 202.0;
pub const PEEK_GAP: f32 = 16.0;
pub const PEEK_MEDIA_TEXT_W: f32 = PEEK_MEDIA_W - 82.0 - 12.0;
pub const RADIUS_EXPANDED: f32 = 20.0;
pub const RADIUS_COLLAPSED: f32 = 16.0;
pub const RADIUS_BODY: f32 = 18.0;
pub const FLARE: f32 = 12.0;

// State 2 (expanded hub) geometry. The hub is 1040 wide; the body is the
// shared tab budget. The monitor inspector scrolls internally, so the body
// stays compact instead of growing to fit its content.
pub const HUB_W: f32 = 1040.0;
pub const HUB_BODY_H: f32 = 304.0;
pub const HUB_BODY_PAD_BOTTOM: f32 = 12.0;
// Header spacing: asymmetric vertical padding, roomy chips and a clear gap
// between the primary and More rows. `header_h` in `notch.rs` and the header
// widget in `header.rs` share these constants so neither clips the other.
pub const HEADER_PAD_TOP: u32 = 9;
pub const HEADER_PAD_BOTTOM: u32 = 7;
pub const HEADER_ROW_GAP: u32 = 7;
pub const TAB_PILL_PAD_Y: u32 = 6;
pub const TAB_PILL_PAD_X: u32 = 10;
pub const TAB_PILL_ICON_SIZE: f32 = 16.0;
pub const TAB_PILL_ICON_LABEL_GAP: u32 = 4;
pub const TAB_PILL_LABEL_LINE_H: f32 = 12.0;
/// Content (icon + gap + label) plus 6px vertical padding on both sides.
pub const TAB_PILL_H: f32 = (TAB_PILL_PAD_Y * 2) as f32
    + TAB_PILL_ICON_SIZE
    + TAB_PILL_ICON_LABEL_GAP as f32
    + TAB_PILL_LABEL_LINE_H;
pub const HEADER_H_COLLAPSED: f32 = HEADER_PAD_TOP as f32 + TAB_PILL_H + HEADER_PAD_BOTTOM as f32;
pub const HEADER_H: f32 = HEADER_H_COLLAPSED + HEADER_ROW_GAP as f32 + TAB_PILL_H;
pub const HUB_H: f32 = HEADER_H + HUB_BODY_H;
pub const STATE2_H: f32 = HUB_H;
// Outer padding inside the tab body, applied to every tab card.
pub const OUTER_PADDING: f32 = 12.0;

// ---- M3 spacing scale (4dp/8dp grid) ----
pub const SPACE_XXS: f32 = 2.0;
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;
pub const SPACE_XXL: f32 = 32.0;

// ---- M3 viewport & card geometry ----
pub const TAB_MARGIN_X: f32 = 24.0;
pub const TAB_MARGIN_TOP: f32 = 6.0;
pub const TAB_MARGIN_BOTTOM: f32 = 14.0;
pub const TAB_CONTENT_W: f32 = EXPANDED_W - (TAB_MARGIN_X * 2.0);
pub const TAB_CONTENT_H: f32 = EXPANDED_H - TAB_MARGIN_TOP - TAB_MARGIN_BOTTOM;
pub const PANE_GAP: f32 = SPACE_MD;
pub const CARD_PADDING: f32 = SPACE_LG;
pub const CARD_PADDING_COMPACT: f32 = SPACE_MD;

// ---- M3 shape scale ----
pub const RADIUS_XS: f32 = 4.0;
pub const RADIUS_SM: f32 = 8.0;
pub const RADIUS_MD: f32 = 12.0;
pub const RADIUS_LG: f32 = 16.0;
pub const RADIUS_XL: f32 = 20.0;
pub const RADIUS_PILL: f32 = 999.0;

pub const fn concentric(outer: f32, inset: f32) -> f32 {
    (outer - inset).max(0.0)
}
// ---- M3 component sizing ----
pub const PILL_BTN_H: f32 = 32.0;
pub const INPUT_H: f32 = 36.0;
pub const LIST_ROW_H: f32 = 46.0;
pub const ICON_BTN_SIZE: f32 = 28.0;

// Backward-compatible aliases used by the header and tab modules.
pub const EXPANDED_W: f32 = HUB_W;
pub const EXPANDED_H: f32 = HUB_BODY_H;

/// Extra room around the largest shape for its shadow, and the fixed window
/// size (width is the full output; height leaves a bottom shadow margin).
pub const MARGIN: f32 = 56.0;
pub const WIN_W: f32 = PEEK_W + 2.0 * MARGIN;
pub const WIN_H: f32 = PEEK_H + MARGIN;

// ---- Fonts ----
pub const UI_FONT: &str = "Google Sans Flex";
pub const DISPLAY_FONT: &str = "Space Grotesk";
pub const ICON_FONT: &str = "Material Symbols Rounded";

/// Compatibility aliases used by the Settings tab.
pub const FONT_ICON: Font = Font::new(ICON_FONT, 11.0);
pub const WINDOW_W: f32 = HUB_W;
pub const RADIUS: f32 = RADIUS_EXPANDED;

// ---- Motion ----
pub const HOVER_GRACE_MS: u64 = 220;

pub fn spring() -> Spring {
    Spring::new(500.0, 0.9)
}

pub fn fade_in() -> Transition {
    Transition::new(220).delay(70).easing(Easing::OutCubic)
}

pub fn fade_out() -> Transition {
    Transition::new(90).easing(Easing::OutQuad)
}

/// Cross-fade a value between 0.0 (off) and 1.0 (on) following `on`.
pub fn fade(cx: &Cx, on: impl Fn() -> bool + Copy + 'static) -> ReadSignal<f32> {
    cx.animate(
        move || if on() { 1.0 } else { 0.0 },
        move || if on() { fade_in() } else { fade_out() },
    )
}

pub const ROOT: Style = Style::new().color(TEXT).font(Font::new(UI_FONT, 13.0));

/// Transparent root style: nothing paints outside the notch so
/// `mask_content(true)` tightly hugs the drawn shape.
pub const TRANSPARENT: Style = Style::new();

pub const PILL: Style = Style::new()
    .background(SURFACE)
    .color(TEXT)
    .font(Font::new(UI_FONT, 13.0));

pub const PEEK: Style = Style::new()
    .background(OBSIDIAN)
    .color(TEXT)
    .font(Font::new(UI_FONT, 13.0));

/// A chip-style pill used for the Nook / Tray mode toggles.
pub const CHIP: Style = Style::new()
    .background(SURFACE_LITE)
    .color(TEXT)
    .font(Font::new(UI_FONT, 11.0))
    .radius(RADIUS_MD);

pub const CHIP_ACTIVE: Style = CHIP.background(Color::hex("#1E1E22")).color(TEXT);

/// A small badge (workspace / media icon).
pub const BADGE: Style = Style::new()
    .background(Color::hex("#1A1A1E"))
    .border(1.0, RIM_LIGHT)
    .radius(RADIUS_SM);

pub const ICON: Font = Font::new(ICON_FONT, 10.0);

/// A text run in the UI font.
pub fn text(size: f32) -> Font {
    Font::new(UI_FONT, size)
}

/// A bold text run in the UI font.
pub fn text_bold(size: f32) -> Font {
    Font::new(UI_FONT, size).weight(700)
}

/// A display/clock digit run using the display font with tabular numerals.
pub fn text_display(size: f32) -> Font {
    Font::new(DISPLAY_FONT, size)
        .weight(700)
        .features(&[FontFeature::TABULAR_NUMBERS])
}

/// An icon glyph in the icon font.
pub fn icon(size: f32) -> Font {
    Font::new(ICON_FONT, size)
}

// ---- M3 type scale helpers ----
pub fn type_display_large() -> Font {
    text_bold(32.0)
}
pub fn type_display_small() -> Font {
    text_bold(32.0)
}
pub fn type_headline_small() -> Font {
    text_bold(20.0)
}
pub fn type_title_medium() -> Font {
    text_bold(14.0)
}
pub fn type_title_small() -> Font {
    text_bold(12.0)
}
pub fn type_body_medium() -> Font {
    text(12.0)
}
pub fn type_body_small() -> Font {
    text(11.0)
}
pub fn type_label_large() -> Font {
    text_bold(12.0)
}
pub fn type_label_medium() -> Font {
    text_bold(11.0)
}
pub fn type_label_small() -> Font {
    text_bold(10.0)
}

// ---------------------------------------------------------------------------
// Semantic theme tokens, palettes and wallpaper extraction.
//
// The shell chrome (header) and Settings read a single reactive `Theme` so a
// palette change repaints the hub without rebuilding tabs. The palette registry
// and the guards below are pure data/functions so they can be unit tested.

use crabshell_ui::{Color, Font, Style};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

/// The preset used when no explicit palette is configured.
pub const DEFAULT_THEME: &str = "catppuccin-mocha";
/// The last-resort palette used when a wallpaper cannot be read and the
/// selected preset is missing/invalid.
pub const SAFE_THEME: &str = "high-contrast";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    #[default]
    Auto,
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Polarity {
    #[default]
    Normal,
    Inverted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallpaperMode {
    Preset,
    Extract,
}

/// A semantic color set. `accent_text` is always chosen by
/// [`pick_text_on`] so labels stay legible on the accent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub id: String,
    pub name: String,
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

impl Palette {
    fn new(id: String, name: String, colors: [&'static str; 10]) -> Self {
        let bg = Color::parse(colors[0]).expect("palette bg");
        let surface = Color::parse(colors[1]).expect("palette surface");
        let surface_alt = Color::parse(colors[2]).expect("palette surface_alt");
        let border = Color::parse(colors[3]).expect("palette border");
        let text = Color::parse(colors[4]).expect("palette text");
        let text_muted = Color::parse(colors[5]).expect("palette text_muted");
        let accent = Color::parse(colors[6]).expect("palette accent");
        let accent_text = pick_text_on(accent);
        let success = Color::parse(colors[7]).expect("palette success");
        let warning = Color::parse(colors[8]).expect("palette warning");
        let danger = Color::parse(colors[9]).expect("palette danger");
        Palette {
            id,
            name,
            bg,
            surface,
            surface_alt,
            border,
            text,
            text_muted,
            accent,
            accent_text,
            success,
            warning,
            danger,
        }
    }
}

pub struct PaletteSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub colors: [&'static str; 10],
}

/// Built-in registry: Catppuccin (4), Gruvbox Dark, Tokyo Night (2), Nord,
/// Dracula, Rose Pine (3), Everforest, Kanagawa, One Dark, Solarized Dark,
/// High-Contrast and Monochrome.
pub const PALETTES: &[PaletteSpec] = &[
    PaletteSpec {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        colors: [
            "#1e1e2e", "#313244", "#45475a", "#585b70", "#cdd6f4", "#a6adc8", "#89b4fa", "#a6e3a1",
            "#f9e2af", "#f38ba8",
        ],
    },
    PaletteSpec {
        id: "catppuccin-macchiato",
        name: "Catppuccin Macchiato",
        colors: [
            "#24273a", "#363a4f", "#4a4d69", "#5b6078", "#cad3f5", "#9ca0b0", "#8aadcf", "#a6da95",
            "#f5a97f", "#f38ba8",
        ],
    },
    PaletteSpec {
        id: "catppuccin-frappe",
        name: "Catppuccin Frappé",
        colors: [
            "#303446", "#444a68", "#555b75", "#6b7095", "#cad3f5", "#a6adc8", "#8aadcf", "#a6e3a1",
            "#f9e2af", "#f38ba8",
        ],
    },
    PaletteSpec {
        id: "catppuccin-latte",
        name: "Catppuccin Latte",
        colors: [
            "#eff1f5", "#ccd0da", "#b8b5c0", "#9ca0b0", "#4c4f69", "#5c5f77", "#8839ef", "#40a02b",
            "#df8e1d", "#d20f39",
        ],
    },
    PaletteSpec {
        id: "gruvbox-dark",
        name: "Gruvbox Dark",
        colors: [
            "#282828", "#3c3836", "#504945", "#665c54", "#ebdbb2", "#a89984", "#fabd2f", "#b8bb26",
            "#fabd2f", "#fb4934",
        ],
    },
    PaletteSpec {
        id: "tokyo-night",
        name: "Tokyo Night",
        colors: [
            "#1a1b26", "#24283b", "#2f334d", "#414868", "#c0caf5", "#8b93c0", "#7aa2f7", "#9ece6a",
            "#e0af68", "#f7768e",
        ],
    },
    PaletteSpec {
        id: "tokyo-night-storm",
        name: "Tokyo Night Storm",
        colors: [
            "#1e2030", "#2a2f45", "#37415e", "#565f89", "#c0caf5", "#8b93c0", "#7aa2f7", "#9ece6a",
            "#e0af68", "#f7768e",
        ],
    },
    PaletteSpec {
        id: "nord",
        name: "Nord",
        colors: [
            "#2e3440", "#3b4252", "#434c5e", "#4c566a", "#d8dee9", "#a6b1c9", "#88c0d0", "#a3be8c",
            "#ebcb8b", "#bf616a",
        ],
    },
    PaletteSpec {
        id: "dracula",
        name: "Dracula",
        colors: [
            "#282a36", "#343746", "#44475a", "#6272a4", "#f8f8f2", "#9b9ad0", "#bd93f9", "#50fa7b",
            "#f1fa8c", "#ff5555",
        ],
    },
    PaletteSpec {
        id: "rose-pine-main",
        name: "Rose Pine Main",
        colors: [
            "#232136", "#2a273f", "#3a3652", "#6e6a86", "#e0def4", "#908caa", "#c4a7e7", "#9ccfd8",
            "#f6c177", "#eb6f92",
        ],
    },
    PaletteSpec {
        id: "rose-pine-moon",
        name: "Rose Pine Moon",
        colors: [
            "#232136", "#2a273f", "#3a3652", "#6e6a86", "#e0def4", "#908caa", "#c4a7e7", "#9ccfd8",
            "#f6c177", "#eb6f92",
        ],
    },
    PaletteSpec {
        id: "rose-pine-dawn",
        name: "Rose Pine Dawn",
        colors: [
            "#f6f1ef", "#e4def4", "#d6d0e8", "#9d7e99", "#575279", "#5f5478", "#d7827e", "#56949d",
            "#b47109", "#b45a70",
        ],
    },
    PaletteSpec {
        id: "everforest",
        name: "Everforest",
        colors: [
            "#2d3536", "#3a4647", "#425049", "#4a5b5a", "#d3c6aa", "#b3b09e", "#a7c080", "#8db1a0",
            "#d69860", "#bd6a6a",
        ],
    },
    PaletteSpec {
        id: "kanagawa",
        name: "Kanagawa",
        colors: [
            "#1f1f28", "#2a2a3a", "#36364a", "#42425a", "#dcd7ca", "#a8a8b8", "#7aa2f7", "#98bb38",
            "#e6c07b", "#e46876",
        ],
    },
    PaletteSpec {
        id: "one-dark",
        name: "One Dark",
        colors: [
            "#282c34", "#2b2f38", "#3a3f4b", "#565c66", "#dfe1e8", "#9aa0ab", "#61afef", "#98c379",
            "#e5c07b", "#e06c75",
        ],
    },
    PaletteSpec {
        id: "solarized-dark",
        name: "Solarized Dark",
        colors: [
            "#002b36", "#073642", "#0b4a58", "#265b66", "#839496", "#93a1ad", "#268bd2", "#859900",
            "#b58900", "#dc322f",
        ],
    },
    PaletteSpec {
        id: "high-contrast",
        name: "High Contrast",
        colors: [
            "#000000", "#0a0a0a", "#141414", "#ffffff", "#ffffff", "#ffffff", "#00ffff", "#00ff00",
            "#ffff00", "#ff0000",
        ],
    },
    PaletteSpec {
        id: "monochrome",
        name: "Monochrome",
        colors: [
            "#111111", "#1c1c1c", "#262626", "#3a3a3a", "#f5f5f5", "#a0a0a0", "#ffffff", "#f5f5f5",
            "#f5f5f5", "#f5f5f5",
        ],
    },
];

/// The built-in palette registry, in display order.
pub fn palettes() -> &'static [PaletteSpec] {
    PALETTES
}

/// Looks up a built-in palette by id.
pub fn palette_by_id(id: &str) -> Option<Palette> {
    PALETTES
        .iter()
        .find(|spec| spec.id.eq_ignore_ascii_case(id))
        .map(|spec| Palette::new(spec.id.to_owned(), spec.name.to_owned(), spec.colors))
}

/// The safe fallback used when no preset or wallpaper can be used.
pub fn safe_palette() -> Palette {
    palette_by_id(SAFE_THEME).unwrap_or_else(|| {
        Palette::new(
            SAFE_THEME.to_owned(),
            "High Contrast".to_owned(),
            [
                "#000000", "#0a0a0a", "#141414", "#ffffff", "#ffffff", "#ffffff", "#00ffff",
                "#00ff00", "#ffff00", "#ff0000",
            ],
        )
    })
}

/// Relative luminance (WCAG 2.x) for a color.
pub fn relative_luminance(color: Color) -> f32 {
    let channel = |v: u8| -> f32 {
        let c = v as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

/// WCAG contrast ratio between two colors, in `[1, 21]`.
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (light, dark) = if la >= lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

/// The color (black or white) with the higher contrast against `bg`.
pub fn pick_text_on(bg: Color) -> Color {
    let white = Color::rgb(255, 255, 255);
    let black = Color::rgb(0, 0, 0);
    if contrast_ratio(bg, white) >= contrast_ratio(bg, black) {
        white
    } else {
        black
    }
}

/// Returns `fg` when it meets `min` contrast against `bg`, otherwise the most
/// contrasty text color for `bg`. Used for accent text, badges, scrims and
/// extracted-wallpaper surfaces.
pub fn ensure_contrast(fg: Color, bg: Color, min: f32) -> Color {
    if contrast_ratio(fg, bg) >= min {
        fg
    } else {
        pick_text_on(bg)
    }
}

/// A muted, non-accent color for inactive tracks. It mixes `surface_alt` and
/// `border`, then lifts or lowers that mix until it clears 3:1 against the
/// palette background, so inactive controls stay visible without colliding
/// with the accent or the text.
pub fn muted_track(palette: &Palette) -> Color {
    let base = mix(palette.surface_alt, palette.border, 0.5);
    if contrast_ratio(base, palette.bg) >= 3.0 {
        return base;
    }
    // The base mix can be too low-contrast on light themes (a border is often
    // under 3:1 there), so blend toward the foreground text, which always has
    // strong contrast, until the track clears 3:1.
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        let candidate = mix(palette.bg, palette.text, mid);
        if contrast_ratio(candidate, palette.bg) >= 3.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    mix(palette.bg, palette.text, hi)
}

fn to_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

pub(crate) fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::rgb(
        to_u8(a.r as f32 + (b.r as f32 - a.r as f32) * t),
        to_u8(a.g as f32 + (b.g as f32 - a.g as f32) * t),
        to_u8(a.b as f32 + (b.b as f32 - a.b as f32) * t),
    )
}

/// Blends `overlay` over `base` by `amount` (0 = base, 1 = overlay).
///
/// Theme modules use this to derive hover/pressed/selection colors from the
/// active palette instead of hardcoding hex values.
pub(crate) fn tint(base: Color, overlay: Color, amount: f32) -> Color {
    mix(base, overlay, amount)
}

/// Applies an alpha channel to a token color, keeping its hue/saturation.
pub(crate) fn with_alpha(color: Color, alpha: u8) -> Color {
    Color::rgba(color.r, color.g, color.b, alpha)
}

pub(crate) fn shade(color: Color, factor: f32) -> Color {
    if factor >= 0.0 {
        mix(color, Color::rgb(255, 255, 255), factor)
    } else {
        mix(color, Color::rgb(0, 0, 0), -factor)
    }
}

fn saturation(color: Color) -> f32 {
    let max = color.r.max(color.g).max(color.b) as f32 / 255.0;
    let min = color.r.min(color.g).min(color.b) as f32 / 255.0;
    if max <= 0.0 { 0.0 } else { (max - min) / max }
}

/// A theme: a palette plus the shell's non-color tokens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub palette: Palette,
    pub radius: f32,
    pub blur: f32,
    /// Native background opacity (0.55-1.00) applied to the translucent chrome
    /// fills. When `high_contrast` is on the effective floor is 0.95.
    pub background_opacity: f32,
    pub notch_opacity: f32,
    pub high_contrast: bool,
    pub reduced_motion: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::from_palette(DEFAULT_THEME)
    }
}

impl Theme {
    pub fn from_palette(id: &str) -> Self {
        let palette = palette_by_id(id).unwrap_or_else(safe_palette);
        Theme {
            palette,
            radius: 20.0,
            blur: 0.0,
            background_opacity: 0.86,
            notch_opacity: 0.86,
            high_contrast: false,
            reduced_motion: false,
        }
    }

    pub fn with_palette(palette: Palette) -> Self {
        Theme {
            palette,
            ..Self::default()
        }
    }

    /// Replaces the accent and recomputes `accent_text` for legibility.
    pub fn with_accent(mut self, accent: Color) -> Self {
        let mut palette = self.palette;
        palette.accent = accent;
        palette.accent_text = pick_text_on(accent);
        self.palette = palette;
        self
    }

    /// Applies the user's tone/polarity choice. When `Light` is requested,
    /// prefers a light preset from the registry over inverting a dark one, so
    /// light mode uses properly designed light palettes rather than a crude
    /// inversion. Falls back to inversion when no light preset matches.
    pub fn with_tone(mut self, tone: Tone, polarity: Polarity) -> Self {
        let mut palette = self.palette;
        let dark = relative_luminance(palette.bg) < 0.40;
        let want_dark = match tone {
            Tone::Auto => dark,
            Tone::Dark => true,
            Tone::Light => false,
        };
        if tone == Tone::Light && dark {
            // Prefer a light preset from the registry over inverting a dark palette.
            if let Some(light) = PALETTES
                .iter()
                .find(|spec| {
                    relative_luminance(Color::parse(spec.colors[0]).unwrap_or(Color::rgb(0, 0, 0)))
                        >= 0.40
                })
                .map(|spec| Palette::new(spec.id.to_owned(), spec.name.to_owned(), spec.colors))
            {
                palette = light;
            } else if polarity == Polarity::Inverted || dark != want_dark {
                palette = invert_palette(&palette);
            }
        } else if dark != want_dark || polarity == Polarity::Inverted {
            palette = invert_palette(&palette);
        }
        self.palette = palette;
        self
    }

    pub fn with_high_contrast(mut self, enabled: bool) -> Self {
        if !enabled {
            return self;
        }
        let mut palette = self.palette;
        palette.text = pick_text_on(palette.bg);
        palette.text_muted = ensure_contrast(mix(palette.text, palette.bg, 0.45), palette.bg, 4.5);
        palette.border = ensure_contrast(mix(palette.text, palette.bg, 0.70), palette.bg, 3.0);
        palette.surface = palette.bg;
        palette.surface_alt = mix(palette.bg, palette.text, 0.06);
        self.palette = palette;
        self
    }

    /// Applies WCAG >=4.5:1 guards across text tokens.
    pub fn with_guards(mut self) -> Self {
        let hc = self.high_contrast;
        self = self.with_high_contrast(hc);
        let mut palette = self.palette;
        palette.text_muted = ensure_contrast(palette.text_muted, palette.bg, 4.5);
        palette.text = ensure_contrast(palette.text, palette.bg, 4.5);
        self.palette = palette;
        self
    }

    /// Dimming fill for full-screen overlays such as the lock screen. It
    /// follows the palette's polarity (dark on dark themes, light on light
    /// themes, including wallpaper-extracted palettes) so the palette text
    /// color always stays legible over it.
    pub fn scrim(&self, alpha: f32) -> Color {
        let alpha = alpha.clamp(0.0, 1.0);
        with_alpha(self.palette.bg, (alpha * 255.0).round() as u8)
    }

    /// The color for text/icons drawn on the accent.
    pub fn on_accent(&self) -> Color {
        self.palette.accent_text
    }
}

// ---------------------------------------------------------------------------
// Material 3 tonal surface roles + glassy chrome
// ---------------------------------------------------------------------------
//
// The palette is a compact 10-slot set, so the higher M3 tonal roles are
// derived from it (mixing toward `text` for surface containers, toward
// `accent` for the secondary container) and the on-colors are picked for
// contrast. `notch_fill` and the specular rim keep the outer chrome translucent
// so Niri's `background-effect` blur shows through.

impl Theme {
    /// `surface_container_lowest`: lowest-emphasis container.
    pub fn surface_container_lowest(&self) -> Color {
        mix(self.palette.surface, self.palette.text, 0.02)
    }

    /// `surface_container_low`: low-emphasis container.
    pub fn surface_container_low(&self) -> Color {
        mix(self.palette.surface, self.palette.text, 0.04)
    }

    /// `surface_container`: tonal surface one step above `surface`.
    pub fn surface_container(&self) -> Color {
        mix(self.palette.surface, self.palette.text, 0.06)
    }

    /// `surface_container_high`: elevated surface for dashboard/tab cards.
    pub fn surface_container_high(&self) -> Color {
        mix(self.palette.surface, self.palette.text, 0.11)
    }

    /// `surface_container_highest`: recessed controls, sliders, inputs.
    pub fn surface_container_highest(&self) -> Color {
        mix(self.palette.surface, self.palette.text, 0.17)
    }

    /// `secondary_container`: tonal accent container for active pills/items.
    pub fn secondary_container(&self) -> Color {
        mix(self.palette.bg, self.palette.accent, 0.22)
    }

    /// `on_secondary_container`: text/icons on [`Theme::secondary_container`].
    pub fn on_secondary_container(&self) -> Color {
        ensure_contrast(self.palette.text, self.secondary_container(), 4.5)
    }

    /// `primary`: the M3 primary color, aliased to the accent for tonal
    /// pill buttons and active fills.
    pub fn primary(&self) -> Color {
        self.palette.accent
    }

    /// `on_primary`: text/icons on [`Theme::primary`].
    pub fn on_primary(&self) -> Color {
        ensure_contrast(self.palette.text, self.primary(), 4.5)
    }

    /// `primary_container`: tonal container for primary emphasis.
    pub fn primary_container(&self) -> Color {
        mix(self.palette.bg, self.palette.accent, 0.14)
    }

    /// `on_primary_container`: text/icons on [`Theme::primary_container`].
    pub fn on_primary_container(&self) -> Color {
        ensure_contrast(self.palette.text, self.primary_container(), 4.5)
    }

    /// `error_container`: tonal container for destructive actions and errors.
    pub fn error_container(&self) -> Color {
        mix(self.palette.bg, self.palette.danger, 0.22)
    }

    /// `on_error_container`: text/icons on [`Theme::error_container`].
    pub fn on_error_container(&self) -> Color {
        ensure_contrast(self.palette.text, self.error_container(), 4.5)
    }

    /// Muted text lifted to at least 4.5:1 on `bg`, for unselected pills and
    /// secondary labels that sit on a tinted surface.
    pub fn muted_on(&self, bg: Color) -> Color {
        ensure_contrast(self.palette.text_muted, bg, 4.5)
    }

    /// Effective background opacity, clamped to the accessible contrast floor
    /// when high contrast is enabled.
    pub fn effective_background_opacity(&self) -> f32 {
        let floor = if self.high_contrast { 0.95 } else { 0.0 };
        self.background_opacity.max(floor)
    }

    /// Translucent outer-notch fill at the configured background opacity.
    pub fn notch_fill(&self) -> Color {
        let a = (self.notch_opacity * 255.0).round().clamp(0.0, 255.0) as u8;
        with_alpha(self.surface_container(), a)
    }

    /// Translucent raised-card fill, slightly more opaque than the base so
    /// nested controls stand out.
    pub fn card_fill(&self) -> Color {
        let base = (self.effective_background_opacity() + 0.05).min(1.0);
        with_alpha(self.surface_container_high(), (base * 255.0).round() as u8)
    }

    /// Translucent recessed control fill, slightly more opaque than the base.
    pub fn control_fill(&self) -> Color {
        let base = (self.effective_background_opacity() + 0.05).min(1.0);
        with_alpha(
            self.surface_container_highest(),
            (base * 255.0).round() as u8,
        )
    }

    /// Subtle specular rim for the outer notch / elevated active pills:
    /// a faint light (dark theme) or dark (light theme) 1px inner stroke.
    pub fn specular_rim(&self) -> Color {
        let dark = relative_luminance(self.palette.bg) < 0.40;
        if dark {
            Color::rgba(255, 255, 255, 41)
        } else {
            Color::rgba(255, 255, 255, 140)
        }
    }

    /// Whether the palette is dark (drives specular/schematic direction).
    pub fn is_dark(&self) -> bool {
        relative_luminance(self.palette.bg) < 0.40
    }
}

fn invert_palette(palette: &Palette) -> Palette {
    let mut inverted = palette.clone();
    std::mem::swap(&mut inverted.bg, &mut inverted.text);
    std::mem::swap(&mut inverted.surface, &mut inverted.surface_alt);
    inverted.border = palette.text_muted;
    inverted.text_muted = ensure_contrast(mix(inverted.bg, inverted.text, 0.45), inverted.bg, 4.5);
    inverted.accent_text = pick_text_on(inverted.accent);
    inverted
}

/// Builds a theme from a preset id, optional wallpaper palette, accent
/// override, tone/polarity and the high-contrast guard.
pub fn build_theme(
    preset: &str,
    wallpaper: Option<&Palette>,
    accent: Option<&str>,
    tone: Tone,
    polarity: Polarity,
    high_contrast: bool,
) -> Theme {
    let base = wallpaper
        .cloned()
        .unwrap_or_else(|| palette_by_id(preset).unwrap_or_else(safe_palette));
    let mut theme = Theme::with_palette(base);
    if let Some(hex) = accent
        && let Some(accent) = Color::parse(hex)
    {
        theme = theme.with_accent(accent);
    }
    theme = theme.with_tone(tone, polarity);
    theme.with_high_contrast(high_contrast)
}

// ---------------------------------------------------------------------------
// Wallpaper palette extraction and disk cache.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CacheEntry {
    pub mtime: u64,
    pub palette: Palette,
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(std::env::home_dir)
}

/// `~/.cache/nalcove/wallpaper-palettes.json`
pub fn wallpaper_cache_path() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".cache")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("nalcove/wallpaper-palettes.json")
}

pub fn load_wallpaper_cache() -> HashMap<String, CacheEntry> {
    let text = std::fs::read_to_string(wallpaper_cache_path()).ok();
    serde_json::from_str(&text.unwrap_or_default()).unwrap_or_default()
}

pub fn save_wallpaper_cache(cache: &HashMap<String, CacheEntry>) -> std::io::Result<()> {
    let path = wallpaper_cache_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(cache).map_err(std::io::Error::other)?;
    atomic_write(&path, text.as_bytes())
}

fn mtime(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Extracts the most useful palette from a wallpaper, using the disk cache
/// when the file has not changed. Returns `None` (and leaves the cache
/// untouched) when the image cannot be decoded.
pub fn wallpaper_palette(path: &Path) -> Option<Palette> {
    let key = path.to_string_lossy().to_string();
    let mut cache = load_wallpaper_cache();
    if let Some(entry) = cache.get(&key)
        && entry.mtime == mtime(path)
    {
        return Some(entry.palette.clone());
    }
    let palette = extract_wallpaper_palette(path)?;
    cache.insert(
        key,
        CacheEntry {
            mtime: mtime(path),
            palette: palette.clone(),
        },
    );
    let _ = save_wallpaper_cache(&cache);
    Some(palette)
}

/// Decodes PNG (8-bit RGB/RGBA/gray) and JPEG into RGBA pixels. Other
/// formats return `None` so the caller falls back to the preset.
fn decode_pixels(path: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let bytes = std::fs::read(path).ok()?;
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => decode_png(&bytes),
        "jpg" | "jpeg" => decode_jpeg(&bytes),
        _ => None,
    }
}

#[allow(clippy::chunks_exact_to_as_chunks)]
fn decode_png(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let (width, height) = (reader.info().width, reader.info().height);
    let size = reader.output_buffer_size()?;
    let mut buf = vec![0u8; size];
    let info = reader.next_frame(&mut buf).ok()?;
    let channels = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        _ => return None,
    };
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    match channels {
        4 => rgba.extend_from_slice(&buf),
        3 => {
            for chunk in buf.chunks_exact(3) {
                rgba.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
        }
        2 => {
            for chunk in buf.chunks_exact(2) {
                rgba.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
        }
        _ => {
            for &v in &buf {
                rgba.extend_from_slice(&[v, v, v, 255]);
            }
        }
    }
    Some((rgba, width, height))
}

#[allow(clippy::chunks_exact_to_as_chunks)]
fn decode_jpeg(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(bytes));
    let info = decoder.info()?.clone();
    let (width, height) = (info.width as u32, info.height as u32);
    let rgb = decoder.decode().ok()?;
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for chunk in rgb.chunks_exact(3) {
        rgba.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
    }
    Some((rgba, width, height))
}

pub(crate) fn palette_from_rgba(rgba: &[u8], width: u32, height: u32) -> Option<Palette> {
    if width == 0 || height == 0 {
        return None;
    }
    let len = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if rgba.len() < len {
        return None;
    }
    let step_x = ((width as usize / 96).max(1)) as u32;
    let step_y = ((height as usize / 96).max(1)) as u32;
    type Bucket = (u32, u32, u32, u32);
    let mut buckets: HashMap<(u8, u8, u8), Bucket> = HashMap::new();
    let mut accent: Option<(f32, Color)> = None;
    let mut y = 0u32;
    while y < height {
        let mut x = 0u32;
        while x < width {
            let i = ((y * width + x) * 4) as usize;
            let color = Color::rgb(rgba[i], rgba[i + 1], rgba[i + 2]);
            let key = (color.r / 24, color.g / 24, color.b / 24);
            let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
            entry.0 += 1;
            entry.1 += color.r as u32;
            entry.2 += color.g as u32;
            entry.3 += color.b as u32;
            let score = saturation(color)
                * if relative_luminance(color) > 0.5 {
                    1.0 - relative_luminance(color)
                } else {
                    relative_luminance(color)
                };
            if accent.is_none_or(|(score_, _)| score > score_) {
                accent = Some((score, color));
            }
            x += step_x;
        }
        y += step_y;
    }
    let (_, r, g, b) = buckets.into_iter().max_by_key(|(_, entry)| entry.0)?.1;
    let dominant = Color::rgb(
        (r / 255).min(255) as u8,
        (g / 255).min(255) as u8,
        (b / 255).min(255) as u8,
    );
    let dominant = mix(dominant, Color::rgb(0, 0, 0), 0.0);
    let raw_accent = accent.map(|(_, color)| color).unwrap_or(dominant);
    let bg = if relative_luminance(dominant) > 0.45 {
        shade(dominant, -0.55)
    } else {
        dominant
    };
    let surface = mix(bg, Color::rgb(255, 255, 255), 0.06);
    let surface_alt = mix(bg, Color::rgb(255, 255, 255), 0.13);
    let text = pick_text_on(bg);
    let text_muted = ensure_contrast(mix(text, bg, 0.42), bg, 4.5);
    let accent = if relative_luminance(raw_accent) < 0.12 || relative_luminance(raw_accent) > 0.85 {
        let target = if relative_luminance(dominant) > 0.45 {
            Color::rgb(0, 0, 0)
        } else {
            Color::rgb(255, 255, 255)
        };
        mix(raw_accent, target, 0.35)
    } else {
        raw_accent
    };
    let accent_text = pick_text_on(accent);
    let border = ensure_contrast(mix(text, bg, 0.68), bg, 1.5);
    Some(Palette {
        id: "wallpaper".to_owned(),
        name: "Wallpaper".to_owned(),
        bg,
        surface,
        surface_alt,
        border,
        text,
        text_muted,
        accent,
        accent_text,
        success: Color::rgb(0, 200, 120),
        warning: Color::rgb(250, 190, 80),
        danger: Color::rgb(240, 110, 120),
    })
}

/// Extracts a harmonious palette from a wallpaper, returning `None` when the
/// path is missing or the format is unsupported.
pub fn extract_wallpaper_palette(path: &Path) -> Option<Palette> {
    let (rgba, width, height) = decode_pixels(path)?;
    palette_from_rgba(&rgba, width, height)
}

// ---------------------------------------------------------------------------
// Reactive theme (one live theme per shell owner/output).
// ---------------------------------------------------------------------------

/// Writes `text` to a file atomically (same directory, rename).
pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("settings.json");
    let tmp = parent.join(format!(
        ".{file_name}.tmp.{}.{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("thread")
    ));
    std::fs::write(&tmp, bytes)?;
    let file = std::fs::File::open(&tmp)?;
    file.sync_all()?;
    drop(file);
    match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(err) => {
            let _ = std::fs::remove_file(&tmp);
            Err(err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muted_track_clears_three_to_one_on_every_palette() {
        for spec in PALETTES {
            let palette = Palette::new(spec.id.to_owned(), spec.name.to_owned(), spec.colors);
            let track = muted_track(&palette);
            let ratio = contrast_ratio(track, palette.bg);
            assert!(
                ratio >= 3.0,
                "muted track for {} has {ratio:.2}:1 against bg",
                spec.id
            );
        }
    }
}
