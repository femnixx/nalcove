//! Tab 9 — Monitor. Displays canvas + inspector, ported from
//! `MonitorTab.qml`. No session-lock APIs.

use crabshell::prelude::*;
use crate::tabs::slider_w;
use crate::theme::*;

const MONITORS: [(&str, &str, bool, f32, f32, f32); 3] = [
	("DP-1", "External · 2560x1440", true, 0.0, 0.0, 1.5),
	("eDP-1", "Built-in · 1920x1080", true, 0.0, 0.0, 1.0),
	("HDMI-A-1", "External · 3840x2160", false, 0.0, 0.0, 1.0),
];

pub fn monitor_tab(cx: &Cx) -> Column {
	let selected = cx.signal(0usize);
	let brightness = cx.signal(60.0f32);
	let resolution = cx.signal("2560x1440".to_string());
	let refresh = cx.signal("120 Hz".to_string());
	let orientation = cx.signal("Normal".to_string());
	let scale = cx.signal("1.5".to_string());
	let x = cx.signal("0".to_string());
	let y = cx.signal("0".to_string());

	let apply = move || {
		let _ = std::process::Command::new("notify-send")
			.args(["-a", "Monitor", "Applied", "Display settings applied."])
			.spawn();
		let _ = std::process::Command::new("brightnessctl")
			.args(["set", &format!("{}%", brightness.get().round() as u32)])
			.spawn();
	};

	let monitor_name = move || MONITORS[selected.get()].0.to_string();
	let monitor_desc = move || MONITORS[selected.get()].1.to_string();

	let canvas = Canvas::new(move |pen| {
		let w = 760.0;
		let h = 300.0;
		let mut rect = |x: f32, y: f32, w: f32, h: f32, color: Color| {
			pen.fill(&Path::rect(Rect::new(x, y, w, h)), color);
		};
		rect(0.0, 0.0, 760.0, 300.0, Color::hex("#0E0E12"));
		let (_, _, enabled, mx, my, _scale) = MONITORS[selected.get()];
		for (i, (name, _desc, on, x, y, scale)) in MONITORS.iter().enumerate() {
			let is_sel = i == selected.get();
			let rw = if *name == "DP-1" { 360.0 } else if *name == "eDP-1" { 240.0 } else { 300.0 };
			let rh = if *name == "DP-1" { 200.0 } else if *name == "eDP-1" { 140.0 } else { 180.0 };
			let rx = 10.0 + (i as f32 % 2.0) * 340.0;
			let ry = 10.0 + (i as f32 / 2.0) * 140.0;
			let color = if is_sel { ACCENT } else if *on { Color::hex("#2A2636") } else { Color::hex("#1A1A1F") };
			pen.fill(&Path::rect(Rect::new(rx, ry, rw, rh)), color);
			if is_sel {
				pen.stroke(&Path::rect(Rect::new(rx - 2.0, ry - 2.0, rw + 4.0, rh + 4.0)), &Stroke::new(2.0, ACCENT));
			}
			let _ = (mx, my, scale, enabled, x, y, name, w, h);
		}
	});

	let pills_row = {
		let mut row = Row::new().gap(8).align(Align::Center);
		for (i, (name, _desc, _on, _x, _y, _scale)) in MONITORS.iter().enumerate() {
			let idx = i;
			let selected_here = selected.get() == i;
			row = row.child(
				Button::new(
					Row::new()
						.gap(5)
						.align(Align::Center)
						.child(Text::new("●").style(Style::new().font(icon(9.0)).color(if selected_here { ACCENT } else { TEXT_MUTED })))
						.child(Text::new(format!("{}. {}", idx + 1, name)).style(Style::new().color(if selected_here { ACCENT } else { TEXT_MUTED }).font(type_label_small()))),
				)
				.style(Style::new().height(28.0).padding(0, CARD_PADDING_COMPACT as u32).radius(RADIUS_SM).background(if selected_here { CHIP_ACTIVE_BG } else { Color::hex("#151519") }).border(1.0, if selected_here { ACCENT } else { Color::hex("#26262C") }))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| selected.set(idx)),
			);
		}
		row
	};

	let picker = |title: &'static str, current: Signal<String>, options: &'static [&'static str]| -> Column {
		let mut row = Row::new().gap(8).align(Align::Center);
		for opt in options {
			let o = *opt;
			let active = current.get() == o;
			row = row.child(
				Button::new(Text::new(o).style(Style::new().color(if active { ACCENT } else { TEXT_MUTED }).font(type_label_small())))
					.style(Style::new().height(26.0).padding(0, 9).radius(RADIUS_SM).background(if active { CHIP_ACTIVE_BG } else { Color::hex("#18181E") }).border(1.0, if active { ACCENT } else { Color::hex("#2C2C33") }))
					.cursor(CursorShape::Pointer)
					.on_click(move |_| current.set(o.to_string())),
			);
		}
		Column::new()
			.gap(4)
			.child(Text::new(title).style(Style::new().color(TEXT_DIM).font(type_label_small())))
			.child(row)
	};

	let left = Column::new()
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W - 32.0 - 12.0 - 470.0).height(EXPANDED_H).background(CARD_BG).border(1.0, CARD_BORDER).radius(RADIUS_LG).padding(CARD_PADDING as u32, CARD_PADDING as u32))
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(24.0))
				.child(Text::new("DISPLAYS").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Text::new(format!("{} · {}", monitor_name(), monitor_desc())).style(Style::new().color(TEXT_DIM).font(type_label_small()))),
		)
		.child(Column::new().align(Align::Center).child(canvas))
		.child(
			Column::new()
				.gap(8)
				.child(pills_row)
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.child(Text::new("Active").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
						.child(
							Text::new(if MONITORS[selected.get()].2 { "Active" } else { "Disconnected" })
								.style(Style::new().color(if MONITORS[selected.get()].2 { Color::hex("#34D399") } else { Color::hex("#F87171") }).font(type_label_small())),
						),
				),
		);

	let right = Column::new()
		.gap(PANE_GAP as u32)
		.style(Style::new().width(470.0).height(EXPANDED_H).background(CARD_BG).border(1.0, CARD_BORDER).radius(RADIUS_LG).padding(CARD_PADDING as u32, CARD_PADDING as u32))
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(28.0))
				.child(Text::new("Inspector").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					Row::new()
						.gap(4)
						.align(Align::Center)
						.style(Style::new().height(20.0).padding(0, 8).radius(RADIUS_SM).background(Color::hex("#13241C")))
						.child(Text::new("●").style(Style::new().font(icon(9.0)).color(Color::hex("#34D399"))))
						.child(Text::new("Active").style(Style::new().color(Color::hex("#34D399")).font(type_label_small()))),
				),
		)
		.child(
			Column::new()
				.gap(4)
				.style(Style::new().height(24.0))
				.child(Text::new(move || monitor_name()).style(Style::new().color(TEXT).font(type_title_medium())))
				.child(Text::new(move || monitor_desc()).style(Style::new().color(TEXT_MUTED).font(type_label_small()))),
		)
		.child(
			Column::new()
				.gap(4)
				.style(Style::new().height(24.0))
				.child(Text::new("Brightness").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.child(slider_w(brightness, ACCENT, 400.0))
						.child(Text::new(move || format!("{}%", brightness.get().round() as u32)).style(Style::new().color(TEXT).font(type_label_small()).width(34.0))),
				),
		)
		.child(
			Column::new()
				.gap(8)
				.child(picker("Resolution", resolution.clone(), &["1920x1080", "2560x1440", "3840x2160"]))
				.child(picker("Refresh", refresh.clone(), &["60 Hz", "120 Hz", "144 Hz"]))
				.child(picker("Orientation", orientation.clone(), &["Normal", "Flipped", "90", "270"]))
				.child(picker("Scale", scale.clone(), &["1.0", "1.25", "1.5", "2.0"])),
		)
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(36.0))
				.child(
					Column::new().gap(2).style(Style::new().width(160.0))
						.child(Text::new("POSITION X").style(Style::new().color(TEXT_DIM).font(type_label_small())))
						.child(TextInput::new(x.clone()).style(Style::new().height(28.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM).color(TEXT).font(type_body_small()).padding(0, 8))),
				)
				.child(
					Column::new().gap(2).style(Style::new().width(160.0))
						.child(Text::new("POSITION Y").style(Style::new().color(TEXT_DIM).font(type_label_small())))
						.child(TextInput::new(y.clone()).style(Style::new().height(28.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM).color(TEXT).font(type_body_small()).padding(0, 8))),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					Button::new(Text::new("Apply").style(Style::new().color(Color::hex("#050505")).font(type_label_small())))
						.style(Style::new().height(32.0).padding(0, 16).radius(RADIUS_SM).background(ACCENT))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| apply()),
				),
		);

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Stretch)
				.child(left)
				.child(right),
		)
}