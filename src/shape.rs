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

// ---------------------------------------------------------------------------
// Reusable concave-fillet ("vampire ear") geometry helpers
// ---------------------------------------------------------------------------
//
// The edge-anchored concave top bar scoops its outer top corners with
// inverted fillets. The helpers below are shared by `bar.rs` so the bar and
// the notch always speak one curve language:
//
//   * `ear_span` / `ear_drop` scale the fillet with the live output width so
//     multi-monitor setups keep proportional ears;
//   * `ear_cubics` emit the exact control points (65% / 35% ratios, the same
//     vocabulary as `outer_path`) for one inverted concave corner scoop;
//   * `concave_bar_path` assembles the full edge-anchored bar silhouette.

/// Ear metrics derived from the theme and the live output scale.
///
/// `span` is the horizontal reach of the corner fillet, `drop` the vertical
/// reach. Both scale mildly with output width (clamped) so a 4K ultrawide
/// does not get cartoonishly large ears, and follow the theme's radius token
/// so the scoops read as part of the shell's shape language.
#[derive(Clone, Copy)]
pub struct EarMetrics {
    pub span: f32,
    pub drop: f32,
}

impl EarMetrics {
    /// Derives ear metrics from the bar strip height and the output width.
    ///
    /// A Noctalia-style bar has no visible strip of its own, so the ears are
    /// small crescents that only cut the bar's own corners: the reach is a
    /// fixed fraction of the strip height (never a width-scaled cartoon), and
    /// the drop is shallower than the reach so the scoop reads as a fillet
    /// instead of a bite. `concave_radius` (config, logical px) overrides the
    /// horizontal reach when positive.
    pub fn new(bar_h: f32, output_w: f32, concave_radius: f32) -> Self {
        // Fixed, output-independent proportions of the strip height.
        let span = (bar_h * 0.42).clamp(6.0, 18.0);
        // The drop stays well under the span so the crescent is a fillet.
        let drop = (span * 0.34).clamp(3.0, 10.0);
        let span = if concave_radius > 0.0 {
            concave_radius.clamp(4.0, 24.0)
        } else {
            // Slightly wider ears on very wide outputs, still bounded.
            let scale = (output_w / 1920.0).clamp(0.85, 1.15);
            (span * scale).clamp(5.0, 20.0)
        };
        EarMetrics { span, drop }
    }
}

/// Emits one inverted concave corner scoop as two cubic segments
/// (`[start, c1, c2, end]` each), split at the curve midpoint so the scoop
/// stays C1-smooth. The scoop runs from the top-edge point `(x, y)` outward
/// to the body wall point `(x - dir*span, y + drop)`; `left` picks the
/// orientation (the left ear mirrors the right).
///
/// Control points hug the removed corner at 50% of the span/drop, mirroring
/// the concave vocabulary of `outer_path`, so every scoop in the shell is the
/// same curve family.
pub fn ear_cubics(x: f32, y: f32, span: f32, drop: f32, left: bool) -> [[Point; 4]; 2] {
    let dir = if left { 1.0 } else { -1.0 };
    let p0 = Point::new(x, y);
    let p3 = Point::new(x - dir * span, y + drop);
    let c1 = Point::new(x - dir * span * 0.5, y);
    let c2 = Point::new(x - dir * span, y + drop * 0.5);
    // De Casteljau split of the cubic [p0, c1, c2, p3] at t = 0.5.
    let m01 = Point::new((p0.x + c1.x) * 0.5, (p0.y + c1.y) * 0.5);
    let m12 = Point::new((c1.x + c2.x) * 0.5, (c1.y + c2.y) * 0.5);
    let m23 = Point::new((c2.x + p3.x) * 0.5, (c2.y + p3.y) * 0.5);
    let m012 = Point::new((m01.x + m12.x) * 0.5, (m01.y + m12.y) * 0.5);
    let m123 = Point::new((m12.x + m23.x) * 0.5, (m12.y + m23.y) * 0.5);
    let mid = Point::new((m012.x + m123.x) * 0.5, (m012.y + m123.y) * 0.5);
    [
        [p0, c1, c2, mid],
        [mid, m123, m23, p3],
    ]
}

/// The edge-anchored bar silhouette, inset by `d` on every side.
///
/// The top edge sits flush at `y = d` (zero outer top gap against the top
/// monitor edge). The outer top corners are scooped with inverted concave
/// fillets (`EarMetrics`): the fill stops short of the monitor corners and
/// the scoops curve back out to the walls, so the silhouette reads as a
/// rounded bar with cut corners rather than as ears glued on top of it. The
/// bottom corners are rounded with `bottom_r`. Built as one closed path for
/// fill + stroke.
pub fn concave_bar_path(
    w: f32,
    h: f32,
    ears: EarMetrics,
    bottom_r: f32,
    dip_w: f32,
    dip_d: f32,
    d: f32,
) -> Path {
    let mid = w / 2.0;
    let half = (dip_w / 2.0).min(mid - ears.span - d);
    let dip_d = dip_d.max(0.0);
    let x0 = ears.span + d;
    let x1 = w - ears.span - d;
    let r = (bottom_r - d).max(0.5);
    // Inverted concave corner scoops, one curve family via `ear_cubics`.
    let left_scoop = ear_cubics(x0, d, ears.span, ears.drop, true);
    let right_scoop = ear_cubics(x1, d, ears.span, ears.drop, false);
    // Top edge starts after the left ear's outer scoop.
    let mut path = Path::new().move_to(Point::new(x0, d));
    // Left inverted fillet: top edge (x0, d) scooped down into the wall.
    for seg in left_scoop {
        path = path.cubic_to(seg[1], seg[2], seg[3]);
    }
    // Down the left wall to the bottom-left corner.
    path = path
        .line_to(Point::new(d, h - r))
        .arc(Point::new(d + r, h - r), r, 180.0, -90.0)
        // Bottom edge, rightwards.
        .line_to(Point::new(w - d - r, h))
        .arc(Point::new(w - d - r, h - r), r, 90.0, -90.0);
    // Up the right wall.
    path = path.line_to(Point::new(w - d, d + ears.drop));
    // Right inverted fillet: wall (w - d, d + drop) -> monitor edge, traced
    // backwards along the shared curve family.
    path = path.cubic_to(right_scoop[1][2], right_scoop[1][1], right_scoop[1][0]);
    path = path.cubic_to(right_scoop[0][2], right_scoop[0][1], right_scoop[0][0]);
    path
        // Top edge back towards the centre dip.
        .line_to(Point::new(mid + half, d))
        // Concave centre dip (clock anchor clearance), same 65/35 vocabulary.
        .cubic_to(
            Point::new(mid + half * 0.35, d),
            Point::new(mid, d + dip_d * 0.35),
            Point::new(mid, d + dip_d),
        )
        .cubic_to(
            Point::new(mid, d + dip_d * 0.35),
            Point::new(mid - half * 0.35, d),
            Point::new(mid - half, d),
        )
        .line_to(Point::new(x0, d))
        .close()
}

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

/// The bar's backing fill: an opaque `surface_container` tint, softened only
/// by the configured `background_opacity` (and the blur factor when "blurry
/// background" is on). Noctalia's bar is a solid dark strip, so the fill is
/// never a translucent wash over the wallpaper: raising `background_opacity`
/// makes it fully solid.
pub(crate) fn bar_backing_fill(theme: &Theme) -> Color {
    let opacity = theme.effective_background_opacity();
    let opacity = if theme.blur > 0.0 {
        (opacity * 0.62).clamp(0.0, 1.0)
    } else {
        opacity
    };
    let a = (opacity * 255.0).round().clamp(0.0, 255.0);
    crate::theme::with_alpha(theme.surface_container(), a as u8)
}

/// Builds the edge-anchored concave bar backing `Canvas`: flush against the
/// top monitor edge (zero outer top gap), scooped outer top corners, an
/// opaque `surface_container` fill at the configured background opacity, a
/// faint `outline_variant` border and a specular rim. Geometry derives from
/// [`EarMetrics`] and the bar height; the fill derives from
/// `theme.background_opacity`. The canvas is exactly the bar strip, so the
/// silhouette is the whole surface and nothing overlaps it.
pub fn concave_bar_canvas(
    w: Memo<f32>,
    concave_radius: ReadSignal<f32>,
    theme: Memo<Theme>,
    bar_h: f32,
) -> Canvas {
    Canvas::new(move |pen| {
        let w = w.get();
        let radius = concave_radius.get();
        let theme = theme.get();
        let ears = EarMetrics::new(bar_h, w, radius);
        let dip_w = (w * 0.16).clamp(140.0, 240.0);
        let outer = concave_bar_path(w, bar_h, ears, 10.0, dip_w, 7.0, 0.0);
        pen.fill(&outer, bar_backing_fill(&theme));
        let sheen = Gradient::linear(
            180.0,
            Color::rgba(255, 255, 255, 14),
            Color::rgba(255, 255, 255, 0),
        )
        .stop(0.35, Color::rgba(255, 255, 255, 0));
        pen.fill(&outer, sheen);
        pen.stroke(
            &outer,
            &Stroke::new(1.0, crate::theme::with_alpha(theme.outline_variant(), 140)),
        );
        let inner = concave_bar_path(w, bar_h, ears, 10.0, dip_w, 7.0, 1.0);
        pen.stroke(&inner, &Stroke::new(1.0, theme.specular_rim()));
    })
    .style(move || {
        Style::new().width(w.get()).height(bar_h).clip(true)
    })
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
