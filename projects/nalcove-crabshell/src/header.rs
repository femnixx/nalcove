//! The expanded hub (state 2) navigation header, ported from `NotchXHeader.qml`.
//! Shows all 14 tab icons/buttons in QML tab order: tabs 1–5 (Home, Media,
//! Shelf, Notes, Calendar) are functional; tabs 6–14 are clean placeholders
//! until Phase 2 & 3. A clock + collapse action sit on the right.

use crabshell::prelude::*;
use crate::theme::*;

/// Ordered tab list, matching `NotchXHeader.qml`'s primary tab order.
const TABS: [(&str, &str); 14] = [
	("Home", "\u{f015}"),
	("Media", "\u{f001}"),
	("Shelf", "\u{f07c}"),
	("Notes", "\u{f02d}"),
	("Calendar", "\u{f073}"),
	("Audio", "\u{f1de}"),
	("Timer", "\u{f017}"),
	("Apps", "\u{f00a}"),
	("Wallpaper", "\u{f03e}"),
	("System", "\u{f085}"),
	("Monitor", "\u{f108}"),
	("Clipboard", "\u{f0ea}"),
	("Bluetooth", "\u{f294}"),
	("Network", "\u{f1eb}"),
];

/// Functional tabs (ports happen in Phase 1); the rest are placeholders.
fn is_real_tab(label: &str) -> bool {
	matches!(
		label,
		"Home" | "Media" | "Shelf" | "Notes" | "Calendar"
	)
}

pub fn header(
	cx: &Cx,
	current_tab: Signal<String>,
	on_select: impl Fn(&str) + 'static + Clone,
	collapse: impl Fn(&Cx) + 'static,
) -> Stack {
	let clock = cx.clock(Precision::Minute);
	let date = move || clock.with(|c| c.strftime("%a %-d").to_string());
	let time = move || clock.with(|c| c.strftime("%H:%M").to_string());

	let active = move |label: &'static str| current_tab.get() == label;

	let select_tab = move |label: &'static str| {
		on_select(label);
	};

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(HEADER_H))
		.child(
			Column::new()
				.padding(6, 16)
				.gap(4)
				.style(Style::new().width(EXPANDED_W).height(HEADER_H))
				.child(
					// Row 1: 14 tabs left | date/time + collapse right.
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(
							Style::new()
								.width(EXPANDED_W - 32.0)
								.height(30.0),
						)
						.child(tabs_row(select_tab, active))
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(header_right(cx, date, time, collapse)),
				),
		)
}

/// The 14 tab chips in QML order. Tabs 1–5 select real views; 6–14 are
/// dimmed placeholders.
fn tabs_row(
	select_tab: impl Fn(&'static str) + 'static + Clone,
	active: impl Fn(&'static str) -> bool + Copy + 'static,
) -> Row {
	let mut row = Row::new().gap(6).align(Align::Center);
	for (label, glyph) in TABS {
		let real = is_real_tab(label);
		row = row.child(tab_chip(label, glyph, real, select_tab.clone(), active));
	}
	row
}

/// One tab chip.
fn tab_chip(
	label: &'static str,
	glyph: &'static str,
	real: bool,
	select_tab: impl Fn(&'static str) + 'static + Clone,
	active: impl Fn(&'static str) -> bool + Copy + 'static,
) -> Button {
	let on = active(label);
	let inner = Column::new()
		.align(Align::Center)
		.justify(Justify::Center)
		.gap(1)
		.child(Text::glyph(glyph).style(
			Style::new()
				.font(icon(10.0))
				.color(if on { ACCENT } else { if real { TEXT } else { TEXT_DIM } }),
		))
		.child(Text::new(label).style(
			Style::new()
				.color(if on { ACCENT } else { if real { TEXT } else { TEXT_DIM } })
				.font(Font::new(UI_FONT, 8.0).weight(if on { 700 } else { 400 })),
		));
	Button::new(inner)
		.style(move || {
			let on = active(label);
			Style::new()
				.width(46.0)
				.height(28.0)
				.radius(8.0)
				.background(if on { Color::hex("#1E1E22") } else { SURFACE_LITE })
				.border(1.0, if on { ACCENT } else { RIM_LIGHT })
		})
		.cursor(if real { CursorShape::Pointer } else { CursorShape::Default })
		.on_click(move |_| {
			if real {
				select_tab(label);
			}
		})
}

fn header_right(
	cx: &Cx,
	date: impl Fn() -> String + 'static,
	time: impl Fn() -> String + 'static,
	collapse: impl Fn(&Cx) + 'static,
) -> Row {
	Row::new()
		.gap(10)
		.align(Align::Center)
		.style(Style::new().height(26.0))
		.child(
			Column::new()
				.align(Align::Center)
				.gap(1)
				.child(Text::new(move || date()).style(
					Style::new().color(TEXT_MUTED).font(text(11.0)),
				))
				.child(Text::new(move || time()).style(
					Style::new().color(TEXT).font(text_bold(12.0)),
				)),
		)
		.child(collapse_button(cx, collapse))
}

/// Collapse (close) action pill: returns to State 0.
fn collapse_button(_cx: &Cx, collapse: impl Fn(&Cx) + 'static) -> Button {
	Button::new(
		Text::new("\u{f00d}").style(Style::new().font(icon(10.0)).line_height(0.85).color(TEXT_MUTED)),
	)
	.style(Style::new().width(24.0).height(24.0).radius(12.0).background(SURFACE_LITE))
	.cursor(CursorShape::Pointer)
	.on_click(move |cx| {
		collapse(cx);
	})
}
