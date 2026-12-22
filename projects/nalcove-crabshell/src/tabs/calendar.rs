//! Tab 5 — Calendar. Month header, weekday strip, and a centered "Nothing
//! scheduled today" placeholder.

use crabshell::prelude::*;
use crate::theme::*;

pub fn calendar_tab(cx: &Cx) -> Stack {
	let clock = cx.clock(Precision::Minute);
	let month = cx.memo(move || clock.with(|c| c.strftime("%B %Y").to_string()));
	let today_num = clock.with(|c| c.strftime("%d").to_string().parse().unwrap_or(22));
	let names = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.padding(22, 32)
				.gap(16)
				.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(Style::new().height(26.0))
						.child(Text::new("Calendar").style(Style::new().color(TEXT).font(text_bold(14.0))))
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(Text::new(move || month.get()).style(Style::new().color(TEXT_MUTED).font(text(12.0)))),
				)
				.child(
					Row::new()
						.gap(6)
						.align(Align::Center)
						.justify(Justify::Center)
						.style(Style::new().height(24.0))
						.children_keyed(
							move || names.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
							|n| n.clone(),
							move |_cx, name| {
								let name = name.get();
								let active = name == "MON";
								Column::new()
									.align(Align::Center)
									.gap(2)
									.child(Text::new(name).style(Style::new().color(if active { ACCENT } else { TEXT_MUTED }).font(text(9.0)).line_height(0.85)))
									.child(Text::new("1").style(Style::new().color(if active { Color::hex("#050505") } else { TEXT_MUTED }).font(text_bold(11.0)).line_height(0.85)))
							},
						),
				)
				.child(
					Column::new()
						.align(Align::Center)
						.gap(4)
						.style(Style::new().grow(1.0))
						.child(Text::new("Nothing scheduled today").style(Style::new().color(TEXT).font(text_bold(13.0))))
						.child(Text::new(move || format!("{} · {}", month.get(), today_num)).style(Style::new().color(TEXT_MUTED).font(text(11.0)))),
				),
		)
}
