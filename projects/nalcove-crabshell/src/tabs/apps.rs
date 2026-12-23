//! Tab 8 — Apps. Launcher ported from `AppsTab.qml`: Recent/All/Categories
//! filters, live search, a grid of desktop entries and launch through the
//! desktop-entry service.

use crabshell::prelude::*;
use crate::theme::*;

pub fn apps_tab(cx: &Cx) -> Column {
	let entries = cx.desktop_entries();
	let apps = entries.applications();
	let query = cx.signal(String::new());
	let mode = cx.signal("All".to_string());
	let category = cx.signal("All".to_string());
	let recent = cx.signal(Vec::<String>::new());

	let filtered = cx.memo(move || {
		let all = apps.get();
		let q = query.get().trim().to_lowercase();
		let mode = mode.get();
		let cat = category.get();
		let recent = recent.get();
		let mut source: Vec<DesktopEntry> = Vec::new();
		if q.is_empty() && mode == "Recent" {
			for name in &recent {
				if let Some(app) = all.iter().find(|a| a.id == *name || a.name == *name) {
					source.push(app.clone());
				}
			}
		} else {
			source = all;
		}
		let mut out: Vec<DesktopEntry> = Vec::new();
		for app in source {
			if q.is_empty() && mode == "Categories" && cat != "All" {
				let wanted = cat.to_lowercase();
				if !app.categories.iter().any(|c| c.to_lowercase().contains(&wanted)) {
					continue;
				}
			}
			let matches = q.is_empty()
				|| app.name.to_lowercase().contains(&q)
				|| app.comment.to_lowercase().contains(&q)
				|| app.exec.to_lowercase().contains(&q)
				|| app.keywords.iter().any(|k| k.to_lowercase().contains(&q));
			if matches {
				out.push(app);
				if out.len() >= 60 {
					break;
				}
			}
		}
		out
	});

	let launch = {
		let entries = entries.clone();
		let recent = recent;
		move |app: DesktopEntry| {
			entries.launch(&app.id);
			recent.update(|list| {
				list.retain(|n| n != &app.id);
				list.insert(0, app.id.clone());
				list.truncate(20);
			});
		}
	};

	let mut mode_row = Row::new().gap(4).align(Align::Center);
	for (label, glyph) in [("Recent", "\u{f017}"), ("All", "\u{f00a}"), ("Categories", "\u{f02c}")] {
		let active = mode.get() == label;
		let label = label.to_string();
		mode_row = mode_row.child(
			Button::new(
				Row::new()
					.gap(6)
					.align(Align::Center)
					.child(Text::new(glyph).style(Style::new().font(icon(10.0)).color(if active { Color::hex("#111114") } else { TEXT_MUTED })))
					.child(Text::new(label.clone()).style(Style::new().color(if active { Color::hex("#111114") } else { TEXT_MUTED }).font(text_bold(11.0)))),
			)
			.style(Style::new().height(28.0).padding(0, 10).radius(9.0).background(if active { Color::hex("#E7E7EC") } else { Color::rgba(0, 0, 0, 0) }).border(1.0, if active { Color::hex("#F2F2F5") } else { Color::rgba(0, 0, 0, 0) }))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| mode.set(label.clone())),
		);
	}

	let mut category_row = Row::new().gap(4).align(Align::Center);
	for cat in ["All", "Network", "AudioVideo", "Development", "System", "Utility"] {
		let active = category.get() == cat;
		let cat = cat.to_string();
		category_row = category_row.child(
			Button::new(Text::new(cat.clone()).style(Style::new().color(if active { TEXT } else { TEXT_MUTED }).font(text_bold(10.0))))
				.style(Style::new().height(22.0).padding(0, 8).radius(7.0).background(if active { Color::hex("#131317") } else { Color::hex("#18181E") }).border(1.0, if active { Color::hex("#2C2C33") } else { Color::rgba(0, 0, 0, 0) }))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| category.set(cat.clone())),
		);
	}

	let selected = cx.signal(String::new());
	let view = cx.signal("list".to_string());

	let row_for = {
		let launch = launch.clone();
		let selected = selected.clone();
		move |_cx: &Cx, app: Memo<DesktopEntry>| {
			let app = app.get();
			let id = app.id.clone();
			let name = app.name.clone();
			let desc = if app.comment.is_empty() { app.exec.clone() } else { app.comment.clone() };
			let selected_here = selected.get() == id;
			let launch_click = launch.clone();
			let app_inner = app.clone();
			let launch_inner = launch.clone();
			Button::new(
				Row::new()
					.gap(10)
					.align(Align::Center)
					.style(Style::new().height(52.0).padding(0, 12).background(if selected_here { Color::hex("#1E1B2C") } else { CARD_LIFT }).border(1.0, if selected_here { ACCENT } else { CARD_BORDER }).radius(10.0))
					.child(
						Column::new()
							.align(Align::Center)
							.justify(Justify::Center)
							.style(Style::new().width(32.0).height(32.0).radius(8.0).background(Color::hex("#24242C")))
							.child(
								_cx.app_icon(&app.icon, 32)
									.map(|icon| Icon::new(icon).size(32))
									.unwrap_or_else(|| Icon::new(IconSource::Name("application-x-executable".to_string())).size(20)),
							),
					)
					.child(
						Column::new()
							.align(Align::Start)
							.gap(1)
							.style(Style::new().grow(1.0))
							.child(Text::new(name.clone()).style(Style::new().color(TEXT).font(text_bold(12.0))))
							.child(Text::new(desc).elide(Elide::End).style(Style::new().color(TEXT_MUTED).font(text(10.0)))),
					)
					.child(
						Button::new(Text::glyph("\u{f04b}").style(Style::new().font(icon(11.0)).color(TEXT_MUTED)))
							.style(Style::new().width(24.0).height(24.0).radius(12.0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
							.cursor(CursorShape::Pointer)
							.on_click(move |_| {
								let a = app_inner.clone();
								let l = launch_inner.clone();
								l(a)
							}),
					),
			)
			.style(Style::new().padding(0, 0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| {
				selected.set(id.clone());
				launch_click(app.clone());
			})
		}
	};

	let list_view = Column::new()
		.gap(6)
		.style(Style::new().grow(1.0))
		.children_keyed(
			move || filtered.get(),
			|app| app.id.clone(),
			move |cx, app| row_for(cx, app),
		);

	let grid_view = Column::new()
		.gap(8)
		.style(Style::new().grow(1.0))
		.children_keyed(
			move || filtered.get(),
			|app| app.id.clone(),
			move |_cx, app| {
				let app = app.get();
				Column::new()
					.align(Align::Center)
					.gap(4)
					.style(Style::new().width(96.0))
					.child(
						_cx.app_icon(&app.icon, 32)
							.map(|icon| Icon::new(icon).size(32))
							.unwrap_or_else(|| Icon::new(IconSource::Name("application-x-executable".to_string())).size(20)),
					)
					.child(Text::new(app.name.clone()).elide(Elide::End).style(Style::new().color(TEXT).font(text(10.0))))
			},
		);
	let _ = grid_view;

	let empty = Column::new()
		.align(Align::Center)
		.justify(Justify::Center)
		.gap(6)
		.style(Style::new().grow(1.0).background(CARD_BG).border(1.0, CARD_BORDER).radius(16.0))
		.child(Text::new("\u{f00a}").style(Style::new().font(icon(24.0)).color(ACCENT)))
		.child(Text::new("No applications match this filter").style(Style::new().color(TEXT_MUTED).font(text(12.0))));

	let view_btn = Button::new(
		Row::new()
			.gap(4)
			.align(Align::Center)
			.child(Text::new(if view.get() == "list" { "\u{f03a}" } else { "\u{f072}" }).style(Style::new().font(icon(11.0)).color(TEXT_MUTED)))
			.child(Text::new(if view.get() == "list" { "List" } else { "Grid" }).style(Style::new().color(TEXT_MUTED).font(text_bold(10.0)))),
	)
	.style(Style::new().height(30.0).padding(0, 10).radius(9.0).background(Color::hex("#18181D")).border(1.0, Color::hex("#2C2C33")))
	.cursor(CursorShape::Pointer)
	.on_click(move |_| view.update(|v| *v = if *v == "list" { "grid".to_string() } else { "list".to_string() }));

	let content = Column::new()
		.gap(10)
		.style(Style::new().grow(1.0))
		.child(if view.get() == "list" { list_view } else { grid_view });

	Column::new()
		.padding(16, 20)
		.gap(10)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Row::new()
				.gap(6)
				.align(Align::Center)
				.style(Style::new().height(38.0).padding(0, 12).background(Color::hex("#151519")).border(1.0, Color::hex("#26262C")).radius(10.0))
				.child(Text::glyph("\u{f002}").style(Style::new().font(icon(12.0)).color(TEXT_MUTED)))
				.child(
					TextInput::new(query.clone())
						.placeholder("Search applications...")
						.style(
							Style::new()
								.grow(1.0)
								.color(TEXT)
								.font(text(11.0))
								.background(Color::hex("#00000000"))
								.border(1.0, Color::hex("#00000000")),
						),
				),
		)
		.child(
			Row::new()
				.gap(6)
				.align(Align::Center)
				.style(Style::new().height(38.0))
				.child(mode_row)
				.child(if mode.get() == "Categories" { Column::new().child(category_row) } else { Column::new() })
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(view_btn),
		)
		.child(ScrollView::new(if filtered.with(|f| f.is_empty()) { empty } else { content }).style(Style::new().grow(1.0)))
}
