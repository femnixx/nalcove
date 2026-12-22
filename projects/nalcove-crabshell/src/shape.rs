//! The concave "vampire-ear" notch shape, drawn with a `Canvas` (tiny-skia).
//!
//! The body is a rounded rect whose bottom corners are rounded and whose top
//! edge is square. Two concave cubic "ears" bulge outward from the top-left
//! and top-right corners, mirroring `NotchShape.qml`. Nothing paints outside
//! the notch bounds, so `PanelWindow::mask_content(true)` tightly hugs the
//! drawn shape and lets pointer input pass through everywhere else.

use crabshell::prelude::*;
use crate::theme::{FLARE, NOTCH_BORDER, NOTCH_FILL};

/// Padding between the body and each ear, and between the ear and the canvas
/// edge.
const PAD: f32 = 2.0;

/// The body: a rounded rect with square top corners and rounded bottom
/// corners, filled with the notch color.
fn body_path(ox: f32, w: f32, h: f32, r: f32) -> Path {
	Path::new()
		.move_to(Point::new(ox, 0.0))
		.line_to(Point::new(ox + w, 0.0))
		.line_to(Point::new(ox + w, h - r))
		.arc(Point::new(ox + w - r, h - r), r, 0.0, 90.0)
		.line_to(Point::new(ox + r, h))
		.arc(Point::new(ox + r, h - r), r, 90.0, 90.0)
		.line_to(Point::new(ox, h - r))
		.close()
}

/// The left ear: a concave cubic bulge just outside the body's top-left
/// corner.
fn left_ear_path(ox: f32, pad: f32) -> Path {
	let lx = ox - FLARE - pad; // ear's left edge
	let rx = ox - pad; // ear's right edge, just left of the body
	Path::new()
		.move_to(Point::new(lx, 0.0))
		.line_to(Point::new(rx, 0.0))
		.line_to(Point::new(rx, FLARE))
		.cubic_to(
			Point::new(rx, FLARE * 0.35),
			Point::new(lx + FLARE * 0.65, 0.0),
			Point::new(lx, 0.0),
		)
		.close()
}

/// The right ear: a concave cubic bulge just outside the body's top-right
/// corner.
fn right_ear_path(ox: f32, w: f32, pad: f32) -> Path {
	let lx = ox + w + pad; // ear's left edge, just right of the body
	let rx = lx + FLARE; // ear's right edge
	Path::new()
		.move_to(Point::new(lx, 0.0))
		.line_to(Point::new(rx, 0.0))
		.cubic_to(
			Point::new(lx + FLARE * 0.35, 0.0),
			Point::new(lx, FLARE * 0.35),
			Point::new(lx, FLARE),
		)
		.line_to(Point::new(lx, 0.0))
		.close()
}

/// Builds the notch `Canvas`. Its style sizes the canvas to `width =
/// w + 2 * (FLARE + PAD)`, `height = h`; the paint closure redraws whenever
/// `w`, `h` or `r` changes.
pub fn notch_shape(w: ReadSignal<f32>, h: ReadSignal<f32>, r: ReadSignal<f32>) -> Canvas {
	let pad = PAD;
	Canvas::new(move |pen| {
		let w = w.get();
		let h = h.get();
		let r = r.get();
		let ox = FLARE + pad; // body's x offset within the canvas

		let body = body_path(ox, w, h, r);
		pen.fill(&body, NOTCH_FILL);

		pen.fill(&left_ear_path(ox, pad), NOTCH_FILL);
		pen.fill(&right_ear_path(ox, w, pad), NOTCH_FILL);

		let stroke = Stroke::new(1.0, NOTCH_BORDER);
		pen.stroke(&body, &stroke);
	})
	.style(move || {
		let w = w.get();
		let h = h.get();
		Style::new()
			.width(w + 2.0 * (FLARE + pad))
			.height(h)
			.clip(true)
	})
}
