//! Tab 9 — Wallpaper. Folder browser ported from `WallpaperTab.qml`: image
//! thumbnails, quick folders, filtering and applying via `feh`/`swaybg`.

use std::path::{Path, PathBuf};

use crabshell::prelude::*;
use crate::theme::*;

#[derive(Clone, PartialEq)]
struct WallEntry {
	name: String,
	path: String,
	is_dir: bool,
}

fn home() -> String {
	std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
}

fn is_image(path: &Path) -> bool {
	match path.extension().and_then(|e| e.to_str()) {
		Some(e) => matches!(e.to_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp"),
		None => false,
	}
}

fn scan(dir: &str) -> Vec<WallEntry> {
	let mut out = Vec::new();
	if let Ok(rd) = std::fs::read_dir(dir) {
		for entry in rd.flatten() {
			let path = entry.path();
			let name = entry.file_name().to_string_lossy().to_string();
			if name.starts_with('.') {
				continue;
			}
			if path.is_dir() {
				out.push(WallEntry { name, path: path.display().to_string(), is_dir: true });
			} else if is_image(&path) {
				out.push(WallEntry { name, path: path.display().to_string(), is_dir: false });
			}
		}
	}
	out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
	out
}

fn apply_wallpaper(path: &str) {
	let _ = std::fs::create_dir_all(format!("{}/.config/notch-niri", home()));
	let _ = std::fs::write(format!("{}/.config/notch-niri/wallpaper", home()), path);
	let uri = format!("file://{}", path);
	let status = std::process::Command::new("feh")
		.args(["--bg-fill", path])
		.status();
	if status.is_err() {
		let _ = std::process::Command::new("swaybg")
			.args(["-i", path, "-m", "fill"])
			.status();
		let _ = std::process::Command::new("gsettings")
			.args(["set", "org.gnome.desktop.background", "picture-uri", &uri])
			.status();
		let _ = std::process::Command::new("gsettings")
			.args(["set", "org.gnome.desktop.background", "picture-uri-dark", &uri])
			.status();
	}
}

pub fn wallpaper_tab(cx: &Cx) -> Column {
	let current_dir = cx.signal(home());
	let root = home();
	let entries = cx.signal(scan(&root));
	let filter = cx.signal(String::new());
	let selected = cx.signal(Option::<String>::None);
	

	let filtered = cx.memo(move || {
		let entries = entries.get();
		let q = filter.get().trim().to_lowercase();
		entries
			.into_iter()
			.filter(|e| q.is_empty() || e.name.to_lowercase().contains(&q))
			.collect()
	});

	let navigate = {
		let current_dir = current_dir;
		let entries = entries;
		move |dir: String| {
			current_dir.set(dir.clone());
			entries.set(scan(&dir));
			selected.set(None);
		}
	};

	let choose = {
		let selected = selected;
		move |entry: WallEntry| {
			if entry.is_dir {
				navigate(entry.path.clone());
			} else {
				selected.set(Some(entry.path));
			}
		}
	};

	let tile = move |_cx: &Cx, entry: Memo<WallEntry>| {
		let entry = entry.get();
		let path = entry.path.clone();
		let is_dir = entry.is_dir;
		let name = entry.name.clone();
		let choose = choose;
		let selected_here = selected.with(|s| s.as_deref() == Some(path.as_str()));
		let content = if is_dir {
			Column::new()
				.align(Align::Center)
				.justify(Justify::Center)
				.gap(2)
				.style(Style::new().width(140.0).height(100.0).background(Color::hex("#1A1A22")).border(1.0, Color::hex("#2C2C36")).radius(RADIUS_SM))
				.child(Text::new("\u{f07b}").style(Style::new().font(icon(28.0)).color(TEXT_MUTED)))
				.child(Text::new(name).elide(Elide::End).style(Style::new().color(TEXT_MUTED).font(type_label_small())))
		} else {
			Column::new()
				.align(Align::Center)
				.gap(2)
				.style(Style::new().width(140.0))
				.child(Image::new(PathBuf::from(&path)).style(Style::new().width(140.0).height(100.0).radius(RADIUS_SM)))
				.child(Text::new(name).elide(Elide::End).style(Style::new().color(if selected_here { TEXT } else { TEXT_MUTED }).font(type_label_small())))
		};
		let path = entry.path.clone();
		Button::new(content)
			.style(Style::new().padding(0, 0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
			.cursor(CursorShape::Pointer)
			.on_click(move |_| choose(entry.clone()))
			.on_double_click(move |_| apply_wallpaper(&path))
	};

	let grid = Column::new()
		.gap(PANE_GAP as u32)
		.style(Style::new().grow(1.0))
		.child(
			Grid::new()
				.columns(6)
				.gap(PANE_GAP as u32)
				.style(Style::new().grow(1.0))
				.children_keyed(
					move || filtered.get(),
					|e| e.path.clone(),
					move |_cx, e| tile(_cx, e),
				),
		);

	let empty = Column::new()
		.align(Align::Center)
		.justify(Justify::Center)
		.gap(PANE_GAP as u32)
		.style(Style::new().grow(1.0).background(CARD_BG).border(1.0, CARD_BORDER).radius(RADIUS_LG))
		.child(Text::new("No images here").style(Style::new().color(TEXT_MUTED).font(type_body_medium())));

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Center)
				.style(Style::new().height(34.0))
				.child(
					Button::new(Text::new("\u{f062}").style(Style::new().font(icon(12.0)).color(TEXT)))
						.style(Style::new().width(30.0).height(30.0).radius(RADIUS_SM).background(Color::hex("#151519")).border(1.0, Color::hex("#26262C")))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| {
							let current = current_dir.get();
							let idx = current.rfind('/').unwrap_or(0);
							let parent = if idx == 0 { "/".to_string() } else { current[..idx].to_string() };
							navigate(parent);
						}),
				)
				.child(
					TextInput::new(filter.clone())
						.placeholder("Filter images...")
						.style(Style::new().width(200.0).height(30.0).background(Color::hex("#151519")).border(1.0, Color::hex("#26262C")).radius(RADIUS_SM).color(TEXT).font(type_body_small()).padding(0, CARD_PADDING_COMPACT as u32)),
				)
				.child(
					Button::new(Text::new("Pictures").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
						.style(Style::new().height(28.0).padding(0, CARD_PADDING_COMPACT as u32).radius(RADIUS_SM).background(Color::hex("#151519")).border(1.0, Color::hex("#26262C")))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| navigate(format!("{}/Pictures", home()))),
				)
				.child(
					Button::new(Text::new("Downloads").style(Style::new().color(Color::hex("#050505")).font(type_label_small())))
						.style(Style::new().height(28.0).padding(0, CARD_PADDING_COMPACT as u32).radius(RADIUS_SM).background(ACCENT).border(1.0, ACCENT))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| navigate(format!("{}/Downloads", home()))),
				)
				.child(
					Button::new(Text::new("Home").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
						.style(Style::new().height(28.0).padding(0, CARD_PADDING_COMPACT as u32).radius(RADIUS_SM).background(Color::hex("#151519")).border(1.0, Color::hex("#26262C")))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| navigate(home())),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(
					Text::new("Double-click image to apply").style(Style::new().color(TEXT_MUTED).font(type_label_small())),
				),
		)
		.child(ScrollView::new(if filtered.with(|f| f.is_empty()) { empty } else { grid }))
}
