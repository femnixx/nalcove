//! Tab 8 — Apps. Launcher ported from `AppsTab.qml`: Recent/All/Categories
//! filters, live search, a grid of desktop entries and launch through the
//! desktop-entry service.

use crate::theme::*;
use crabshell::prelude::*;
use std::path::{Path, PathBuf};

const FALLBACK_GLYPH: &str = "\u{f013}";
const GENERIC_ICON: &str = "application-x-executable";
const DARK_TEXT: Color = Color::hex("#050505");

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

fn scan_icon_file(icon: &str) -> Option<PathBuf> {
	for base in icon_dirs() {
		if !base.is_dir() {
			continue;
		}
		for ext in ["png", "svg"] {
			let direct = base.join(format!("{icon}.{ext}"));
			if direct.is_file() {
				return Some(direct);
			}
		}
		let home = std::env::var("HOME")
			.ok()
			.map(PathBuf::from)
			.unwrap_or_default();
		let recursive = !home.as_os_str().is_empty() && base.starts_with(&home)
			|| base == Path::new("/usr/share/pixmaps");
		if recursive {
			if let Some(found) = scan_icon(&base, icon) {
				return Some(found);
			}
		}
	}
	None
}

/// The reactive icon source and whether the icon is still missing. The
/// theme lookup runs in the binding; the directory scan is a one-time
/// last resort for names the theme does not know.
fn icon_sources(
	cx: &Cx,
	name: &str,
	size: u32,
) -> (
	impl Fn() -> IconSource + 'static,
	impl Fn() -> bool + Clone + 'static,
) {
	let cx_source = cx.clone();
	let cx_missing = cx.clone();
	let name_source = name.to_string();
	let name_missing = name.to_string();
	let scanned = scan_icon_file(&name);
	let scanned_missing = scanned.clone();
	let source = move || {
		cx_source
			.app_icon(&name_source, size)
			.or_else(|| match IconSource::parse(&name_source) {
				Some(IconSource::File(path)) if path.is_file() => Some(IconSource::File(path)),
				_ => None,
			})
			.or_else(|| {
				scanned
					.clone()
					.filter(|path| path.is_file())
					.map(IconSource::File)
			})
			.unwrap_or_else(|| IconSource::Name(GENERIC_ICON.into()))
	};
	let missing = move || {
		cx_missing.app_icon(&name_missing, size).is_none()
			&& !matches!(IconSource::parse(&name_missing), Some(IconSource::File(path)) if path.is_file())
			&& scanned_missing.is_none()
	};
	(source, missing)
}

fn app_icon_row(
	cx: &Cx,
	name: &str,
	size: u32,
	selected: impl Fn() -> bool + Clone + 'static,
) -> Box<dyn Widget> {
	let (source, missing) = icon_sources(cx, name, size);
	let missing_icon = missing.clone();
	let missing_fallback = missing;
	let selected_icon = selected.clone();
	let icon_node = Icon::new(source)
		.size(size)
		.tint(move || {
			if selected_icon() {
				Some(DARK_TEXT)
			} else {
				None
			}
		})
		.visible(move || !missing_icon());
	let selected_fallback = selected.clone();
	let fallback = Text::glyph(FALLBACK_GLYPH)
		.style(move || {
			Style::new()
				.font(icon(size as f32))
				.color(if selected_fallback() {
					DARK_TEXT
				} else {
					ACCENT
				})
		})
		.visible(move || missing_fallback());
	Box::new(Stack::new().child(icon_node).child(fallback))
}

fn app_icon_widget(cx: &Cx, name: &str, size: u32) -> Box<dyn Widget> {
	let (source, missing) = icon_sources(cx, name, size);
	let missing_icon = missing.clone();
	let missing_fallback = missing;
	let icon_node = Icon::new(source)
		.size(size)
		.visible(move || !missing_icon());
	let fallback = Text::glyph(FALLBACK_GLYPH)
		.style(Style::new().font(icon(size as f32)).color(ACCENT))
		.visible(move || missing_fallback());
	Box::new(Stack::new().child(icon_node).child(fallback))
}

fn suspend_session() {
	if std::process::Command::new("systemctl")
		.args(["suspend"])
		.spawn()
		.is_err()
	{
		let _ = std::process::Command::new("loginctl")
			.args(["suspend"])
			.spawn();
	}
}

pub fn apps_tab(cx: &Cx) -> Stack {
	let entries = cx.desktop_entries();
	let apps = entries.applications();
	let loaded = entries.loaded();
	let query = cx.signal(String::new());
	crate::notch::track_text(cx, query.clone());
	let mode = cx.signal("All".to_string());
	let category = cx.signal("All".to_string());
	let recent = cx.signal(Vec::<String>::new());
	let selected_index = cx.signal(0usize);
	let view = cx.signal("list".to_string());
	let refresh = cx.signal(0u32);

	let filtered = cx.memo(move || {
		let all = apps.get();
		let q = query.get().trim().to_lowercase();
		let mode = mode.get();
		let cat = category.get();
		let recent = recent.get();
		let _ = refresh.get();

		let source: Vec<DesktopEntry> = if mode == "Recent" {
			if recent.is_empty() {
				all
			} else {
				recent
					.iter()
					.filter_map(|name| {
						all.iter()
							.find(|a| a.id == *name || a.name == *name)
							.cloned()
					})
					.collect()
			}
		} else if mode == "Providers" {
			all.into_iter()
				.filter(|app| app.exec.to_lowercase().contains("flatpak"))
				.collect()
		} else {
			all
		};

		let mut out: Vec<DesktopEntry> = Vec::new();
		for app in source {
			if mode == "Categories" && cat != "All" {
				let wanted = cat.to_lowercase();
				if !app
					.categories
					.iter()
					.any(|c| c.to_lowercase().contains(&wanted))
				{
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
			if crate::tabs::load_config().general.close_on_app_launch {
				crate::notch::collapse_on_launch();
			}
			recent.update(|list| {
				list.retain(|n| n != &app.id);
				list.insert(0, app.id.clone());
				list.truncate(20);
			});
		}
	};

	cx.effect(move || {
		let _ = query.get();
		let _ = mode.get();
		let _ = category.get();
		selected_index.set(0);
	});

	let filter_pill = {
		let mode = mode;
		move |label: &'static str, glyph: &'static str| -> Button {
			let label = label.to_string();
			let glyph = glyph.to_string();
			let label_click = label.clone();
			let active_label = label.clone();
			let active = move || mode.get() == active_label;
			Button::new(
				Row::new()
					.gap(6)
					.align(Align::Center)
					.child(Text::new(glyph.clone()).style({
						let active = active.clone();
						move || {
							Style::new().font(icon(10.0)).color(if active() {
								DARK_TEXT
							} else {
								TEXT_MUTED
							})
						}
					}))
					.child(Text::new(label.clone()).style({
						let active = active.clone();
						move || {
							Style::new().font(type_label_small()).color(if active() {
								DARK_TEXT
							} else {
								TEXT_MUTED
							})
						}
					})),
			)
			.style({
				let active = active.clone();
				move || {
					let active = active();
					Style::new()
						.height(PILL_BTN_H)
						.padding(0, 10)
						.radius(RADIUS_SM)
						.background(if active {
							ACCENT
						} else {
							Color::rgba(0, 0, 0, 0)
						})
						.border(
							1.0,
							if active {
								ACCENT
							} else {
								Color::rgba(0, 0, 0, 0)
							},
						)
				}
			})
			.cursor(CursorShape::Pointer)
			.on_click(move |_| mode.set(label_click.clone()))
		}
	};

	let category_pill = {
		let category = category;
		move |label: &'static str| -> Button {
			let label = label.to_string();
			let label_click = label.clone();
			let active_label = label.clone();
			let active = move || category.get() == active_label;
			Button::new(Text::new(label.clone()).style({
				let active = active.clone();
				move || {
					Style::new().font(type_label_small()).color(if active() {
						TEXT
					} else {
						TEXT_MUTED
					})
				}
			}))
			.style({
				let active = active.clone();
				move || {
					let active = active();
					Style::new()
						.height(28.0)
						.padding(0, 8)
						.radius(RADIUS_SM)
						.background(if active {
							Color::hex("#1E1E22")
						} else {
							Color::rgba(0, 0, 0, 0)
						})
						.border(
							1.0,
							if active {
								Color::hex("#3A3A44")
							} else {
								Color::rgba(0, 0, 0, 0)
							},
						)
				}
			})
			.cursor(CursorShape::Pointer)
			.on_click(move |_| category.set(label_click.clone()))
		}
	};

	let view_btn = Button::new(
		Text::new(move || {
			if view.get() == "list" {
				"\u{f03a}".to_string()
			} else {
				"\u{f00a}".to_string()
			}
		})
		.style(Style::new().font(icon(11.0)).color(TEXT_MUTED)),
	)
	.style(
		Style::new()
			.width(28.0)
			.height(28.0)
			.radius(RADIUS_SM)
			.background(Color::hex("#18181D"))
			.border(1.0, Color::hex("#2C2C33")),
	)
	.cursor(CursorShape::Pointer)
	.on_click(move |_| {
		view.update(|v| {
			*v = if *v == "list" {
				"grid".to_string()
			} else {
				"list".to_string()
			}
		});
	});

	let refresh_btn =
		Button::new(Text::new("\u{f021}").style(Style::new().font(icon(11.0)).color(TEXT_MUTED)))
			.style(
				Style::new()
					.width(28.0)
					.height(28.0)
					.radius(RADIUS_SM)
					.background(Color::hex("#18181D"))
					.border(1.0, Color::hex("#2C2C33")),
			)
			.cursor(CursorShape::Pointer)
			.on_click(move |_| refresh.update(|v| *v = v.wrapping_add(1)));

	let top_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().height(40.0).width(TAB_CONTENT_W))
		.child(
			Row::new()
				.align(Align::Center)
				.style(
					Style::new()
						.height(PILL_BTN_H + 8.0)
						.padding(4, 6)
						.radius(RADIUS_LG)
						.background(CARD_BG)
						.border(1.0, CARD_BORDER),
				)
				.child(
					Row::new()
						.gap(6)
						.align(Align::Center)
						.child(filter_pill("Recent", "\u{f017}"))
						.child(filter_pill("All", "\u{f00a}"))
						.child(filter_pill("Categories", "\u{f02c}"))
						.child(filter_pill("Providers", "\u{f0e7}")),
				),
		)
		.child(Spacer::new().style(Style::new().grow(1.0)))
		.child(
			Row::new()
				.gap(6)
				.align(Align::Center)
				.child(view_btn)
				.child(refresh_btn),
		);

	let category_bar = Row::new()
		.gap(6)
		.align(Align::Center)
		.style(Style::new().height(28.0).width(TAB_CONTENT_W))
		.child(category_pill("All"))
		.child(category_pill("Network"))
		.child(category_pill("AudioVideo"))
		.child(category_pill("Development"))
		.child(category_pill("System"))
		.child(category_pill("Utility"))
		.visible(move || mode.get() == "Categories");

	let row_for = {
		let launch = launch.clone();
		let selected_index = selected_index.clone();
		let filtered = filtered.clone();
		move |cx: &Cx, app: Memo<DesktopEntry>| {
			let app = app.get();
			let launch_click = launch.clone();
			let id = app.id.clone();
			let name = app.name.clone();
			let desc = if app.comment.is_empty() {
				app.exec.clone()
			} else {
				app.comment.clone()
			};
			let icon_name = app.icon.clone();
			let has_badge = app.exec.to_lowercase().contains("flatpak") || app.id.contains('.');

			let id_style = id.clone();
			let is_selected = move || {
				selected_index.get()
					== filtered
						.get()
						.iter()
						.position(|a| a.id == id_style)
						.unwrap_or(usize::MAX)
			};

			let sel_icon = is_selected.clone();
			let icon_widget = app_icon_row(cx, &icon_name, 30, sel_icon);

			let sel_name = is_selected.clone();
			let title = Text::new(name.clone()).elide(Elide::End).style(move || {
				Style::new()
					.color(if sel_name() { DARK_TEXT } else { TEXT })
					.font(type_title_small())
			});

			let sel_desc = is_selected.clone();
			let comment = Text::new(desc.clone()).elide(Elide::End).style(move || {
				Style::new()
					.color(if sel_desc() { DARK_TEXT } else { TEXT_MUTED })
					.font(type_body_small())
			});

			let sel_badge = is_selected.clone();
			let badge_icon = Text::glyph("\u{f1b2}")
				.style(move || {
					Style::new().font(icon(11.0)).color(if sel_badge() {
						DARK_TEXT
					} else {
						TEXT_MUTED
					})
				})
				.visible(move || has_badge);

			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.justify(Justify::Start)
					.style(
						Style::new()
							.width(TAB_CONTENT_W)
							.height(LIST_ROW_H)
							.padding(0, CARD_PADDING_COMPACT as u32)
							.radius(RADIUS_MD)
							.background(Color::rgba(0, 0, 0, 0))
							.border(0.0, Color::rgba(0, 0, 0, 0)),
					)
					.child(icon_widget)
					.child(
						Column::new()
							.align(Align::Start)
							.justify(Justify::Center)
							.style(Style::new().grow(1.0))
							.gap(1)
							.child(title)
							.child(comment),
					)
					.child(badge_icon),
			)
			.style({
				let sel = is_selected.clone();
				move || {
					Style::new()
						.width(TAB_CONTENT_W)
						.height(LIST_ROW_H)
						.padding(0, 0)
						.radius(RADIUS_MD)
						.background(if sel() {
							ACCENT
						} else {
							Color::rgba(0, 0, 0, 0)
						})
						.border(
							1.0,
							if sel() {
								ACCENT
							} else {
								Color::rgba(0, 0, 0, 0)
							},
						)
				}
			})
			.hover_style({
				let sel = is_selected.clone();
				move || Style::new().background(if sel() { ACCENT } else { SURFACE_LITE })
			})
			.pressed_style(move || {
				let sel = is_selected.clone();
				Style::new().background(if sel() { ACCENT } else { RIM_LIGHT })
			})
			.cursor(CursorShape::Pointer)
			.on_click(move |_| {
				let idx = filtered
					.get()
					.iter()
					.position(|a| a.id == id)
					.unwrap_or(usize::MAX);
				if idx != usize::MAX {
					selected_index.set(idx);
				}
				launch_click(app.clone());
			})
		}
	};

	let list_view = Column::new()
		.gap(8)
		.style(Style::new().width(TAB_CONTENT_W))
		.children_keyed(
			move || filtered.get(),
			|app| app.id.clone(),
			move |cx, app| row_for(cx, app),
		);

	let grid_view = Column::new()
		.style(Style::new().width(TAB_CONTENT_W))
		.child(
			Row::new()
				.wrap(true)
				.gap(SPACE_SM as u32)
				.style(Style::new().width(TAB_CONTENT_W))
				.children_keyed(
					move || filtered.get(),
					|app| app.id.clone(),
					move |cx, app| {
						let app = app.get();
						let launch_click = launch.clone();
						Button::new(
							Column::new()
								.align(Align::Center)
								.gap(SPACE_XS as u32)
								.style(
									Style::new()
										.width(96.0)
										.height(74.0)
										.padding(SPACE_XS as u32, SPACE_XS as u32)
										.radius(RADIUS_SM)
										.background(Color::hex("#16161C"))
										.border(1.0, Color::hex("#262630")),
								)
								.child(app_icon_widget(cx, &app.icon, 32))
								.child(
									Text::new(app.name.clone())
										.elide(Elide::End)
										.style(Style::new().color(TEXT).font(type_body_small())),
								),
						)
						.style(Style::new().width(96.0).height(74.0))
						.hover_style(move || Style::new().background(Color::hex("#21212B")))
						.pressed_style(move || Style::new().background(RIM_LIGHT))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| launch_click(app.clone()))
					},
				),
		);

	let empty_view = Column::new()
		.align(Align::Center)
		.justify(Justify::Center)
		.gap(8)
		.style(
			Style::new()
				.width(TAB_CONTENT_W)
				.padding(SPACE_LG as u32, SPACE_MD as u32)
				.background(CARD_BG)
				.border(1.0, CARD_BORDER)
				.radius(RADIUS_LG),
		)
		.child(Text::glyph("\u{f00a}").style(Style::new().font(icon(24.0)).color(ACCENT)))
		.child(
			Text::new(move || {
				if loaded.get() {
					"No applications match this filter".to_string()
				} else {
					"Loading applications...".to_string()
				}
			})
			.style(Style::new().color(TEXT_MUTED).font(type_body_small())),
		);

	let viewport = Column::new()
		.style(Style::new().width(TAB_CONTENT_W))
		.child(list_view.visible(move || !filtered.get().is_empty() && view.get() == "list"))
		.child(grid_view.visible(move || !filtered.get().is_empty() && view.get() == "grid"))
		.child(empty_view.visible(move || filtered.get().is_empty()));

	let cycle_mode = {
		let mode = mode;
		move || {
			let next = match mode.get().as_str() {
				"Recent" => "All",
				"All" => "Categories",
				"Categories" => "Providers",
				_ => "Recent",
			};
			mode.set(next.to_string());
		}
	};

	let dock = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(
			Style::new()
				.width(TAB_CONTENT_W)
				.height(40.0)
				.padding(0, 10)
				.background(Color::hex("#0C0C0F"))
				.border(1.0, Color::hex("#24242C"))
				.radius(RADIUS_MD),
		)
		.child(
			Button::new(Text::glyph("\u{f002}").style(Style::new().font(icon(12.0)).color(ACCENT)))
				.style(
					Style::new()
						.width(26.0)
						.height(26.0)
						.radius(RADIUS_PILL)
						.background(Color::rgba(0, 0, 0, 0))
						.border(1.5, ACCENT),
				)
				.cursor(CursorShape::Pointer)
				.on_click(move |_| cycle_mode()),
		)
		.child(
			TextInput::new(query.clone())
				.placeholder("Search applications...")
				.style(
					Style::new()
						.grow(1.0)
						.height(30.0)
						.radius(RADIUS_SM)
						.background(INPUT_BG)
						.border(1.0, ACCENT)
						.color(TEXT)
						.font(text(11.0)),
				),
		)
		.child(
			Button::new(
				Text::glyph("\u{f011}").style(Style::new().font(icon(12.0)).color(TEXT_MUTED)),
			)
			.style(
				Style::new()
					.width(26.0)
					.height(26.0)
					.radius(RADIUS_PILL)
					.background(Color::rgba(0, 0, 0, 0))
					.border(0.0, Color::rgba(0, 0, 0, 0)),
			)
			.cursor(CursorShape::Pointer)
			.on_click(|_| suspend_session()),
		);

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.gap(8)
				.style(
					Style::new()
						.padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32)
						.padding_bottom(TAB_MARGIN_BOTTOM as u32)
						.width(EXPANDED_W)
						.height(EXPANDED_H),
				)
				.child(top_row)
				.child(category_bar)
				.child(ScrollView::new(viewport).style(Style::new().width(TAB_CONTENT_W).grow(1.0)))
				.child(dock),
		)
}
