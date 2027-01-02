//! Theme constants, fonts and styles for the nalcove notch (ported from
//! `Theme.qml`). The lock screen consumes these tokens through
//! `lockscreen.rs`; this crate is notch + peek + lock.

#![allow(dead_code)]

use crabshell::prelude::*;

// ---- Core palette (glossy macOS dark) ----
pub const OBSIDIAN: Color = Color::hex("#0D0E11");
pub const SURFACE: Color = Color::hex("#141519");
pub const SURFACE_LITE: Color = Color::hex("#1C1D22");
pub const CARD_LIFT: Color = Color::hex("#1C1D22");
pub const TRACK: Color = Color::hex("#25272E");
pub const RIM_LIGHT: Color = Color::hex("#30323B");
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
pub const BAR_H: f32 = 28.0;
pub const BAR_W: f32 = 1040.0;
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
pub const FLARE: f32 = 16.0;

// State 2 (expanded hub) geometry. The hub body is fixed at 740 wide and
// 470 tall (header + body); the 772 window includes 16dp concave ears on
// each side. The 716dp inner root is the body minus 12dp left/right padding,
// and the rail version budgets 48dp of capsule + 10dp gutter, leaving a
// 658dp net content column. The monitor inspector scrolls internally, so the
// body stays compact instead of growing to fit its content.
pub const HUB_W: f32 = 740.0;
pub const HUB_WINDOW_W: f32 = HUB_W + 2.0 * 16.0;
/// Horizontal pad reserved around the hub panel for its drop shadow.
pub const HUB_SHADOW_PAD: f32 = 18.0;
pub const HUB_WINDOW_W_SHADOW: f32 = HUB_WINDOW_W + 2.0 * HUB_SHADOW_PAD;
pub const HUB_ROOT_W: f32 = HUB_W - 2.0 * RAIL_INSET;
pub const HUB_CONTENT_W: f32 = HUB_W - 2.0 * RAIL_INSET - RAIL_W - RAIL_GAP;
/// Notch hub body has no left rail, so its tabs get the full 716dp root.
pub const HUB_CONTENT_NO_RAIL: f32 = HUB_ROOT_W;
pub const HUB_BODY_H: f32 = 409.0;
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
pub const OUTER_PADDING: f32 = 8.0;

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
pub const TAB_CONTENT_W: f32 = HUB_ROOT_W;
pub const TAB_CONTENT_H: f32 = EXPANDED_H - TAB_MARGIN_TOP - TAB_MARGIN_BOTTOM;
pub const PANE_GAP: f32 = 8.0;
pub const CARD_RADIUS: f32 = 14.0;
pub const CARD_PADDING: f32 = 10.0;
pub const CARD_PADDING_COMPACT: f32 = 10.0;

// Expanded-hub left rail: a 48dp M3 capsule with 6dp inner padding, inset
// 12dp from the hub body and separated from the content by a 10dp gutter.
// The 658dp content budget follows from 740 - 2*12 - 48 - 10.
pub const RAIL_W: f32 = 48.0;
pub const RAIL_PAD: f32 = 6.0;
pub const RAIL_RADIUS: f32 = 16.0;
pub const RAIL_GAP: f32 = 10.0;
pub const RAIL_INSET: f32 = 12.0;
// App-volume and thumbnail cards use the 12dp M3 card padding; their rows are
// budgeted from this so dropdowns/sliders never bleed past the card rim.
pub const APP_CARD_PADDING: f32 = 12.0;
pub const CARD_RADIUS_LG: f32 = 14.0;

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
pub fn type_tab_title() -> Font {
    text_bold(15.0)
}
pub fn type_clock() -> Font {
    text(13.0).weight(600)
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

// ---------------------------------------------------------------------------
// Material You HCT / perceptual tonal ladder.
//
// M3's dynamic color is built on HCT: a hue (h), a chroma budget (c) and a
// perceptual tone (t, CIE L* 0..100). Every role below is produced at an
// exact tone from one seed colour, so adjacent surface containers never collapse
// into muddy slate-on-slate and every on-role is computed against its own fill.
// Lab->sRGB clips by reducing chroma at fixed L* and hue (never by darkening),
// which keeps the ladder's tonal separation intact even for vivid accents.
// ---------------------------------------------------------------------------

const D65_X: f32 = 0.95047;
const D65_Z: f32 = 1.08883;

pub fn srgb_to_lab(color: Color) -> (f32, f32, f32) {
    let linear = |v: u8| -> f32 {
        let c = v as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (linear(color.r), linear(color.g), linear(color.b));
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / D65_X;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / D65_Z;
    let f = |t: f32| -> f32 {
        if t > 0.008856451679 {
            t.cbrt()
        } else {
            7.787037 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

/// Lab -> sRGB with gamut-preserving chroma reduction: lowers chroma (keeping
/// L* and hue) until all three channels are in `[0, 255]`, so the tone of a
/// swatch never drifts when its hue is out of sRGB gamut at that lightness.
fn lab_to_srgb(l: f32, a: f32, b: f32) -> Color {
    let fy = (l + 16.0) / 116.0;
    let finv = |t: f32| -> f32 {
        if t.powi(3) > 0.008856451679 {
            t.powi(3)
        } else {
            (t - 16.0 / 116.0) / 7.787037
        }
    };
    // Linear sRGB at L*=`l` and Lab `(ca, cb)`, before gamma encoding.
    let linear_rgb = |ca: f32, cb: f32| -> (f32, f32, f32) {
        let fx = fy + ca / 500.0;
        let fz = fy - cb / 200.0;
        let (x, y, z) = (finv(fx) * D65_X, finv(fy), finv(fz) * D65_Z);
        (
            3.2404542 * x - 1.5371385 * y - 0.4985314 * z,
            -0.9692660 * x + 1.8760108 * y + 0.0415560 * z,
            0.0556434 * x - 0.2040259 * y + 1.0572252 * z,
        )
    };
    let in_gamut = |(r, g, bl): (f32, f32, f32)| -> bool {
        (0.0..=1.0).contains(&r) && (0.0..=1.0).contains(&g) && (0.0..=1.0).contains(&bl)
    };
    // Reduce chroma at fixed L* and hue until the linear channels fit sRGB.
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let mid = (lo + hi) * 0.5;
        if in_gamut(linear_rgb(a * mid, b * mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (r, g, b) = linear_rgb(a * lo, b * lo);
    let enc = |c: f32| -> f32 {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.0031308 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    };
    Color::rgb(
        (enc(r) * 255.0).round() as u8,
        (enc(g) * 255.0).round() as u8,
        (enc(b) * 255.0).round() as u8,
    )
}

/// Builds a colour at HCT tone `tone` (CIE L* 0..100) with `hue` (degrees) and
/// `chroma` (Lab radius), reducing chroma only as needed to stay in sRGB.
pub fn hct(hue: f32, chroma: f32, tone: f32) -> Color {
    let rad = hue.to_radians();
    let (a, b) = (chroma * rad.cos(), chroma * rad.sin());
    lab_to_srgb(tone.clamp(0.0, 100.0), a, b)
}

/// Extracts the perceptual hue/chroma of `color`, used as the seed for a
/// Material You tonal palette.
pub fn hue_chroma(color: Color) -> (f32, f32) {
    let (_, a, b) = srgb_to_lab(color);
    let chroma = a.hypot(b);
    let hue = if chroma < 0.5 {
        260.0 // neutral seed: a gentle violet-tinted gray ladder
    } else {
        b.atan2(a).rem_euclid(std::f32::consts::TAU).to_degrees()
    };
    (hue, chroma)
}

/// Complete M3 tonal role set generated from one HCT seed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TonalRoles {
    pub surface_container_lowest: Color,
    pub surface: Color,
    pub surface_container_low: Color,
    pub surface_container: Color,
    pub surface_container_high: Color,
    pub surface_container_highest: Color,
    pub on_surface: Color,
    pub on_surface_variant: Color,
    pub outline: Color,
    pub outline_variant: Color,
    pub primary: Color,
    pub on_primary: Color,
    pub primary_container: Color,
    pub on_primary_container: Color,
    pub secondary: Color,
    pub on_secondary: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,
    pub tertiary: Color,
    pub on_tertiary: Color,
    pub tertiary_container: Color,
    pub on_tertiary_container: Color,
    pub error: Color,
    pub on_error: Color,
    pub error_container: Color,
    pub on_error_container: Color,
    pub success: Color,
    pub warning: Color,
}

impl Default for TonalRoles {
    fn default() -> Self {
        Self::generate(Color::hex("#a78bfa"), true)
    }
}

impl TonalRoles {
    /// Generates dark or light tonal roles at the exact M3 ladder tones.
    pub fn generate(seed: Color, dark: bool) -> Self {
        let (hue, seed_chroma) = hue_chroma(seed);
        // Low-chroma neutral surfaces: enough seed hue to feel personal, never
        // muddy. Accents keep a expressive but bounded Lab chroma budget.
        let surface_c = (seed_chroma * 0.10).clamp(0.0, 6.0);
        let accent_c = seed_chroma.clamp(36.0, 52.0);
        let secondary_c = (accent_c * 0.45).clamp(8.0, 26.0);
        let tertiary_hue = (hue + 60.0) % 360.0;
        let tertiary_c = (accent_c * 0.72).clamp(18.0, 42.0);
        let pair =
            |h: f32, c: f32, container: f32, on_container: f32| -> (Color, Color, Color, Color) {
                let fill = hct(h, c, if dark { 80.0 } else { 40.0 });
                let on_fill = hct(h, c * 0.2, if dark { 20.0 } else { 100.0 });
                let cont = hct(h, c * 0.55, container);
                let on_cont = hct(h, c * 0.35, on_container);
                (
                    fill,
                    ensure_contrast(on_fill, fill, 4.5),
                    cont,
                    ensure_contrast(on_cont, cont, 4.5),
                )
            };
        let (primary, on_primary, primary_container, on_primary_container) = pair(
            hue,
            accent_c,
            if dark { 30.0 } else { 90.0 },
            if dark { 90.0 } else { 10.0 },
        );
        let (secondary, on_secondary, secondary_container, on_secondary_container) = pair(
            hue,
            secondary_c,
            if dark { 30.0 } else { 90.0 },
            if dark { 90.0 } else { 10.0 },
        );
        let (tertiary, on_tertiary, tertiary_container, on_tertiary_container) = pair(
            tertiary_hue,
            tertiary_c,
            if dark { 30.0 } else { 90.0 },
            if dark { 90.0 } else { 10.0 },
        );
        let (error, on_error, error_container, on_error_container) = pair(
            25.0,
            42.0,
            if dark { 30.0 } else { 90.0 },
            if dark { 90.0 } else { 10.0 },
        );
        let s = |tone: f32| hct(hue, surface_c, tone);
        let (surface, on_surface, on_surface_variant, outline, outline_variant) = if dark {
            (s(6.0), s(90.0), s(80.0), s(60.0), s(30.0))
        } else {
            (s(98.0), s(10.0), s(30.0), s(50.0), s(80.0))
        };
        TonalRoles {
            surface_container_lowest: s(if dark { 4.0 } else { 100.0 }),
            surface,
            surface_container_low: s(if dark { 10.0 } else { 96.0 }),
            surface_container: s(if dark { 12.0 } else { 94.0 }),
            surface_container_high: s(if dark { 17.0 } else { 92.0 }),
            surface_container_highest: s(if dark { 22.0 } else { 90.0 }),
            on_surface,
            on_surface_variant,
            outline,
            outline_variant,
            primary,
            on_primary,
            primary_container,
            on_primary_container,
            secondary,
            on_secondary,
            secondary_container,
            on_secondary_container,
            tertiary,
            on_tertiary,
            tertiary_container,
            on_tertiary_container,
            error,
            on_error,
            error_container,
            on_error_container,
            success: hct(150.0, 38.0, if dark { 80.0 } else { 40.0 }),
            warning: hct(85.0, 42.0, if dark { 80.0 } else { 40.0 }),
        }
    }

    /// Mirrors every tonal role back onto the compact legacy `Palette` slots
    /// so all tabs and the lock screen consume the same ladder.
    fn into_palette(self, id: String, name: String) -> Palette {
        Palette {
            id,
            name,
            bg: self.surface,
            surface: self.surface_container_low,
            surface_alt: self.surface_container_high,
            border: self.outline_variant,
            text: self.on_surface,
            text_muted: self.on_surface_variant,
            accent: self.primary,
            accent_text: self.on_primary,
            success: self.success,
            warning: self.warning,
            danger: self.error,
            tonal: self,
        }
    }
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
    /// Full M3 tonal ladder derived from this palette's HCT seed.
    #[serde(default)]
    pub tonal: TonalRoles,
}

impl Palette {
    fn new(id: String, name: String, colors: [&'static str; 10]) -> Self {
        let accent = Color::parse(colors[6]).expect("palette accent");
        let dark = relative_luminance(Color::parse(colors[0]).expect("palette bg")) < 0.40;
        // Presets keep their identity but every surface/semantic role is
        // regenerated through the shared HCT ladder from the preset's accent.
        TonalRoles::generate(accent, dark).into_palette(id, name)
    }

    /// Generates a complete Material You palette from a single seed color.
    pub fn from_seed(id: &str, name: &str, seed: Color, dark: bool) -> Self {
        TonalRoles::generate(seed, dark).into_palette(id.to_owned(), name.to_owned())
    }

    /// Regenerates the same palette for the opposite polarity, preserving its
    /// HCT hue/chroma instead of crude channel inversion.
    pub fn retone(&self, dark: bool) -> Self {
        TonalRoles::generate(self.tonal.primary, dark)
            .into_palette(self.id.clone(), self.name.clone())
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

    /// Replaces the HCT seed (custom accent) and regenerates the entire tonal
    /// ladder so surfaces, containers and accents stay harmoniously separated.
    pub fn with_accent(mut self, accent: Color) -> Self {
        let dark = self.is_dark();
        self.palette = Palette::from_seed(&self.palette.id, &self.palette.name, accent, dark);
        self
    }

    /// Applies the user's tone/polarity choice by regenerating the tonal
    /// ladder for the wanted polarity (never crude channel inversion).
    pub fn with_tone(mut self, tone: Tone, polarity: Polarity) -> Self {
        let dark = self.is_dark();
        let mut want_dark = match tone {
            Tone::Auto => dark,
            Tone::Dark => true,
            Tone::Light => false,
        };
        if polarity == Polarity::Inverted {
            want_dark = !want_dark;
        }
        if want_dark != dark {
            self.palette = self.palette.retone(want_dark);
        }
        self
    }

    pub fn with_high_contrast(mut self, enabled: bool) -> Self {
        if !enabled {
            return self;
        }
        let mut palette = self.palette;
        palette.text = ensure_contrast(palette.tonal.on_surface, palette.bg, 4.5);
        palette.text_muted = ensure_contrast(palette.tonal.on_surface_variant, palette.bg, 4.5);
        palette.border = ensure_contrast(palette.tonal.outline, palette.bg, 3.0);
        palette.surface = palette.bg;
        palette.surface_alt = palette.tonal.surface_container_high;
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

    /// Soft elevation shadow color, `alpha` in 0.0-1.0. M3 communicates
    /// depth with tonal shadows; this derives a neutral dark shadow that
    /// reads correctly under both polarities (it sits *under* the surface,
    /// never behind text).
    pub fn shadow(&self, alpha: f32) -> Color {
        let alpha = alpha.clamp(0.0, 1.0);
        with_alpha(Color::rgb(0, 0, 0), (alpha * 255.0).round() as u8)
    }
}

// ---------------------------------------------------------------------------
// Material 3 tonal surface roles + glassy chrome
// ---------------------------------------------------------------------------
//
// All roles come straight from `Palette::tonal`, generated once per seed/polarity
// at fixed HCT tones. `notch_fill` and the specular rim keep the outer chrome
// translucent so Niri's `background-effect` blur shows through.

impl Theme {
    /// `surface_container_lowest`: tone 4 (dark) / 100 (light).
    pub fn surface_container_lowest(&self) -> Color {
        self.palette.tonal.surface_container_lowest
    }

    /// `surface_container_low`: tone 10 (dark) / 96 (light).
    pub fn surface_container_low(&self) -> Color {
        self.palette.tonal.surface_container_low
    }

    /// `surface_container`: tone 12 (dark) / 94 (light).
    pub fn surface_container(&self) -> Color {
        self.palette.tonal.surface_container
    }

    /// `surface_container_high`: tone 17 (dark) / 92 (light).
    pub fn surface_container_high(&self) -> Color {
        self.palette.tonal.surface_container_high
    }

    /// `surface_container_highest`: tone 22 (dark) / 90 (light).
    pub fn surface_container_highest(&self) -> Color {
        self.palette.tonal.surface_container_highest
    }

    /// M3 `on_surface` (tone 90 dark / 10 light).
    pub fn on_surface(&self) -> Color {
        self.palette.tonal.on_surface
    }

    /// M3 `on_surface_variant` (tone 80 dark / 30 light).
    pub fn on_surface_variant(&self) -> Color {
        self.palette.tonal.on_surface_variant
    }

    /// M3 `outline` / `outline_variant`.
    pub fn outline(&self) -> Color {
        self.palette.tonal.outline
    }

    pub fn outline_variant(&self) -> Color {
        self.palette.tonal.outline_variant
    }

    /// `secondary_container`: tonal accent container for active pills/items.
    pub fn secondary_container(&self) -> Color {
        self.palette.tonal.secondary_container
    }

    /// `on_secondary_container`: text/icons on [`Theme::secondary_container`].
    pub fn on_secondary_container(&self) -> Color {
        self.palette.tonal.on_secondary_container
    }

    /// `secondary` and its on-color (muted chroma, same hue).
    pub fn secondary(&self) -> Color {
        self.palette.tonal.secondary
    }

    pub fn on_secondary(&self) -> Color {
        self.palette.tonal.on_secondary
    }

    /// `primary`: tone 80 (dark) / 40 (light).
    pub fn primary(&self) -> Color {
        self.palette.tonal.primary
    }

    /// `on_primary`: tone 20 (dark) / 100 (light).
    pub fn on_primary(&self) -> Color {
        self.palette.tonal.on_primary
    }

    /// `primary_container`: tone 30 (dark) / 90 (light).
    pub fn primary_container(&self) -> Color {
        self.palette.tonal.primary_container
    }

    /// `on_primary_container`: tone 90 (dark) / 10 (light).
    pub fn on_primary_container(&self) -> Color {
        self.palette.tonal.on_primary_container
    }

    /// `tertiary`: analogous hue-shifted role for secondary accents such as
    /// microphone/input sliders.
    pub fn tertiary(&self) -> Color {
        self.palette.tonal.tertiary
    }

    pub fn on_tertiary(&self) -> Color {
        self.palette.tonal.on_tertiary
    }

    pub fn tertiary_container(&self) -> Color {
        self.palette.tonal.tertiary_container
    }

    pub fn on_tertiary_container(&self) -> Color {
        self.palette.tonal.on_tertiary_container
    }

    /// `error_container`: tonal container for destructive actions and errors.
    pub fn error_container(&self) -> Color {
        self.palette.tonal.error_container
    }

    /// `on_error_container`: text/icons on [`Theme::error_container`].
    pub fn on_error_container(&self) -> Color {
        self.palette.tonal.on_error_container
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
        let a = (self.shell_opacity(self.notch_opacity) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8;
        with_alpha(self.surface_container(), a)
    }

    /// "Blurry background" scales a surface's requested opacity down. There is
    /// no compositor blur pass behind these surfaces — Niri blurs only the
    /// backdrop behind a layer surface, i.e. the wallpaper — so the frosted look
    /// is expressed here, as native per-pixel alpha that the compositor blends
    /// over the real desktop, windows included. Leaving the fill fully opaque
    /// would hide the desktop entirely, so `theme.blur > 0` makes room for it.
    fn shell_opacity(&self, opacity: f32) -> f32 {
        if self.blur > 0.0 {
            (opacity * 0.62).clamp(0.0, 1.0)
        } else {
            opacity
        }
    }

    /// Shared 1px card rim from the outline token at low alpha.
    pub fn card_border(&self) -> Color {
        self.palette.border.with_alpha(0.18)
    }

    /// Translucent raised-card fill in the card surface tone, slightly more
    /// opaque than the base so nested controls stand out.
    pub fn card_fill(&self) -> Color {
        let base = (self.effective_background_opacity() + 0.05).min(1.0);
        let base = self.shell_opacity(base);
        with_alpha(self.surface_container(), (base * 255.0).round() as u8)
    }

    /// Translucent hub/bar base fill in the lowest surface tone.
    pub fn hub_surface(&self) -> Color {
        let base = (self.effective_background_opacity() + 0.05).min(1.0);
        let base = self.shell_opacity(base);
        with_alpha(
            self.surface_container_lowest(),
            (base * 255.0).round() as u8,
        )
    }

    /// Translucent recessed control fill, slightly more opaque than the base.
    pub fn control_fill(&self) -> Color {
        let base = (self.effective_background_opacity() + 0.05).min(1.0);
        let base = self.shell_opacity(base);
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
    let mut buckets_all: HashMap<(u8, u8, u8), Bucket> = HashMap::new();
    let mut accent: Option<(f32, Color)> = None;
    let mut y = 0u32;
    while y < height {
        let mut x = 0u32;
        while x < width {
            let i = ((y * width + x) * 4) as usize;
            let color = Color::rgb(rgba[i], rgba[i + 1], rgba[i + 2]);
            let lum = relative_luminance(color);
            let sat = saturation(color);
            let key = (color.r / 24, color.g / 24, color.b / 24);
            let entry = buckets_all.entry(key).or_insert((0, 0, 0, 0));
            entry.0 += 1;
            entry.1 += color.r as u32;
            entry.2 += color.g as u32;
            entry.3 += color.b as u32;
            // Skip dull gray / near-black / near-white pixels for the
            // dominant bucket so wallpapers don't collapse to slate gray.
            if sat >= 0.12 && lum > 0.05 && lum < 0.95 {
                let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
                entry.0 += 1;
                entry.1 += color.r as u32;
                entry.2 += color.g as u32;
                entry.3 += color.b as u32;
            }
            let score = sat * if lum > 0.5 { 1.0 - lum } else { lum };
            if accent.is_none_or(|(score_, _)| score > score_) {
                accent = Some((score, color));
            }
            x += step_x;
        }
        y += step_y;
    }
    let chosen_buckets = if buckets.is_empty() {
        &buckets_all
    } else {
        &buckets
    };
    let (_, r, g, b) = chosen_buckets.iter().max_by_key(|(_, entry)| entry.0)?.1;
    let dominant = Color::rgb(
        (r / 255).min(255) as u8,
        (g / 255).min(255) as u8,
        (b / 255).min(255) as u8,
    );
    // The most saturated representative pixel supplies the HCT hue/chroma
    // seed; the wallpaper's dominant lightness decides dark vs light polarity.
    // Both feed the exact same tonal generator as presets and custom accents.
    // Background/surfaces take the wallpaper's dominant colour; the accent is
    // derived from the same hue but kept expressive rather than dominant, so
    // the two never fight for attention.
    let seed = dominant;
    let dark = relative_luminance(dominant) <= 0.45;
    Some(Palette::from_seed("wallpaper", "Wallpaper", seed, dark))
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

/// CSS custom properties matching Matugen/GTK4 `--md-sys-color-*` naming, so
/// external wallpaper-sync consumers can reuse the exact same tonal ladder.
pub fn m3_css_tokens(theme: &Theme) -> String {
    let t = &theme.palette.tonal;
    let color = |c: Color| format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b);
    format!(
        ":root {{\n\
         \x20 --md-sys-color-surface-container-lowest: {};\n\
         \x20 --md-sys-color-surface: {};\n\
         \x20 --md-sys-color-surface-container-low: {};\n\
         \x20 --md-sys-color-surface-container: {};\n\
         \x20 --md-sys-color-surface-container-high: {};\n\
         \x20 --md-sys-color-surface-container-highest: {};\n\
         \x20 --md-sys-color-on-surface: {};\n\
         \x20 --md-sys-color-on-surface-variant: {};\n\
         \x20 --md-sys-color-outline: {};\n\
         \x20 --md-sys-color-outline-variant: {};\n\
         \x20 --md-sys-color-primary: {};\n\
         \x20 --md-sys-color-on-primary: {};\n\
         \x20 --md-sys-color-primary-container: {};\n\
         \x20 --md-sys-color-on-primary-container: {};\n\
         \x20 --md-sys-color-secondary: {};\n\
         \x20 --md-sys-color-on-secondary: {};\n\
         \x20 --md-sys-color-secondary-container: {};\n\
         \x20 --md-sys-color-on-secondary-container: {};\n\
         \x20 --md-sys-color-tertiary: {};\n\
         \x20 --md-sys-color-on-tertiary: {};\n\
         \x20 --md-sys-color-tertiary-container: {};\n\
         \x20 --md-sys-color-on-tertiary-container: {};\n\
         \x20 --md-sys-color-error: {};\n\
         \x20 --md-sys-color-on-error: {};\n\
         \x20 --md-sys-color-error-container: {};\n\
         \x20 --md-sys-color-on-error-container: {};\n\
         }}\n",
        color(t.surface_container_lowest),
        color(t.surface),
        color(t.surface_container_low),
        color(t.surface_container),
        color(t.surface_container_high),
        color(t.surface_container_highest),
        color(t.on_surface),
        color(t.on_surface_variant),
        color(t.outline),
        color(t.outline_variant),
        color(t.primary),
        color(t.on_primary),
        color(t.primary_container),
        color(t.on_primary_container),
        color(t.secondary),
        color(t.on_secondary),
        color(t.secondary_container),
        color(t.on_secondary_container),
        color(t.tertiary),
        color(t.on_tertiary),
        color(t.tertiary_container),
        color(t.on_tertiary_container),
        color(t.error),
        color(t.on_error),
        color(t.error_container),
        color(t.on_error_container),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanded_hub_geometry_has_no_right_overhang() {
        assert_eq!(HUB_W, 740.0);
        assert_eq!(HUB_WINDOW_W, 772.0);
        assert_eq!(HUB_ROOT_W, 716.0);
        assert_eq!(HUB_CONTENT_W, 658.0);
        assert_eq!(HUB_CONTENT_NO_RAIL, 716.0);
        // 48px rail + 10px gutter + 658px content exactly fills the 716px root.
        assert_eq!(RAIL_W + RAIL_GAP + HUB_CONTENT_W, HUB_ROOT_W);
    }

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

    #[test]
    fn hct_preserves_exact_tone_steps_for_dark_and_light_ladders() {
        for dark in [true, false] {
            let roles = TonalRoles::generate(Color::hex("#7aa2f7"), dark);
            let expected = if dark {
                [
                    (roles.surface_container_lowest, 4.0),
                    (roles.surface, 6.0),
                    (roles.surface_container_low, 10.0),
                    (roles.surface_container, 12.0),
                    (roles.surface_container_high, 17.0),
                    (roles.surface_container_highest, 22.0),
                    (roles.on_surface, 90.0),
                    (roles.on_surface_variant, 80.0),
                    (roles.primary, 80.0),
                    (roles.on_primary, 20.0),
                    (roles.primary_container, 30.0),
                    (roles.on_primary_container, 90.0),
                ]
            } else {
                [
                    (roles.surface_container_lowest, 100.0),
                    (roles.surface, 98.0),
                    (roles.surface_container_low, 96.0),
                    (roles.surface_container, 94.0),
                    (roles.surface_container_high, 92.0),
                    (roles.surface_container_highest, 90.0),
                    (roles.on_surface, 10.0),
                    (roles.on_surface_variant, 30.0),
                    (roles.primary, 40.0),
                    (roles.on_primary, 100.0),
                    (roles.primary_container, 90.0),
                    (roles.on_primary_container, 10.0),
                ]
            };
            for (color, tone) in expected {
                let actual = srgb_to_lab(color).0;
                assert!(
                    (actual - tone).abs() < 1.5,
                    "dark={dark}: expected tone {tone}, got {actual:.1}"
                );
            }
            // Adjacent surface steps must stay visually distinct.
            let ladder = [
                roles.surface_container_lowest,
                roles.surface,
                roles.surface_container_low,
                roles.surface_container,
                roles.surface_container_high,
                roles.surface_container_highest,
            ];
            for pair in ladder.windows(2) {
                let delta = (srgb_to_lab(pair[0]).0 - srgb_to_lab(pair[1]).0).abs();
                assert!(delta >= 1.5, "adjacent surface steps collapsed: {delta:.2}");
            }
            assert!(contrast_ratio(roles.on_surface, roles.surface) >= 4.5);
            assert!(contrast_ratio(roles.on_surface_variant, roles.surface) >= 4.5);
            assert!(contrast_ratio(roles.on_primary, roles.primary) >= 4.5);
            assert!(contrast_ratio(roles.on_secondary_container, roles.secondary_container) >= 4.5);
            assert!(contrast_ratio(roles.on_tertiary_container, roles.tertiary_container) >= 4.5);
            assert!(contrast_ratio(roles.on_error_container, roles.error_container) >= 4.5);
        }
    }

    #[test]
    fn presets_custom_accents_and_wallpapers_share_the_tonal_generator() {
        for spec in PALETTES {
            let p = Palette::new(spec.id.to_owned(), spec.name.to_owned(), spec.colors);
            assert_eq!(p.bg, p.tonal.surface);
            assert_eq!(p.text, p.tonal.on_surface);
            assert_eq!(p.accent, p.tonal.primary);
            assert!(contrast_ratio(p.text, p.bg) >= 4.5, "{}", spec.id);
            assert!(contrast_ratio(p.text_muted, p.bg) >= 4.5, "{}", spec.id);
            assert!(
                contrast_ratio(p.accent_text, p.accent) >= 4.5,
                "{}",
                spec.id
            );
            let light = p.retone(false);
            assert!(Theme::with_palette(light).is_dark() == false, "{}", spec.id);
        }
        let custom = Theme::default().with_accent(Color::hex("#ff5722"));
        assert!(
            custom.palette.tonal.on_tertiary_container
                != Theme::default().palette.tonal.on_tertiary_container
        );
        assert!(contrast_ratio(custom.palette.accent_text, custom.palette.accent) >= 4.5);
        let css = m3_css_tokens(&custom);
        assert!(css.contains("--md-sys-color-tertiary:"));
    }
}

#[cfg(test)]
mod debug_print {
    use super::*;
    #[test]
    fn print_mocha_surface_colors() {
        let palette = palette_by_id("catppuccin-mocha").unwrap();
        let t = &palette.tonal;
        println!("surface_container: {:?}", t.surface_container);
        println!("surface_container_high: {:?}", t.surface_container_high);
        println!("surface: {:?}", t.surface);
        println!("bg: {:?}", palette.bg);
        println!("primary: {:?}", t.primary);
    }
}

#[cfg(test)]
mod debug_print2 {
    use super::*;
    #[test]
    fn print_more() {
        let palette = palette_by_id("catppuccin-mocha").unwrap();
        let t = &palette.tonal;
        println!("lowest: {:?}", t.surface_container_lowest);
        println!("low: {:?}", t.surface_container_low);
        println!("container: {:?}", t.surface_container);
        println!("high: {:?}", t.surface_container_high);
        println!("highest: {:?}", t.surface_container_highest);
        println!("outline_variant: {:?}", t.outline_variant);
        println!("outline: {:?}", t.outline);
    }
}
