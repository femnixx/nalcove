//! Theme constants, fonts and styles for the nalcove notch (ported from
//! `Theme.qml`). Lock and session handling are out of scope: this crate is
//! notch + peek only.

#![allow(dead_code)]

use crabshell::prelude::*;

// ---- Core palette (glossy macOS dark) ----
pub const OBSIDIAN: Color = Color::hex("#0C0C0F");
pub const SURFACE: Color = Color::hex("#141418");
pub const SURFACE_LITE: Color = Color::hex("#1B1B20");
pub const SURFACE_ELEVATED: Color = Color::hex("#1A1A1F");
pub const CARD_BG: Color = Color::hex("#111115");
pub const CARD_LIFT: Color = Color::hex("#141419");
pub const CARD_BORDER: Color = Color::hex("#24242C");
pub const CHIP_ACTIVE_BG: Color = Color::hex("#272438");
pub const CHIP_ACTIVE_BORDER: Color = Color::hex("#6B5A8C");
pub const INPUT_BG: Color = Color::hex("#151519");
pub const INPUT_BORDER: Color = Color::hex("#26262C");
pub const TRACK: Color = Color::hex("#242429");
pub const BUTTON_BG: Color = Color::hex("#1D1D22");
pub const BUTTON_BORDER: Color = Color::hex("#34343C");
pub const TEXT_SECONDARY: Color = Color::hex("#A0A0A8");
pub const RIM_LIGHT: Color = Color::hex("#3A3A42");
pub const TEXT: Color = Color::hex("#F2F2F5");
pub const TEXT_MUTED: Color = Color::hex("#A1A1AA");
pub const TEXT_DIM: Color = Color::hex("#72727A");
pub const ACCENT: Color = Color::hex("#A78BFA");
pub const ACCENT_HOVER: Color = Color::hex("#B79CFF");
pub const ACCENT_DEEP: Color = Color::hex("#8B5CF6");
// Font Awesome glyph names used by mute toggles.
pub const ICON_SPEAKER: &str = "\u{f028}";
pub const ICON_SPEAKER_MUTED: &str = "\u{f026}";
pub const ICON_MICROPHONE: &str = "\u{f130}";
pub const ICON_MICROPHONE_MUTED: &str = "\u{f131}";

// Notch shape colors (NotchShape.qml)
pub const NOTCH_FILL: Color = Color::hex("#050505");
pub const NOTCH_BORDER: Color = Color::hex("#3A3A42");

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

// State 2 (expanded hub) geometry. The hub is 1040 wide; the body is tall
// enough for the five-card System & Network monitor (94 + 98 + 110 row
// heights, gaps, and padding) without clipping the bottom split.
pub const HUB_W: f32 = 1040.0;
pub const HUB_BODY_H: f32 = 346.0;
pub const HEADER_H: f32 = 90.0;
pub const HEADER_H_COLLAPSED: f32 = 44.0;
pub const HUB_H: f32 = HEADER_H + HUB_BODY_H;
pub const STATE2_H: f32 = HUB_H;
// Outer padding inside the tab body, applied to every tab card.
pub const OUTER_PADDING: f32 = 12.0;

// ---- M3 spacing scale (4dp/8dp grid) ----
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;
pub const SPACE_XXL: f32 = 32.0;

// ---- M3 viewport & card geometry ----
pub const TAB_MARGIN_X: f32 = 24.0;
pub const TAB_MARGIN_TOP: f32 = 8.0;
pub const TAB_MARGIN_BOTTOM: f32 = 16.0;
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
pub const RADIUS_PILL: f32 = 999.0;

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
pub const UI_FONT: &str = "Cantarell";
pub const ICON_FONT: &str = "FontAwesome";

// ---- Motion ----
pub const HOVER_GRACE_MS: u64 = 220;

pub fn spring() -> Spring {
	Spring::new(300.0, 1.05)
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

/// An icon glyph in the icon font.
pub fn icon(size: f32) -> Font {
	Font::new(ICON_FONT, size)
}

// ---- M3 type scale helpers ----
pub fn type_display_small() -> Font { text_bold(32.0) }
pub fn type_headline_small() -> Font { text_bold(20.0) }
pub fn type_title_medium() -> Font { text_bold(14.0) }
pub fn type_title_small() -> Font { text_bold(12.0) }
pub fn type_body_medium() -> Font { text(12.0) }
pub fn type_body_small() -> Font { text(11.0) }
pub fn type_label_large() -> Font { text_bold(12.0) }
pub fn type_label_medium() -> Font { text_bold(11.0) }
pub fn type_label_small() -> Font { text_bold(10.0) }
