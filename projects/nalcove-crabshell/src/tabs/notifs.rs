//! Tab 16 — Notifications. Grouped by app, with urgency color, time ago,
//! dismiss-all, dismiss-app, and Do Not Disturb toggle. Uses
//! `cx.notifications()` (D-Bus notification server via crabshell-services).
//! No session-lock or screen-lock APIs.

use crabshell::prelude::*;
use crate::theme::*;

#[derive(Clone, PartialEq)]
struct NotifGroup {
	app_name: String,
	items: Vec<NotifItem>,
	latest_time: u64,
	expanded: bool,
}

#[derive(Clone, PartialEq)]
struct NotifItem {
	id: u32,
	summary: String,
	body: String,
	urgency: u8,
	timestamp: u64,
}

fn urgency_color(urgency: u8) -> Color {
	match urgency {
		2 => Color::hex("#FF6B6B"),
		0 => Color::hex("#8E8E93"),
		_ => ACCENT,
	}
}

fn time_ago(ts: u64) -> String {
	let now = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap_or_default()
		.as_secs();
	let diff = now.saturating_sub(ts);
	if diff < 60 {
		"Just now".to_string()
	} else if diff < 3600 {
		format!("{}m ago", diff / 60)
	} else if diff < 86400 {
		format!("{}h ago", diff / 3600)
	} else {
		format!("{}d ago", diff / 86400)
	}
}

pub fn notifs_tab(cx: &Cx) -> Column {
	let notifications = cx.notifications();
	let list = notifications.list();
	let dnd = cx.signal(false);
	let time_filter = cx.signal("All".to_string());
	let expanded_groups = cx.signal(std::collections::HashMap::<String, bool>::new());

	let now_ms = cx.memo(move || {
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs() * 1000
	});

	let grouped = cx.memo(move || {
		let items = list.get();
		let now = now_ms.get();
		let day_ms = 86400000u64;
		let filter = time_filter.get();

		let mut groups: std::collections::HashMap<String, NotifGroup> = std::collections::HashMap::new();
		let mut order: Vec<String> = Vec::new();

		for n in items.iter() {
			let ts = n.received.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
			let age = now.saturating_sub(ts);
			match filter.as_str() {
				"Today" if age > day_ms => continue,
				"Yesterday" if !(age > day_ms && age <= day_ms * 2) => continue,
				"Older" if age <= day_ms * 2 => continue,
				_ => {}
			}
			let app = if n.app_name.is_empty() { "System".to_string() } else { n.app_name.clone() };
			if !groups.contains_key(&app) {
				groups.insert(app.clone(), NotifGroup {
					app_name: app.clone(),
					items: Vec::new(),
					latest_time: ts,
					expanded: false,
				});
				order.push(app.clone());
			}
			if let Some(g) = groups.get_mut(&app) {
				g.items.push(NotifItem {
					id: n.id,
					summary: n.summary.clone(),
					body: n.body.clone(),
					urgency: match n.urgency {
						Urgency::Critical => 2,
						Urgency::Low => 0,
						_ => 1,
					},
					timestamp: ts,
				});
				if ts > g.latest_time {
					g.latest_time = ts;
				}
			}
		}

		let mut result: Vec<NotifGroup> = order.into_iter().map(|app| groups.remove(&app).unwrap()).collect();
		result.sort_by(|a, b| b.latest_time.cmp(&a.latest_time));

		let exp = expanded_groups.get();
		for g in result.iter_mut() {
			g.expanded = exp.get(&g.app_name).copied().unwrap_or(false);
		}
		result
	});

	let dnd_toggle = {
		let dnd = dnd.clone();
		move || {
			dnd.update(|v| *v = !*v);
		}
	};

	let clear_all = {
		let notifications = notifications.clone();
		move || {
			notifications.clear();
		}
	};

	let dismiss_app = {
		let notifications = notifications.clone();
		let expanded_groups = expanded_groups.clone();
		move |app_name: String| {
			let to_dismiss: Vec<u32> = list.get().iter()
				.filter(|n| n.app_name == app_name)
				.map(|n| n.id)
				.collect();
			for id in to_dismiss {
				notifications.dismiss(id);
			}
			expanded_groups.update(|m| { m.remove(&app_name); });
		}
	};

	let toggle_group = {
		let expanded_groups = expanded_groups.clone();
		move |app_name: String| {
			expanded_groups.update(|m| {
				if m.contains_key(&app_name) {
					m.remove(&app_name);
				} else {
					m.insert(app_name.clone(), true);
				}
			});
		}
	};

	let header = Row::new()
		.gap(PANE_GAP as u32)
		.align(Align::Center)
		.style(Style::new().height(32.0))
		.child(
			Text::new("Notifications").style(Style::new().color(TEXT).font(type_headline_small())),
		)
		.child(
			Column::new()
				.align(Align::Center)
				.justify(Justify::Center)
				.style(Style::new().height(20.0).radius(RADIUS_SM).background(Color::hex("#2A2633")).border(1.0, Color::hex("#4A3F63")))
				.child(Text::new(move || list.get().len().to_string()).style(Style::new().color(Color::hex("#D8CCFF")).font(type_label_small())))
				.visible(move || !list.get().is_empty()),
		)
		.child(Spacer::new().style(Style::new().grow(1.0)))
		.child(
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(Style::new().height(28.0).radius(RADIUS_LG).background(if dnd.get() { Color::hex("#A78BFA2D") } else { Color::hex("#1A1A1F") }).border(1.0, if dnd.get() { Color::hex("#A78BFA73") } else { Color::hex("#2E2E35") }))
					.child(
						Text::new(if dnd.get() { "\u{f1f6}" } else { "\u{f0f3}" }).style(Style::new().font(icon(10.0)).color(if dnd.get() { ACCENT } else { TEXT_MUTED })),
					)
					.child(
						Text::new(if dnd.get() { "Focus" } else { "Alerts" }).style(Style::new().color(if dnd.get() { ACCENT } else { TEXT_MUTED }).font(type_label_small())),
					),
			)
			.style(Style::new().height(28.0).radius(RADIUS_LG).background(Color::hex("#00000000")))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| dnd_toggle()),
		)
		.child(
			Button::new(Text::glyph("\u{f2ed}").style(Style::new().font(icon(11.0)).color(TEXT_MUTED)))
				.style(Style::new().width(28.0).height(26.0).radius(RADIUS_LG).background(Color::hex("#1A1A1F")).border(1.0, Color::hex("#2A2A30")))
				.hover_style(Style::new().background(Color::hex("#3A1F24")).border(1.0, Color::hex("#7F3A44")).color(Color::hex("#FCA5A5")))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| clear_all()),
		);

	let filter_row = Row::new()
		.gap(4)
		.align(Align::Center)
		.style(Style::new().height(34.0).radius(RADIUS_MD).background(Color::hex("#151519")).border(1.0, Color::hex("#2C2C33")))
		.children_keyed(
			move || vec!["All", "Today", "Yesterday", "Older"],
			|s| s.to_string(),
			move |_cx, filter| {
				let f = filter.get();
				let active = time_filter.get() == f;
				Button::new(Text::new(f).style(Style::new().color(if active { Color::hex("#111114") } else { TEXT_MUTED }).font(Font::new(UI_FONT, 11.0).weight(if active { 700 } else { 400 }))))
					.style(move || {
						Style::new()
							.height(28.0)
							.radius(RADIUS_SM)
							.background(if active { Color::hex("#E7E7EC") } else { Color::hex("#00000000") })
							.border(1.0, if active { Color::hex("#F2F2F5") } else { Color::hex("#00000000") })
					})
					.cursor(CursorShape::Pointer)
					.on_click(move |_| time_filter.set(f.to_string()))
			},
		);

	let empty_state = Column::new()
		.align(Align::Center)
		.gap(PANE_GAP as u32)
		.child(
			Column::new()
				.align(Align::Center)
				.justify(Justify::Center)
				.style(Style::new().width(54.0).height(54.0).radius(RADIUS_PILL).background(Color::hex("#18181D")).border(1.0, Color::hex("#2A2A31")))
				.child(Text::new(if dnd.get() { "\u{f1f6}" } else { "\u{f0a2}" }).style(Style::new().font(icon(20.0)).color(if dnd.get() { ACCENT } else { Color::hex("#7F7F87") }))),
		)
		.child(
			Text::new(if dnd.get() { "Focus is on" } else { "No New Notifications" }).style(Style::new().color(TEXT).font(type_title_medium())),
		)
		.child(
			Text::new(if dnd.get() { "Alerts are muted while Do Not Disturb is enabled." } else { "You're all caught up." }).style(Style::new().color(TEXT_MUTED).font(type_body_small())).style(Style::new().width(320.0)),
		)
		.visible(move || grouped.get().is_empty());

	let list_view = Column::new()
		.gap(8)
		.style(Style::new().grow(1.0))
		.children_keyed(
			move || grouped.get(),
			|g| g.app_name.clone(),
			move |_cx, group| {
				let g = group.get();
				let app_name = g.app_name.clone();
				let app_name_toggle = app_name.clone();
				let app_name_dismiss = app_name.clone();
				let items = g.items.clone();
				let items_len = items.clone();
				let items_extra = items.clone();
				let items_extra_leaked: &'static [NotifItem] = Box::leak(items_extra.clone().into_boxed_slice());
				let head = items.first().cloned();
				let has_more = items.len() > 1;
				let head_cond = head.clone();
				let head_body = head.clone();
				let is_exp = g.expanded;
				let urgency = head.as_ref().map_or(1, |h| h.urgency);
				let dismiss_app = dismiss_app.clone();
				let toggle_group = toggle_group.clone();
				let dismiss_app_btn = {
					let app_name = app_name_dismiss.clone();
					let dismiss_app = dismiss_app.clone();
					move || {
						dismiss_app(app_name.clone());
					}
				};

				Column::new()
					.style(
						Style::new()
							.grow(1.0)
							.background(Color::hex("#17171B"))
							.border(1.0, Color::hex("#2A2A31"))
							.radius(RADIUS_LG),
					)
					.padding(SPACE_SM as u32, SPACE_SM as u32)
					.gap(8)
					.child(
						Row::new()
							.gap(PANE_GAP as u32)
							.align(Align::Start)
							.style(Style::new().height(34.0))
							.child(
								Column::new()
									.align(Align::Center)
									.justify(Justify::Center)
									.style(Style::new().width(34.0).height(34.0).radius(RADIUS_SM).background(Color::hex("#24242A")).border(1.0, Color::hex("#3A3A42")))
									.child(Text::glyph("\u{f0f3}").style(Style::new().font(icon(13.0)).color(urgency_color(urgency)))),
							)
							.child(
								Column::new()
									.align(Align::Start)
									.gap(2)
									.style(Style::new().grow(1.0))
									.child(
										Row::new()
											.gap(8)
											.align(Align::Center)
											.style(Style::new().height(16.0))
											.child(Text::new(app_name.clone()).elide(Elide::End).style(Style::new().color(TEXT).font(type_title_small()).grow(1.0)))
											.child(Text::new(head.as_ref().map_or_else(|| "".to_string(), |h| time_ago(h.timestamp))).style(Style::new().color(TEXT_DIM).font(type_label_small()))),
									)
									.child(
										Text::new(head.as_ref().map_or_else(|| "Notification".to_string(), |h| h.summary.clone())).elide(Elide::End).style(Style::new().color(Color::hex("#E2E2E7")).font(type_title_small())).style(Style::new().width(1000.0)),
									)
									.child_when(
										move || head_cond.as_ref().map_or(true, |h| !h.body.is_empty()),
										move |_cx| {
											Text::new(head_body.as_ref().map_or_else(|| "".to_string(), |h| h.body.clone())).style(Style::new().color(TEXT_MUTED).font(type_label_small())).visible(is_exp).max_lines(if is_exp { 8 } else { 2 }).elide(Elide::End)
										},
									),
							),
					)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Start)
							.style(Style::new().height(20.0))
							.child_when(
								move || has_more,
								move |_cx| {
									let label = if is_exp { "Show less".to_string() } else { format!("{} more", items_len.len() - 1) };
									let toggle_group_btn = {
										let app_name = app_name_toggle.clone();
										let toggle_group = toggle_group.clone();
										move || {
											toggle_group(app_name.clone());
										}
									};
									Button::new(
										Row::new()
											.gap(5)
											.align(Align::Center)
											.style(Style::new().height(20.0).radius(RADIUS_SM).background(Color::hex("#1E1E23")).border(1.0, Color::hex("#33333B")))
										.child(Text::new(label).style(Style::new().color(TEXT_MUTED).font(type_label_small())))
										.child(Text::new(if is_exp { "\u{f077}" } else { "\u{f078}" }).style(Style::new().font(icon(8.0)).color(TEXT_MUTED))),
									)
										.style(Style::new().height(20.0).radius(RADIUS_SM).background(Color::hex("#1E1E23")).border(1.0, Color::hex("#33333B")))
										.cursor(CursorShape::Pointer)
										.on_click(move |_| toggle_group_btn())})
									.child(Spacer::new().style(Style::new().grow(1.0)))
								.child(
									Text::new("Clear").style(Style::new().color(Color::hex("#8A8A93")).font(type_label_small())),
								)
								.child(
									Button::new(Text::glyph("\u{f00d}").style(Style::new().font(icon(10.0)).color(Color::hex("#8A8A93"))))
										.style(Style::new().width(22.0).height(20.0).radius(RADIUS_SM).background(Color::hex("#00000000")))
										.hover_style(Style::new().background(Color::hex("#3A1F24")).border(1.0, Color::hex("#6B343C")).color(Color::hex("#F87171")))
										.cursor(CursorShape::Pointer)
										.on_click(move |_| dismiss_app_btn()),
								),
					)
					.child_when(
						move || is_exp && has_more,
						move |_cx| {
							Column::new()
								.gap(4)
								.child(
									Row::new()
										.style(Style::new().height(1.0).background(Color::hex("#2A2A31")))
								)
								.children_keyed(
									move || items_extra_leaked[1..].to_vec(),
									|i| i.id.to_string(),
									move |_cx, extra| {
										let e = extra.get();
										Column::new()
											.gap(0)
											.child(
												Row::new()
													.gap(8)
													.align(Align::Start)
													.style(Style::new().height(16.0))
													.child(Text::new(e.summary.clone()).elide(Elide::End).style(Style::new().color(Color::hex("#E2E2E7")).font(type_label_small()))).style(Style::new().grow(1.0))
													.child(Text::new(time_ago(e.timestamp)).style(Style::new().color(TEXT_DIM).font(type_label_small())))
											)
											.child(
												Text::new(e.body.clone()).style(Style::new().color(TEXT_MUTED).font(type_label_small())).visible(!e.body.is_empty()).max_lines(4).elide(Elide::End)
											)
									},
								)
							},
						)
			},
		)
		.visible(move || !grouped.get().is_empty());

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(header)
		.child(filter_row)
		.child(
			Column::new()
				.style(Style::new().grow(1.0))
				.child(empty_state)
				.child(list_view),
		)
}
