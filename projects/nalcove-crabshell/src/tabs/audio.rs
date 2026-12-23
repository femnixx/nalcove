//! Tab 6 — Audio. Output/input device pickers, global and per-app output
//! volume controls. Ported from `AudioTab.qml` (input streams come from the
//! global source controls; the audio service exposes sink inputs per app).
//! Multiple instances of the same app are grouped together; expanding a
//! group shows per-stream volume sliders and output/input-device selectors.

use crabshell::prelude::*;
use crate::tabs::{slider_w, watch_change};
use crate::theme::*;
use std::collections::HashMap;

#[derive(Clone, PartialEq)]
struct StreamInfo {
	index: u32,
	title: String,
	volume: u32,
	muted: bool,
	sink: String,
}

#[derive(Clone, PartialEq)]
struct AppGroup {
	name: String,
	icon: String,
	streams: Vec<StreamInfo>,
	out_vol: u32,
	has_out: bool,
	expanded: bool,
}

fn device_popup(
	title: &str,
	items: &[(String, String)],
	accent: Color,
	on_pick: impl Fn(String) + Clone + 'static,
) -> PopupWindow {
	let items = items.to_vec();
	let title = title.to_string();
	let on_pick = on_pick.clone();
	PopupWindow::new()
		.style(Style::new().background(Color::hex("#14141A")).border(1.0, accent).radius(RADIUS_MD))
		.child(
			Column::new()
				.padding(SPACE_SM as u32, SPACE_SM as u32)
				.gap(SPACE_XS as u32)
				.style(Style::new().width(250.0))
				.child(Text::new(title).style(Style::new().color(TEXT_MUTED).font(type_label_small())))
				.children_keyed(
					move || items.clone(),
					|(name, _)| name.clone(),
					move |_cx, item| {
						let (name, desc) = item.get();
						let on_pick = on_pick.clone();
						Button::new(Text::new(desc).elide(Elide::End).style(Style::new().color(TEXT).font(type_body_small())))
							.style(Style::new().width(234.0).height(28.0).radius(RADIUS_SM).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
							.cursor(CursorShape::Pointer)
							.on_click(move |cx| {
							on_pick(name.clone());
							cx.close_popup();
						})
					},
				),
		)
}

fn device_button(
	glyph: Option<&'static str>,
	icon_color: Color,
	label: impl Fn() -> String + 'static,
	width: f32,
	on_open: impl Fn(&Cx, Signal<bool>) + 'static,
	open: Signal<bool>,
) -> Button {
	let mut row = Row::new().gap(8).align(Align::Center);
	if let Some(g) = glyph {
		row = row.child(Text::new(g).style(Style::new().font(icon(11.0)).color(icon_color)));
	}
	let row = row
		.child(Text::new(label).elide(Elide::End).style(Style::new().color(TEXT).font(type_label_small()).width(width - 46.0)))
		.child(Text::new("\u{f078}").style(Style::new().font(icon(9.0)).color(TEXT_MUTED)));
	Button::new(row)
		.style(Style::new().height(INPUT_H).padding(0, CARD_PADDING_COMPACT as u32).background(Color::hex("#131317")).border(1.0, Color::hex("#222228")).radius(RADIUS_MD))
		.cursor(CursorShape::Pointer)
		.on_click(move |cx| {
			if open.get() {
				cx.close_popup();
			} else {
				open.set(true);
				on_open(cx, open.clone());
			}
		})
}

fn mute_btn(
	muted: impl Fn() -> bool + Clone + 'static,
	on_toggle: impl Fn(bool) + Clone + 'static,
	unmuted_glyph: &'static str,
	muted_glyph: &'static str,
	unmuted_color: Color,
	muted_color: Color,
) -> Button {
	let muted = muted.clone();
	let on_toggle = on_toggle.clone();
	let muted_text = muted.clone();
	let muted_click = muted.clone();
	let is_muted = muted_text();
	Button::new(
		Text::new(move || if muted_text() { muted_glyph.to_string() } else { unmuted_glyph.to_string() })
			.style(Style::new().font(icon(10.0)).color(if is_muted { muted_color } else { unmuted_color })),
	)
	.style(Style::new().width(24.0).height(24.0).radius(RADIUS_XS).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
	.cursor(CursorShape::Pointer)
	.on_click(move |_| {
		let m = muted_click();
		on_toggle(!m);
	})
}

pub fn audio_tab(cx: &Cx) -> Column {
	let audio = cx.audio();
	let sinks = audio.sinks();
	let sources = audio.sources();
	let streams = audio.streams();
	let default_sink = audio.default_sink();
	let default_source = audio.default_source();

	let expanded_groups = cx.signal(HashMap::<String, bool>::new());

	let out_vol = cx.signal(50.0);
	let in_vol = cx.signal(100.0);

	cx.effect(move || {
		let v = default_sink.with(|s| s.as_ref().map_or(50.0, |s| s.volume_percent as f32));
		out_vol.set(v);
	});
	cx.effect(move || {
		let v = default_source.with(|s| s.as_ref().map_or(100.0, |s| s.volume_percent as f32));
		in_vol.set(v);
	});

	let audio_out = audio.clone();
	let out_name = audio.default_sink();
	watch_change(cx, out_vol, move |v| {
		if let Some(sink) = out_name.with(|s| s.clone()) {
			audio_out.set_sink_volume(&sink.name, v as u32);
		}
	});
	let audio_in = audio.clone();
	let in_name = audio.default_source();
	watch_change(cx, in_vol, move |v| {
		if let Some(source) = in_name.with(|s| s.clone()) {
			audio_in.set_source_volume(&source.name, v as u32);
		}
	});

	let out_muted = cx.signal(false);
	let in_muted = cx.signal(false);

	cx.effect(move || {
		out_muted.set(default_sink.with(|s| s.as_ref().map_or(false, |s| s.muted)));
	});
	cx.effect(move || {
		in_muted.set(default_source.with(|s| s.as_ref().map_or(false, |s| s.muted)));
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
		let muted = in_muted.get();
		if let Some(source) = in_name_m.with(|s| s.clone()) {
			audio_in_m.set_source_mute(&source.name, muted);
		}
	});

	let sink_items_fn = move || sinks.with(|list| list.iter().map(|s| (s.name.clone(), s.description.clone())).collect::<Vec<_>>());
	let source_items_fn = move || sources.with(|list| list.iter().map(|s| (s.name.clone(), s.description.clone())).collect::<Vec<_>>());
	let sink_label = move || {
		let name = default_sink.with(|s| s.as_ref().map(|s| s.name.clone()));
		sinks.with(|list| name.as_ref().and_then(|n| list.iter().find(|s| &s.name == n).map(|s| s.description.clone())))
			.unwrap_or_else(|| name.unwrap_or_else(|| "Default Output".to_string()))
	};
	let source_label = move || default_source.with(|s| s.as_ref().map(|s| s.description.clone())).unwrap_or_else(|| "Default Input".to_string());

	let groups = cx.memo(move || {
		let exp = expanded_groups.get();
		let mut map: HashMap<String, AppGroup> = HashMap::new();
		for stream in streams.with(|s| s.clone()) {
			let entry = map.entry(stream.app_name.clone()).or_insert_with(|| AppGroup {
				name: stream.app_name.clone(),
				icon: stream.icon_name.clone(),
				streams: Vec::new(),
				out_vol: stream.volume_percent,
				has_out: true,
				expanded: exp.get(&stream.app_name).copied().unwrap_or(false),
			});
			if entry.icon.is_empty() {
				entry.icon = stream.icon_name.clone();
			}
			entry.streams.push(StreamInfo {
				index: stream.index,
				title: if stream.title.is_empty() { stream.app_name.clone() } else { stream.title.clone() },
				volume: stream.volume_percent,
				muted: stream.muted,
				sink: stream.sink.clone(),
			});
			entry.out_vol = stream.volume_percent;
		}
		let mut out: Vec<AppGroup> = map.into_values().collect();
		out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
		out
	});

	let master_out = {
		Row::new()
			.gap(8)
			.align(Align::Center)
			.style(Style::new().height(20.0))
			.child(mute_btn(
				move || out_muted.get(),
				move |m| {
					out_muted.set(m);
				},
				ICON_SPEAKER,
				ICON_SPEAKER_MUTED,
				ACCENT,
				Color::hex("#4A4A55"),
			))
			.child(slider_w(out_vol, ACCENT, 170.0))
			.child(
				Text::new(move || format!("{}%", out_vol.get().round() as u32))
					.style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(30.0)),
			)
	};
	let master_in = {
		Row::new()
			.gap(8)
			.align(Align::Center)
			.style(Style::new().height(20.0))
			.child(mute_btn(
				move || in_muted.get(),
				move |m| {
					in_muted.set(m);
				},
				ICON_MICROPHONE,
				ICON_MICROPHONE_MUTED,
				Color::hex("#60A5FA"),
				Color::hex("#4A4A55"),
			))
			.child(slider_w(in_vol, Color::hex("#60A5FA"), 170.0))
			.child(
				Text::new(move || format!("{}%", in_vol.get().round() as u32))
					.style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(30.0)),
			)
	};

	let sink_pill = {
		let audio = audio.clone();
		let streams = audio.streams();
		let sink_open = cx.signal(false);
		device_button(
			None,
			ACCENT,
			sink_label,
			210.0,
			move |cx, open| {
				let audio = audio.clone();
				let streams = streams.clone();
				cx.open_popup(move |_| {
					let items = sink_items_fn();
					device_popup("Output device", &items, ACCENT, move |n| {
						audio.set_default_sink(&n);
						for stream in streams.with(|s| s.clone()) {
							audio.move_stream(stream.index, &n);
						}
					})
					.on_close(move || open.set(false))
				});
			},
			sink_open,
		)
	};
	let source_pill = {
		let audio = audio.clone();
		let source_open = cx.signal(false);
		device_button(
			None,
			Color::hex("#60A5FA"),
			source_label,
			190.0,
			move |cx, open| {
				let audio = audio.clone();
				cx.open_popup(move |_| {
					let items = source_items_fn();
					device_popup("Input device", &items, Color::hex("#60A5FA"), move |n| audio.set_default_source(&n))
						.on_close(move || open.set(false))
				});
			},
			source_open,
		)
	};

	let empty_col = Column::new()
		.style(Style::new().grow(1.0))
		.child(
			Column::new()
				.align(Align::Center)
				.justify(Justify::Center)
				.gap(8)
				.style(Style::new().width(TAB_CONTENT_W).background(CARD_BG).border(1.0, CARD_BORDER).radius(RADIUS_LG))
				.child(Text::new("\u{f001}").style(Style::new().font(icon(24.0)).color(ACCENT)))
				.child(Text::new("No applications currently using audio").style(Style::new().color(TEXT_MUTED).font(type_body_medium()))),
		);

	let list_col = Column::new()
		.gap(8)
		.style(Style::new().grow(1.0))
		.children_keyed(
			move || groups.get(),
			|g| g.name.clone(),
			move |row_cx, group| {
				let group = group.get();
				let name = group.name.clone();
				let streams = group.streams.clone();
				let out_vol = row_cx.signal(group.out_vol as f32);
				let group_in_vol = row_cx.signal(group.out_vol as f32);
				let sink = group.streams.first().map(|s| s.sink.clone()).unwrap_or_default();
				let count = streams.len();
				let audio_vol = audio.clone();
				let audio_for_streams = audio.clone();
				let audio_group = audio.clone();
				let streams_group = streams.clone();
				let streams_vol = streams.clone();
				let streams_vol_button = streams_vol.clone();

				let streams_vol_out = streams_vol.clone();
				let audio_vol_out = audio_vol.clone();
				watch_change(row_cx, out_vol, move |v| {
					for stream in &streams_vol_out {
						if !stream.muted {
							audio_vol_out.set_stream_volume(stream.index, v as u32);
						}
					}
				});

				watch_change(row_cx, group_in_vol, move |v| {
					for stream in &streams_vol {
						audio_vol.set_stream_volume(stream.index, v as u32);
					}
				});

				let sink_items_vec = sink_items_fn();
				let _sink_items = sink_items_vec.clone();
				let source_items_vec = source_items_fn();

				// Clone for single-instance branch (moved into stream_list closure below).
				let streams_single = streams.clone();
				let audio_single = audio_for_streams.clone();
				let sink_items_single = sink_items_vec.clone();
				let source_items_single = source_items_vec.clone();

				let is_expanded_btn = {
					let groups = expanded_groups.clone();
					let name = name.clone();
					move || groups.get().get(&name).copied().unwrap_or(false)
				};
				let is_expanded_visible = {
					let groups = expanded_groups.clone();
					let name = name.clone();
					move || groups.get().get(&name).copied().unwrap_or(false)
				};

				let toggle_btn = {
					let name = name.clone();
					let groups = expanded_groups.clone();
					Button::new(Text::new(move || if is_expanded_btn() { "\u{f078}".to_string() } else { "\u{f054}".to_string() }).style(Style::new().font(icon(10.0)).color(TEXT_MUTED)))
						.style(Style::new().width(22.0).height(22.0).radius(RADIUS_XS).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| {
							groups.update(|m| {
								if m.remove(&name).is_some() {
									// was expanded, now collapsed
								} else {
									m.insert(name.clone(), true);
								}
							});
						})
				};

				// Per-stream rows, shown when the group is expanded (or directly for single-instance apps).
				let source_items_list = source_items_vec.clone();
				let stream_list = Column::new()
					.gap(8)
					.style(Style::new().padding(0, CARD_PADDING_COMPACT as u32))
					.visible(move || count > 1 && is_expanded_visible())
					.children_keyed(
						move || streams.clone(),
						|s| s.index.to_string(),
						move |_row_cx, stream| {
							let s = stream.get();
							let index = s.index;
							let title = s.title.clone();
							let stream_sink = s.sink.clone();
							let stream_vol = _row_cx.signal(s.volume as f32);
							let stream_vol_in = _row_cx.signal(s.volume as f32);
							let stream_muted = _row_cx.signal(s.muted as u32 as f32);
							let audio_s = audio_for_streams.clone();
							let audio_m = audio_for_streams.clone();
							let audio_si = audio_for_streams.clone();
							let sink_items_inner = sink_items_vec.clone();
							let source_items_inner = source_items_list.clone();

							watch_change(_row_cx, stream_vol, move |v| {
								audio_s.set_stream_volume(index, v as u32);
							});

							watch_change(_row_cx, stream_vol_in, move |v| {
								audio_si.set_stream_volume(index, v as u32);
							});

							_row_cx.effect(move || {
								let muted = stream_muted.get() > 0.5;
								audio_m.set_stream_mute(index, muted);
							});

							let stream_in_muted = _row_cx.signal(false);
							let audio_im = audio_for_streams.clone();
							let in_name_im = audio_for_streams.default_source();
							_row_cx.effect(move || {
								let muted = stream_in_muted.get();
								if let Some(source) = in_name_im.with(|s| s.clone()) {
									audio_im.set_source_mute(&source.name, muted);
								}
							});

							let sink_open = _row_cx.signal(false);
							let stream_sink_btn = device_button(
								None,
								TEXT_MUTED,
								move || sinks.with(|list| list.iter().find(|sink| sink.name == stream_sink).map(|sink| sink.description.clone())).unwrap_or_else(|| stream_sink.clone()),
								150.0,
								move |cx, open| {
									let audio = cx.audio();
									let items = sink_items_inner.clone();
									cx.open_popup(move |_| device_popup("Route output to", &items, ACCENT, move |n| {
										audio.move_stream(index, &n);
									}).on_close(move || open.set(false)));
								},
								sink_open,
							);

							let source_open = _row_cx.signal(false);
							let stream_source_btn = device_button(
								None,
								Color::hex("#60A5FA"),
								move || default_source.with(|d| d.as_ref().map_or_else(|| "Default Input".to_string(), |d| d.description.clone())),
								150.0,
								move |cx, open| {
									let audio = cx.audio();
									let items = source_items_inner.clone();
									cx.open_popup(move |_| device_popup("Route input to", &items, Color::hex("#60A5FA"), move |n| {
										audio.set_default_source(&n);
									}).on_close(move || open.set(false)));
								},
								source_open,
							);

							Row::new()
								.gap(8)
								.align(Align::Center)
								.style(Style::new().height(34.0).padding(0, CARD_PADDING_COMPACT as u32).background(Color::hex("#1A1A1F")).border(1.0, Color::hex("#222228")).radius(RADIUS_SM))
								.child(
									Column::new()
										.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(Color::hex("#24242C")))
										.child(Text::glyph("\u{f001}").style(Style::new().font(icon(13.0)).color(ACCENT))),
								)
								.child(
									Text::new(title).elide(Elide::End).style(
										Style::new().color(TEXT).font(text_bold(10.0)).grow(1.0),
									),
								)
								.child(
									Row::new()
										.gap(8)
										.align(Align::Center)
										.style(Style::new().height(20.0))
										.child(mute_btn(
											move || stream_muted.get() > 0.5,
											move |m| {
												stream_muted.set(if m { 1.0 } else { 0.0 });
											},
											ICON_SPEAKER,
											ICON_SPEAKER_MUTED,
											ACCENT,
											Color::hex("#4A4A55"),
										))
										.child(slider_w(stream_vol, ACCENT, 110.0))
										.child(Text::new(move || format!("{}%", stream_vol.get().round() as u32)).style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(28.0))),
								)
								.child(stream_sink_btn)
								.child(
									Row::new()
										.gap(8)
										.align(Align::Center)
										.style(Style::new().height(20.0))
										.child(mute_btn(
											move || stream_in_muted.get(),
											move |m| {
												stream_in_muted.set(m);
											},
											ICON_MICROPHONE,
											ICON_MICROPHONE_MUTED,
											Color::hex("#60A5FA"),
											Color::hex("#4A4A55"),
										))
										.child(slider_w(stream_vol_in, Color::hex("#60A5FA"), 110.0))
										.child(Text::new(move || format!("{}%", stream_vol_in.get().round() as u32)).style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(28.0))),
								)
								.child(stream_source_btn)
						},
					);

				// Single-instance app: stream controls shown directly (no chevron, no separate group header).
				if count == 1 {
					let s = streams_single.first().cloned().unwrap();
					let index = s.index;
					let title = s.title.clone();
					let stream_sink = s.sink.clone();
					let stream_vol = row_cx.signal(s.volume as f32);
					let stream_vol_in = row_cx.signal(s.volume as f32);
					let stream_muted = row_cx.signal(s.muted as u32 as f32);
					let audio_s = audio_single.clone();
					let audio_m = audio_single.clone();
					let audio_si = audio_single.clone();
					let sink_items_inner = sink_items_single.clone();
					let source_items_inner = source_items_single.clone();

					watch_change(row_cx, stream_vol, move |v| {
						audio_s.set_stream_volume(index, v as u32);
					});

					watch_change(row_cx, stream_vol_in, move |v| {
						audio_si.set_stream_volume(index, v as u32);
					});

					row_cx.effect(move || {
						let muted = stream_muted.get() > 0.5;
						audio_m.set_stream_mute(index, muted);
					});

					let stream_in_muted = row_cx.signal(false);
					let audio_im = audio_single.clone();
					let in_name_im = audio_single.default_source();
					row_cx.effect(move || {
						let muted = stream_in_muted.get();
						if let Some(source) = in_name_im.with(|s| s.clone()) {
							audio_im.set_source_mute(&source.name, muted);
						}
					});

					let sink_open = row_cx.signal(false);
					let stream_sink_btn = device_button(
						None,
						TEXT_MUTED,
						move || sinks.with(|list| list.iter().find(|sink| sink.name == stream_sink).map(|sink| sink.description.clone())).unwrap_or_else(|| stream_sink.clone()),
						150.0,
						move |cx, open| {
							let audio = cx.audio();
							let items = sink_items_inner.clone();
							cx.open_popup(move |_| device_popup("Route output to", &items, ACCENT, move |n| {
								audio.move_stream(index, &n);
							}).on_close(move || open.set(false)));
						},
						sink_open,
					);

					let source_open = row_cx.signal(false);
					let stream_source_btn = device_button(
						None,
						Color::hex("#60A5FA"),
						move || default_source.with(|d| d.as_ref().map_or_else(|| "Default Input".to_string(), |d| d.description.clone())),
						150.0,
						move |cx, open| {
							let audio = cx.audio();
							let items = source_items_inner.clone();
							cx.open_popup(move |_| device_popup("Route input to", &items, Color::hex("#60A5FA"), move |n| {
								audio.set_default_source(&n);
							}).on_close(move || open.set(false)));
						},
						source_open,
					);

					Column::new()
						.style(
							Style::new()
								.grow(1.0)
								.background(CARD_LIFT)
								.border(1.0, CARD_BORDER)
								.radius(RADIUS_MD),
						)
						.padding(0, CARD_PADDING_COMPACT as u32)
						.gap(8)
						.child(
							Row::new()
								.gap(8)
								.align(Align::Center)
								.style(Style::new().height(LIST_ROW_H))
								.child(
									Column::new()
										.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(Color::hex("#24242C")))
										.child(Text::glyph("\u{f001}").style(Style::new().font(icon(13.0)).color(ACCENT))),
								)
								.child(
									Column::new()
										.align(Align::Start)
										.gap(1)
										.style(Style::new().grow(1.0))
										.child(
											Text::new(name.clone()).elide(Elide::End).style(
												Style::new().color(TEXT).font(type_label_small()),
											),
										)
										.child(
											Text::new(title).elide(Elide::End).style(
												Style::new().color(TEXT_MUTED).font(type_label_small()),
											),
										),
								)
								.child(
									Row::new()
										.gap(8)
										.align(Align::Center)
										.style(Style::new().height(20.0))
										.child(mute_btn(
											move || stream_muted.get() > 0.5,
											move |m| {
												stream_muted.set(if m { 1.0 } else { 0.0 });
											},
											ICON_SPEAKER,
											ICON_SPEAKER_MUTED,
											ACCENT,
											Color::hex("#4A4A55"),
										))
										.child(slider_w(stream_vol, ACCENT, 140.0))
										.child(Text::new(move || format!("{}%", stream_vol.get().round() as u32)).style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(28.0))),
								)
								.child(stream_sink_btn)
								.child(
									Row::new()
										.gap(8)
										.align(Align::Center)
										.style(Style::new().height(20.0))
										.child(mute_btn(
											move || stream_in_muted.get(),
											move |m| {
												stream_in_muted.set(m);
											},
											ICON_MICROPHONE,
											ICON_MICROPHONE_MUTED,
											Color::hex("#60A5FA"),
											Color::hex("#4A4A55"),
										))
										.child(slider_w(stream_vol_in, Color::hex("#60A5FA"), 140.0))
										.child(Text::new(move || format!("{}%", stream_vol_in.get().round() as u32)).style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(28.0))),
								)
								.child(stream_source_btn)
						)
				} else {
					let group_out_muted = row_cx.signal(false);
					let audio_go = audio_group.clone();
					let streams_go = streams_group.clone();
					row_cx.effect(move || {
						let muted = group_out_muted.get();
						for stream in &streams_go {
							audio_go.set_stream_mute(stream.index, muted);
						}
					});

					let group_in_muted = row_cx.signal(false);
					let audio_gi = audio_group.clone();
					let in_name_gi = audio_group.default_source();
					row_cx.effect(move || {
						let muted = group_in_muted.get();
						if let Some(source) = in_name_gi.with(|s| s.clone()) {
							audio_gi.set_source_mute(&source.name, muted);
						}
					});

					// Multi-instance app: group header + expandable per-stream rows.
					let sink_open = row_cx.signal(false);
					let source_open = row_cx.signal(false);
					Column::new()
						.style(
							Style::new()
								.grow(1.0)
								.background(CARD_LIFT)
								.border(1.0, CARD_BORDER)
								.radius(RADIUS_MD),
						)
						.padding(0, CARD_PADDING_COMPACT as u32)
						.gap(8)
						.child(
							Row::new()
								.gap(8)
								.align(Align::Center)
								.style(Style::new().height(LIST_ROW_H))
								.child(
									Column::new()
										.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(Color::hex("#24242C")))
										.child(Text::glyph("\u{f001}").style(Style::new().font(icon(13.0)).color(ACCENT))),
								)
								.child(
									Column::new()
										.style(Style::new().width(22.0).height(22.0).radius(RADIUS_MD).background(CHIP_ACTIVE_BG))
										.child(
											Text::new(move || count.to_string())
												.style(Style::new().color(Color::hex("#050505")).font(text_bold(10.0)))
												.style(Style::new().text_align(TextAlign::Center)),
										),
								)
								.child(
									Column::new()
										.align(Align::Start)
										.gap(1)
										.style(Style::new().grow(1.0))
										.child(
											Text::new(name.clone()).elide(Elide::End).style(
												Style::new().color(TEXT).font(type_label_small()),
											),
										)
										.child(
											Text::new(move || format!("{} stream{}", count, if count == 1 { "" } else { "s" }))
												.style(Style::new().color(TEXT_DIM).font(type_label_small())),
										),
								)
								.child(
									Row::new()
										.gap(8)
										.align(Align::Center)
										.style(Style::new().height(20.0))
										.child(mute_btn(
											move || group_out_muted.get(),
											move |m| {
												group_out_muted.set(m);
											},
											ICON_SPEAKER,
											ICON_SPEAKER_MUTED,
											ACCENT,
											Color::hex("#4A4A55"),
										))
										.child(slider_w(out_vol, ACCENT, 95.0))
										.child(Text::new(move || format!("{}%", out_vol.get().round() as u32)).style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(26.0))),
								)
										.child(device_button(
									None,
									TEXT_MUTED,
									move || sinks.with(|list| list.iter().find(|s| s.name == sink).map(|s| s.description.clone())).unwrap_or_else(|| sink.clone()),
									100.0,
									move |cx, open| {
										let audio = cx.audio();
										let items = _sink_items.clone();
										let streams_inner = streams_vol_button.clone();
										cx.open_popup(move |_| device_popup("Route output to", &items, ACCENT, move |n| {
											for stream in &streams_inner {
												audio.move_stream(stream.index, &n);
											}
										}).on_close(move || open.set(false)));
									},
									sink_open,
								))
								.child(
									Row::new()
										.gap(8)
										.align(Align::Center)
										.style(Style::new().height(20.0))
										.child(mute_btn(
											move || group_in_muted.get(),
											move |m| {
												group_in_muted.set(m);
											},
											ICON_MICROPHONE,
											ICON_MICROPHONE_MUTED,
											Color::hex("#60A5FA"),
											Color::hex("#4A4A55"),
										))
										.child(slider_w(group_in_vol, Color::hex("#60A5FA"), 95.0))
										.child(Text::new(move || format!("{}%", group_in_vol.get().round() as u32)).style(Style::new().color(TEXT_MUTED).font(type_label_small()).width(26.0))),
								)
										.child(device_button(
									None,
									Color::hex("#60A5FA"),
									move || default_source.with(|d| d.as_ref().map_or_else(|| "Default Input".to_string(), |d| d.description.clone())),
									100.0,
									move |cx, open| {
										let audio = cx.audio();
										let items = source_items_vec.clone();
										cx.open_popup(move |_| device_popup("Route input to", &items, Color::hex("#60A5FA"), move |n| {
											audio.set_default_source(&n);
										}).on_close(move || open.set(false)));
									},
									source_open,
								))
								.child(toggle_btn)
						)
						.child(stream_list)
				}
			},
		);

	let show_empty = groups.with(|g| g.is_empty());

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W))
		.child(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Center)
				.style(Style::new().height(LIST_ROW_H))
				.child(sink_pill)
				.child(source_pill)
				.child(
					Column::new()
						.gap(8)
						.style(Style::new().width(260.0))
						.child(master_out)
						.child(master_in),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					Button::new(Text::new("\u{f021}").style(Style::new().font(icon(13.0)).color(TEXT_MUTED)))
						.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
						.cursor(CursorShape::Pointer),
				)
				.child(
					Button::new(Text::new("\u{f013}").style(Style::new().font(icon(13.0)).color(TEXT_MUTED)))
						.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| {
							let _ = std::process::Command::new("pavucontrol").spawn();
						}),
				),
		)
		.child(if show_empty { empty_col } else { list_col })
}
