//! Shared shell primitives for the Notch window.
//!
//! Crabshell runs Notch only, so this module owns `TabLayout` (the exact
//! width/height budget every tab consumes) and `WindowPlacement` (per-output
//! placement data).

use crabshell::prelude::*;

/// Inner gutter reserved inside every tab budget so cards sit clear of the
/// hub edges instead of touching the background container. 8dp each side.
pub const TAB_GUTTER: f32 = 8.0;

/// Exact layout budget available to a single tab inside the Notch window.
///
/// `content_width`/`content_height` are the exact inner dimensions available
/// to the active tab after subtracting the Notch's horizontal outer padding.
/// All 17 tabs consume this so they reflow cleanly within the Notch without
/// right-edge horizontal clipping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabLayout {
    pub content_width: f32,
    pub content_height: f32,
}

#[allow(dead_code)]
impl TabLayout {
    /// Build a tab budget with the shared inner gutter applied.
    pub fn new(content_width: f32, content_height: f32) -> Self {
        Self {
            content_width: (content_width - 2.0 * TAB_GUTTER).max(1.0),
            content_height: (content_height - 2.0 * TAB_GUTTER).max(1.0),
        }
    }

    /// `true` when the tab should use its compact (single-column) layout.
    pub fn is_compact(&self) -> bool {
        self.content_width < 820.0
    }

    /// Responsive column count for multi-column card rows.
    pub fn columns(&self) -> usize {
        if self.content_width < 560.0 {
            1
        } else if self.content_width < 880.0 {
            2
        } else {
            3
        }
    }

    /// Exact per-card width for a `cols`-column `surface_card` row so cards
    /// never overflow `content_width` given `gap` between columns.
    pub fn card_width(&self, cols: usize, gap: f32) -> f32 {
        if cols == 0 {
            return 0.0;
        }
        ((self.content_width - (cols - 1) as f32 * gap) / cols as f32).max(0.0)
    }
}

/// Placement data shared by every per-output shell window.
#[derive(Clone, Copy)]
pub struct WindowPlacement {
    pub window_layer: Signal<crate::tabs::settings::WindowLayer>,
    pub hide_on_fullscreen: Signal<bool>,
    pub exclusive_zone: Signal<bool>,
    pub top_margin_px: Signal<i32>,
    pub fullscreen: Signal<bool>,
}
