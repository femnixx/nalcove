//! The concave "vampire-ear" notch shape, drawn as one continuous
//! tiny-skia path (ported from `NotchShape.qml`).
//!
//! The silhouette is a body with bottom-rounded corners plus two filled
//! "vampire ear" crescents at the outer top corners. It is a single open
//! path: the ears, the left wall, the bottom corners, the bottom edge, the
//! right wall and the right ear. There is deliberately no `.close()`: the
//! path is stroked as the open outer U-perimeter and filled by implicitly
//! closing it along the top edge, so no closing chord is ever stroked.
//!
//! The arcs are written with the *sweep* form (`start`, `sweep`). Each arc's
//! start angle is chosen to equal the current point, which avoids the
//! implicit line-to-start that tiny-skia adds when the two don't match; a
//! mismatch there used to draw a chord across the notch interior.
//!
//! The shape is filled with #050505. The 1px #3A3A42 border follows the
//! outer silhouette (ear curves, walls, bottom corners) but skips the top
//! edge, so the notch fuses into the bezel.

use crate::theme::{FLARE, Theme};
use crabshell::prelude::*;
use crabshell_ui::Gradient;

/// The open outer silhouette: ear curves, body walls, bottom corners, bottom
/// edge and the other ear. Built once per paint and used for both the fill
/// and the stroke. It never calls `close()`.
fn outer_path(w: f32, h: f32, r: f32) -> Path {
    let x0 = FLARE;
    let x1 = w + FLARE;
    Path::new()
        // Left ear: outer top-left (0, 0) -> body wall (x0, FLARE).
        .move_to(Point::new(0.0, 0.0))
        .cubic_to(
            Point::new(FLARE * 0.65, 0.0),
            Point::new(x0, FLARE * 0.35),
            Point::new(x0, FLARE),
        )
        // Down the left wall to the bottom-left corner's left point.
        .line_to(Point::new(x0, h - r))
        // Bottom-left corner: left point (180°) -> bottom point (90°),
        // counter-clockwise. The arc starts exactly at (x0, h - r).
        .arc(Point::new(x0 + r, h - r), r, 180.0, -90.0)
        // Bottom edge, rightwards, to the bottom-right corner's bottom point.
        .line_to(Point::new(x1 - r, h))
        // Bottom-right corner: bottom point (90°) -> right point (0°),
        // counter-clockwise. The arc starts exactly at (x1 - r, h).
        .arc(Point::new(x1 - r, h - r), r, 90.0, -90.0)
        // Up the right wall to the ear's bottom-right.
        .line_to(Point::new(x1, FLARE))
        // Right ear: body wall (x1, FLARE) -> outer top-right.
        .cubic_to(
            Point::new(x1, FLARE * 0.35),
            Point::new(w + 2.0 * FLARE - FLARE * 0.65, 0.0),
            Point::new(w + 2.0 * FLARE, 0.0),
        )
}

fn outer_path_inset(w: f32, h: f32, r: f32, d: f32) -> Path {
    let x0 = FLARE + d;
    let x1 = w + FLARE - d;
    let inset_r = (r - d).max(0.5);
    Path::new()
        .move_to(Point::new(d, d))
        .cubic_to(
            Point::new(d + FLARE * 0.65, d),
            Point::new(x0, d + FLARE * 0.35),
            Point::new(x0, FLARE + d),
        )
        .line_to(Point::new(x0, h - inset_r - d))
        .arc(
            Point::new(x0 + inset_r, h - inset_r - d),
            inset_r,
            180.0,
            -90.0,
        )
        .line_to(Point::new(x1 - inset_r, h - d))
        .arc(
            Point::new(x1 - inset_r, h - inset_r - d),
            inset_r,
            90.0,
            -90.0,
        )
        .line_to(Point::new(x1, FLARE + d))
        .cubic_to(
            Point::new(x1, d + FLARE * 0.35),
            Point::new(w + 2.0 * FLARE - d - FLARE * 0.65, d),
            Point::new(w + 2.0 * FLARE - d, d),
        )
}

/// Native translucent fill. Backdrop blur is not a separate layer/shader pass:
/// the whole surface is one transparent Wayland buffer and translucency is
/// expressed purely through per-pixel alpha (theme::notch_fill).
fn glass_fill(theme: &Theme) -> Color {
    theme.notch_fill()
}

/// Builds the notch `Canvas`. Canvas width = `w + 2 * FLARE` so the ears sit
/// at the canvas's left and right edges, flush with the top edge of the
/// monitor. Nothing paints outside the notch so `mask_content(true)` tightly
/// hugs the drawn shape.
pub fn notch_shape(
    w: ReadSignal<f32>,
    h: ReadSignal<f32>,
    r: ReadSignal<f32>,
    theme: Memo<Theme>,
) -> Canvas {
    Canvas::new(move |pen| {
        let w = w.get();
        let h = h.get();
        let r = r.get();
        let theme = theme.get();

        // One open path for both fill and stroke. The fill implicitly closes
        // along the top edge; the stroke does not, so the top edge and the
        // ear attachment edges are never drawn as chords.
        let outer = outer_path(w, h, r);
        pen.fill(&outer, glass_fill(&theme));
        let sheen = Gradient::linear(
            180.0,
            Color::rgba(255, 255, 255, 20),
            Color::rgba(255, 255, 255, 0),
        )
        .stop(0.35, Color::rgba(255, 255, 255, 0));
        pen.fill(&outer, sheen);

        // Stroke the open outer edge only (top edge unstroked -> fuses into bezel).
        let stroke = Stroke::new(1.0, theme.palette.border);
        pen.stroke(&outer, &stroke);
        let inner = outer_path_inset(w, h, r, 1.0);
        pen.stroke(&inner, &Stroke::new(1.0, theme.specular_rim()));
    })
    .style(move || {
        let w = w.get();
        let h = h.get();
        let _ = theme.get();
        Style::new().width(w + 2.0 * FLARE).height(h).clip(true)
    })
}

/// The bar's outer silhouette: the same concave vampire-ear top corners as the
/// notch, but the bar spans the full output width, so the ears sit at the
/// monitor's top corners. Bottom corners are rounded with `r`.
fn bar_outer_path(w: f32, h: f32, r: f32) -> Path {
    let x0 = FLARE;
    let x1 = w - FLARE;
    Path::new()
        // Left ear: outer top-left (0, 0) -> body wall (x0, FLARE).
        .move_to(Point::new(0.0, 0.0))
        .cubic_to(
            Point::new(FLARE * 0.65, 0.0),
            Point::new(x0, FLARE * 0.35),
            Point::new(x0, FLARE),
        )
        // Down the left wall to the bottom-left corner's left point.
        .line_to(Point::new(x0, h - r))
        .arc(Point::new(x0 + r, h - r), r, 180.0, -90.0)
        // Bottom edge, rightwards.
        .line_to(Point::new(x1 - r, h))
        .arc(Point::new(x1 - r, h - r), r, 90.0, -90.0)
        // Up the right wall to the ear's bottom-right.
        .line_to(Point::new(x1, FLARE))
        // Right ear: body wall (x1, FLARE) -> outer top-right (w, 0).
        .cubic_to(
            Point::new(x1, FLARE * 0.35),
            Point::new(w - FLARE * 0.65, 0.0),
            Point::new(w, 0.0),
        )
}

fn bar_outer_path_inset(w: f32, h: f32, r: f32, d: f32) -> Path {
    let x0 = FLARE + d;
    let x1 = w - FLARE - d;
    let inset_r = (r - d).max(0.5);
    Path::new()
        .move_to(Point::new(d, d))
        .cubic_to(
            Point::new(d + FLARE * 0.65, d),
            Point::new(x0, d + FLARE * 0.35),
            Point::new(x0, FLARE + d),
        )
        .line_to(Point::new(x0, h - inset_r - d))
        .arc(
            Point::new(x0 + inset_r, h - inset_r - d),
            inset_r,
            180.0,
            -90.0,
        )
        .line_to(Point::new(x1 - inset_r, h - d))
        .arc(
            Point::new(x1 - inset_r, h - inset_r - d),
            inset_r,
            90.0,
            -90.0,
        )
        .line_to(Point::new(x1, FLARE + d))
        .cubic_to(
            Point::new(x1, d + FLARE * 0.35),
            Point::new(w - d - FLARE * 0.65, d),
            Point::new(w - d, d),
        )
}

/// Builds the bar backing `Canvas` with the notch's vampire-ear top corners and
/// rounded bottom corners. The canvas is exactly the bar strip, so the silhouette
/// is the whole surface.
pub fn bar_shape(
    w: Memo<f32>,
    height: Memo<f32>,
    r: f32,
    theme: Memo<Theme>,
    hub_open: Signal<bool>,
) -> Canvas {
    Canvas::new(move |pen| {
        let w = w.get();
        let h = height.get();
        let theme = theme.get();
        let fill = theme.hub_surface();
        let outer = bar_outer_path(w, h, r);
        pen.fill(&outer, fill);
        let sheen = Gradient::linear(
            180.0,
            Color::rgba(255, 255, 255, 20),
            Color::rgba(255, 255, 255, 0),
        )
        .stop(0.35, Color::rgba(255, 255, 255, 0));
        pen.fill(&outer, sheen);
        let stroke = Stroke::new(1.0, theme.palette.border);
        pen.stroke(&outer, &stroke);
        let inner = bar_outer_path_inset(w, h, r, 1.0);
        pen.stroke(&inner, &Stroke::new(1.0, theme.specular_rim()));
        if hub_open.get() {
            // Erase the bar's bottom rim across the throat so the hub and its
            // shadow continue from the bar instead of meeting a horizontal line.
            let gap = crate::theme::HUB_WINDOW_W_SHADOW.min(w);
            let x0 = (w - gap) / 2.0;
            let throat = Path::rect(Rect::new(x0, h - 2.0, gap, 2.0));
            pen.fill(&throat, fill);
        }
    })
    .style(move || {
        let w = w.get();
        let h = height.get();
        Style::new().width(w).height(h).clip(true)
    })
}
