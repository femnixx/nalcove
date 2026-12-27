//! Tab 1 — Home: the five-column bento grid from `HomeTab.qml`.
//!
//! Clock/status, output+input sliders with device dropdowns and brightness,
//! a recent-notes card, Bluetooth devices, and a right column with the
//! 2x5 workspace grid plus the 2x3 quick-toggle grid. Uses [`crate::ui`]
//! primitives throughout so nothing can overflow `TAB_CONTENT_W × TAB_CONTENT_H`.

use crabshell::prelude::*;
use crate::tabs::{notes_path, run, screenshot_capture_command, small_icon_button, watch_change};
use crate::theme::*;
use crate::ui::*;

	const GAP: u32 = 10;
#[allow(dead_code)]
const CARD_RADIUS: f32 = RADIUS_LG;

pub fn home_tab(
	cx: &Cx,
	theme: Signal<Theme>,
	_on_select: impl Fn(&str) + 'static + Clone,
) -> Column {
	let audio = cx.audio();
	let niri = cx.niri();
	let bluetooth = cx.bluetooth();

	let out_vol = cx.signal(50.0);
	let in_vol = cx.signal(100.0);
	let brightness_service = cx.brightness();
	let brightness_service_for_effect = brightness_service.clone();
	let brightness_devices = brightness_service.devices();
	let initial_brightness = brightness_devices
		.get()
		.first()
		.map(|device| device.brightness as f32 * 100.0 / device.max_brightness.max(1) as f32)
		.unwrap_or(50.0);
	let bright = cx.signal(initial_brightness);
	let mut brightness_seeded = false;
	cx.effect(move || {
		if !brightness_seeded {
			if let Some(device) = brightness_devices.get().first() {
				bright.set(
					device.brightness as f32 * 100.0 / device.max_brightness.max(1) as f32,
				);
				brightness_seeded = true;
			}
		}
	});
	let last_brightness_apply = std::cell::Cell::new(None::<u32>);
	cx.effect(move || {
		let percent = bright.get().round().clamp(0.0, 100.0) as u32;
		let previous = last_brightness_apply.get();
		last_brightness_apply.set(Some(percent));
		if previous.is_none() {
			return;
		}
		if previous != Some(percent) {
			if let Some(device) = brightness_devices.get_untracked().first() {
				brightness_service_for_effect.set(
					&device.name,
					(percent as f32 / 100.0 * device.max_brightness as f32).round() as u32,
				);
			}
		}
	});
	let caffeine = cx.signal(false);
	let mic_muted = cx.signal(false);
	let out_muted = cx.signal(false);
	let active_ws = cx.signal(1u32);

	let out_default = audio.default_sink();
	let in_default = audio.default_source();
	let sinks = audio.sinks();
	let sources = audio.sources();

	let out_percent = cx.memo(move || {
		out_default.with(|s| s.as_ref().map_or(50.0, |s| s.volume_percent as f32))
	});
	let in_percent = cx.memo(move || {
		in_default.with(|s| s.as_ref().map_or(100.0, |s| s.volume_percent as f32))
	});

	cx.effect(move || {
		out_vol.set(out_percent.get());
	});
	cx.effect(move || {
		in_vol.set(in_percent.get());
	});
	cx.effect(move || {
		mic_muted.set(in_default.with(|s| s.as_ref().map_or(false, |s| s.muted)));
	});
	cx.effect(move || {
		out_muted.set(out_default.with(|s| s.as_ref().map_or(false, |s| s.muted)));
	});

	let audio_out = audio.clone();
	watch_change(cx, out_vol, move |v| {
		if let Some(sink) = out_default.with(|s| s.clone()) {
			audio_out.set_sink_volume(&sink.name, v as u32);
		}
	});
	let audio_in = audio.clone();
	watch_change(cx, in_vol, move |v| {
		if let Some(source) = in_default.with(|s| s.clone()) {
			audio_in.set_source_volume(&source.name, v as u32);
		}
	});
	let audio_out_m = audio.clone();
	let out_name_m = audio.default_sink();
	cx.effect(move || {
		let muted = out_muted.get();
		if let Some(sink) = out_name_m.with(|s| s.clone()) {
			audio_out_m.set_sink_mute(&sink.name, muted);
		}
	});
	let audio_in_m = audio.clone();
	let in_name_m = audio.default_source();
	cx.effect(move || {
		let muted = mic_muted.get();
		if let Some(source) = in_name_m.with(|s| s.clone()) {
			audio_in_m.set_source_mute(&source.name, muted);
		}
	});

	let sink_label = move || {
		let name = out_default.with(|s| s.as_ref().map(|s| s.name.clone()));
		let desc = sinks.with(|list| {
			name.as_ref().and_then(|n| {
				list.iter()
					.find(|s| &s.name == n)
					.map(|s| s.description.clone())
			})
		});
		desc.unwrap_or_else(|| name.unwrap_or_else(|| "Default Output".to_string()))
	};
	let source_label = move || {
		in_default.with(|s| {
			s.as_ref()
				.map(|s| s.description.clone())
				.unwrap_or_else(|| "Default Input".to_string())
		})
	};

	// Clock + status.
	let clock = cx.clock(Precision::Second);
	let clock_card = m3_card(theme)
		.style(Style::new().width(140.0).height(TAB_CONTENT_H))
		.padding(CARD_PADDING_COMPACT as u32, 8)
		.gap(4)
		.child(
			Row::new()
				.gap(2)
				.align(Align::Center)
				.style(Style::new().height(30.0))
				.child(
					Text::new(move || clock.with(|c| c.strftime("%I:%M").to_string()))
						.style(Style::new().color(theme.get().palette.text).font(text_bold(22.0))),
				)
				.child(
					Text::new(move || clock.with(|c| c.strftime("%p").to_string()))
						.style(Style::new().color(theme.get().palette.accent).font(text_bold(14.0))),
				),
		)
		.child(
			Text::new(move || clock.with(|c| c.strftime("%A, %-d %b").to_string()))
				.elide(Elide::End)
				.style(Style::new().color(theme.get().palette.text_muted).font(text(14.0))),
		)
		.child(
			Row::new()
				.justify(Justify::Center)
				.style(Style::new().height(20.0))
				.child(
					Row::new()
						.gap(4)
						.align(Align::Center)
						.justify(Justify::Center)
						.style(
							Style::new()
								.height(20.0)
								.padding(0, 8)
								.radius(RADIUS_SM)
								.background(theme.get().palette.surface_alt)
								.border(1.0, theme.get().palette.border),
						)
						.child(
							Column::new()
								.style(
									Style::new()
										.width(6.0)
										.height(6.0)
										.radius(3.0)
										.background(theme.get().palette.accent),
								),
						)
						.child(
							Text::new("Niri · Wayland").style(
								Style::new().color(theme.get().palette.text_muted).font(text(9.0)),
							),
						),
				),
		);

	let audio_out = audio.clone();
	let audio_in = audio.clone();
	let brightness_service_for_bright = brightness_service.clone();

	// Audio card: output/input sliders + device dropdowns + brightness.
	let output_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().width(200.0).height(20.0))
		.child(
			Button::new(
				Text::new(move || if out_muted.get() { ICON_SPEAKER_MUTED.to_string() } else { ICON_SPEAKER.to_string() })
					.style(move || Style::new().font(icon(13.0)).color(if out_muted.get() { theme.get().palette.danger } else { theme.get().palette.text_muted })),
			)
			.style(Style::new().width(18.0).height(24.0).radius(4.0))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| out_muted.update(|v| *v = !*v)),
		)
        .child(m3_slider(theme, out_vol, 0.0, 100.0, 128.0, move |v| {
			if let Some(sink) = out_default.with(|s| s.clone()) {
				audio_out.set_sink_volume(&sink.name, v as u32);
			}
		}))
		.child(
			Text::new(move || format!("{}%", out_vol.get().round() as u32))
				.style(move || {
				let t = theme.get();
				Style::new().color(t.palette.text_muted).font(text(13.0)).width(36.0)
			}),
		);

	let mic_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().width(200.0).height(20.0))
		.child(
			Button::new(
				Text::new(move || if mic_muted.get() { ICON_MICROPHONE_MUTED.to_string() } else { ICON_MICROPHONE.to_string() })
					.style(move || Style::new().font(icon(13.0)).color(if mic_muted.get() { theme.get().palette.danger } else { theme.get().palette.text_muted })),
			)
			.style(Style::new().width(18.0).height(24.0).radius(4.0))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| mic_muted.update(|v| *v = !*v)),
		)
        .child(m3_slider(theme, in_vol, 0.0, 100.0, 128.0, move |v| {
			if let Some(source) = in_default.with(|s| s.clone()) {
				audio_in.set_source_volume(&source.name, v as u32);
			}
		}))
		.child(
			Text::new(move || format!("{}%", in_vol.get().round() as u32))
				.style(move || {
				let t = theme.get();
				Style::new().color(t.palette.text_muted).font(text(13.0)).width(36.0)
			}),
		);

	let brightness_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().width(200.0).height(20.0))
		.child(
			Text::new("\u{f185}")
				.style(Style::new().font(icon(13.0)).color(theme.get().palette.text_muted)),
		)
        .child(m3_slider(theme, bright, 0.0, 100.0, 128.0, move |v| {
			if let Some(device) = brightness_devices.get_untracked().first() {
				brightness_service_for_bright.set(
					&device.name,
					(v as f32 / 100.0 * device.max_brightness as f32).round() as u32,
				);
			}
		}))
		.child(
			Text::new(move || format!("{}%", bright.get().round() as u32))
				.style(move || {
				let t = theme.get();
				Style::new().color(t.palette.text_muted).font(text(13.0)).width(36.0)
			}),
		);

// Device pickers: true toggleable M3 dropdowns.
	let sink_audio = audio.clone();
	let source_audio = audio.clone();
	let out_open = cx.signal(false);
	let in_open = cx.signal(false);
	let sink_items = {
		let sinks = sinks.clone();
		move || sinks.with(|list| list.iter().map(|s| (s.name.clone(), s.description.clone())).collect::<Vec<_>>())
	};
	let source_items = {
		let sources = sources.clone();
		move || sources.with(|list| list.iter().map(|s| (s.name.clone(), s.description.clone())).collect::<Vec<_>>())
	};
	let sink_pick = {
		let audio = sink_audio.clone();
		let streams = audio.streams();
		move |n: String| {
			audio.set_default_sink(&n);
			for stream in streams.with(|s| s.clone()) {
				audio.move_stream(stream.index, &n);
			}
		}
	};
	let source_pick = {
		let audio = source_audio.clone();
		move |n: String| audio.set_default_source(&n)
	};

	let sink_dropdown = m3_dropdown(
		theme,
		out_open,
		sink_label,
		sink_items,
		200.0,
		move |n| {
			sink_pick(n);
			out_open.set(false);
		},
	);

	let source_dropdown = m3_dropdown(
		theme,
		in_open,
		source_label,
		source_items,
		200.0,
		move |n| {
			source_pick(n);
			in_open.set(false);
		},
	);

	let audio_card = m3_card(theme)
		.style(Style::new().width(215.0).height(TAB_CONTENT_H))
		.padding(CARD_PADDING_COMPACT as u32, 8)
		.gap(PANE_GAP as u32)
		.justify(Justify::Center)
		.child(output_row)
		.child(sink_dropdown)
		.child(mic_row)
		.child(source_dropdown)
		.child(brightness_row);

	// NOTES card with recent lines + quick-open.
	let notes_file = cx.file_view(notes_path());
	let note_text = notes_file.text();
	let recent = cx.memo(move || {
		note_text.with(|t| {
			t.as_deref()
				.map(|t| {
					t.lines()
						.filter(|l| !l.trim().is_empty())
						.take(3)
						.map(|l| l.trim().to_string())
						.collect::<Vec<_>>()
				})
				.unwrap_or_default()
		})
	});
	let notes_card = m3_card(theme)
		.style(Style::new().width(200.0).height(TAB_CONTENT_H))
		.padding(CARD_PADDING as u32, 8)
		.gap(PANE_GAP as u32)
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(24.0))
				.child(
					Text::new("NOTES")
						.style(Style::new().color(theme.get().palette.text_muted).font(type_label_small())),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					small_icon_button("\u{f08e}", move || _on_select("Notes"), theme),
				),
		)
		.child(
			Column::new()
				.gap(4)
				.padding(CARD_PADDING_COMPACT as u32, 8)
				.style(
					Style::new()
						.width(181.0)
						.background(theme.get().palette.surface_alt)
						.border(1.0, theme.get().palette.border)
						.radius(RADIUS_MD),
				)
				.children_keyed(
					move || recent.get(),
					|note| note.clone(),
					move |_cx, note| {
						let note = note.get();
						Column::new()
							.align(Align::Start)
							.gap(1)
							.child(
									Text::new(note)
										.elide(Elide::End)
										.style(Style::new().color(theme.get().palette.text).font(text(13.0))),
							)
					},
				)
				.child(
					Text::new("No notes yet")
						.style(Style::new().color(theme.get().palette.text_muted).font(text(11.0)))
						.visible(move || recent.get().is_empty()),
				),
		);

	// Bluetooth card.
	let bt_devices = bluetooth.devices();
	let bt_card = m3_card(theme)
		.style(Style::new().width(140.0).height(TAB_CONTENT_H))
		.padding(CARD_PADDING_COMPACT as u32, 8)
		.gap(PANE_GAP as u32)
		.child(
			Row::new()
				.gap(4)
				.align(Align::Center)
				.style(Style::new().height(24.0))
				.child(
					Text::new("NOTES")
						.elide(Elide::End)
						.style(Style::new().color(theme.get().palette.text_muted).font(type_title_small())),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(small_icon_button("\u{f021}", || {}, theme))
				.child(small_icon_button(
					"\u{f013}",
					|| run("blueman-manager", &[]),
					theme,
				)),
		)
		.child(
			Column::new()
				.gap(4)
				.children_keyed(
					move || bt_devices.with(|d| d.clone()),
					|d| d.path.clone(),
					move |_cx, device| {
						let device = device.get();
						let bluetooth = bluetooth.clone();
						Button::new(
							Row::new()
								.gap(8)
								.align(Align::Center)
								.style(Style::new().height(40.0).padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32))
								.child(
									Text::new("\u{f294}")
										.style(Style::new().font(icon(13.0)).color(if device.connected { theme.get().palette.accent } else { theme.get().palette.text_muted })),
								)
								.child(
									Column::new()
										.align(Align::Start)
										.gap(0)
										.style(Style::new().grow(1.0))
										.child(
											Text::new(device.name.clone())
												.elide(Elide::End)
												.style(Style::new().color(theme.get().palette.text).font(text(13.0))),
										)
										.child(
											Text::new(if device.connected {
												match device.battery {
												 Some(b) => format!("Connected · {b}%"),
												 None => "Connected".to_string(),
												}
											} else {
												"Paired".to_string()
											})
											.style(Style::new().color(if device.connected { theme.get().palette.accent } else { theme.get().palette.text_muted }).font(text(10.0))),
										),
								),
						)
						.style(move || {
							Style::new()
								.height(34.0)
								.background(if device.connected { theme.get().palette.surface_alt } else { theme.get().palette.surface_alt })
								.border(1.0, if device.connected { theme.get().palette.accent } else { theme.get().palette.border })
								.radius(RADIUS_SM).color(theme.get().palette.text)
						})
						.cursor(CursorShape::Pointer)
						.on_click(move |_| {
							if device.connected {
								bluetooth.disconnect(&device.address);
							} else {
								bluetooth.connect(&device.address);
							}
						})
					},
				)
				.child(
					Text::new(if bt_devices.get().is_empty() { "No Bluetooth devices" } else { "" })
						.style(Style::new().color(theme.get().palette.text_muted).font(text(11.0)))
						.visible(move || bt_devices.get().is_empty()),
				),
		);

	// Right column: workspace card + quick-toggle card.
	let niri_grid = niri.clone();
	let workspace_grid = Grid::new()
		.columns(5)
		.column_gap(2)
		.row_gap(4)
		.style(Style::new().width(184.0).height(56.0))
		.children_keyed(
			move || (1..=10u32).collect::<Vec<_>>(),
			|id| *id,
			move |_cx, id| {
				let id = id.get();
				let active = active_ws.get() == id;
				let niri = niri_grid.clone();
				Button::new(
					Text::new(id.to_string())
				.style(Style::new().color(if active { theme.get().on_accent() } else { theme.get().palette.text_muted }).font(text_bold(15.0))),
			)
			.style(move || {
				Style::new()
					.width(35.0)
					.height(32.0)
					.radius(RADIUS_SM)
						.background(if active { theme.get().palette.accent } else { theme.get().palette.surface_alt })
						.border(1.0, if active { theme.get().palette.accent } else { theme.get().palette.border })
						.color(if active { theme.get().on_accent() } else { theme.get().palette.text_muted })
				})
				.cursor(CursorShape::Pointer)
				.on_click(move |_| {
					niri.focus_workspace(id as u64);
					active_ws.set(id);
				})
			},
		);

	let niri_prev = niri.clone();
	let niri_next = niri.clone();
	let workspace_card = m3_card(theme)
		.style(Style::new().width(200.0).grow(1.0))
		.padding(CARD_PADDING as u32, 8)
		.gap(8)
		.justify(Justify::SpaceBetween)
		.child(workspace_grid)
		.child(
			Row::new()
				.gap(4)
				.align(Align::Center)
				.style(Style::new().height(24.0))
				.child(
					Text::new(move || format!("WS {}", active_ws.get()))
						.style(Style::new().color(theme.get().palette.text).font(text_bold(11.0))),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					small_icon_button("\u{f053}", move || {
						let id = active_ws.get().saturating_sub(1).max(1);
						niri_prev.focus_workspace(id as u64);
						active_ws.set(id);
					}, theme),
				)
				.child(
					small_icon_button("\u{f054}", move || {
						let id = active_ws.get().saturating_add(1).min(10);
						niri_next.focus_workspace(id as u64);
						active_ws.set(id);
					}, theme),
				),
		);

	let quick_grid = Grid::new()
		.columns(3)
		.gap(8)
		.row_gap(6)
		.style(Style::new().width(184.0).height(82.0))
		.children_keyed(
			move || (0..=5u32).collect::<Vec<_>>(),
			|i| *i,
			move |_cx, i| {
				let i = i.get();
				let glyph = move |i: u32| -> &'static str {
					match i {
						0 => "\u{f0e7}",
						1 => "\u{f111}",
						2 => "\u{f132}",
						3 => "\u{f0c4}",
						4 => "\u{f1fc}",
						_ => "\u{f002}",
					}
				};
				Button::new(
					Text::new(move || glyph(i).to_string()).style(move || {
						Style::new()
							.font(icon(18.0))
							.line_height(0.85)
							.color(if i == 0 && caffeine.get() {
								theme.get().palette.accent
							} else if i == 1 && mic_muted.get() {
								theme.get().palette.danger
							} else {
								theme.get().palette.text
							})
					})
				)
				.style(move || {
					let bg = if i == 0 && caffeine.get() {
						theme.get().palette.surface_alt
					} else if i == 1 && mic_muted.get() {
						Color::rgba(theme.get().palette.danger.r, theme.get().palette.danger.g, theme.get().palette.danger.b, 0x3B)
					} else {
						theme.get().palette.surface_alt
					};
					let border = if i == 0 && caffeine.get() {
						theme.get().palette.accent
					} else if i == 1 && mic_muted.get() {
						theme.get().palette.danger
					} else {
						theme.get().palette.border
					};
					let color = if i == 0 && caffeine.get() {
						theme.get().palette.accent
					} else if i == 1 && mic_muted.get() {
						theme.get().palette.danger
					} else {
						theme.get().palette.text
					};
					Style::new()
						.width(56.0)
						.height(38.0)
						.radius(RADIUS_MD)
						.background(bg)
						.border(1.0, border)
						.color(color)
				})
				.cursor(CursorShape::Pointer)
				.on_click(move |_| match i {
					0 => caffeine.update(|v| *v = !*v),
					1 => {}
					3 => {
					let downloads = format!(
						"{}/Downloads",
						std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
					);
					let filename = format!(
						"Screenshot-{}.png",
						std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							.map(|d| d.as_secs())
							.unwrap_or(0)
					);
					let out = format!("{downloads}/{filename}");
					let cmd = screenshot_capture_command(&filename, "~/Downloads", &out);
					run("sh", &["-c", &cmd]);
				}
					_ => {}
				})
			},
		);

	let quick_card = m3_card(theme)
		.style(Style::new().width(200.0).grow(1.0))
		.padding(CARD_PADDING as u32, 8)
		.gap(8)
		.justify(Justify::Center)
		.child(quick_grid);

	let right_column = Column::new()
		.gap(4)
		.justify(Justify::SpaceBetween)
		.style(Style::new().width(200.0).height(TAB_CONTENT_H))
		.child(workspace_card)
		.child(quick_card);

	let grid_row = Row::new()
		.gap(GAP)
		.justify(Justify::Center)
		.style(Style::new().width(TAB_CONTENT_W).height(TAB_CONTENT_H).color(theme.get().palette.text))
		.child(clock_card)
		.child(audio_card)
		.child(notes_card)
		.child(bt_card)
		.child(right_column);

	m3_tab_shell(grid_row)
}
