//! Tab 8 — Apps. Launcher ported from `AppsTab.qml`: Recent/All/Categories
//! filters, live search, a grid of desktop entries and launch through the
//! desktop-entry service.

use crabshell::prelude::*;
use crate::theme::*;
use std::path::{Path, PathBuf};

const FALLBACK_GLYPH: &str = "\u{f013}";

fn icon_dirs() -> Vec<PathBuf> {
	let mut dirs: Vec<PathBuf> = vec![
		"/usr/share/icons/hicolor/256x256/apps".into(),
		"/usr/share/icons/hicolor/128x128/apps".into(),
		"/usr/share/icons/hicolor/64x64/apps".into(),
		"/usr/share/icons/hicolor/48x48/apps".into(),
		"/usr/share/icons/hicolor/scalable/apps".into(),
		"/usr/share/icons/Adwaita/256x256/apps".into(),
		"/usr/share/icons/Adwaita/128x128/apps".into(),
		"/usr/share/icons/Adwaita/64x64/apps".into(),
		"/usr/share/icons/Adwaita/48x48/apps".into(),
		"/usr/share/icons/Adwaita/scalable/apps".into(),
		"/usr/share/icons/Papirus/256x256/apps".into(),
		"/usr/share/icons/Papirus/128x128/apps".into(),
		"/usr/share/icons/Papirus/64x64/apps".into(),
		"/usr/share/icons/Papirus/48x48/apps".into(),
		"/usr/share/icons/Papirus/scalable/apps".into(),
		"/usr/share/pixmaps".into(),
	];
	if let Ok(home) = std::env::var("HOME") {
		let home = PathBuf::from(home);
		dirs.extend([
			home.join(".local/share/icons/hicolor/256x256/apps"),
			home.join(".local/share/icons/hicolor/128x128/apps"),
			home.join(".local/share/icons/hicolor/64x64/apps"),
			home.join(".local/share/icons/hicolor/48x48/apps"),
			home.join(".local/share/icons/hicolor/scalable/apps"),
			home.join(".local/share/icons"),
			home.join(".icons"),
		]);
	}
	dirs
}

/// Resolve a desktop entry's `Icon=` value to a real file on disk: theme /
/// desktop-entry lookup first, then a raw path or `file://` URI, then a
/// bounded search across common icon theme directories for `<name>.png` /
/// `<name>.svg`.
fn resolve_app_icon(cx: &Cx, icon: &str) -> Option<IconSource> {
	let trimmed = icon.trim();
	if let Some(IconSource::File(path)) = IconSource::parse(trimmed) {
		if path.is_file() {
			return Some(IconSource::File(path));
		}
	}
	if let Some(src) = cx.app_icon(trimmed, 48) {
		match src {
			IconSource::File(path) if path.is_file() => return Some(IconSource::File(path)),
			IconSource::Name(name) => {
				if let Some(path) = cx.icon_path(&name, 48) {
					if path.is_file() {
						return Some(IconSource::File(path));
					}
				}
			}
			_ => {}
		}
	}
	for base in icon_dirs() {
		if !base.is_dir() {
			continue;
		}
		for ext in ["png", "svg"] {
			let direct = base.join(format!("{trimmed}.{ext}"));
			if direct.is_file() {
				return Some(IconSource::File(direct));
			}
		}
		let home = std::env::var("HOME").ok().map(PathBuf::from).unwrap_or_default();
		let recursive = !home.as_os_str().is_empty() && base.starts_with(&home)
			|| base == Path::new("/usr/share/pixmaps");
		if recursive {
			if let Some(found) = scan_icon(&base, trimmed) {
				return Some(IconSource::File(found));
			}
		}
	}
	None
}

/// Bounded recursive scan of `dir` for `<icon>.png` or `<icon>.svg`.
fn scan_icon(dir: &Path, icon: &str) -> Option<PathBuf> {
	fn inner(dir: &Path, icon: &str, depth: usize) -> Option<PathBuf> {
		if depth > 4 {
			return None;
		}
		for entry in std::fs::read_dir(dir).ok()?.flatten() {
			let path = entry.path();
			if path.is_dir() {
				if let Some(found) = inner(&path, icon, depth + 1) {
					return Some(found);
				}
			} else if let (Some(stem), Some(ext)) = (
				path.file_stem().and_then(|s| s.to_str()),
				path.extension().and_then(|e| e.to_str()),
			) {
				if stem == icon && (ext == "png" || ext == "svg") {
					return Some(path);
				}
			}
		}
		None
	}
	inner(dir, icon, 0)
}

fn app_icon_widget(cx: &Cx, name: &str, size: u32) -> Box<dyn Widget> {
	match resolve_app_icon(cx, name) {
		Some(src) => Box::new(Icon::new(src).size(size)),
		None => Box::new(
			Text::glyph(FALLBACK_GLYPH)
				.style(Style::new().font(icon(size as f32)).color(ACCENT)),
		),
	}
}

pub fn apps_tab(cx: &Cx) -> Stack {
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

	let mut mode_row = Row::new().gap(SPACE_XS as u32).align(Align::Center);
	for (label, glyph) in [("Recent", "\u{f017}"), ("All", "\u{f00a}"), ("Categories", "\u{f02c}")] {
		let active = mode.get() == label;
		let label = label.to_string();
		mode_row = mode_row.child(
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.child(Text::new(glyph).style(Style::new().font(icon(10.0)).color(if active { Color::hex("#111114") } else { TEXT_MUTED })))
					.child(Text::new(label.clone()).style(Style::new().color(if active { Color::hex("#111114") } else { TEXT_MUTED }).font(type_label_small()))),
			)
			.style(Style::new().height(PILL_BTN_H).padding(0, 10).radius(RADIUS_SM).background(if active { Color::hex("#E7E7EC") } else { Color::rgba(0, 0, 0, 0) }).border(1.0, if active { Color::hex("#F2F2F5") } else { Color::rgba(0, 0, 0, 0) }))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| mode.set(label.clone())),
		);
	}

	let mut category_row = Row::new().gap(SPACE_XS as u32).align(Align::Center);
	for cat in ["All", "Network", "AudioVideo", "Development", "System", "Utility"] {
		let active = category.get() == cat;
		let cat = cat.to_string();
		category_row = category_row.child(
			Button::new(Text::new(cat.clone()).style(Style::new().color(if active { TEXT } else { TEXT_MUTED }).font(type_label_small())))
				.style(Style::new().height(PILL_BTN_H).padding(0, 8).radius(RADIUS_SM).background(if active { Color::hex("#131317") } else { Color::hex("#18181E") }).border(1.0, if active { Color::hex("#2C2C33") } else { Color::rgba(0, 0, 0, 0) }))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| category.set(cat.clone())),
		);
	}

	let selected = cx.signal(String::new());
	let view = cx.signal("list".to_string());

	let list_w = TAB_CONTENT_W;

	let row_for = {
		let launch = launch.clone();
		let selected = selected.clone();
		move |cx: &Cx, app: Memo<DesktopEntry>| {
			let app = app.get();
			let id = app.id.clone();
			let name = app.name.clone();
			let desc = if app.comment.is_empty() { app.exec.clone() } else { app.comment.clone() };
			let selected_here = selected.get() == id;
			let launch_click = launch.clone();
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(Style::new()
						.height(LIST_ROW_H)
						.padding(0, CARD_PADDING_COMPACT as u32)
						.radius(RADIUS_MD)
						.background(if selected_here { SURFACE_LITE } else { Color::rgba(0, 0, 0, 0) })
						.border(1.0, if selected_here { ACCENT } else { Color::rgba(0, 0, 0, 0) }))
					.child(
						Column::new()
							.align(Align::Center)
							.justify(Justify::Center)
							.style(Style::new()
								.width(28.0)
								.height(PILL_BTN_H)
								.radius(RADIUS_SM)
								.background(Color::hex("#16161C"))
								.border(1.0, Color::hex("#262630")))
							.child(app_icon_widget(cx, &app.icon, 24)),
					)
					.child(
						Column::new()
							.align(Align::Start)
							.gap(1)
							.style(Style::new().grow(1.0))
							.child(Text::new(name.clone()).style(Style::new().color(TEXT).font(type_title_small())))
							.child(Text::new(desc).elide(Elide::End).style(Style::new().color(TEXT_MUTED).font(type_body_small()))),
					),
			)
			.style(Style::new().padding(0, 0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
			.hover_style(Style::new().background(Color::hex("#1E1E26")))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| {
				selected.set(id.clone());
				launch_click(app.clone());
			})
		}
	};

	let list_view = Column::new()
		.gap(8)
		.style(Style::new().grow(1.0).width(list_w))
		.children_keyed(
			move || filtered.get(),
			|app| app.id.clone(),
			move |cx, app| row_for(cx, app),
		);

	let grid_view = Column::new()
		.gap(8)
		.style(Style::new().grow(1.0).width(list_w))
		.children_keyed(
			move || filtered.get(),
			|app| app.id.clone(),
			move |cx, app| {
				let app = app.get();
				Column::new()
					.align(Align::Center)
					.gap(SPACE_XS as u32)
					.style(Style::new().width(96.0))
					.child(app_icon_widget(cx, &app.icon, 32))
					.child(Text::new(app.name.clone()).elide(Elide::End).style(Style::new().color(TEXT).font(type_body_small())))
			},
		);

	let empty = Column::new()
		.align(Align::Center)
		.justify(Justify::Center)
		.gap(8)
		.style(Style::new().grow(1.0).background(CARD_BG).border(1.0, CARD_BORDER).radius(RADIUS_LG))
		.child(Text::new("\u{f00a}").style(Style::new().font(icon(24.0)).color(ACCENT)))
		.child(Text::new("No applications match this filter").style(Style::new().color(TEXT_MUTED).font(text(12.0))));

	let view_btn = Button::new(
		Row::new()
			.gap(SPACE_XS as u32)
			.align(Align::Center)
			.child(Text::new(if view.get() == "list" { "\u{f03a}" } else { "\u{f072}" }).style(Style::new().font(icon(11.0)).color(TEXT_MUTED)))
			.child(Text::new(if view.get() == "list" { "List" } else { "Grid" }).style(Style::new().color(TEXT_MUTED).font(type_label_small()))),
	)
	.style(Style::new().height(PILL_BTN_H).padding(0, 10).radius(RADIUS_SM).background(Color::hex("#18181D")).border(1.0, Color::hex("#2C2C33")))
	.cursor(CursorShape::Pointer)
	.on_click(move |_| view.update(|v| *v = if *v == "list" { "grid".to_string() } else { "list".to_string() }));

	let content = Column::new()
		.gap(8)
		.style(Style::new().grow(1.0).width(list_w))
		.child(if view.get() == "list" { list_view } else { grid_view });

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.style(Style::new().padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32).padding_bottom(TAB_MARGIN_BOTTOM as u32).width(EXPANDED_W).height(EXPANDED_H))
				.gap(8)
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(Style::new()
							.height(INPUT_H)
							.width(list_w)
							.padding(0, CARD_PADDING_COMPACT as u32)
							.background(INPUT_BG)
							.border(1.0, INPUT_BORDER)
							.radius(RADIUS_MD))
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
						.gap(8)
						.align(Align::Center)
						.style(Style::new().height(INPUT_H).width(list_w))
						.child(mode_row)
						.child(if mode.get() == "Categories" { Column::new().child(category_row) } else { Column::new() })
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(view_btn),
				)
				.child(
					ScrollView::new(if filtered.with(|f| f.is_empty()) { empty } else { content })
						.style(Style::new().width(list_w).grow(1.0)),
				),
		)
}
