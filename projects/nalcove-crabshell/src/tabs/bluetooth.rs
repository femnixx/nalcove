//! Tab 13 — Bluetooth. Adapter power, scan, paired + available devices,
//! connect/disconnect/forget. Ported from `BluetoothTab.qml` using
//! `cx.bluetooth()` (BlueZ over D-Bus via crabshell-services). No
//! session-lock or screen-lock APIs.

use std::rc::Rc;

use crabshell::prelude::*;
use crate::tabs::run;
use crate::theme::*;

fn device_icon(name: &str) -> &'static str {
	let n = name.to_lowercase();
	if n.contains("headphone") || n.contains("buds") || n.contains("pod") || n.contains("wh-") || n.contains("wf-") {
		"\u{f025}"
	} else if n.contains("mouse") || n.contains("g304") || n.contains("mx ") {
		"\u{f8cc}"
	} else if n.contains("key") || n.contains("kbd") {
		"\u{f11c}"
	} else if n.contains("controller") || n.contains("xbox") || n.contains("dualsense") {
		"\u{f11b}"
	} else if n.contains("speaker") || n.contains("sound") || n.contains("jbl") {
		"\u{f028}"
	} else {
		"\u{f294}"
	}
}

fn device_card(
	dev: BluetoothDevice,
	on_connect: Rc<dyn Fn(String)>,
	on_forget: Rc<dyn Fn(String)>,
	connected: bool,
) -> Column {
	let path = dev.path.clone();
	let path_forget = path.clone();
	let name = dev.name.clone();
	let battery = dev.battery;

	let subtitle = if connected {
		match battery {
			Some(b) => format!("Connected · {b}%"),
			None => "Connected".to_string(),
		}
	} else {
		"Paired".to_string()
	};

	Column::new().child(
		Button::new(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Center)
				.style(Style::new().height(44.0).padding(0, CARD_PADDING_COMPACT as u32))
				.child(
					Column::new()
						.align(Align::Center)
						.justify(Justify::Center)
						.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(if connected { ACCENT } else { Color::hex("#1E1E24") }))
						.child(Text::new(device_icon(&name)).style(Style::new().font(icon(12.0)).color(if connected { Color::hex("#050505") } else { TEXT_MUTED }))),
				)
				.child(
					Column::new()
						.align(Align::Start)
						.gap(0)
						.style(Style::new().grow(1.0))
						.child(Text::new(name).elide(Elide::End).style(Style::new().color(TEXT).font(type_title_small())))
						.child(Text::new(subtitle).style(Style::new().color(if connected { ACCENT } else { TEXT_DIM }).font(type_label_small()))),
				)
				.child(
					Button::new(Text::glyph("\u{f1f8}").style(Style::new().font(icon(11.0)).color(TEXT_DIM)))
						.style(Style::new().width(22.0).height(22.0).radius(RADIUS_MD).background(Color::hex("#00000000")))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| (*on_forget)(path_forget.clone())),
				),
		)
		.style(move || {
			Style::new()
				.height(44.0)
				.background(if connected { CHIP_ACTIVE_BG } else { CARD_LIFT })
				.border(1.0, if connected { ACCENT } else { CARD_BORDER })
				.radius(RADIUS_MD)
		})
		.cursor(CursorShape::Pointer)
		.on_click(move |_| {
			(*on_connect)(path.clone());
		})
	)
}

pub fn bluetooth_tab(cx: &Cx) -> Column {
	let bluetooth = cx.bluetooth();
	let bluetooth_scan = bluetooth.clone();
	let bluetooth_toggle = bluetooth.clone();
	let bluetooth_power = bluetooth.clone();
	let adapters = bluetooth.adapters();
	let adapter_path = cx.memo(move || {
		adapters.get().first().map(|a| a.path.clone()).unwrap_or_default()
	});
	let adapter_powered = cx.memo(move || {
		adapters.get().first().map_or(false, |a| a.powered)
	});
	let scanning = cx.memo(move || {
		adapters.get().first().map_or(false, |a| a.discovering)
	});
	let devices = bluetooth.devices();

	let connect_device: Rc<dyn Fn(String)> = Rc::new({
		let b = bluetooth.clone();
		move |path: String| {
			b.connect(&path);
		}
	});

	let _disconnect_device = {
		let b = bluetooth.clone();
		move |path: String| {
			b.disconnect(&path);
		}
	};

	let forget_device: Rc<dyn Fn(String)> = Rc::new({
		let b = bluetooth.clone();
		move |path: String| {
			b.forget(&path);
		}
	});

	let paired = cx.memo(move || {
		devices.with(|list| list.iter().filter(|d| d.paired).cloned().collect::<Vec<_>>())
	});

	let available = cx.memo(move || {
		devices.with(|list| list.iter().filter(|d| !d.paired).cloned().collect::<Vec<_>>())
	});

	let header = Row::new()
		.gap(PANE_GAP as u32)
		.align(Align::Center)
		.style(Style::new().height(36.0))
		.child(
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(
						Style::new()
							.height(36.0)
							.radius(RADIUS_MD)
							.background(if adapter_powered.get() { Color::hex("#2A2633") } else { Color::hex("#151519") })
							.border(1.0, if adapter_powered.get() { Color::hex("#5A4A78") } else { Color::hex("#26262C") }),
					)
					.child(Text::glyph("\u{f294}").style(Style::new().font(icon(12.0)).color(if adapter_powered.get() { ACCENT } else { TEXT_MUTED })))
					.child(
						Text::new(move || {
							if adapter_powered.get() {
								"Bluetooth On".to_string()
							} else {
								"Bluetooth Off".to_string()
							}
						})
						.style(Style::new().color(if adapter_powered.get() { TEXT } else { TEXT_MUTED }).font(type_title_small())),
					),
			)
			.style(
				Style::new()
					.height(36.0)
					.radius(RADIUS_MD)
					.background(if adapter_powered.get() { Color::hex("#2A2633") } else { Color::hex("#151519") })
					.border(1.0, if adapter_powered.get() { Color::hex("#5A4A78") } else { Color::hex("#26262C") }),
			)
			.cursor(CursorShape::Pointer)
			.on_click(move |cx| {
				let b = bluetooth_power.clone();
				let path = adapter_path.get();
				let powered = adapter_powered.get();
				cx.after(std::time::Duration::from_millis(100), move || {
					b.set_powered(&path, !powered);
				});
			}),
		)
		.child(Spacer::new().style(Style::new().grow(1.0)))
		.child(
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(
						Style::new()
							.height(36.0)
							.radius(RADIUS_MD)
							.background(if scanning.get() { Color::hex("#2A2633") } else { Color::hex("#151519") })
							.border(1.0, if scanning.get() { Color::hex("#5A4A78") } else { Color::hex("#26262C") }),
					)
					.child(Text::new(if scanning.get() { "\u{f021}" } else { "\u{f002}" }).style(Style::new().font(icon(11.0)).color(if scanning.get() { ACCENT } else { TEXT })))
					.child(Text::new(if scanning.get() { "Scanning…" } else { "Scan" }).style(Style::new().color(if scanning.get() { ACCENT } else { TEXT }).font(type_label_small()))),
			)
			.style(
				Style::new()
					.height(36.0)
					.radius(RADIUS_MD)
					.background(if scanning.get() { Color::hex("#2A2633") } else { Color::hex("#151519") })
					.border(1.0, if scanning.get() { Color::hex("#5A4A78") } else { Color::hex("#26262C") }),
			)
			.cursor(CursorShape::Pointer)
			.on_click(move |cx| {
				if scanning.get() {
					let b = bluetooth_toggle.clone();
					let path = adapter_path.get();
					cx.after(std::time::Duration::from_millis(100), move || {
						b.stop_discovery(&path);
					});
				} else {
					let b = bluetooth_scan.clone();
					let path = adapter_path.get();
					cx.after(std::time::Duration::from_millis(100), move || {
						b.start_discovery(&path);
					});
				}
			}),
		)
		.child(
			Button::new(Text::glyph("\u{f013}").style(Style::new().font(icon(12.0)).color(TEXT_MUTED)))
				.style(Style::new().width(36.0).height(36.0).radius(RADIUS_MD).background(Color::hex("#151519")).border(1.0, Color::hex("#26262C")))
				.hover_style(Style::new().background(Color::hex("#222228")).color(ACCENT))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| run("blueman-manager", &[])),
		);

	let list = |devices: Memo<Vec<BluetoothDevice>>, title: &'static str, connected: bool| {
		let connect_device = connect_device.clone();
		let forget_device = forget_device.clone();
		Column::new()
			.style(
				Style::new()
					.width(EXPANDED_W / 2.0 - 24.0)
					.background(CARD_BG)
					.border(1.0, CARD_BORDER)
					.radius(RADIUS_LG),
			)
			.align(Align::Stretch)
			.padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
			.gap(8)
			.child(
				Row::new()
					.gap(PANE_GAP as u32)
					.align(Align::Center)
					.style(Style::new().height(20.0))
					.child(Text::glyph("\u{f294}").style(Style::new().font(icon(12.0)).color(TEXT_MUTED)))
					.child(Text::new(title).style(Style::new().color(TEXT_MUTED).font(type_label_small())))
					.child(Spacer::new().style(Style::new().grow(1.0)))
					.child(
						Text::new(move || devices.get().len().to_string())
							.style(Style::new().color(Color::hex("#D8CCFF")).font(type_label_small()))
							.visible(!devices.get().is_empty()),
					),
			)
			.child(
				Column::new()
					.style(Style::new().grow(1.0))
					.children_keyed(
						move || devices.get(),
						|d| d.path.clone(),
						move |_cx, dev| {
							let d = dev.get();
							device_card(d.clone(), connect_device.clone(), forget_device.clone(), connected)
						},
					)
					.child(
						Text::new(if devices.get().is_empty() {
							if connected { "No paired devices" } else { "No devices found" }
						} else { "" })
						.style(Style::new().color(TEXT_DIM).font(type_label_small()))
						.visible(move || devices.get().is_empty()),
					),
			)
	};

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(header)
		.child(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Start)
				.style(Style::new().grow(1.0))
				.child(list(paired, "Paired", true))
				.child(list(available, "Available", false)),
		)
}
