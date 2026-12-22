//! Tab 3 — Shelf. Quick-launch grid of app/actions chips.

use crabshell::prelude::*;
use crate::theme::*;

pub fn shelf_tab(_cx: &Cx) -> Stack {
	let apps = [
		("Home", "\u{f015}"),
		("Media", "\u{f001}"),
		("Shelf", "\u{f07c}"),
		("Notes", "\u{f02d}"),
		("Calendar", "\u{f073}"),
		("Audio", "\u{f1de}"),
		("Timer", "\u{f017}"),
		("Apps", "\u{f00a}"),
	];

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.padding(22, 32)
				.gap(12)
				.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(Style::new().height(26.0))
						.child(Text::new("Shelf").style(Style::new().color(TEXT).font(text_bold(14.0))))
						.child(Spacer::new().style(Style::new().grow(1.0))),
				)
				.child(
					Row::new()
						.gap(10)
						.align(Align::Start)
						.style(Style::new().grow(1.0))
						.children_keyed(
							move || apps.to_vec(),
							|(label, _)| *label,
							move |_cx, app| {
								let (label, glyph) = app.get();
								Button::new(
									Column::new()
										.align(Align::Center)
										.gap(4)
										.child(Text::glyph(glyph).style(Style::new().font(icon(15.0)).line_height(0.85).color(ACCENT)))
										.child(Text::new(label).style(Style::new().color(TEXT).font(text(10.0)).line_height(0.85))),
								)
								.style(Style::new().width(64.0).height(72.0).radius(12.0).background(SURFACE_LITE).border(1.0, RIM_LIGHT))
								.cursor(CursorShape::Pointer)
							},
						),
				),
		)
}
