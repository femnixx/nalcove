//! The hover peek (state 1): Nook / Tray mode pills, media info, a week-day
//! strip, the date, and lock / expand actions. A subset of `PeekPill.qml`.

use crabshell::prelude::*;
use crate::theme::*;

pub fn peek(cx: &Cx, open: Signal<bool>) -> Stack {
	let clock = cx.clock(Precision::Minute);
	let peek_lock = cx.signal(false);
	let peek_mode = cx.signal("Nook".to_string());

	let date = move || clock.with(|c| c.strftime("%a %-d").to_string());

	let collapse = move |_cx: &Cx| {
		open.set(false);
	};

	let nook_on = move || peek_mode.get() == "Nook";

	Stack::new()
		.style(Style::new().width(PEEK_W).height(PEEK_H))
		.child(
			Column::new()
				.style(Style::new().width(PEEK_W).height(PEEK_H))
				.child(
					// Top bar: Nook / Tray pills, lock, expand.
					Row::new()
						.gap(10)
						.padding(10, 18)
						.align(Align::Start)
						.style(
							Style::new()
								.width(PEEK_W - 36.0)
								.height(26.0),
						)
						.child(mode_pill(cx, "Nook", "\u{f015}", peek_mode.clone()))
						.child(mode_pill(cx, "Tray", "\u{f07c}", peek_mode.clone()))
						.child(Spacer::new())
						.child(lock_button(cx, peek_lock))
						.child(expand_button(cx, collapse)),
				)
				.child(
					// Nook mode: media + week strip + date.
					Column::new()
						.visible(move || nook_on())
						.style(
							Style::new()
								.width(PEEK_W - 36.0)
								.height(PEEK_H - 46.0),
						)
						.child(media_row())
						.child(Spacer::new())
						.child(date_strip(date)),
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

/// Lock button: keeps the peek open while toggled.
fn lock_button(_cx: &Cx, peek_lock: Signal<bool>) -> Button {
	Button::new(
		Text::new("\u{f023}").style(Style::new().font(icon(9.0)).color(TEXT_DIM)),
	)
	.style(move || {
		let on = peek_lock.get();
		Style::new()
			.width(22.0)
			.height(22.0)
			.radius(11.0)
			.background(if on { ACCENT } else { SURFACE_LITE })
			.border(1.0, if on { ACCENT } else { RIM_LIGHT })
	})
	.cursor(CursorShape::Pointer)
	.on_click(move |_| {
		peek_lock.update(|v| *v = !*v);
	})
}

/// Expand button: since state 2 is deferred, this collapses back to the pill.
fn expand_button(_cx: &Cx, collapse: impl Fn(&Cx) + 'static) -> Button {
	Button::new(
		Text::new("\u{f065}").style(Style::new().font(icon(9.0)).color(TEXT_DIM)),
	)
	.style(Style::new().width(22.0).height(22.0).radius(11.0).border(1.0, RIM_LIGHT))
	.cursor(CursorShape::Pointer)
	.on_click(move |cx| {
		collapse(cx);
	})
}

/// Media info row: album art placeholder, title, artist.
fn media_row() -> Row {
	let art = Stack::new()
		.style(Style::new().width(82.0).height(82.0))
		.child(
			Stack::new()
				.style(
					Style::new()
						.background(Color::hex("#151519"))
						.border(1.0, RIM_LIGHT)
						.radius(13.0),
				)
				.style(Style::new().width(82.0).height(82.0))
				.child(Text::glyph("\u{f001}").style(Style::new().font(icon(24.0)).color(ACCENT))),
		);

	Row::new()
		.gap(16)
		.align(Align::Start)
		.style(Style::new().width(PEEK_W - 36.0).height(86.0))
		.child(art)
		.child(
				Column::new()
				.gap(2)
				.align(Align::Start)
				.style(
					Style::new()
						.width(PEEK_W - 36.0 - 82.0 - 16.0)
						.height(86.0),
				)
				.child(
					Text::new("Nothing Playing").style(
						Style::new().color(TEXT).font(text_bold(13.0)),
					),
				)
				.child(
					Text::new("WS 1 · Ready").style(
						Style::new().color(TEXT_MUTED).font(text(11.0)),
					),
				),
		)
}

/// Date strip: month + day number.
fn date_strip(date: impl Fn() -> String + 'static) -> Row {
	Row::new()
		.gap(4)
		.align(Align::Center)
		.style(Style::new().height(30.0))
		.child(Text::new("Dec").style(Style::new().color(TEXT).font(text_bold(18.0))))
		.child(Text::new(move || date()).style(Style::new().color(TEXT_MUTED).font(text_bold(12.0))))
}
