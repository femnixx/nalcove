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

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crabshell::prelude::*;
use crate::header::header as header_widget;
use crate::peek::peek as peek_widget;
use crate::pill::pill;
use crate::shape::notch_shape;
use crate::tabs::{
	apps_tab, audio_tab, bluetooth_tab, calendar_tab, clipboard_tab, home_tab, media_tab,
			monitor_tab, network_tab, notifs_tab, notes_tab, power_tab, shelf_tab, settings_tab,
	system_tab, timer_tab, wallpaper_tab, weather_tab,
};
use crate::theme::*;

fn log(m: &str) {
	eprintln!("[notch] {m}");
}

pub fn window(
	cx: &Cx,
	o: &Output,
	peek: Signal<bool>,
	expanded: Signal<bool>,
	any_hovered: Signal<bool>,
	hovereds: Rc<RefCell<Vec<Signal<bool>>>>,
) -> PanelWindow {
	let hovered = cx.signal(false);
	// Track whether *any* output's notch is hovered. The peek/expanded state
	// is shared across outputs (one panel per output, one hover state), so
	// each output must not restart the grace collapse while a different
	// output is being hovered: that closed the shared peek in a loop.
	hovereds.borrow_mut().push(hovered);
	cx.effect(move || {
		let any = hovereds.borrow().iter().any(|s| s.get());
		if any != any_hovered.get_untracked() {
			any_hovered.set(any);
		}
	});
	let pinned = cx.signal(false);
	let more_expanded = cx.signal(true);
	let header_h = cx.signal(if more_expanded.get() { 90.0 } else { 44.0 });
	cx.effect(move || {
		let h = if more_expanded.get() { 90.0 } else { 44.0 };
		header_h.set(h);
	});
	// Log hover transitions so a peek that "opens slightly and closes"
	// can be traced to whether it is a pointer leave vs a grace collapse.
	cx.effect(move || {
		if hovered.get() {
			log("hover IN");
		} else {
			log("hover OUT");
		}
	});
	// Guard that suppresses any auto-collapse triggered by the click that just
	// opened State 2 (prevents a click/focus/pointer-leave race from closing
	// the hub immediately after opening it). Manual actions (Escape, the
	// close button) always collapse.
	let just_expanded = cx.signal(false);
	// Suppresses the grace collapse briefly when peek opens (hover or pill
	// click), so the pill→peek size transition can't flicker `hovered` off and
	// immediately restart grace, which made the peek open-then-close and
	// forced a double-click/hover.
	let peek_guard = cx
		.after(Duration::from_millis(300), move || {
			just_expanded.set(false);
		})
		.stopped();
	let grace = cx
		.after(Duration::from_millis(HOVER_GRACE_MS), move || {
			if !just_expanded.get()
				&& !any_hovered.get_untracked()
				&& !pinned.get_untracked()
				&& !expanded.get_untracked()
			{
				log("grace fired -> peek=false (state 0 pill)");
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
	// `just_expanded` is also set here (and on pill click) so the pill→peek
	// size transition can't flicker `hovered` off and immediately restart the
	// grace collapse, which previously made the peek open-then-close and
	// forced a double-click/hover.
	cx.effect(move || {
		if hovered.get() && !peek.get() && !expanded.get() && !just_expanded.get() {
			log("hover -> peek (state 1)");
			// Set the guard BEFORE peeking so the collapsing effect never observes
			// peek=true with the guard still false and restarts grace mid-transition.
			just_expanded.set(true);
			peek_guard.restart();
			peek.set(true);
		}
	});
	cx.effect(move || {
		// `peek_guard.running()` is a second layer: while the 300ms transition
		// guard is armed we must not restart the grace collapse even if
		// `just_expanded` was momentarily false during the reactive flush.
		let collapsing = !any_hovered.get()
			&& peek.get()
			&& !expanded.get()
			&& !pinned.get()
			&& !just_expanded.get()
			&& !peek_guard.running();
		if collapsing {
			log("leave peek -> grace restart (will collapse to pill if still not hovered/pinned)");
			grace.restart();
		} else if any_hovered.get() || pinned.get() || expanded.get() || just_expanded.get() || peek_guard.running() {
			grace.stop();
		}
	});

	let open_state2 = move |_cx: &Cx| {
		log("open_state2 -> state 2 (expanded hub)");
		grace.stop();
		expanded.set(true);
		peek.set(false);
		just_expanded.set(true);
		let guard = just_expanded;
		_cx.after(Duration::from_millis(300), move || {

			guard.set(false);
		});
	};

	// Collapse everything back to the pill (state 0), unless the peek is
	// locked open: then just shrink the hub to the peek and keep it pinned.
	let close = move |_cx: &Cx| {
		grace.stop();
		if pinned.get_untracked() {
			log("close -> state 1 (peek), stays pinned");
			expanded.set(false);
			peek.set(true);
			just_expanded.set(true);
			let guard = just_expanded;
			_cx.after(Duration::from_millis(300), move || guard.set(false));
		} else {
			log("close -> state 0 (pill), unpins");
			pinned.set(false);
			expanded.set(false);
			peek.set(false);
		}
	};

	// Collapse the hub to the hover peek (state 1) without closing the
	// notifier entirely.
	let collapse_to_peek = move |cx: &Cx| {
		log("collapse_to_peek -> state 1 (preview); auto-collapses to pill if not pinned/hovered");
		grace.stop();
		expanded.set(false);
		peek.set(true);
		just_expanded.set(true);
		let guard = just_expanded;
		cx.after(Duration::from_millis(300), move || {

			guard.set(false);
		});
	};

	let toggle_pin = move || {
		let new_val = !pinned.get_untracked();

		pinned.update(|v| *v = new_val);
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
				// The hub background follows the header height, so the body
				// keeps its own height and the bottom padding stays put when
				// the More row collapses (90 vs 44).
				2 => header_h.get() + HUB_BODY_H,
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
				// Shrink to the preview (state 1); if it isn't pinned the
				// grace timer then returns it to the pill (state 0).
				// A pinned preview stays open.
				collapse_to_peek(_cx);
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
								just_expanded.set(true);
								peek_guard.restart();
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
						// Clone per build so the view can re-run; the wrapper
						// button also expands on empty-body clicks (the peek's
						// catcher only covers what's left of the content).
						let expand = open_state2.clone();
						let content = peek_widget(cx, pinned, expand.clone());
						Button::new(content)
							.hovered(hovered)
							.cursor(CursorShape::Pointer)
							.on_click(move |cx| {
								log("peek click -> open_state2 (single click expands)");
								expand(cx);
							})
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
						let header = header_widget(
							cx,
							current_tab,
							on_select,
							pinned,
							toggle_pin,
							collapse_to_peek,
							close.clone(),
							more_expanded,
							move || header_h.get(),
						);
						let placeholder = |_cx: &Cx, label: &str| {
							Stack::new()
								.style(Style::new().width(HUB_W).height(HUB_BODY_H))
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
											Style::new().color(TEXT_MUTED).font(type_title_medium()),
										))
										.child(Text::new("Placeholder — coming in Phase 2 & 3").style(
											Style::new().color(TEXT_DIM).font(type_body_small()).line_height(0.85),
										)),
								)
						};
						let body = Column::new()
							.style(move || {
								Style::new()
									.width(w_now.get())
									.height((h_now.get() - header_h.get()).max(0.0))
							})
							.children_keyed(
								move || vec![current_tab.get()],
								|tab| tab.clone(),
								move |cx, tab| {
									let tab = tab.get();
									match tab.as_str() {
										"Home" => home_tab(cx, on_select.clone()),
										"Media" => Column::new().child(media_tab(cx)),
										"Shelf" => Column::new().child(shelf_tab(cx)),
					"Monitor" => Column::new().child(monitor_tab(cx)),
										"Notes" => Column::new().child(notes_tab(cx)),
										"Calendar" => Column::new().child(calendar_tab(cx)),
										"Audio" => Column::new().child(audio_tab(cx)),
										"Timer" => Column::new().child(timer_tab(cx)),
										"Apps" => Column::new().child(apps_tab(cx)),
										"Wallpaper" => Column::new().child(wallpaper_tab(cx)),
										"System" => Column::new().child(system_tab(cx)),
										"Clipboard" => Column::new().child(clipboard_tab(cx)),
										"Bluetooth" => Column::new().child(bluetooth_tab(cx)),
										"Network" => Column::new().child(network_tab(cx)),
										"Power" => Column::new().child(power_tab(cx)),
										"Notifs" => Column::new().child(notifs_tab(cx)),
										"Weather" => Column::new().child(weather_tab(cx)),
										"Settings" => Column::new().child(settings_tab(cx)),
										_ => Column::new().child(placeholder(cx, &tab)),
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
							.on_click(move |cx| {
								// Click on the hub background (not a tab/control)
								// shrinks the hub to the preview (state 1). If it
								// isn't pinned the grace timer then returns it to
								// the pill (state 0).
								log("hub background/outside click -> collapse_to_peek");
								grace.stop();
								expanded.set(false);
								peek.set(true);
								just_expanded.set(true);
								let guard = just_expanded;
								cx.after(Duration::from_millis(300), move || guard.set(false));
							})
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
