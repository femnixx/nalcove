//! The overlay panel: one per output, fixed-size with the animated notch
//! shape positioned inside via style offsets (never animating the window
//! dimensions, so the compositor is not flooded with configure events).
//! `mask_content(true)` restricts pointer input to the drawn notch bounds.

use std::time::Duration;

use crabshell::prelude::*;
use crate::peek::peek as peek_widget;
use crate::pill::pill;
use crate::shape::notch_shape;
use crate::theme::*;

pub fn window(cx: &Cx, o: &Output, peek: Signal<bool>) -> PanelWindow {
	let hovered = cx.signal(false);
	let grace = cx
		.after(Duration::from_millis(HOVER_GRACE_MS), move || {
			if !hovered.get_untracked() {
				peek.set(false);
			}
		})
		.stopped();

	let peek_on = move || peek.get();
	// Hovering the notch opens the peek; leaving starts the grace collapse.
	cx.effect(move || {
		if hovered.get() && !peek.get() {
			peek.set(true);
		}
	});
	cx.effect(move || {
		if !hovered.get() && peek.get() {
			grace.restart();
		} else if hovered.get() {
			grace.stop();
		}
	});

	// Animated shape goals for the active state.
	let w = cx.spring(move || if peek_on() { PEEK_W } else { PILL_W }, spring());
	let h = cx.spring(move || if peek_on() { PEEK_H } else { PILL_H }, spring());
	let r = cx.spring(
		move || if peek_on() { RADIUS_EXPANDED } else { RADIUS_COLLAPSED },
		spring(),
	);

	// Cross-fade the pill and peek content.
	let pill_a = fade(cx, move || !peek_on());
	let peek_a = fade(cx, peek_on);

	// Output width, to center the notch within the full-width panel.
	let info = cx.output_info(o.name());
	let output_w = cx.memo(move || {
		info.with(|i| i.as_ref().map_or(WIN_W as f32, |info| info.width as f32))
	});
	let canvas_w = cx.memo(move || w.value().get() + 2.0 * (FLARE + 2.0));
	let notch_left = cx.memo(move || (output_w.get() - canvas_w.get()) / 2.0);

	let toggle = move |_cx: &Cx| {
		grace.stop();
		peek.update(|p| *p = !*p);
	};

	PanelWindow::new(o)
		.anchors(Edge::Top | Edge::Left | Edge::Right)
		.height(WIN_H as u32)
		.layer(Layer::Top)
		.exclusive_zone(0)
		.namespace("nalcove-notch")
		.keyboard_focus(KeyboardFocus::None)
		.mask_content(true)
		.on_key(move |_cx, e| {
			if e.key == Key::Escape {
				peek.set(false);
				true
			} else {
				false
			}
		})
		.style(TRANSPARENT)
		.child(
			Stack::new()
				.style(move || {
					Style::new()
						.width(output_w.get())
						.height(WIN_H as f32)
				})
				.child(
					// The animated notch shape; nothing paints outside it.
					notch_shape(w.value(), h.value(), r.value()).style(move || {
						let left = notch_left.get();
						let width = canvas_w.get();
						let height = h.value().get();
						Style::new()
							.left(left)
							.top(0.0)
							.width(width)
							.height(height)
					}),
				)
				// Collapsed pill (state 0), cross-faded in.
				.child_when(
					move || !peek_on() || pill_a.get() > 0.003,
					move |cx| {
						let content = pill(cx);
						Button::new(content)
							.hovered(hovered)
							.cursor(CursorShape::Pointer)
							.on_click(move |cx| toggle(cx))
							.style(move || {
								let left = (output_w.get() - PILL_W) / 2.0;
								let height = h.value().get();
								Style::new()
									.left(left)
									.top(0.0)
									.width(PILL_W)
									.height(height)
									.opacity(pill_a.get())
							})
							.visible(move || !peek_on() || pill_a.get() > 0.003)
					},
				)
				// Hover peek (state 1), cross-faded in.
				.child_when(
					move || peek_on() || peek_a.get() > 0.003,
					move |cx| {
						let content = peek_widget(cx, peek);
						Button::new(content)
							.hovered(hovered)
							.cursor(CursorShape::Pointer)
							.on_click(move |_cx| {
								peek.set(false);
							})
							.style(move || {
								let left = (output_w.get() - PEEK_W) / 2.0;
								let height = h.value().get();
								Style::new()
									.left(left)
									.top(0.0)
									.width(PEEK_W)
									.height(height)
									.opacity(peek_a.get())
							})
							.visible(move || peek_on() || peek_a.get() > 0.003)
					},
				),
		)
}
