//! The overlay panel: one per output, fixed-size with the animated notch
//! shape positioned inside via style offsets (never animating the window
//! dimensions, so the compositor is not flooded with configure events).
//! `mask_content(true)` restricts pointer input to the drawn notch bounds.
//!
//! Three states:
//!   0 = collapsed pill, 1 = hover peek, 2 = expanded hub.
//! Clicking the peeked notch body (or the expand button / `crabshell ipc
//! notch expand`) opens State 2. State 2 takes KeyboardFocus::OnDemand;
//! collapse restores KeyboardFocus::None.

use std::time::Duration;

use crabshell::prelude::*;
use crate::header::header as header_widget;
use crate::peek::peek as peek_widget;
use crate::pill::pill;
use crate::shape::notch_shape;
use crate::tabs::{calendar_tab, home_tab, media_tab, notes_tab, shelf_tab};
use crate::theme::*;

pub fn window(cx: &Cx, o: &Output, peek: Signal<bool>, expanded: Signal<bool>) -> PanelWindow {
	let hovered = cx.signal(false);
	let pinned = cx.signal(false);
	// Guard that suppresses any auto-collapse triggered by the click that just
	// opened State 2 (prevents a click/focus/pointer-leave race from closing
	// the hub immediately after opening it). Manual actions (Escape, the
	// close button) always collapse.
	let just_expanded = cx.signal(false);
	let grace = cx
		.after(Duration::from_millis(HOVER_GRACE_MS), move || {
			if !just_expanded.get()
				&& !hovered.get_untracked()
				&& !pinned.get_untracked()
				&& !expanded.get_untracked()
			{
				peek.set(false);
			}
		})
		.stopped();

	let peek_on = move || peek.get();
	let expanded_on = move || expanded.get();
	let state = move || {
		if expanded_on() {
			2
		} else if peek_on() {
			1
		} else {
			0
		}
	};

	// Hovering the notch opens the peek; leaving starts the grace collapse
	// (unless the peek is locked open, we're expanded, or we just expanded).
	cx.effect(move || {
		if hovered.get() && !peek.get() && !expanded.get() && !pinned.get() && !just_expanded.get() {
			peek.set(true);
		}
	});
	cx.effect(move || {
		let collapsing = !hovered.get()
			&& peek.get()
			&& !expanded.get()
			&& !pinned.get()
			&& !just_expanded.get();
		if collapsing {
			grace.restart();
		} else if hovered.get() || pinned.get() || expanded.get() || just_expanded.get() {
			grace.stop();
		}
	});

	let open_state2 = move |_cx: &Cx| {
		grace.stop();
		expanded.set(true);
		peek.set(false);
		just_expanded.set(true);
		let guard = just_expanded;
		_cx.after(Duration::from_millis(300), move || {
			guard.set(false);
		});
	};

	// Collapse everything back to the pill (state 0).
	let collapse = move |_cx: &Cx| {
		grace.stop();
		expanded.set(false);
		peek.set(false);
	};

	// Animated shape goals for the active state.
	let w = cx.spring(
		move || {
			match state() {
				2 => HUB_W,
				1 => PEEK_W,
				_ => PILL_W,
			}
		},
		spring(),
	);
	let h = cx.spring(
		move || {
			match state() {
				2 => HUB_H,
				1 => PEEK_H,
				_ => PILL_H,
			}
		},
		spring(),
	);
	let r = cx.spring(
		move || {
			if state() == 0 {
				RADIUS_COLLAPSED
			} else {
				RADIUS_EXPANDED
			}
		},
		spring(),
	);
	// Memoized live spring values: the style closures must track these the
	// same way `canvas_w` does, otherwise the peek height can stay stale at
	// the collapsed value while the content is already expanded.
	let h_now = cx.memo(move || h.value().get());
	let w_now = cx.memo(move || w.value().get());

	// Cross-fade the pill, peek, and expanded hub.
	let pill_a = fade(cx, move || state() == 0);
	let peek_a = fade(cx, move || state() == 1);
	let hub_a = fade(cx, move || state() == 2);

	// Output width, to center the notch within the full-width panel.
	let info = cx.output_info(o.name());
	let output_w = cx.memo(move || {
		info.with(|i| i.as_ref().map_or(WIN_W as f32, |info| info.width as f32))
	});
	let canvas_w = cx.memo(move || w_now.get() + 2.0 * FLARE);
	let notch_left = cx.memo(move || (output_w.get() - canvas_w.get()) / 2.0);


	PanelWindow::new(o)
		.anchors(Edge::Top | Edge::Left | Edge::Right)
		.height(move || (h_now.get() + MARGIN) as u32)
		.layer(Layer::Top)
		.exclusive_zone(0)
		.namespace("nalcove-notch")
		.keyboard_focus(move || {
			if state() == 2 {
				KeyboardFocus::OnDemand
			} else {
				KeyboardFocus::None
			}
		})
		.mask_content(true)
		.on_key(move |_cx, e| {
			if e.key == Key::Escape {
				collapse(_cx);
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
						let height = h_now.get();
						Style::new()
							.left(left)
							.top(0.0)
							.width(width)
							.height(height)
					}),
				)
				// Collapsed pill (state 0), cross-faded in.
				.child_when(
					move || state() == 0 || pill_a.get() > 0.003,
					move |cx| {
						let content = pill(cx);
						Button::new(content)
							.hovered(hovered)
							.cursor(CursorShape::Pointer)
							.on_click(move |_cx| {
								grace.stop();
								peek.set(true);
							})
							.style(move || {
								let left = (output_w.get() - PILL_W) / 2.0;
								let height = h_now.get();
								Style::new()
									.left(left)
									.top(0.0)
									.width(PILL_W)
									.height(height)
									.opacity(pill_a.get())
							})
							.visible(move || state() == 0 || pill_a.get() > 0.003)
					},
				)
				// Hover peek (state 1), cross-faded in. Clicking the peek body
				// (the peek widget's own catcher) expands into State 2.
				.child_when(
					move || state() == 1 || peek_a.get() > 0.003,
					move |cx| {
						let content = peek_widget(cx, pinned, open_state2);
						Button::new(content)
							.hovered(hovered)
							.cursor(CursorShape::Pointer)
							.style(move || {
								let left = (output_w.get() - PEEK_W) / 2.0;
								let height = h_now.get();
								Style::new()
									.left(left)
									.top(0.0)
									.width(PEEK_W)
									.height(height)
									.opacity(peek_a.get())
							})
							.visible(move || state() == 1 || peek_a.get() > 0.003)
					},
				)
				// Expanded hub (state 2): header + tab body below. The
				// background Canvas (notch_shape) and this content share the
				// exact same centered box (left, top, width, height springs)
				// so the hub is never transparent, never pinned to (0, 0),
				// and never misaligned. Content is clipped to the body.
				.child_when(
					move || state() == 2 || hub_a.get() > 0.003,
					move |cx| {
						let current_tab = cx.signal("Home".to_string());
						let on_select = move |label: &str| {
							current_tab.set(label.to_string());
						};
						let header = header_widget(cx, current_tab, on_select, collapse);
						let placeholder = |_cx: &Cx, label: &str| {
							Stack::new()
								.style(Style::new().width(HUB_W).height(HUB_H))
								.child(
									Column::new()
										.align(Align::Center)
										.justify(Justify::Center)
										.gap(8)
										.style(Style::new().grow(1.0))
										.child(Text::glyph("\u{f128}").style(
											Style::new().font(icon(30.0)).line_height(0.85).color(TEXT_DIM),
										))
										.child(Text::new(label).style(
											Style::new().color(TEXT_MUTED).font(text_bold(13.0)),
										))
										.child(Text::new("Placeholder — coming in Phase 2 & 3").style(
											Style::new().color(TEXT_DIM).font(text(11.0)).line_height(0.85),
										)),
								)
						};
						let body = Column::new()
							.style(move || {
								Style::new()
									.width(w_now.get())
									.height((h_now.get() - HEADER_H).max(0.0))
							})
							.children_keyed(
								move || vec![current_tab.get()],
								|tab| tab.clone(),
								move |cx, tab| {
									let tab = tab.get();
									match tab.as_str() {
										"Home" => home_tab(cx),
										"Media" => media_tab(cx),
										"Shelf" => shelf_tab(cx),
										"Notes" => notes_tab(cx),
										"Calendar" => calendar_tab(cx),
										_ => placeholder(cx, &tab),
									}
								},
							);
						let content = Column::new()
							.child(header)
							.child(body)
							.style(move || {
								Style::new()
									.width(w_now.get())
									.height(h_now.get())
									.clip(true)
							});
						Button::new(content)
							.hovered(hovered)
							.cursor(CursorShape::Default)
							.style(move || {
								let left = notch_left.get() + FLARE;
								let width = w_now.get();
								let height = h_now.get();
								Style::new()
									.left(left)
									.top(0.0)
									.width(width)
									.height(height)
									.opacity(hub_a.get())
							})
							.visible(move || state() == 2 || hub_a.get() > 0.003)
					},
				),
		)
}
