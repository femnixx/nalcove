//! The collapsed pill (state 0): workspace badge, clock and date, with a
//! media marquee + visualizer subset deferred to follow-up work.

use crabshell::prelude::*;
use crate::theme::*;

pub fn pill(cx: &Cx) -> Stack {
	let clock = cx.clock(Precision::Minute);

	let time = move || clock.with(|c| c.strftime("%H:%M").to_string());
	let date = move || clock.with(|c| c.strftime("%a %-d").to_string());

	Stack::new()
		.style(Style::new().width(PILL_W).height(PILL_H))
		.child(
			Row::new()
				.gap(10)
				.padding(4, 16)
				.align(Align::Center)
				.style(Style::new().width(PILL_W - 32.0).height(PILL_H - 8.0))
				.child(
					Row::new()
						.align(Align::Center)
						.justify(Justify::Center)
						.style(
							Style::new()
								.background(Color::hex("#1A1A1E"))
								.border(1.0, RIM_LIGHT)
								.radius(10.0)
								.width(22.0)
								.height(20.0),
						)
						.child(
							Text::new("1")
								.style(Style::new().color(ACCENT).font(text_bold(11.0)).line_height(0.85)),
						),
				)
				.child(Text::new(move || time()).style(
					Style::new().color(TEXT).font(text_bold(13.0)),
				))
				.child(Spacer::new())
				.child(
					Text::new(move || date()).style(
						Style::new().color(TEXT_MUTED).font(text(11.0)),
					),
				),
		)
}
