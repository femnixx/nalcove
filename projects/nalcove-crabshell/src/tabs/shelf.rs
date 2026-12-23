//! Tab 3 — Shelf. Staged files with quick actions ported from
//! `ShelfTab.qml`: Add, Zip/multi-select, Unzip, Convert, Capture and
//! Clear, over the shared shelf manifest. Items are pure path references
//! persisted to `~/.local/share/nalcove-shelf.json`, shared with the Tray
//! peek so nothing is copied or deleted on disk. `~/Downloads` remains the
//! default output directory for new `.zip` archives and `Capture`
//! screenshots, which are auto-staged as references.

use crabshell::prelude::*;
use crate::shelf_store::*;
use crate::theme::*;
use std::path::PathBuf;

fn home() -> String {
	std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
}

fn shq(s: &str) -> String {
	format!("'{}'", s.replace('\'', "'\\''"))
}

fn convert_image(path: &str, ext: &str) {
	let dir = std::path::Path::new(path)
		.parent()
		.map(|p| p.display().to_string())
		.unwrap_or_else(|| "/tmp".to_string());
	let stem = std::path::Path::new(path)
		.file_stem()
		.map(|s| s.to_string_lossy().to_string())
		.unwrap_or_else(|| "image".to_string());
	let mut out = format!("{dir}/{stem}.{ext}");
	if out == path {
		out = format!("{dir}/{stem}-converted.{ext}");
	}
	let script = format!(
		"if command -v magick >/dev/null 2>&1; then magick {} {}; elif command -v convert >/dev/null 2>&1; then convert {} {}; elif command -v ffmpeg >/dev/null 2>&1; then ffmpeg -y -i {} {} >/dev/null 2>&1; else exit 1; fi",
		shq(path), shq(&out), shq(path), shq(&out), shq(path), shq(&out)
	);
	run(&script);
}

fn convert_selected_to(selected: &[String], ext: &str) {
	for path in selected {
		if is_image_path(path) {
			convert_image(path, ext);
		}
	}
}

fn run(cmd: &str) {
	let _ = std::process::Command::new("sh").arg("-c").arg(cmd).spawn();
}

pub fn shelf_tab(cx: &Cx) -> Stack {
	// The shelf holds references to dropped files, never copies. It starts
	// empty and grows as files are dropped; removal only clears the list.
	let items = cx.signal(load_shelf_items());
	let selected = cx.signal(Vec::<String>::new());
	let zip_mode = cx.signal(false);
	let convert_open = cx.signal(false);

	let selected_paths = {
		let selected = selected;
		move || selected.get()
	};

	let zip_selected = {
		let selected = selected;
		let zip_mode = zip_mode;
		move || {
			let paths = selected.get();
			if paths.is_empty() {
				return;
			}
			let stamp = std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0);
			let downloads = format!("{}/Downloads", home());
			let out = format!("{downloads}/NotchShelf-{stamp}.zip");
			let mut cmd = format!("mkdir -p '{downloads}' && ");
			for path in &paths {
				let dir = std::path::Path::new(path)
					.parent()
					.map(|p| p.display().to_string())
					.unwrap_or_else(|| "/tmp".to_string());
				let name = std::path::Path::new(path)
					.file_name()
					.map(|n| n.to_string_lossy().to_string())
					.unwrap_or_default();
				cmd.push_str(&format!("(cd {} && zip -r {} {}) && ", shq(&dir), shq(&out), shq(&name)));
			}
			cmd.pop();
			run(&cmd);
			// Auto-stage the newly created archive as a shelf reference.
			add_shelf_uris(vec![out.clone()]);
			items.set(load_shelf_items());
			zip_mode.set(false);
			selected.set(Vec::new());
		}
	};

	let unzip_selected = {
		let selected = selected;
		move || {
			let Some(path) = selected.get().first().cloned() else { return };
			if !path.to_lowercase().ends_with(".zip") {
				return;
			}
			let dir = std::path::Path::new(&path)
				.parent()
				.map(|p| p.display().to_string())
				.unwrap_or_else(|| "/tmp".to_string());
			let stem = std::path::Path::new(&path)
				.file_stem()
				.map(|s| s.to_string_lossy().to_string())
				.unwrap_or_else(|| "archive".to_string());
			let dest = format!("{dir}/{stem}");
			run(&format!("mkdir -p {} && unzip -o {} -d {}", shq(&dest), shq(&path), shq(&dest)));
		}
	};

	let capture = {
		move || {
			let downloads = format!("{}/Downloads", home());
			let out = format!("{downloads}/Screenshot-{}.png", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
			run(&format!("mkdir -p '{downloads}' && grim -g \"$(slurp)\" {} && wl-copy < {}", shq(&out), shq(&out)));
			// Auto-stage the newly captured screenshot as a shelf reference.
			add_shelf_uris(vec![out.clone()]);
			items.set(load_shelf_items());
		}
	};

	let clear = {
		let items = items;
		let selected = selected;
		let zip_mode = zip_mode;
		move || {
			items.set(clear_shelf());
			selected.set(Vec::new());
			zip_mode.set(false);
		}
	};

	let has_items = {
		let items = items;
		move || !items.get().is_empty()
	};
	let has_image = {
		let selected = selected;
		move || selected.get().iter().any(|path| is_image_path(path))
	};
	let has_zip = {
		let selected = selected;
		move || selected.get().first().map(|path| path.to_lowercase().ends_with(".zip")).unwrap_or(false)
	};

	let convert_dropdown = {
		let selected = selected;
		let convert_open = convert_open;
		move |_: &Cx| {
			let mut dropdown = Column::new()
				.gap(SPACE_XS as u32)
				.padding(SPACE_XS as u32, SPACE_XS as u32)
				.style(Style::new().background(Color::hex("#18181D")).border(1.0, Color::hex("#2C2C34")).radius(RADIUS_SM));
			for ext in ["png", "jpg", "webp", "gif"] {
				let ext = ext.to_string();
				dropdown = dropdown.child(
					Button::new(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.child(Text::new(format!("To {}", ext.to_uppercase())).style(Style::new().color(TEXT).font(type_title_small()))),
					)
					.style(Style::new().height(26.0).padding(0, 10).radius(8.0).background(Color::rgba(0, 0, 0, 0)))
					.cursor(CursorShape::Pointer)
					.on_click(move |_| {
						convert_selected_to(&selected.get(), &ext);
						convert_open.set(false);
					}),
				);
			}
			dropdown
		}
	};

	let mut toolbar = Row::new().gap(8).align(Align::Center);
	toolbar = toolbar.child(
		Button::new(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.child(Text::new("\u{f067}").style(Style::new().font(icon(11.0)).color(TEXT)))
				.child(Text::new("Add").style(Style::new().color(TEXT).font(type_title_small()))),
		)
		.style(Style::new().height(PILL_BTN_H).padding(0, CARD_PADDING_COMPACT as u32).radius(RADIUS_LG).background(Color::hex("#151519")).border(1.0, Color::hex("#28282E")))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| run(&format!("xdg-open {}", shq(&home())))),
	);
	toolbar = toolbar.child(
		Button::new(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.child(Text::new("\u{f187}").style(Style::new().font(icon(11.0)).color(TEXT)))
				.child(Text::new(if zip_mode.get() { "Cancel" } else { "Zip" }).style(Style::new().color(TEXT).font(type_title_small()))),
		)
		.style(Style::new().height(PILL_BTN_H).padding(0, CARD_PADDING_COMPACT as u32).radius(RADIUS_LG).background(Color::hex("#151519")).border(1.0, Color::hex("#28282E")))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| {
			if zip_mode.get() {
				zip_mode.set(false);
				selected.set(Vec::new());
			} else {
				zip_mode.set(true);
			}
		}),
	);
	if zip_mode.get() {
		toolbar = toolbar.child(
			Button::new(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.child(Text::new("\u{f187}").style(Style::new().font(icon(11.0)).color(Color::hex("#050505"))))
					.child(Text::new(move || format!("Zip ({}) {}", selected_paths().len(), if selected_paths().len() == 1 { "item" } else { "items" })).style(Style::new().color(Color::hex("#050505")).font(type_title_small()))),
			)
			.style(move || {
				let enabled = !selected.get().is_empty();
				Style::new()
					.height(PILL_BTN_H)
					.padding(0, CARD_PADDING_COMPACT as u32)
					.radius(RADIUS_LG)
					.background(ACCENT)
					.border(1.0, ACCENT)
					.opacity(if enabled { 1.0 } else { 0.40 })
			})
			.enabled(move || !selected.get().is_empty())
			.cursor(move || if !selected.get().is_empty() { CursorShape::Pointer } else { CursorShape::Default })
			.on_click(move |_| zip_selected()),
		);
	}
	toolbar = toolbar.child(
		Button::new(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.child(Text::new("\u{f07c}").style(Style::new().font(icon(11.0)).color(if selected.with(|s| s.first().map(|p| p.to_lowercase().ends_with(".zip")).unwrap_or(false)) { TEXT } else { TEXT_MUTED })))
				.child(Text::new("Unzip").style(Style::new().color(if selected.with(|s| s.first().map(|p| p.to_lowercase().ends_with(".zip")).unwrap_or(false)) { TEXT } else { TEXT_MUTED }).font(type_title_small()))),
		)
		.style(move || {
			let enabled = has_zip();
			Style::new()
				.height(PILL_BTN_H)
				.padding(0, CARD_PADDING_COMPACT as u32)
				.radius(RADIUS_LG)
				.background(Color::hex("#151519"))
				.border(1.0, Color::hex("#28282E"))
				.opacity(if enabled { 1.0 } else { 0.40 })
		})
		.enabled(move || has_zip())
		.cursor(move || if has_zip() { CursorShape::Pointer } else { CursorShape::Default })
		.on_click(move |_| unzip_selected()),
	);
	toolbar = toolbar.child(
		Button::new(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.child(Text::new("\u{f03e}").style(Style::new().font(icon(11.0)).color(TEXT)))
				.child(Text::new("Convert").style(Style::new().color(TEXT).font(type_title_small())))
				.child(Text::new("\u{f0d7}").style(Style::new().font(icon(11.0)).color(TEXT_MUTED))),
		)
		.style(move || {
			let enabled = has_image();
			Style::new()
				.height(PILL_BTN_H)
				.padding(0, CARD_PADDING_COMPACT as u32)
				.radius(RADIUS_LG)
				.background(Color::hex("#151519"))
				.border(1.0, Color::hex("#28282E"))
				.opacity(if enabled { 1.0 } else { 0.40 })
		})
		.enabled(move || has_image())
		.cursor(move || if has_image() { CursorShape::Pointer } else { CursorShape::Default })
		.on_click(move |_| {
			if has_image() {
				convert_open.update(|open| *open = !*open);
			}
		}),
	);
	toolbar = toolbar.child(
		Button::new(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.child(Text::new("\u{f125}").style(Style::new().font(icon(11.0)).color(TEXT)))
				.child(Text::new("Capture").style(Style::new().color(TEXT).font(type_title_small()))),
		)
		.style(Style::new().height(PILL_BTN_H).padding(0, CARD_PADDING_COMPACT as u32).radius(RADIUS_LG).background(Color::hex("#151519")).border(1.0, Color::hex("#28282E")))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| capture()),
	);
	toolbar = toolbar.child(
		Button::new(Text::new("Clear").style(Style::new().color(TEXT).font(type_title_small())))
			.style(move || {
				let enabled = has_items();
				Style::new()
					.height(PILL_BTN_H)
					.padding(0, CARD_PADDING_COMPACT as u32)
					.radius(RADIUS_LG)
					.background(Color::hex("#151519"))
					.border(1.0, Color::hex("#28282E"))
					.opacity(if enabled { 1.0 } else { 0.40 })
			})
			.enabled(move || has_items())
			.cursor(move || if has_items() { CursorShape::Pointer } else { CursorShape::Default })
			.on_click(move |_| clear()),
	);

	// One card for a staged file: a thumbnail or icon, name and size. The
	// card holds a reference to the file where it lives — dragging it offers
	// that path, and clicking opens it (or selects it in zip mode). Nothing
	// is copied or deleted.
	let make_card_factory = move || {
		let selected = selected;
		let zip_mode = zip_mode;
		let items = items;
		move |_cx: &Cx, item: Memo<ShelfItem>| {
			let item = item.get();
			let path = item.path.clone();
			let name = item.name.clone();
			let is_zip = item.is_zip;
			let is_image = item.is_image;
			let size = item.size.clone();
			let selected_here = selected.get().iter().any(|p| *p == path);
			let checked = zip_mode.get() && selected_here;
			let thumb = Column::new().child(if is_image {
				Column::new().child(Image::new(PathBuf::from(&path)).style(Style::new().width(126.0).height(92.0).radius(RADIUS_SM)))
			} else {
				Column::new()
					.align(Align::Center)
					.justify(Justify::Center)
					.gap(SPACE_XS as u32)
					.style(Style::new().width(126.0).height(92.0).radius(RADIUS_SM).background(Color::hex("#0B0B0E")).border(1.0, Color::hex("#1E1E24")))
					.child(Text::new(if is_zip { "\u{f187}" } else { "\u{f016}" }).style(Style::new().font(icon(28.0)).color(ACCENT)))
			});
			let path_rm = path.clone();
			let remove_btn = Button::new(
				Text::new("\u{f00d}")
					.style(Style::new().font(icon(9.0)).color(Color::hex("#F87171"))),
			)
			.style(
				Style::new()
					.width(18.0)
					.height(18.0)
					.radius(RADIUS_SM)
					.background(Color::hex("#2E151B"))
					.border(1.0, Color::hex("#F87171")),
			)
			.cursor(CursorShape::Pointer)
			.on_click(move |_| {
				items.set(remove_shelf_path(&path_rm));
				selected.update(|list| list.retain(|p| p != &path_rm));
			});
			let card = Column::new()
				.align(Align::Center)
				.gap(3)
				.style(Style::new().width(150.0).height(168.0).padding(CARD_PADDING_COMPACT as u32, 8).radius(RADIUS_LG).background(if checked { Color::hex("#241E36") } else if selected_here { Color::hex("#1D1A26") } else { Color::hex("#131317") }).border(1.0, if checked || selected_here { ACCENT } else { Color::hex("#222228") }))
				.child(thumb)
				.child(Text::new(name.clone()).elide(Elide::End).style(Style::new().color(Color::hex("#F2F2F7")).font(type_title_small()).width(126.0).text_align(TextAlign::Center)))
				.child(Text::new(size).style(Style::new().color(TEXT_MUTED).font(type_body_small()).width(126.0).text_align(TextAlign::Center)));
			let stacked = Stack::new()
				.style(Style::new().width(150.0).height(168.0))
				.child(card)
				.child(
					Column::new()
						.align(Align::End)
						.justify(Justify::Start)
						.style(Style::new().padding(SPACE_XS as u32, SPACE_XS as u32))
						.child(remove_btn),
				);
			Button::new(stacked)
				.style(Style::new().padding(0, 0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)).grow(1.0))
				.cursor(CursorShape::Pointer)
				.drag_content(Some(DragContent::Uris(vec![path.clone()])))
				.on_click(move |_| {
					if zip_mode.get() {
						selected.update(|list| {
							if let Some(pos) = list.iter().position(|p| *p == path) {
								list.remove(pos);
							} else {
								list.push(path.clone());
							}
						});
					} else {
						selected.set(vec![path.clone()]);
						run(&format!("xdg-open {}", shq(&path)));
					}
				})
		}
	};

	let add_dropped_empty = {
		let items = items;
		move |_cx: &Cx, content: DragContent| {
			eprintln!("[shelf drop] {:?}", content);
			match content {
				DragContent::Uris(uris) => {
					items.set(add_shelf_uris(uris));
				}
				DragContent::Text(text) => {
					items.set(add_shelf_uris(vec![text]));
				}
				_ => {}
			}
		}
	};

	let add_dropped_files = {
		let items = items;
		move |_cx: &Cx, content: DragContent| {
			eprintln!("[shelf drop] {:?}", content);
			match content {
				DragContent::Uris(uris) => {
					items.set(add_shelf_uris(uris));
				}
				DragContent::Text(text) => {
					items.set(add_shelf_uris(vec![text]));
				}
				_ => {}
			}
		}
	};

	let files_container = Column::new()
		.style(Style::new().width(TAB_CONTENT_W).grow(1.0))
		.child(
			Column::new()
				.style(
					Style::new()
						.width(TAB_CONTENT_W)
						.grow(1.0)
						.padding(CARD_PADDING_COMPACT as u32, 8)
						.background(Color::hex("#0E0E11"))
						.border(1.0, Color::hex("#1F1F24"))
						.radius(RADIUS_LG),
				)
				.child(
					Button::new(
						Column::new()
							.align(Align::Center)
							.justify(Justify::Center)
							.gap(8)
							.style(Style::new().width(TAB_CONTENT_W - 2.0 * CARD_PADDING_COMPACT).grow(1.0))
							.child(Text::new("\u{f07c}").style(Style::new().font(icon(18.0)).color(ACCENT)))
							.child(
								Text::new("Drop files here, click + Add to open Files, or Capture a screenshot")
									.style(Style::new().color(TEXT_MUTED).font(text(12.0))),
							),
					)
					.style(Style::new().padding(0, 0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)).grow(1.0).width(TAB_CONTENT_W - 2.0 * CARD_PADDING_COMPACT))
					.cursor(CursorShape::Default)
					.on_drop_content(add_dropped_empty),
				)
				.visible(move || items.get().is_empty()),
		)
		.child(
			Column::new()
				.style(
					Style::new()
						.width(TAB_CONTENT_W)
						.grow(1.0)
						.padding(CARD_PADDING_COMPACT as u32, 8)
						.background(Color::hex("#0E0E11"))
						.border(1.0, Color::hex("#1F1F24"))
						.radius(RADIUS_LG),
				)
				.child(
					Button::new(
						ScrollView::new(
							Row::new()
								.gap(8)
								.align(Align::Start)
								.justify(Justify::Start)
								.wrap(true)
								.children_keyed(
									move || items.get(),
									|item: &ShelfItem| item.path.clone(),
									make_card_factory(),
								),
						)
						.style(Style::new().width(TAB_CONTENT_W - 2.0 * CARD_PADDING_COMPACT).grow(1.0)),
					)
					.style(Style::new().padding(0, 0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)).grow(1.0).width(TAB_CONTENT_W - 2.0 * CARD_PADDING_COMPACT))
					.cursor(CursorShape::Default)
					.on_drop_content(add_dropped_files),
				)
				.visible(move || !items.get().is_empty()),
		);

	Stack::new()
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Column::new()
				.gap(8)
				.style(Style::new().width(EXPANDED_W).height(EXPANDED_H).padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32).padding_bottom(TAB_MARGIN_BOTTOM as u32))
				.child(toolbar)
				.child_when(move || convert_open.get(), convert_dropdown)
				.child(files_container),
		)
}
