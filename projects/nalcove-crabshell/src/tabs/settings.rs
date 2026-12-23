//! Tab 18 — Settings. Toggles for hub behavior (auto-collapse, DND,
//! pin persistence) plus quick actions (restart shell, open config).
//! Values live in `~/.config/nalcove/settings.txt` (key=value, one per
//! line). No crabshell settings service exists; no session-lock or
//! screen-lock APIs.

use crabshell::prelude::*;
use crate::tabs::run;
use crate::theme::*;
use std::collections::HashMap;

#[derive(Clone, PartialEq)]
struct Setting {
	key: &'static str,
	label: &'static str,
	desc: &'static str,
	glyph: &'static str,
}

const SETTINGS: [Setting; 6] = [
	Setting {
		key: "auto_collapse",
		label: "Auto-collapse hub",
		desc: "Close the expanded hub when you click away.",
		glyph: "\u{f065}",
	},
	Setting {
		key: "do_not_disturb",
		label: "Do Not Disturb",
		desc: "Suppress notification popups until dismissed.",
		glyph: "\u{f1f6}",
	},
	Setting {
		key: "pin_on_open",
		label: "Pin peek on open",
		desc: "Keep the hover peek open instead of auto-closing.",
		glyph: "\u{f023}",
	},
	Setting {
		key: "blurry_bg",
		label: "Blurry background",
		desc: "Blur content behind the hub panel.",
		glyph: "\u{f043}",
	},
	Setting {
		key: "compact_chips",
		label: "Compact tab chips",
		desc: "Smaller tabs in the header row.",
		glyph: "\u{f00a}",
	},
	Setting {
		key: "show_seconds",
		label: "Show seconds in clock",
		desc: "Display seconds in the hub date/time.",
		glyph: "\u{f017}",
	},
];

fn settings_path() -> std::path::PathBuf {
	std::env::home_dir()
		.unwrap_or_default()
		.join(".config/nalcove/settings.txt")
}

fn load_settings() -> HashMap<String, bool> {
	let path = settings_path();
	let text = std::fs::read_to_string(&path).unwrap_or_default();
	let mut map: HashMap<String, bool> = HashMap::new();
	for line in text.lines() {
		let line = line.trim();
		if line.is_empty() || line.starts_with('#') {
			continue;
		}
		if let Some((k, v)) = line.split_once('=') {
			map.insert(k.trim().to_string(), v.trim() == "1");
		}
	}
	map
}

fn save_settings(map: &HashMap<String, bool>) {
	let path = settings_path();
	if let Some(parent) = path.parent() {
		let _ = std::fs::create_dir_all(parent);
	}
	let text: String = map.iter().map(|(k, v)| format!("{}={}\n", k, if *v { "1" } else { "0" })).collect();
	let _ = std::fs::write(&path, text);
}

pub fn settings_tab(cx: &Cx) -> Column {
	let initial = load_settings();
	let states: HashMap<String, Signal<bool>> = SETTINGS.iter()
		.map(|s| (s.key.to_string(), cx.signal(initial.get(s.key).copied().unwrap_or(false))))
		.collect();

	let states_for_effect = states.clone();
	cx.effect(move || {
		let map: HashMap<String, bool> = SETTINGS.iter().filter_map(|s| {
			states_for_effect.get(s.key).map(|sig| (s.key.to_string(), sig.get()))
		}).collect();
		save_settings(&map);
	});

	let restart_shell = move || {
		run("niri", &["msg", "action", "quit"]);
	};

	let open_config = move || {
		run("sh", &["-c", "xdg-open ~/.config/nalcove 2>/dev/null || true"]);
	};

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Start)
				.style(Style::new().height(34.0))
				.child(Text::new("Settings").style(Style::new().color(TEXT).font(type_display_small())))
				.child(Spacer::new().style(Style::new().grow(1.0))),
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
				.gap(PANE_GAP as u32)
				.children_keyed(
					move || SETTINGS.to_vec(),
					|s| s.key.to_string(),
					move |_cx, setting| {
						let s = setting.get();
						let sig = states.get(s.key).copied().expect("setting signal must exist");
						let desc = s.desc.to_string();
						let toggled = move || sig.get();
						Column::new()
							.style(
								Style::new()
									.grow(1.0)
									.background(CARD_LIFT)
									.border(1.0, CARD_BORDER)
									.radius(RADIUS_MD),
							)
							.padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
							.gap(8)
							.child(
								Row::new()
									.gap(PANE_GAP as u32)
									.align(Align::Start)
									.style(Style::new().height(36.0))
									.child(Text::new(s.glyph).style(Style::new().font(icon(14.0)).color(ACCENT)))
									.child(
										Column::new()
											.gap(1)
											.style(Style::new().grow(1.0))
											.child(Text::new(s.label).style(Style::new().color(TEXT).font(type_title_medium())))
											.child(Text::new(desc).style(Style::new().color(TEXT_DIM).font(type_label_small()))),
									)
									.child(
										Button::new(Text::glyph(if toggled() { "\u{f00c}" } else { "\u{f00d}" }).style(Style::new().font(icon(11.0)).color(if toggled() { Color::hex("#050505") } else { TEXT_MUTED })))
											.style(move || {
												Style::new()
													.width(30.0)
													.height(30.0)
													.radius(RADIUS_SM)
													.background(if toggled() { ACCENT } else { CARD_BG })
													.border(1.0, if toggled() { ACCENT } else { CARD_BORDER })
											})
											.cursor(CursorShape::Pointer)
											.on_click(move |_| {
												sig.update(|v| *v = !*v);
											})
									)
							)
					},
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
				.gap(PANE_GAP as u32)
				.child(Text::new("Actions").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
				.child(
					Row::new()
						.gap(8)
						.align(Align::Start)
						.style(Style::new().height(40.0))
						.child(
							Button::new(
								Row::new()
									.gap(8)
									.align(Align::Center)
									.style(Style::new().height(24.0))
									.child(Text::new("\u{f0e7}").style(Style::new().font(icon(12.0)).color(Color::hex("#F87171"))))
									.child(Text::new("Restart Shell").style(Style::new().color(TEXT).font(type_title_small()))),
							)
							.style(Style::new().grow(1.0).height(40.0).radius(RADIUS_SM).background(CARD_LIFT).border(1.0, CARD_BORDER))
							.cursor(CursorShape::Pointer)
							.on_click(move |_| restart_shell()),
						)
						.child(
							Button::new(
								Row::new()
									.gap(8)
									.align(Align::Center)
									.style(Style::new().height(24.0))
									.child(Text::new("\u{f013}").style(Style::new().font(icon(12.0)).color(ACCENT)))
									.child(Text::new("Open Config").style(Style::new().color(TEXT).font(type_title_small()))),
							)
							.style(Style::new().grow(1.0).height(40.0).radius(RADIUS_SM).background(CARD_LIFT).border(1.0, CARD_BORDER))
							.cursor(CursorShape::Pointer)
							.on_click(move |_| open_config()),
						),
				),
		)
}
