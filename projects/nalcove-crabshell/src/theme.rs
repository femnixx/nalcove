//! Theme constants, fonts and styles for the nalcove notch (ported from
//! `Theme.qml`). Lock and session handling are out of scope: this crate is
//! notch + peek only.

#![allow(dead_code)]

use crabshell::prelude::*;

// ---- Core palette (glossy macOS dark) ----
pub const OBSIDIAN: Color = Color::hex("#0C0C0F");
pub const SURFACE: Color = Color::hex("#141418");
pub const SURFACE_LITE: Color = Color::hex("#1B1B20");
pub const RIM_LIGHT: Color = Color::hex("#3A3A42");
pub const TEXT: Color = Color::hex("#F2F2F5");
pub const TEXT_MUTED: Color = Color::hex("#A1A1AA");
pub const TEXT_DIM: Color = Color::hex("#72727A");
pub const ACCENT: Color = Color::hex("#A78BFA");
pub const ACCENT_HOVER: Color = Color::hex("#B79CFF");

// Notch shape colors (NotchShape.qml)
pub const NOTCH_FILL: Color = Color::hex("#050505");
pub const NOTCH_BORDER: Color = Color::hex("#3A3A42");

// ---- Geometry ----
pub const PILL_W: f32 = 290.0;
pub const PILL_H: f32 = 38.0;
pub const PEEK_W: f32 = 540.0;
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

// State 2 (expanded hub) geometry. `HUB_W`/`HUB_H` are the exact QML pixel
// tokens for the expanded hub canvas; `STATE2_H` is kept as an alias.
pub const HUB_W: f32 = 1280.0;
pub const HEADER_H: f32 = 68.0;
pub const HUB_BODY_H: f32 = 460.0;
pub const HUB_H: f32 = HEADER_H + HUB_BODY_H;
pub const STATE2_H: f32 = HUB_H;
// Backward-compatible aliases used by the header and tab modules.
pub const EXPANDED_W: f32 = HUB_W;
pub const EXPANDED_H: f32 = HUB_H;

/// Extra room around the largest shape for its shadow, and the fixed window
/// size (width is the full output; height leaves a bottom shadow margin).
pub const MARGIN: f32 = 56.0;
pub const WIN_W: f32 = PEEK_W + 2.0 * MARGIN;
pub const WIN_H: f32 = PEEK_H + MARGIN;

// ---- Fonts ----
pub const UI_FONT: &str = "Cantarell";
pub const ICON_FONT: &str = "FontAwesome";

// ---- Motion ----
pub const HOVER_GRACE_MS: u64 = 220;

pub fn spring() -> Spring {
	Spring::new(420.0, 0.78)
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

pub const ROOT: Style = Style::new()
	.color(TEXT)
	.font(Font::new(UI_FONT, 13.0));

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
	.radius(12.0);

pub const CHIP_ACTIVE: Style = CHIP.background(Color::hex("#1E1E22")).color(TEXT);

/// A small badge (workspace / media icon).
pub const BADGE: Style = Style::new()
	.background(Color::hex("#1A1A1E"))
	.border(1.0, RIM_LIGHT)
	.radius(10.0);

pub const ICON: Font = Font::new(ICON_FONT, 10.0);

/// A text run in the UI font.
pub fn text(size: f32) -> Font {
	Font::new(UI_FONT, size)
}

/// A bold text run in the UI font.
pub fn text_bold(size: f32) -> Font {
	Font::new(UI_FONT, size).weight(700)
}

/// An icon glyph in the icon font.
pub fn icon(size: f32) -> Font {
	Font::new(ICON_FONT, size)
}
