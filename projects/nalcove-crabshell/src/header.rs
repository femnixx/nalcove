//! The expanded hub (state 2) navigation header, ported from `NotchXHeader.qml`.
//!
//! Two rows: the primary tabs (Home … Monitor) plus a More toggle that shows
//! the secondary overflow row (Clipboard … Settings), and a top-right status
//! cluster with the date/time, a battery pill, and pin / collapse-to-peek /
//! close actions. All eleven primary tabs are functional; the secondary row
//! renders placeholders.
//!
//! No lock or session APIs are used here: the pin button only pins the peek,
//! and collapse returns the hub to State 0.

use crabshell::prelude::*;
use crate::theme::*;

/// Primary tab order, matching `NotchXHeader.qml`'s first row.
const PRIMARY_TABS: [(&str, &str); 11] = [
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
];

/// Secondary tab order, matching the QML's More row.
const SECONDARY_TABS: [(&str, &str); 7] = [
	("Clipboard", "\u{f0ea}"),
	("Bluetooth", "\u{f294}"),
	("Network", "\u{f1eb}"),
	("Power", "\u{f0e7}"),
	("Notifs", "\u{f0f3}"),
	("Weather", "\u{f0c2}"),
	("Settings", "\u{f013}"),
];

/// Functional tabs (all primary tabs plus the secondary overflow tabs).
fn is_functional(label: &str) -> bool {
	matches!(
		label,
		"Home"
			| "Media"
			| "Shelf"
			| "Notes"
			| "Calendar"
			| "Audio"
			| "Timer"
			| "Apps"
			| "Wallpaper"
			| "System"
			| "Clipboard"
			| "Bluetooth"
			| "Network"
			| "Power"
			| "Notifs"
			| "Weather"
			| "Settings"
	)
}

fn has_active_secondary(current_tab: Signal<String>) -> impl Fn() -> bool + Copy + 'static {
	move || {
		matches!(
			current_tab.get().as_str(),
			"Clipboard" | "Bluetooth" | "Network" | "Power" | "Notifs" | "Weather" | "Settings"
		)
	}
}

pub fn header(
	cx: &Cx,
	current_tab: Signal<String>,
	on_select: impl Fn(&str) + 'static + Clone,
	pinned: Signal<bool>,
	toggle_pin: impl Fn() + 'static + Clone,
	collapse_to_peek: impl Fn(&Cx) + 'static + Clone,
	collapse: impl Fn(&Cx) + 'static + Clone,
	more_expanded: Signal<bool>,
	header_h: impl Fn() -> f32 + Copy + 'static,
) -> Column {
	let clock = cx.clock(Precision::Minute);
	let date_time = move || clock.with(|c| c.strftime("%a %-d %b · %I:%M %p").to_string());

	// Battery: real UPower percentage when a battery is present, else the
	// design's 80% light-gray pill.
	let display = cx.upower().display_device();
	let battery = cx.memo(move || {
		display
			.with(|device| match device {
				Some(device) if device.present => (
					device.percent.round().clamp(0.0, 100.0) as u32,
					device.state == BatteryState::Charging,
				),
				_ => (80, false),
			})
	});

	let secondary_active = has_active_secondary(current_tab);
	let toggle_more = move || more_expanded.update(|v| *v = !*v);

	let mut left = chips_row(&PRIMARY_TABS, current_tab, on_select.clone());
	left = left.child(more_chip(
		more_expanded,
		secondary_active,
		toggle_more,
	));

	Column::new()
		.style(move || Style::new().width(EXPANDED_W).height(header_h()))
		.padding(0, 16)
		.gap(4)
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().width(EXPANDED_W - 32.0).height(30.0))
				.child(left)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(header_right(
					date_time,
					battery,
					pinned,
					toggle_pin,
					collapse_to_peek,
					collapse,
				)),
		)
		.child_when(
			move || more_expanded.get(),
			move |_cx| {
				let mut row = chips_row(&SECONDARY_TABS, current_tab, on_select.clone());
				row = row.style(Style::new().height(34.0));
				row
			},
		)
}

/// A row of icon+label tab chips.
fn chips_row(
	tabs: &[(&'static str, &'static str)],
	current_tab: Signal<String>,
	select_tab: impl Fn(&str) + 'static + Clone,
) -> Row {
	let mut row = Row::new().gap(6).align(Align::Center);
	for &(label, glyph) in tabs {
		let active = move || current_tab.get() == label;
		row = row.child(tab_chip(label, glyph, active, select_tab.clone()));
	}
	row
}

/// One primary/secondary tab chip.
fn tab_chip(
	label: &'static str,
	glyph: &'static str,
	active: impl Fn() -> bool + Copy + 'static,
	select_tab: impl Fn(&str) + 'static + Clone,
) -> Button {
	let functional = is_functional(label);
	Button::new(
		Column::new()
			.align(Align::Center)
			.justify(Justify::Center)
			.gap(1)
			.child(
				Text::new(glyph.to_string()).style(move || Style::new()
					.font(icon(10.0))
					.color(if active() {
						ACCENT
					} else if functional {
						TEXT
					} else {
						TEXT_DIM
					})),
			)
			.child(
				Text::new(label).style(move || Style::new()
					.color(if active() {
						ACCENT
					} else if functional {
						TEXT
					} else {
						TEXT_DIM
					})
					.font(Font::new(UI_FONT, 8.0).weight(if active() { 700 } else { 400 }))),
			),
	)
	.style(move || {
		let on = active();
		Style::new()
			.width(50.0)
			.height(28.0)
			.radius(8.0)
			.background(if on { Color::hex("#272438") } else { Color::hex("#00000000") })
			.border(1.0, if on { Color::hex("#6B5A8C") } else { Color::hex("#00000000") })
			.color(if on { ACCENT } else if functional { TEXT } else { TEXT_DIM })
	})
	.hover_style(Style::new().background(Color::hex("#17171C")))
	.cursor(if functional { CursorShape::Pointer } else { CursorShape::Default })
	.on_click(move |_| {
		if functional {
			select_tab(label);
		}
	})
}

/// The More toggle that reveals/hides the secondary overflow row.
fn more_chip(
	more_expanded: Signal<bool>,
	has_active: impl Fn() -> bool + Copy + 'static,
	toggle: impl Fn() + 'static + Clone,
) -> Button {
	Button::new(
		Row::new()
			.gap(5)
			.align(Align::Center)
			.justify(Justify::Center)
			.style(Style::new().height(24.0))
			.child(
				Text::new(if more_expanded.get() {
					"\u{f078}"
				} else {
					"\u{f077}"
				})
				.style(move || Style::new()
					.font(icon(12.0))
					.color(if more_expanded.get() || has_active() {
						ACCENT
					} else {
						TEXT_MUTED
					})),
			)
			.child(
				Text::new("More").style(move || Style::new()
					.color(if more_expanded.get() || has_active() {
						ACCENT
					} else {
						TEXT_MUTED
					})
					.font(Font::new(UI_FONT, 10.0).weight(if more_expanded.get() || has_active() {
						700
					} else {
						400
					}))),
			),
	)
	.style(move || {
		let on = more_expanded.get() || has_active();
		Style::new()
			.width(50.0)
			.height(28.0)
			.radius(9.0)
			.background(if on { Color::hex("#2A2534") } else { Color::hex("#00000000") })
			.border(1.0, if on { Color::hex("#5A4A78") } else { Color::hex("#00000000") })
			.color(if on { ACCENT } else { TEXT_MUTED })
	})
	.hover_style(Style::new().background(Color::hex("#1A1A20")))
	.cursor(CursorShape::Pointer)
	.on_click(move |_| toggle())
}

/// Top-right status cluster: date/time, light-gray battery pill, and the
/// pin / collapse-to-peek / close actions.
fn header_right(
	date_time: impl Fn() -> String + 'static,
	battery: Memo<(u32, bool)>,
	pinned: Signal<bool>,
	toggle_pin: impl Fn() + 'static + Clone,
	collapse_to_peek: impl Fn(&Cx) + 'static + Clone,
	close: impl Fn(&Cx) + 'static + Clone,
) -> Row {
	Row::new()
		.gap(10)
		.align(Align::Center)
		.style(Style::new().height(26.0))
		.child(
			Text::new(move || date_time()).style(
				Style::new().color(TEXT_MUTED).font(text(11.0)),
			),
		)
		.child(battery_pill(battery))
		.child(
			Row::new()
				.gap(4)
				.align(Align::Center)
				.justify(Justify::Center)
				.style(
					Style::new()
						.height(28.0)
						.padding(0, 4)
						.radius(14.0)
						.background(Color::hex("#1A1A1F"))
						.border(1.0, Color::hex("#34343C")),
				)
				// Pushpin: pins the hub/peek open, never collapses.
				.child(action_button(
					"\u{f0ac}",
					move || pinned.get(),
					move |_| toggle_pin(),
				))
				// Collapse: State 2 -> State 1 (hover peek).
				.child(action_button("\u{f078}", move || false, collapse_to_peek))
				// Close: State 2 -> State 0 (pill) and unpins.
				.child(action_button("\u{f00d}", move || false, close)),
		)
}

/// Light-gray battery percentage pill. Shows a bolt while charging.
fn battery_pill(battery: Memo<(u32, bool)>) -> Row {
	let (pct, charging) = battery.get();
	Row::new()
		.gap(5)
		.align(Align::Center)
		.justify(Justify::Center)
		.style(
			Style::new()
				.height(26.0)
				.padding(0, 10)
				.radius(13.0)
				.background(Color::hex("#A1A1AA"))
				.color(Color::hex("#050505")),
		)
		.child(
			Text::new(battery_glyph(pct, charging).to_string()).style(
				Style::new()
					.font(icon(11.0))
					.color(Color::hex("#050505")),
			),
		)
		.child(
			Text::new(move || format!("{}%", battery.get().0)).style(
				Style::new()
					.font(Font::new(UI_FONT, 11.0).weight(700))
					.color(Color::hex("#050505")),
			),
		)
}

/// One circular utility button in the header action pill.
fn action_button(
	glyph: &'static str,
	active: impl Fn() -> bool + Copy + 'static,
	on_click: impl Fn(&Cx) + 'static + Clone,
) -> Button {
	Button::new(Text::new(glyph).style(move || Style::new()
		.font(icon(10.0))
		.line_height(0.85)
		.color(if active() {
			Color::hex("#050505")
		} else {
			TEXT_MUTED
		})))
	.style(move || {
		let on = active();
		Style::new()
			.width(24.0)
			.height(24.0)
			.radius(12.0)
			.background(if on { ACCENT } else { Color::hex("#1E1E22") })
			.border(1.0, if on { ACCENT } else { Color::hex("#34343C") })
			.color(if on { Color::hex("#050505") } else { TEXT_MUTED })
	})
	.cursor(CursorShape::Pointer)
	.on_click(move |cx| on_click(cx))
}

fn battery_glyph(pct: u32, charging: bool) -> &'static str {
	if charging {
		"\u{f0e7}"
	} else if pct >= 85 {
		"\u{f240}"
	} else if pct >= 60 {
		"\u{f241}"
	} else if pct >= 35 {
		"\u{f242}"
	} else if pct >= 15 {
		"\u{f243}"
	} else {
		"\u{f244}"
	}
}