//! The concave "vampire-ear" notch shape, drawn as a single continuous
//! tiny-skia path (ported from `NotchShape.qml`).
//!
//! The silhouette is a body with bottom-rounded corners plus two filled
//! "vampire ear" crescents at the outer top corners, mirroring the QML's
//! body `Rectangle` and its two `ShapePath` ears. The ears attach along the
//! body walls and taper to the outer top corners.
//!
//! The shape is filled with #050505. The 1px #3A3A42 border follows the
//! outer silhouette (ear curves, walls, bottom corners) but skips the top
//! edge and the ear attachment edges, so the notch fuses into the bezel.

use crabshell::prelude::*;
use crate::theme::{FLARE, NOTCH_BORDER, NOTCH_FILL};

/// The body: width `w`, height `h`, bottom corners radius `r`, sharp top.
/// It sits inset by `FLARE` on each side of the canvas.
fn body_path(w: f32, h: f32, r: f32) -> Path {
	let x0 = FLARE;
	let x1 = w + FLARE;
	Path::new()
		.move_to(Point::new(x0, 0.0))
		.line_to(Point::new(x1, 0.0))
		.line_to(Point::new(x1, h - r))
		// Bottom-right corner: right point (0°) → bottom point (90°).
		.arc(Point::new(x1 - r, h - r), r, 0.0, 90.0)
		.line_to(Point::new(x0 + r, h))
		// Bottom-left corner: bottom point (90°) → left point (180°).
		.arc(Point::new(x0 + r, h - r), r, 90.0, 90.0)
		.close()
}

/// Left ear crescent: fills the box above/outside the body's left wall and
/// tapers from the body corner (FLARE, 0) to the outer top-left (0, 0).
fn left_ear_path() -> Path {
	Path::new()
		.move_to(Point::new(0.0, 0.0))
		.line_to(Point::new(FLARE, 0.0))
		.line_to(Point::new(FLARE, FLARE))
		// From the ear's bottom-right (on the body wall) back to the outer
		// top-left, bowing toward the top edge.
		.cubic_to(
			Point::new(FLARE, FLARE * 0.35),
			Point::new(FLARE * 0.65, 0.0),
			Point::new(0.0, 0.0),
		)
		.close()
}

/// Right ear crescent: the mirror of the left ear on the body's right wall.
fn right_ear_path(w: f32) -> Path {
	let x1 = w + FLARE;
	Path::new()
		.move_to(Point::new(x1, 0.0))
		.line_to(Point::new(w + 2.0 * FLARE, 0.0))
		// From the outer top-right back to the ear's bottom-left (on the
		// body wall), bowing toward the body corner.
		.cubic_to(
			Point::new(w + 2.0 * FLARE - FLARE * 0.65, 0.0),
			Point::new(x1, FLARE * 0.35),
			Point::new(x1, FLARE),
		)
		.close()
}

/// The open outer silhouette used for the 1px border: ear curves, body
/// walls, bottom corners, and ear curves — but not the top edge or the ear
/// attachment edges, which stay unstroked so the notch fuses into the
/// screen bezel.
fn notch_stroke_path(w: f32, h: f32, r: f32) -> Path {
	let x0 = FLARE;
	let x1 = w + FLARE;
	Path::new()
		// Left ear, outer top-left → body wall bottom.
		.move_to(Point::new(0.0, 0.0))
		.cubic_to(
			Point::new(FLARE * 0.65, 0.0),
			Point::new(x0, FLARE * 0.35),
			Point::new(x0, FLARE),
		)
		// Down the left wall to the bottom-left corner.
		.line_to(Point::new(x0, h - r))
		// Bottom-right corner: right point (0°) → bottom point (90°).
		.arc(Point::new(x1 - r, h - r), r, 0.0, 90.0)
		// Bottom edge, leftward.
		.line_to(Point::new(x0 + r, h))
		// Bottom-left corner: bottom point (90°) → left point (180°).
		.arc(Point::new(x0 + r, h - r), r, 90.0, 90.0)
		// Up the right wall to the ear's bottom-right.
		.line_to(Point::new(x1, FLARE))
		// Right ear, body wall bottom → outer top-right.
		.cubic_to(
			Point::new(x1, FLARE * 0.35),
			Point::new(w + 2.0 * FLARE - FLARE * 0.65, 0.0),
			Point::new(w + 2.0 * FLARE, 0.0),
		)
}

/// Builds the notch `Canvas`. Canvas width = `w + 2 * FLARE` so the ears sit
/// at the canvas's left and right edges, flush with the top edge of the
/// monitor. Nothing paints outside the notch so `mask_content(true)` tightly
/// hugs the drawn shape.
pub fn notch_shape(w: ReadSignal<f32>, h: ReadSignal<f32>, r: ReadSignal<f32>) -> Canvas {
	Canvas::new(move |pen| {
		let w = w.get();
		let h = h.get();
		let r = r.get();

		// Body plus both ear crescents, filled separately (like the QML's
		// Rectangle + two Shape paths) so the shared attachment edges don't
		// cancel in a combined nonzero fill.
		pen.fill(&body_path(w, h, r), NOTCH_FILL);
		pen.fill(&left_ear_path(), NOTCH_FILL);
		pen.fill(&right_ear_path(w), NOTCH_FILL);

		// Stroke the open outer edge (top edge unstroked → fuses into bezel).
		let stroke = Stroke::new(1.0, NOTCH_BORDER);
		pen.stroke(&notch_stroke_path(w, h, r), &stroke);
	})
	.style(move || {
		let w = w.get();
		let h = h.get();
		Style::new()
			.width(w + 2.0 * FLARE)
			.height(h)
			.clip(true)
	})
}