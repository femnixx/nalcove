//! Tab 17 — Weather. Current conditions + 3-day forecast. No crabshell
//! weather service exists, so conditions come from `wttr.in` via `curl`
//! (spawned once on mount) plus a manual refresh. Falls back to
//! placeholder text if the fetch fails. No session-lock or screen-lock
//! APIs.

use crabshell::prelude::*;
use crate::tabs::run;
use crate::theme::*;

#[derive(Clone, PartialEq)]
struct Weather {
	location: String,
	temp: String,
	condition: String,
	icon: String,
	high: String,
	low: String,
	humidity: String,
	wind: String,
	precip: String,
}

fn json_str(text: &str, key: &str) -> Option<String> {
	let pat = format!("\"{}\":\"", key);
	let start = text.find(&pat)?;
	let start = start + pat.len();
	let end = text[start..].find('"')?;
	Some(text[start..start + end].to_string())
}

pub fn weather_tab(cx: &Cx) -> Column {
	let weather = cx.signal(Weather {
		location: "Loading…".to_string(),
		temp: "--°".to_string(),
		condition: "Fetching".to_string(),
		icon: "\u{f013}".to_string(),
		high: "--°".to_string(),
		low: "--°".to_string(),
		humidity: "--%".to_string(),
		wind: "--".to_string(),
			precip: "--%".to_string(),
		});

	let cx = cx.clone();
	let fetching = cx.signal(true);

	fn parse_and_set(weather: Signal<Weather>, fetching: Signal<bool>, text: String) {
		let region = json_str(&text, "region").unwrap_or_else(|| "Unknown".to_string());
		let temp_c = json_str(&text, "temp_C").unwrap_or_else(|| "--".to_string());
		let weather_desc = json_str(&text, "value").unwrap_or_else(|| "Unknown".to_string());
		let humidity = json_str(&text, "humidity").unwrap_or_else(|| "--".to_string());
		let wind = json_str(&text, "windspeedKmph").unwrap_or_else(|| "--".to_string());
		let precip = json_str(&text, "precipMM").unwrap_or_else(|| "--".to_string());
		let weather_code = json_str(&text, "weatherCode").unwrap_or_default();
		let icon = match weather_code.as_str() {
			"113" | "116" => "\u{f00d}",
			"119" | "122" => "\u{f013}",
			"248" | "260" | "281" | "284" | "311" | "314" | "317" => "\u{f014}",
			"302" | "305" | "308" | "350" | "353" | "356" | "359" | "362" | "365" | "386" | "389" | "392" | "395" => "\u{f019}",
			"200" | "227" | "230" => "\u{f01a}",
			_ => "\u{f013}",
		};
		weather.set(Weather {
			location: region,
			temp: format!("{}°", temp_c),
			condition: weather_desc,
			icon: icon.to_string(),
			high: "--°".to_string(),
			low: "--°".to_string(),
			humidity: format!("{}%", humidity),
			wind: format!("{} km/h", wind),
			precip: format!("{} mm", precip),
		});
		fetching.set(false);
	}

	let refresh = move |cx: &Cx| {
		fetching.set(true);
		run("sh", &["-c", "curl -s --max-time 6 'wttr.in/?format=j1' > /tmp/nalcove_weather.json 2>/dev/null || true"]);
		cx.after(std::time::Duration::from_millis(700), move || {
			let text = std::fs::read_to_string("/tmp/nalcove_weather.json").unwrap_or_default();
			if !text.is_empty() {
				parse_and_set(weather, fetching, text);
			} else {
				weather.set(Weather {
					location: "Unavailable".to_string(),
					temp: "--°".to_string(),
					condition: "No data".to_string(),
					icon: "\u{f013}".to_string(),
					high: "--°".to_string(),
					low: "--°".to_string(),
					humidity: "--%".to_string(),
					wind: "--".to_string(),
					precip: "--%".to_string(),
				});
				fetching.set(false);
			}
		});
	};

	refresh(&cx);

	let forecast = [
		("Today", "\u{f00d}", "--°", "--°", "—"),
		("Tomorrow", "\u{f013}", "--°", "--°", "—"),
		("Day +2", "\u{f019}", "--°", "--°", "—"),
	];

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Start)
				.style(Style::new().height(44.0))
				.child(Text::new("Weather").style(Style::new().color(TEXT).font(type_display_small())))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					Button::new(Text::glyph("\u{f021}").style(Style::new().font(icon(11.0)).color(ACCENT)))
						.style(Style::new().width(32.0).height(30.0).radius(RADIUS_SM).background(CARD_LIFT).border(1.0, CARD_BORDER))
						.hover_style(Style::new().background(Color::hex("#2A2A32")).border(1.0, ACCENT))
						.cursor(CursorShape::Pointer)
						.on_click(move |cx| { refresh(cx); }),
				),
		)
		.child(
			Column::new()
				.style(
					Style::new()
						.grow(1.0)
						.background(CARD_BG)
						.border(1.0, CARD_BORDER)
						.radius(RADIUS_PILL),
				)
				.padding(CARD_PADDING as u32, CARD_PADDING as u32)
				.gap(SPACE_LG as u32)
				.child(
					Row::new()
						.gap(SPACE_LG as u32)
						.align(Align::Start)
						.style(Style::new().height(110.0))
						.child(
							Column::new()
								.align(Align::Center)
								.justify(Justify::Center)
								.style(Style::new().width(70.0).height(70.0).radius(RADIUS_PILL).background(CARD_LIFT).border(1.0, CARD_BORDER))
								.child(Text::new(move || weather.get().icon.clone()).style(Style::new().font(icon(36.0)).color(ACCENT))),
						)
						.child(
							Column::new()
								.gap(2)
								.child(Text::new(move || weather.get().location.clone()).style(Style::new().color(TEXT).font(type_headline_small())))
								.child(Text::new(move || weather.get().condition.clone()).style(Style::new().color(TEXT_MUTED).font(type_body_medium()))),
						)
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(
							Column::new()
								.align(Align::Center)
								.justify(Justify::Center)
								.child(Text::new(move || weather.get().temp.clone()).style(Style::new().color(TEXT).font(text_bold(48.0))))
								.child(Text::new(move || format!("H {} · L {}", weather.get().high, weather.get().low)).style(Style::new().color(TEXT_MUTED).font(type_body_small()))),
						),
				)
				.child(
					Row::new()
						.gap(PANE_GAP as u32)
						.align(Align::Start)
						.style(Style::new().height(60.0))
						.child(
							Column::new()
								.gap(2)
								.child(Text::new("Humidity").style(Style::new().color(TEXT_DIM).font(type_label_small())))
								.child(Text::new(move || weather.get().humidity.clone()).style(Style::new().color(TEXT).font(type_title_small()))),
						)
						.child(
							Column::new()
								.gap(2)
								.child(Text::new("Wind").style(Style::new().color(TEXT_DIM).font(type_label_small())))
								.child(Text::new(move || weather.get().wind.clone()).style(Style::new().color(TEXT).font(type_title_small()))),
						)
						.child(
							Column::new()
								.gap(2)
								.child(Text::new("Precip").style(Style::new().color(TEXT_DIM).font(type_label_small())))
								.child(Text::new(move || weather.get().precip.clone()).style(Style::new().color(TEXT).font(type_title_small()))),
						)
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(
							Column::new()
								.align(Align::Center)
								.justify(Justify::Center)
								.style(Style::new().height(24.0).width(1.0).background(CARD_BORDER)),
						)
						.child(
							Text::new(if fetching.get() { "Updating…" } else { "Live · wttr.in" }).style(Style::new().color(TEXT_DIM).font(type_label_small())),
						),
				)
				.child(
					Text::new("FORECAST").style(Style::new().color(TEXT_MUTED).font(type_label_small())),
				)
				.child(
					Row::new()
						.gap(8)
						.align(Align::Start)
						.style(Style::new().height(70.0))
						.children_keyed(
							move || forecast.to_vec(),
							|d| d.0.to_string(),
							move |_cx, day| {
								let (label, weather_icon, high, low, _precip) = day.get();
								Column::new()
									.align(Align::Center)
									.justify(Justify::Center)
									.gap(8)
									.style(
										Style::new()
											.width(70.0)
											.background(CARD_LIFT)
											.border(1.0, CARD_BORDER)
											.radius(RADIUS_MD),
									)
									.child(Text::new(label.to_string()).style(Style::new().color(TEXT_MUTED).font(type_label_small())))
									.child(Text::new(weather_icon.to_string()).style(Style::new().font(icon(20.0)).color(ACCENT)))
									.child(Text::new(high.to_string()).style(Style::new().color(TEXT).font(type_title_small())))
									.child(Text::new(low.to_string()).style(Style::new().color(TEXT_MUTED).font(type_label_small())))
							},
						),
				)
		)
}
