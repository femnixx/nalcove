//! Material Design 3 component library and layout system for the nalcove
//! notch. Every tab consumes these primitives so layout bounds, typography,
//! cards, sliders, dropdowns and switches are defined once and reused
//! everywhere — no per-tab overflow patching.

use std::rc::Rc;

use crabshell::prelude::*;
use crate::theme::*;

// ---------------------------------------------------------------------------
// Layout enforcers
// ---------------------------------------------------------------------------

/// Wraps every tab's content in `EXPANDED_W` × `EXPANDED_H` with symmetric
/// padding, constraining the inner slot strictly to `TAB_CONTENT_W` ×
/// `TAB_CONTENT_H` with `.clip(true)` so no child element can ever spill
/// past the notch border.
pub fn m3_tab_shell(content: impl Widget + 'static) -> Column {
	Column::new()
		.style(
			Style::new()
				.width(EXPANDED_W)
				.height(EXPANDED_H)
				.padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32)
				.padding_bottom(TAB_MARGIN_BOTTOM as u32),
		)
		.child(
			Column::new()
				.style(
					Style::new()
						.width(TAB_CONTENT_W)
						.height(TAB_CONTENT_H)
						.clip(true),
				)
				.child(content),
		)
}

/// Two-column split inside the tab content bounds. The left column takes
/// `left_w`; the right column fills the remaining width. Both columns are
/// constrained to `TAB_CONTENT_H`.
pub fn m3_split_two(
	left_w: f32,
	left: impl Widget + 'static,
	right: impl Widget + 'static,
) -> Row {
	let gap = PANE_GAP;
	let right_w = (TAB_CONTENT_W - left_w - gap).max(0.0);
	Row::new()
		.gap(gap as u32)
		.style(Style::new().width(TAB_CONTENT_W).height(TAB_CONTENT_H))
		.child(
			Column::new()
				.style(Style::new().width(left_w).height(TAB_CONTENT_H))
				.child(left),
		)
		.child(
			Column::new()
				.style(Style::new().width(right_w).height(TAB_CONTENT_H))
				.child(right),
		)
}

/// Three-column split inside the tab content bounds. Columns 1 and 2 take
/// `w1` and `w2`; column 3 fills the remaining width. All columns are
/// constrained to `TAB_CONTENT_H`.
pub fn m3_split_three(
	w1: f32,
	w2: f32,
	c1: impl Widget + 'static,
	c2: impl Widget + 'static,
	c3: impl Widget + 'static,
) -> Row {
	let gap = PANE_GAP * 2.0;
	let w3 = (TAB_CONTENT_W - w1 - w2 - gap).max(0.0);
	Row::new()
		.gap(gap as u32)
		.style(Style::new().width(TAB_CONTENT_W).height(TAB_CONTENT_H))
		.child(
			Column::new()
				.style(Style::new().width(w1).height(TAB_CONTENT_H))
				.child(c1),
		)
		.child(
			Column::new()
				.style(Style::new().width(w2).height(TAB_CONTENT_H))
				.child(c2),
		)
		.child(
			Column::new()
				.style(Style::new().width(w3).height(TAB_CONTENT_H))
				.child(c3),
		)
}

// ---------------------------------------------------------------------------
// Cards
// ---------------------------------------------------------------------------

/// Pre-styled M3 card: `CARD_BG`, `1.0px` `CARD_BORDER`, `RADIUS_LG`,
/// `CARD_PADDING`, `.clip(true)`.
pub fn m3_card() -> Column {
	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING as u32)
		.style(
			Style::new()
				.background(CARD_BG)
				.border(1.0, CARD_BORDER)
				.radius(RADIUS_LG)
				.clip(true),
		)
}

/// Compact variant using `CARD_PADDING_COMPACT`.
pub fn m3_card_compact() -> Column {
	Column::new()
		.padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
		.style(
			Style::new()
				.background(CARD_BG)
				.border(1.0, CARD_BORDER)
				.radius(RADIUS_LG)
				.clip(true),
		)
}

/// Recessed inner container: `CARD_LIFT`, `1.0px` `CARD_BORDER`,
/// `RADIUS_MD`.
pub fn m3_well() -> Column {
	Column::new()
		.style(
			Style::new()
				.background(CARD_LIFT)
				.border(1.0, CARD_BORDER)
				.radius(RADIUS_MD),
		)
}

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------

/// M3 overline: 10px bold uppercase `TEXT_MUTED`.
pub fn m3_overline(label: impl Into<String>) -> Text {
	Text::new(label.into())
		.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
}

/// M3 title: 14px bold `TEXT`.
pub fn m3_title(label: impl Into<String>) -> Text {
	Text::new(label.into())
		.style(Style::new().color(TEXT).font(type_title_medium()))
}

/// M3 row title: 12px bold `TEXT`.
pub fn m3_row_title(label: impl Into<String>) -> Text {
	Text::new(label.into())
		.style(Style::new().color(TEXT).font(type_label_large()))
}

/// M3 subtitle: 11px regular `TEXT_MUTED`.
pub fn m3_subtitle(label: impl Into<String>) -> Text {
	Text::new(label.into())
		.style(Style::new().color(TEXT_MUTED).font(type_body_small()))
}

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

/// M3 slider: a slim `6px` rounded track with a reactive fill bar and a
/// `14x14` circular thumb, vertically centered inside a `20px` hit target.
///
/// Maps pointer X across `0.0..=width` to `min + ratio * (max - min)` —
/// tap to seek, drag to slide — updating `value` and invoking
/// `on_change(new_val)` on every change (the initial render is skipped).
/// `accent` paints the fill bar and thumb border.
pub fn m3_slider(
	value: Signal<f32>,
	min: f32,
	max: f32,
	width: f32,
	accent: Color,
	on_change: impl Fn(f32) + 'static + Clone,
) -> Stack {
	let track_w = width;
	let track_h = 6.0;
	let track_y = 7.0;
	let thumb_size = 14.0;
	let thumb_y = 3.0;
	let span = (max - min).max(0.001);

	let ratio = move || ((value.get().clamp(min, max) - min) / span).clamp(0.0, 1.0);

	let fill_width = move || ratio() * track_w;
	let thumb_x = move || (ratio() * track_w - thumb_size / 2.0).clamp(0.0, track_w - thumb_size);

	let thumb_color = Color::hex("#F2F2F5");

	let on_change = Rc::new(on_change);

	let track = Column::new()
		.style(
			Style::new()
				.left(0.0)
				.top(track_y)
				.width(track_w)
				.height(track_h)
				.radius(RADIUS_PILL)
				.background(TRACK),
		);

	let fill = Column::new()
		.style(move || {
			Style::new()
				.left(0.0)
				.top(track_y)
				.width(fill_width())
				.height(track_h)
				.radius(RADIUS_PILL)
				.background(accent)
		});

	let thumb = Column::new()
		.style(move || {
			Style::new()
				.left(thumb_x())
				.top(thumb_y)
				.width(thumb_size)
				.height(thumb_size)
				.radius(RADIUS_PILL)
				.background(thumb_color)
				.border(2.0, accent)
		});

	let on_change_drag = on_change.clone();
	let hit = Button::new(Spacer::new().style(Style::new().width(1.0).height(1.0)))
		.style(
			Style::new()
				.width(track_w)
				.height(20.0)
				.background(Color::rgba(0, 0, 0, 0))
				.border(0.0, Color::rgba(0, 0, 0, 0)),
		)
		.cursor(CursorShape::Pointer)
		.on_drag(move |_cx, drag: Drag| {
			let x = drag.position.x.clamp(0.0, track_w);
			let ratio = (x / track_w).clamp(0.0, 1.0);
			let new_val = min + ratio * (max - min);
			value.set(new_val);
			on_change_drag(new_val);
		});

	Stack::new()
		.style(Style::new().width(width).height(20.0))
		.child(track)
		.child(fill)
		.child(thumb)
		.child(hit)
}

// ---------------------------------------------------------------------------
// Dropdown (floating on-top overlay menu)
// ---------------------------------------------------------------------------

/// True toggleable M3 dropdown whose menu floats on top of the UI via
/// `cx.open_popup`, anchored to the trigger button. Clicking the trigger
/// toggles `is_open` and flips the chevron (`\u{f078}` down closed /
/// `\u{f077}` up open). Clicking an option calls `on_select(id)` and closes
/// the menu; clicking outside or re-clicking the trigger also closes it.
pub fn m3_dropdown(
	is_open: Signal<bool>,
	current_label: impl Fn() -> String + 'static,
	items: impl Fn() -> Vec<(String, String)> + 'static,
	width: f32,
	on_select: impl Fn(String) + 'static + Clone,
) -> Column {
	let on_select = Rc::new(on_select);
	let items = Rc::new(items);
	let current_label = Rc::new(current_label);

	let trigger = {
		let current_label = current_label.clone();

		Button::new(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(PILL_BTN_H))
				.child(
					Text::new(move || current_label())
						.elide(Elide::End)
						.style(Style::new().color(TEXT).font(type_label_small())),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					Text::new(move || {
						if is_open.get() {
							"\u{f077}".to_string()
						} else {
							"\u{f078}".to_string()
						}
					})
					.style(Style::new().font(icon(10.0)).color(TEXT_MUTED)),
				),
		)
		.style(move || {
			Style::new()
				.width(width)
				.height(PILL_BTN_H)
				.padding(0, 10)
				.radius(RADIUS_SM)
				.background(SURFACE_ELEVATED)
				.border(
					1.0,
					if is_open.get() { ACCENT } else { RIM_LIGHT },
				)
		})
		.cursor(CursorShape::Pointer)
		.on_click(move |cx| {
			if is_open.get() {
				is_open.set(false);
			} else {
				is_open.set(true);
				let on_select = on_select.clone();
				let items = items.clone();
				let is_open_for_close = is_open;
				cx.open_popup(move |_| {
					let menu_items = move || items();
					let menu = Column::new()
						.gap(SPACE_XS as u32)
						.style(Style::new().width(width))
						.children_keyed(
							menu_items,
							|(name, _)| name.clone(),
							move |_cx, item| {
								let (name, desc) = item.get();
								let on_select = on_select.clone();
								let is_open_for_close = is_open_for_close;
								// Clone _cx into owned Cxs so the effect is 'static and
								// can close the popup when is_open is toggled off externally.
								let cx_effect = _cx.clone();
								_cx.effect(move || {
									if !is_open_for_close.get() {
										cx_effect.close_popup();
									}
								});
								Button::new(
									Text::new(desc)
										.elide(Elide::End)
										.style(Style::new().color(TEXT).font(type_body_small())),
								)
								.style(
									Style::new()
										.width(width - 16.0)
										.height(28.0)
										.radius(RADIUS_SM)
										.background(Color::rgba(0, 0, 0, 0))
										.border(0.0, Color::rgba(0, 0, 0, 0)),
								)
								.cursor(CursorShape::Pointer)
								.on_click(move |cx| {
									on_select(name.clone());
									is_open_for_close.set(false);
									cx.close_popup();
								})
							},
						);
					PopupWindow::new()
						.style(
							Style::new()
								.background(CARD_ELEVATED)
								.border(1.0, ACCENT)
								.radius(RADIUS_SM)
								.padding(4, 4),
						)
						.adjustment(Adjust::FLIP | Adjust::SLIDE)
						.on_close(move || {
							is_open_for_close.set(false);
						})
						.child(
							ScrollView::new(menu)
								.style(Style::new().width(width).max_height(140.0).clip(true)),
						)
				});
			}
		})
	};

	Column::new()
		.gap(SPACE_XS as u32)
		.style(Style::new().width(width))
		.child(trigger)
}

// ---------------------------------------------------------------------------
// Pill toggle switch
// ---------------------------------------------------------------------------

/// Standardized M3 pill toggle switch: `40x22` pill (`RADIUS_PILL`) with
/// reactive track fill (`ACCENT` when `on`, `TRACK` when `off`) and
/// reactive thumb position (`left` when `off`, `right` when `on`).
pub fn m3_switch(
	cx: &Cx,
	value: Signal<bool>,
	on_change: impl Fn(bool) + 'static + Clone,
) -> Button {
	let on_change = Rc::new(on_change);

	let track_w = 40.0;
	let track_h = 22.0;
	let thumb_size = 18.0;
	let thumb_margin = 2.0;

	let thumb_x = cx.memo(move || {
		if value.get() {
			track_w - thumb_size - thumb_margin
		} else {
			thumb_margin
		}
	});

	let track_style = move || {
		Style::new()
			.width(track_w)
			.height(track_h)
			.radius(RADIUS_PILL)
			.background(if value.get() { ACCENT } else { TRACK })
			.border(0.0, Color::rgba(0, 0, 0, 0))
	};

	let thumb_style = move || {
		Style::new()
			.width(thumb_size)
			.height(thumb_size)
			.radius(RADIUS_PILL)
			.background(Color::hex("#F2F2F5"))
			.border(0.0, Color::rgba(0, 0, 0, 0))
			.left(thumb_x.get())
			.top((track_h - thumb_size) / 2.0)
	};

	Button::new(
		Stack::new()
			.style(track_style)
			.child(
				Stack::new()
					.style(thumb_style)
			),
	)
	.cursor(CursorShape::Pointer)
	.on_click(move |_: &Cx| {
		let new_val = !value.get();
		value.set(new_val);
		on_change(new_val);
	})
}
