//! Tab 4 — Notes. Reads the notes file reactively and lists each line as a
//! checkable item.

use crabshell::prelude::*;
use crate::theme::*;

pub fn notes_tab(cx: &Cx) -> Stack {
	let notes_path = cx.signal(std::path::PathBuf::from(std::env::home_dir().unwrap_or_default()).join(".config/nalcove/notes.json"));
	let notes = cx.file_view(notes_path.get());
	let note_text = notes.text();

	let items = cx.memo(move || {
		note_text.with(|t| {
			t.as_deref()
				.map(|t| {
					t.lines()
						.filter(|l| !l.trim().is_empty())
						.map(|l| l.trim().to_string())
						.collect::<Vec<_>>()
				})
				.unwrap_or_default()
		})
	});

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.padding(22, 32)
				.gap(10)
				.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(Style::new().height(26.0))
						.child(Text::new("Notes").style(Style::new().color(TEXT).font(text_bold(14.0))))
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(
							Text::glyph("\u{f067}").style(Style::new().font(icon(11.0)).line_height(0.85).color(ACCENT)),
						),
				)
				.child(
					Text::new("No notes yet").style(
						Style::new().color(TEXT_MUTED).font(text(12.0)).line_height(0.85),
					)
					.visible(move || items.get().is_empty()),
				)
				.child(
					Column::new()
						.align(Align::Start)
						.gap(6)
						.style(Style::new().grow(1.0))
						.children_keyed(
							move || items.get(),
							|note| note.clone(),
							move |cx, note| {
								let note = note.get();
								let done = cx.signal(false);
								Row::new()
									.gap(8)
									.align(Align::Center)
									.style(Style::new().height(30.0))
									.child(
										Button::new(
											Text::new(move || {
												if done.get() { "\u{f058}".to_string() } else { "\u{f0c7}".to_string() }
											})
											.style(move || {
												Style::new()
													.font(icon(10.0))
													.line_height(0.85)
													.color(if done.get() { ACCENT } else { TEXT_MUTED })
											}),
										)
										.style(move || {
											if done.get() {
												Style::new().width(22.0).height(22.0).radius(11.0).background(ACCENT).border(1.0, ACCENT)
											} else {
												Style::new().width(22.0).height(22.0).radius(11.0).border(1.0, RIM_LIGHT)
											}
										})
										.cursor(CursorShape::Pointer)
										.on_click(move |_| { done.update(|d| *d = !*d); }),
									)
									.child(
										Text::new(note).style(
											Style::new().color(TEXT).font(text(11.0)).line_height(0.85),
										),
									)
							},
						),
				),
		)
}
