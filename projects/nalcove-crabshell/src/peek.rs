//! The hover peek (state 1): top header row + 2-column NotchNook body
//! (media left, calendar right), pinned via the lock/pin button. A subset of
//! `PeekPill.qml`. No gear/settings tile here.

use crabshell::prelude::*;
use crate::theme::*;

pub fn peek(
	cx: &Cx,
	pinned: Signal<bool>,
	expand: impl Fn(&Cx) + 'static + Clone,
) -> Stack {
	let clock = cx.clock(Precision::Minute);
	let peek_mode = cx.signal("Nook".to_string());

	let date = move || clock.with(|c| c.strftime("%a %-d").to_string());

	let nook_on = move || peek_mode.get() == "Nook";
	// Pin / lock toggle: keeps the peek open (suppresses hover-leave collapse,
	// handled in notch.rs) and highlights the button. Strictly a notch-pin —
	// no Wayland session lock / ext-session-lock API anywhere.
	let toggle_pin = move || {
		pinned.update(|v| *v = !*v);
	};

	// MPRIS media state: track title/artist when something plays, else the
	// "Nothing Playing" placeholder.
	let mpris = cx.mpris();
	let players = mpris.players();
	let active_player = cx.memo(move || {
		players.with(|list| {
			list.iter()
				.find(|p| p.status == PlaybackStatus::Playing)
				.cloned()
				.or_else(|| list.first().cloned())
		})
	});
	let has_media = cx.memo(move || {
		active_player.with(|p| {
			p.as_ref()
				.map_or(false, |p| p.status == PlaybackStatus::Playing || !p.title.is_empty())
		})
	});
	let track_title = cx.memo(move || {
		active_player.with(|p| p.as_ref().map_or_else(|| "Nothing Playing".into(), |p| p.title.clone()))
	});
	let track_artist = cx.memo(move || {
		active_player.with(|p| {
			p.as_ref()
				.map_or_else(|| "WS 1 · Ready".into(), |p| {
					if p.artists.is_empty() {
						"Unknown Artist".into()
					} else {
						p.artists.join(", ")
					}
				})
		})
	});

	let expand_catcher = expand.clone();

	Stack::new()
		.style(Style::new().width(PEEK_W).height(PEEK_H))
		// Transparent click catcher behind the content: empty space expands
		// into State 2 (the expand button does the same). Interactive buttons
		// above consume their own clicks.
		.child(
			Button::new(Spacer::new())
				.style(Style::new().width(PEEK_W).height(PEEK_H))
				.cursor(CursorShape::Default)
				.on_click(move |cx| {
					expand_catcher(cx);
				}),
		)
		.child(
			Column::new()
				.padding(10, 18)
				.style(Style::new().width(PEEK_W).height(PEEK_H))
				.child(
					// Top Header Row: Nook/Tray pills left; pin + expand right.
					Row::new()
						.gap(10)
						.align(Align::Start)
						.style(
							Style::new()
								.width(PEEK_W - 36.0)
								.height(26.0),
						)
						.child(mode_pill(cx, "Nook", "\u{f015}", peek_mode.clone()))
						.child(mode_pill(cx, "Tray", "\u{f07c}", peek_mode.clone()))
						.child(Spacer::new())
						.child(pin_button(cx, pinned, toggle_pin))
						.child(expand_button(cx, expand)),
				)
				.child(
					// Main Body: 2 columns — media | calendar (gear removed).
					Row::new()
						.visible(move || nook_on())
						.gap(16)
						.justify(Justify::Start)
						.align(Align::Start)
						.style(
							Style::new()
								.width(PEEK_W - 36.0)
								.height(PEEK_H - 46.0)
								.grow(1.0),
						)
						.child(media_column(cx, has_media, track_title, track_artist))
						.child(calendar_column(date)),
				),
		)
}

/// One Nook / Tray mode chip.
fn mode_pill(_cx: &Cx, label: &'static str, glyph: &'static str, mode: Signal<String>) -> Button {
	let active = move || mode.get() == label;
	Button::new(
		Row::new()
			.gap(5)
			.align(Align::Center)
			.justify(Justify::Center)
			.style(Style::new().height(24.0))
			.child(Text::glyph(glyph).style(Style::new().font(icon(10.0)).color(TEXT)))
			.child(Text::new(label).style(text_style(active()))),
	)
	.style(move || {
		let on = active();
		Style::new()
			.height(24.0)
			.radius(12.0)
			.background(if on { Color::hex("#1E1E22") } else { SURFACE_LITE })
			.color(if on { TEXT } else { TEXT_MUTED })
			.font(Font::new(UI_FONT, 11.0).weight(if on { 700 } else { 400 }))
	})
	.cursor(CursorShape::Pointer)
	.on_click(move |_| {
		mode.set(label.to_string());
	})
}

fn text_style(active: bool) -> Style {
	if active {
		Style::new().color(TEXT).font(Font::new(UI_FONT, 11.0).weight(700))
	} else {
		Style::new().color(TEXT_MUTED).font(Font::new(UI_FONT, 11.0))
	}
}

/// Pin / lock button: keeps the peek open (suppresses hover-leave collapse).
/// Highlights when pinned. Strictly a notch-pin — no Wayland session lock.
fn pin_button(_cx: &Cx, pinned: Signal<bool>, toggle_pin: impl Fn() + 'static) -> Button {
	Button::new(
		Text::new("\u{f023}")
			.style(Style::new().font(icon(9.0)).line_height(0.85).color(TEXT_DIM)),
	)
	.style(move || {
		let on = pinned.get();
		Style::new()
			.width(22.0)
			.height(22.0)
			.radius(11.0)
			.background(if on { ACCENT } else { SURFACE_LITE })
			.border(1.0, if on { ACCENT } else { RIM_LIGHT })
			.color(if on { Color::hex("#050505") } else { TEXT_DIM })
	})
	.cursor(CursorShape::Pointer)
	.on_click(move |_| {
		toggle_pin();
	})
}

/// Expand button: opens the full notch (state 2).
fn expand_button(_cx: &Cx, expand: impl Fn(&Cx) + 'static) -> Button {
	Button::new(
		Text::new("\u{f065}").style(Style::new().font(icon(9.0)).line_height(0.85).color(TEXT_DIM)),
	)
	.style(Style::new().width(22.0).height(22.0).radius(11.0).border(1.0, RIM_LIGHT))
	.cursor(CursorShape::Pointer)
	.on_click(move |cx| {
		expand(cx);
	})
}

/// Left column (Media): album art + title/artist + transport controls. Shows
/// the live track when MPRIS reports one playing, else the placeholder. The
/// title is ellipsized and the column is width-constrained so a long track
/// title can never collide with the calendar column to its right.
fn media_column(
	_cx: &Cx,
	has_media: Memo<bool>,
	title: Memo<String>,
	artist: Memo<String>,
) -> Column {
	let art = Column::new()
		.align(Align::Center)
		.justify(Justify::Center)
		.style(
			Style::new()
				.width(82.0)
				.height(82.0)
				.background(Color::hex("#151519"))
				.border(1.0, RIM_LIGHT)
				.radius(13.0)
				.align_self(Align::Start)
				.justify_self(Align::Center),
		)
		.child(Text::glyph("\u{f001}")
			.style(Style::new().font(icon(24.0)).line_height(0.85).color(ACCENT)));

	let controls = Row::new()
		.gap(22)
		.align(Align::Center)
		.justify(Justify::Center)
		.style(Style::new().width(110.0).height(24.0))
		.child(control_glyph("\u{f048}")) // previous
		.child(control_glyph("\u{f04b}")) // play
		.child(control_glyph("\u{f051}")) // next
		.visible(move || has_media.get());

	Column::new()
		.align(Align::Start)
		.gap(2)
		.style(
			Style::new()
				.width(PEEK_MEDIA_W)
				.height(86.0),
		)
		.child(
			Row::new()
				.gap(12)
				.justify(Justify::Start)
				.align(Align::Start)
				.style(Style::new().height(82.0))
				.child(art)
				.child(
					Column::new()
						.align(Align::Start)
						.gap(2)
						.style(Style::new().height(82.0).width(PEEK_MEDIA_TEXT_W))
						.child(
							Text::new(move || title.get())
								.elide(Elide::End)
								.style(Style::new().color(TEXT).font(text_bold(13.0))),
						)
						.child(
							Text::new(move || artist.get())
								.elide(Elide::End)
								.style(Style::new().color(TEXT_MUTED).font(text(11.0))),
						)
						.child(Spacer::new())
						.child(controls),
				),
		)
}

/// A single transport-control glyph (non-functional until MPRIS is wired).
fn control_glyph(glyph: &'static str) -> Text {
	Text::new(glyph).style(
		Style::new()
			.font(icon(13.0))
			.line_height(0.85)
			.color(TEXT_DIM),
	)
}

/// Center column (Calendar): bold month beside a 5-day week strip, with a
/// subtle "Nothing for today" line centered underneath.
fn calendar_column(date: impl Fn() -> String + 'static) -> Column {
	let week = week_days(date);

	Column::new()
		.align(Align::Center)
		.justify(Justify::Center)
		.gap(10)
		.style(
			Style::new()
				.width(202.0)
				.height(86.0),
		)
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.justify(Justify::Center)
				.style(Style::new().height(30.0))
				.child(Text::new("Dec").style(Style::new().color(TEXT).font(text_bold(18.0))))
				.child(week_strip(week)),
		)
		.child(
			Row::new()
				.align(Align::Center)
				.justify(Justify::Center)
				.style(Style::new().height(20.0))
				.child(
					Text::new("Nothing for today").style(
						Style::new().color(TEXT_DIM).font(text(10.0)).line_height(0.85),
					),
				),
		)
}

/// Week days for the strip: day name above, number below, active day
/// highlighted in accent. Five days centered on today.
fn week_days(date: impl Fn() -> String + 'static) -> Vec<(String, String, bool)> {
	let today = date();
	let now_day: u32 = today.split_whitespace().last().and_then(|s| s.parse().ok()).unwrap_or(22);
	let names = ["MON", "TUE", "WED", "THU", "FRI"];
	let mut out = Vec::new();
	for (i, name) in names.iter().enumerate() {
		let num = now_day as i32 - 2 + i as i32;
		out.push((name.to_string(), num.to_string(), num == now_day as i32));
	}
	out
}

/// 5-day horizontal week strip: day name above, number below, active day
/// highlighted in accent blue.
fn week_strip(week: Vec<(String, String, bool)>) -> Row {
	let mut row = Row::new().gap(6).align(Align::Center).justify(Justify::Center);
	for (name, num, active) in week {
		row = row.child(
			Column::new()
				.align(Align::Center)
				.gap(2)
				.style(Style::new().width(28.0).height(30.0))
				.child(
					Text::new(name).style(
						Style::new()
							.color(if active { Color::hex("#050505") } else { TEXT_MUTED })
							.font(Font::new(UI_FONT, 7.0).weight(if active { 700 } else { 400 }))
							.line_height(0.85),
					),
				)
				.child(
					Text::new(num).style(
						Style::new()
							.color(if active { Color::hex("#050505") } else { TEXT_MUTED })
							.font(text_bold(12.0))
							.line_height(0.85),
					),
				)
				.style(move || {
					if active {
						Style::new()
							.background(ACCENT)
							.radius(9.0)
							.width(28.0)
							.height(32.0)
					} else {
						Style::new()
					}
				}),
		);
	}
	row
}
