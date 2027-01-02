//! Shared bar/hub sizing so hub components can never outgrow the hub.
//!
//! Geometry lives in `theme.rs`; this owns the narrow-layout breakpoint and
//! the card inner-width math used by the hub tabs. Kept intentionally small.

/// Width below which hub tabs switch from side-by-side to stacked layouts.
pub const NARROW_BREAKPOINT: f32 = 740.0;

/// Inner width of a surface card: content width minus padding/border on both
/// sides, clamped to a sane minimum for tiny hubs.
pub fn card_inner_width(content_width: f32, padding: f32, border: f32) -> f32 {
    (content_width - 2.0 * (padding + border)).max(1.0)
}
