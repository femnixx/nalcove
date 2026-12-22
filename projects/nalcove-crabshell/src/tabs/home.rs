//! Tab 1 — Home. Clock/date card, a now-playing glance via MPRIS, a notes
//! preview from the notes file, and a row of quick-action chips.

use crabshell::prelude::*;
use crate::theme::*;

pub fn home_tab(cx: &Cx) -> Stack {
	let clock = cx.clock(Precision::Minute);
	let date = cx.memo(move || clock.with(|c| c.strftime("%a %-d").to_string()));
	let time = cx.memo(move || clock.with(|c| c.strftime("%H:%M").to_string()));

	let mpris = cx.mpris();
	let players = mpris.players();
	let now_playing = cx.memo(move || {
		players.with(|list| {
			list.iter()
				.find(|p| p.status == PlaybackStatus::Playing)
				.map(|p| p.title.clone())
				.unwrap_or_else(|| "Nothing playing".into())
		})
	});

	let notes_path = cx.signal(std::path::PathBuf::from(std::env::home_dir().unwrap_or_default()).join(".config/nalcove/notes.json"));
	let notes = cx.file_view(notes_path.get());
	let note_text = notes.text();

	let note_preview = cx.memo(move || {
		note_text.with(|t| {
			t.as_deref()
				.and_then(|t| t.lines().find(|l| !l.trim().is_empty()))
				.map_or("No notes yet".into(), |l| l.trim().chars().take(60).collect::<String>())
		})
	});

	let chip = |label: &'static str, glyph: &'static str, color: Color| {
		Button::new(
			Column::new()
				.align(Align::Center)
				.gap(4)
				.child(Text::glyph(glyph).style(Style::new().font(icon(13.0)).line_height(0.85).color(color)))
				.child(Text::new(label).style(Style::new().color(TEXT).font(text(9.0)).line_height(0.85))),
		)
		.style(Style::new().width(56.0).height(60.0).radius(10.0).background(SURFACE_LITE).border(1.0, RIM_LIGHT))
		.cursor(CursorShape::Pointer)
	};

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.padding(22, 32)
				.gap(14)
				.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
				.child(
					// Header card: clock, date, now-playing glance.
					Column::new()
						.align(Align::Start)
						.gap(2)
						.style(Style::new().height(78.0))
						.child(Text::new(move || time.get()).style(Style::new().color(TEXT).font(text_bold(30.0))))
						.child(Text::new(move || date.get()).style(Style::new().color(TEXT_MUTED).font(text(12.0))))
						.child(Text::new(move || now_playing.get()).style(Style::new().color(ACCENT).font(text_bold(11.0)).line_height(0.85))),
				)
				.child(
					// Notes preview chip + quick actions row.
					Row::new()
						.gap(10)
						.align(Align::Start)
						.justify(Justify::Start)
						.style(Style::new().height(110.0).grow(1.0))
						.child(
							Button::new(
								Column::new()
									.align(Align::Start)
									.gap(4)
									.child(Text::new("Notes").style(Style::new().color(TEXT_MUTED).font(text(9.0))))
									.child(Text::new(move || note_preview.get()).style(Style::new().color(TEXT).font(text(10.0)).line_height(0.9))),
							)
							.style(Style::new().width(210.0).height(100.0).radius(10.0).background(SURFACE_LITE).border(1.0, RIM_LIGHT))
							.cursor(CursorShape::Pointer),
						)
						.child(
							Row::new()
								.gap(8)
								.align(Align::Center)
								.style(Style::new().grow(1.0))
								.child(chip("Caffeine", "\u{f0e7}", ACCENT))
								.child(chip("Mic", "\u{f130}", TEXT))
								.child(chip("Screen", "\u{f0c4}", TEXT))
								.child(chip("Search", "\u{f002}", TEXT))
								.child(Spacer::new()),
						),
				),
		)
}
