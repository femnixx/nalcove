//! Tab 1 — Home: the five-column bento grid from `HomeTab.qml`.
//!
//! Clock/status, output+input sliders with device dropdowns and brightness,
//! a recent-notes card, Bluetooth devices, and a right column with the
//! 2x5 workspace grid plus the 2x3 quick-toggle grid.

use crabshell::prelude::*;
use crate::tabs::{
	notes_path, run, slider_w, small_icon_button, watch_change, dropdown_popup,
};
use crate::theme::*;

const GAP: u32 = 12;
const CARD_RADIUS: f32 = RADIUS_LG;

pub fn home_tab(
	cx: &Cx,
	on_select: impl Fn(&str) + 'static + Clone,
) -> Column {
	let audio = cx.audio();
	let niri = cx.niri();
	let bluetooth = cx.bluetooth();

	let out_vol = cx.signal(50.0);
	let in_vol = cx.signal(100.0);
	let bright = cx.signal(50.0);
	let caffeine = cx.signal(false);
	let mic_muted = cx.signal(false);
	let out_muted = cx.signal(false);
	let active_ws = cx.signal(1u32);

	let out_default = audio.default_sink();
	let in_default = audio.default_source();
	let sinks = audio.sinks();
	let sources = audio.sources();

	// Reactive volume memos that track the current default device so the
	// sliders always show the system-wide default output/input volume.
	let out_percent = cx.memo(move || {
		out_default.with(|s| s.as_ref().map_or(50.0, |s| s.volume_percent as f32))
	});
	let in_percent = cx.memo(move || {
		in_default.with(|s| s.as_ref().map_or(100.0, |s| s.volume_percent as f32))
	});

	// Seed the sliders from the live default devices (re-runs when default
	// device changes).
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

	// Apply slider changes to the current default device reactively.
	let audio_out = audio.clone();
	watch_change(cx, out_vol, move |v| {
		if let Some(sink) = out_default.with(|s| s.clone()) {
			audio_out.set_sink_volume(&sink.name, v);
		}
	});
	let audio_in = audio.clone();
	watch_change(cx, in_vol, move |v| {
		if let Some(source) = in_default.with(|s| s.clone()) {
			audio_in.set_source_volume(&source.name, v);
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
	let clock_card = Column::new()
		.padding(CARD_PADDING_COMPACT as u32, 8)
		.gap(4)
		.style(
			Style::new()
				.width(140.0)
				.background(CARD_BG)
				.height(TAB_CONTENT_H)
				.border(1.0, CARD_BORDER)
				.radius(CARD_RADIUS),
		)
		.child(
			Row::new()
				.gap(2)
				.align(Align::Center)
				.style(Style::new().height(30.0))
				.child(
					Text::new(move || clock.with(|c| c.strftime("%I:%M").to_string()))
						.style(Style::new().color(TEXT).font(text_bold(18.0))),
				)
				.child(
					Text::new(move || clock.with(|c| c.strftime("%p").to_string()))
						.style(Style::new().color(ACCENT).font(text_bold(11.0))),
				),
		)
		.child(
			Text::new(move || clock.with(|c| c.strftime("%A, %-d %b").to_string()))
				.elide(Elide::End)
				.style(Style::new().color(TEXT_MUTED).font(text(11.0))),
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
								.background(CARD_LIFT)
								.border(1.0, CARD_BORDER),
						)
						.child(
							Column::new()
								.style(
									Style::new()
										.width(6.0)
										.height(6.0)
										.radius(3.0)
										.background(ACCENT),
								),
						)
						.child(
							Text::new("Niri · Wayland").style(
								Style::new().color(TEXT_DIM).font(text(9.0)),
							),
						),
				),
		);

	// Audio card: output/input sliders + device dropdowns + brightness.
	let output_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().width(200.0).height(20.0))
	.child(
		Button::new(
			Text::new(move || if out_muted.get() { ICON_SPEAKER_MUTED.to_string() } else { ICON_SPEAKER.to_string() })
				.style(move || Style::new().font(icon(11.0)).color(if out_muted.get() { Color::hex("#F87171") } else { TEXT_MUTED })),
		)
		.style(Style::new().width(14.0).height(20.0).radius(4.0))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| out_muted.update(|v| *v = !*v)),
	)
	.child(slider_w(out_vol, ACCENT, 153.0))
		.child(
			Text::new(move || format!("{}%", out_vol.get().round() as u32))
				.style(Style::new().color(TEXT_MUTED).font(text(11.0)).width(30.0)),
		);

	let mic_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().width(200.0).height(20.0))
	.child(
		Button::new(
			Text::new(move || if mic_muted.get() { ICON_MICROPHONE_MUTED.to_string() } else { ICON_MICROPHONE.to_string() })
				.style(move || Style::new().font(icon(11.0)).color(if mic_muted.get() { Color::hex("#F87171") } else { TEXT_MUTED })),
		)
		.style(Style::new().width(14.0).height(20.0).radius(4.0))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| mic_muted.update(|v| *v = !*v)),
	)
	.child(slider_w(in_vol, ACCENT, 153.0))
		.child(
			Text::new(move || format!("{}%", in_vol.get().round() as u32))
				.style(Style::new().color(TEXT_MUTED).font(text(11.0)).width(30.0)),
		);

	let brightness_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().width(200.0).height(20.0))
		.child(
			Text::new("\u{f185}")
				.style(Style::new().font(icon(11.0)).color(TEXT_MUTED)),
		)
		.child(slider_w(bright, ACCENT, 153.0))
		.child(
			Text::new(move || format!("{}%", bright.get().round() as u32))
				.style(Style::new().color(TEXT_MUTED).font(text(11.0)).width(30.0)),
		);

	// Dedicated clones so the popup closures and the quick grid each own an
	// `Audio` handle (the `move` closures would otherwise consume `audio`).
	let sink_audio = audio.clone();
	let source_audio = audio.clone();

	// Device pickers are inline panels toggled by these signals so clicking
	// the trigger closes an open picker instead of only reopening it.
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

	let audio_card = Column::new()
		.padding(CARD_PADDING_COMPACT as u32, 8)
		.gap(PANE_GAP as u32)
		.justify(Justify::Center)
		.style(
			Style::new()
				.width(215.0)
				.background(CARD_BG)
				.height(TAB_CONTENT_H)
				.border(1.0, CARD_BORDER)
				.radius(CARD_RADIUS),
		)
		.child(output_row)
		.child(
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(Style::new().height(28.0))
					.child(
						Text::new(move || sink_label())
							.elide(Elide::End)
							.style(Style::new().color(TEXT).font(text(11.0)).width(160.0)),
					)
					.child(
						Text::new("\u{f078}")
							.style(Style::new().font(icon(9.0)).color(TEXT_MUTED)),
					),
			)
			.style(Style::new().width(200.0).height(28.0).radius(RADIUS_SM).background(SURFACE_ELEVATED).border(1.0, RIM_LIGHT))
			.cursor(CursorShape::Pointer)
			.on_click(move |cx| {
				if out_open.get() {
					cx.close_popup();
					return;
				}
				out_open.set(true);
				let sink_pick = sink_pick.clone();
				let sink_items = sink_items.clone();
				let close_out = out_open.clone();
				let popup = dropdown_popup("Output device", sink_items(), ACCENT, 240.0, move |n| {
					sink_pick(n);
					close_out.set(false);
				})
				.on_close(move || close_out.set(false));
				cx.open_popup(move |_| popup);
			}),
		)
		.child(mic_row)
		.child(
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(Style::new().height(28.0))
					.child(
						Text::new(move || source_label())
							.elide(Elide::End)
							.style(Style::new().color(TEXT).font(text(11.0)).width(160.0)),
					)
					.child(
						Text::new("\u{f078}")
							.style(Style::new().font(icon(9.0)).color(TEXT_MUTED)),
					),
			)
			.style(Style::new().width(200.0).height(28.0).radius(RADIUS_SM).background(SURFACE_ELEVATED).border(1.0, RIM_LIGHT))
			.cursor(CursorShape::Pointer)
			.on_click(move |cx| {
				if in_open.get() {
					cx.close_popup();
					return;
				}
				in_open.set(true);
				let source_pick = source_pick.clone();
				let source_items = source_items.clone();
				let close_in = in_open.clone();
				let popup = dropdown_popup("Input device", source_items(), Color::hex("#60A5FA"), 240.0, move |n| {
					source_pick(n);
					close_in.set(false);
				})
				.on_close(move || close_in.set(false));
				cx.open_popup(move |_| popup);
			}),
		)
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
	let notes_card = Column::new()
		.padding(CARD_PADDING as u32, 8)
		.gap(PANE_GAP as u32)
		.style(
			Style::new()
				.width(200.0)
				.background(CARD_BG)
				.height(TAB_CONTENT_H)
				.border(1.0, CARD_BORDER)
				.radius(CARD_RADIUS),
		)
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(24.0))
				.child(
					Text::new("NOTES")
						.style(Style::new().color(TEXT_MUTED).font(type_label_small())),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					small_icon_button("\u{f08e}", move || on_select("Notes")),
				),
		)
		.child(
			Column::new()
				.gap(4)
				.padding(CARD_PADDING_COMPACT as u32, 8)
				.style(
					Style::new()
						.width(181.0)
						.background(CARD_LIFT)
						.border(1.0, CARD_BORDER)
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
									.style(Style::new().color(TEXT).font(text(11.0))),
							)
					},
				)
				.child(
					Text::new("No notes yet")
						.style(Style::new().color(TEXT_DIM).font(text(11.0)))
						.visible(move || recent.get().is_empty()),
				),
		);

	// Bluetooth card.
	let bt_devices = bluetooth.devices();
	let bt_card = Column::new()
		.padding(CARD_PADDING_COMPACT as u32, 8)
		.gap(PANE_GAP as u32)
		.style(
			Style::new()
				.width(140.0)
				.background(CARD_BG)
				.height(TAB_CONTENT_H)
				.border(1.0, CARD_BORDER)
				.radius(CARD_RADIUS),
		)
		.child(
			Row::new()
				.gap(4)
				.align(Align::Center)
				.style(Style::new().height(24.0))
				.child(
					Text::new("BLUETOOTH")
						.elide(Elide::End)
						.style(Style::new().color(TEXT_MUTED).font(type_label_small())),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(small_icon_button("\u{f021}", || {}))
				.child(small_icon_button(
					"\u{f013}",
					|| run("blueman-manager", &[]),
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
								.style(Style::new().height(34.0).padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32))
								.child(
									Text::new("\u{f294}")
										.style(Style::new().font(icon(11.0)).color(if device.connected { ACCENT } else { TEXT_MUTED })),
								)
								.child(
									Column::new()
										.align(Align::Start)
										.gap(0)
										.style(Style::new().grow(1.0))
										.child(
											Text::new(device.name.clone())
												.elide(Elide::End)
												.style(Style::new().color(TEXT).font(text(11.0))),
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
											.style(Style::new().color(if device.connected { ACCENT } else { TEXT_DIM }).font(text(8.0))),
										),
								),
						)
						.style(move || {
							Style::new()
								.height(34.0)
								.background(if device.connected { CHIP_ACTIVE_BG } else { CARD_LIFT })
								.border(1.0, if device.connected { ACCENT } else { CARD_BORDER })
								.radius(RADIUS_SM)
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
						.style(Style::new().color(TEXT_DIM).font(text(11.0)))
						.visible(move || bt_devices.get().is_empty()),
				),
		);

	// Right column: workspace card + quick-toggle card.
	let niri_grid = niri.clone();
	let workspace_grid = Grid::new()
		.columns(5)
		.gap(4)
		.style(Style::new().width(184.0).height(92.0))
		.children_keyed(
			move || (1..=10u32).collect::<Vec<_>>(),
			|id| *id,
			move |_cx, id| {
				let id = id.get();
				let active = active_ws.get() == id;
				let niri = niri_grid.clone();
				Button::new(
					Text::new(id.to_string())
						.style(Style::new().color(if active { Color::hex("#050505") } else { TEXT_MUTED }).font(text_bold(13.0))),
				)
				.style(move || {
					Style::new()
						.width(31.0)
						.height(30.0)
						.radius(RADIUS_SM)
						.background(if active { ACCENT } else { CARD_LIFT })
						.border(1.0, if active { ACCENT } else { CARD_BORDER })
						.color(if active { Color::hex("#050505") } else { TEXT_MUTED })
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
	let workspace_card = Column::new()
		.padding(CARD_PADDING as u32, 8)
		.gap(8)
		.style(
			Style::new()
				.width(200.0)
				.height(112.0)
				.background(CARD_BG)
				.border(1.0, CARD_BORDER)
				.radius(CARD_RADIUS),
		)
		.child(workspace_grid)
		.child(
			Row::new()
				.gap(4)
				.align(Align::Center)
				.style(Style::new().height(24.0))
				.child(
					Text::new(move || format!("WS {}", active_ws.get()))
						.style(Style::new().color(TEXT).font(text_bold(11.0))),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					small_icon_button("\u{f053}", move || {
						let id = active_ws.get().saturating_sub(1).max(1);
						niri_prev.focus_workspace(id as u64);
						active_ws.set(id);
					}),
				)
				.child(
					small_icon_button("\u{f054}", move || {
						let id = active_ws.get().saturating_add(1).min(10);
						niri_next.focus_workspace(id as u64);
						active_ws.set(id);
					}),
				),
		);

	let quick_grid = Grid::new()
		.columns(3)
		.gap(8)
		.style(Style::new().width(184.0))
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
							.font(icon(15.0))
							.line_height(0.85)
							.color(if i == 0 && caffeine.get() {
								ACCENT
							} else if i == 1 && mic_muted.get() {
								Color::hex("#F87171")
							} else {
								TEXT
							})
					})
				)
				.style(move || {
					let bg = if i == 0 && caffeine.get() {
						CHIP_ACTIVE_BG
					} else if i == 1 && mic_muted.get() {
						Color::hex("#2E151B")
					} else {
						CARD_LIFT
					};
					let border = if i == 0 && caffeine.get() {
						ACCENT
					} else if i == 1 && mic_muted.get() {
						Color::hex("#F87171")
					} else {
						CARD_BORDER
					};
					let color = if i == 0 && caffeine.get() {
						ACCENT
					} else if i == 1 && mic_muted.get() {
						Color::hex("#F87171")
					} else {
						TEXT
					};
					Style::new()
						.width(53.0)
						.height(44.0)
						.radius(RADIUS_MD)
						.background(bg)
						.border(1.0, border)
						.color(color)
				})
				.cursor(CursorShape::Pointer)
				.on_click(move |_| match i {
					0 => caffeine.update(|v| *v = !*v),
					1 => {}
					3 => run("sh", &["-c", "grim -g \"$(slurp)\" - | wl-copy"]),
					_ => {}
				})
			},
		);

	let quick_card = Column::new()
		.padding(CARD_PADDING as u32, 8)
		.gap(8)
		.style(
			Style::new()
				.width(200.0)
				.background(CARD_BG)
				.border(1.0, CARD_BORDER)
				.radius(CARD_RADIUS),
		)
		.child(quick_grid);

let right_column = Column::new()
		.gap(2)
		.justify(Justify::SpaceBetween)
		.style(Style::new().width(200.0).height(TAB_CONTENT_H))
		.child(workspace_card)
		.child(quick_card);

	let grid_row = Row::new()
		.gap(GAP)
		.justify(Justify::Center)
		.style(Style::new().width(TAB_CONTENT_W).height(TAB_CONTENT_H))
		.child(clock_card)
		.child(audio_card)
		.child(notes_card)
		.child(bt_card)
		.child(right_column);

	Column::new().child(grid_row)
}

