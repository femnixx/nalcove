//! Tab 12 — Clipboard. Live clipboard history via `cx.clipboard()`:
//! newly copied text and image entries appear immediately, clicking an
//! entry copies it back (`cx.clipboard().copy(id)`), the search box filters
//! the list live, and `Clear` empties history. No session-lock APIs.

use crabshell::prelude::*;
use crate::theme::*;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, PartialEq)]
struct Clip {
	id: u64,
	preview: String,
	is_image: bool,
	image_path: Option<PathBuf>,
}

pub fn clipboard_tab(cx: &Cx) -> Column {
	let clipboard = cx.clipboard();
	let search = cx.signal(String::new());
	let ocr_texts = cx.signal(HashMap::<u64, String>::new());

	// OCR newly copied images with tesseract so they become searchable and
	// show extracted text instead of just "[image]". Runs once per image.
	cx.effect(move || {
		let entries = clipboard.history().get();
		let ocr = ocr_texts.get();
		let needs_ocr = entries.iter().any(|e| {
			matches!(e.content, ClipboardContent::Image(_)) && !ocr.contains_key(&e.id)
		});
		if !needs_ocr {
			return;
		}
		let mut updates = HashMap::new();
		for entry in entries.iter() {
			if let ClipboardContent::Image(path) = &entry.content {
				if !ocr.contains_key(&entry.id) {
					if let Ok(output) = std::process::Command::new("tesseract")
						.arg(path)
						.arg("stdout")
						.output()
					{
						let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
						if !text.is_empty() {
							updates.insert(entry.id, text);
						}
					}
				}
			}
		}
		if !updates.is_empty() {
			ocr_texts.update(|map| {
				for (id, text) in updates {
					map.insert(id, text);
				}
			});
		}
	});

	let history = cx.memo(move || {
		let entries = clipboard.history().get();
		let s = search.get();
		let ocr = ocr_texts.get();
		let mut result: Vec<Clip> = Vec::new();
		for entry in entries.iter().rev() {
			let preview = match &entry.content {
				ClipboardContent::Text(text) => {
					let t: String = text.chars().take(48).collect();
					if text.len() > 48 { format!("{t}…") } else { t }
				}
				ClipboardContent::Image(_) => ocr
					.get(&entry.id)
					.cloned()
					.unwrap_or_else(|| "[image]".to_string()),
				_ => "[item]".to_string(),
			};
			let ocr_text = ocr.get(&entry.id).cloned().unwrap_or_default();
			if s.is_empty()
				|| preview.to_lowercase().contains(&s.to_lowercase())
				|| ocr_text.to_lowercase().contains(&s.to_lowercase())
			{
				result.push(Clip {
					id: entry.id,
					preview,
					is_image: matches!(entry.content, ClipboardContent::Image(_)),
					image_path: match &entry.content {
						ClipboardContent::Image(path) => Some(path.clone()),
						_ => None,
					},
				});
			}
		}
		result
	});

	let copy_clip = move |id: u64| {
		clipboard.copy(id);
	};

	let delete_clip = move |id: u64| {
		clipboard.remove(id);
	};

	let wipe_all = move || {
		clipboard.clear_history();
	};

	let icon_glyph = |is_image: bool| {
		if is_image {
			"\u{f03e}"
		} else {
			"\u{f0f6}"
		}
	};

	let make_clip_row = move |clip: Clip| -> Column {
		let id_copy = clip.id;
		let id_del = clip.id;
		let preview = clip.preview.clone();
		let is_image = clip.is_image;
		let image_path = clip.image_path.clone();

		let icon_bg = if is_image { ACCENT } else { Color::hex("#1E1E24") };
		let icon_color = if is_image { Color::hex("#050505") } else { ACCENT };

		let icon_col = match image_path {
			Some(ref path) => {
				Column::new()
					.align(Align::Center)
					.justify(Justify::Center)
					.style(Style::new().width(36.0).height(36.0).radius(RADIUS_SM).background(Color::hex("#101014")).border(1.0, RIM_LIGHT).clip(true))
					.child(Image::new(path.clone()).fit(Fit::Cover).style(Style::new().width(36.0).height(36.0)))
			}
			None => {
				Column::new()
					.align(Align::Center)
					.justify(Justify::Center)
					.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(icon_bg))
					.child(Text::glyph(icon_glyph(is_image)).style(
						Style::new().font(icon(14.0)).color(icon_color),
					))
			}
		};

		let text_col = Column::new()
			.align(Align::Start)
			.gap(0)
			.style(Style::new().grow(1.0))
			.child(
				Text::new(preview).elide(Elide::End).style(
					Style::new().color(TEXT).font(type_title_small()),
				),
			)
			.child(
				Text::new(if is_image { "Image" } else { "Text" }).style(
					Style::new().color(TEXT_DIM).font(type_label_small()),
				),
			);

		let copy_btn = Button::new(Text::glyph("\u{f0c5}").style(
			Style::new().font(icon(12.0)).color(TEXT_MUTED),
		))
		.style(Style::new().width(24.0).height(24.0).radius(RADIUS_MD).background(Color::hex("#00000000")))
		.hover_style(Style::new().background(Color::hex("#1A1A20")).color(ACCENT))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| copy_clip(id_copy));

		let del_btn = Button::new(Text::glyph("\u{f1f8}").style(
			Style::new().font(icon(12.0)).color(TEXT_MUTED),
		))
		.style(Style::new().width(24.0).height(24.0).radius(RADIUS_MD).background(Color::hex("#00000000")))
		.hover_style(Style::new().background(Color::hex("#2E151B")).color(Color::hex("#F87171")))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| delete_clip(id_del));

		let row = Row::new()
			.gap(PANE_GAP as u32)
			.align(Align::Center)
			.style(Style::new().height(34.0))
			.child(icon_col)
			.child(text_col)
			.child(copy_btn)
			.child(del_btn);

		Column::new()
			.style(
				Style::new()
					.width(EXPANDED_W - 32.0)
					.background(CARD_LIFT)
					.border(1.0, CARD_BORDER)
					.radius(RADIUS_MD),
			)
			.padding(SPACE_SM as u32, SPACE_SM as u32)
			.gap(8)
			.child(row)
	};

	let list_view = Column::new()
		.gap(4)
		.style(Style::new().grow(1.0))
		.children_keyed(
			move || history.get(),
			|c| c.id.to_string(),
			move |_cx, clip| {
				let c = clip.get();
				make_clip_row(c.clone())
			},
		)
		.child(
			Text::new("Clipboard history is empty — copy text or an image to test")
				.style(Style::new().color(TEXT_MUTED).font(type_body_medium()))
				.visible(move || history.get().is_empty()),
		);

	let clear_btn = Button::new(Text::new("Clear").style(
		Style::new().color(Color::hex("#F87171")).font(type_title_small()),
	))
	.style(Style::new().grow(1.0).height(40.0).radius(RADIUS_SM).background(CARD_LIFT).border(1.0, CARD_BORDER))
	.cursor(CursorShape::Pointer)
	.on_click(move |_| wipe_all());

	let search_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().height(40.0).radius(RADIUS_MD).background(Color::hex("#151519")).border(1.0, Color::hex("#2C2C33")).padding(0, CARD_PADDING_COMPACT as u32))
		.child(Text::glyph("\u{f002}").style(Style::new().font(icon(12.0)).color(TEXT_MUTED)))
		.child(
			TextInput::new(search.clone())
				.placeholder("Search clips…")
				.style(
					Style::new()
						.grow(1.0)
						.color(TEXT)
						.font(type_body_medium())
						.background(Color::hex("#00000000"))
						.border(1.0, Color::hex("#00000000")),
				),
		);

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(search_row)
		.child(
			ScrollView::new(list_view).style(Style::new().height(EXPANDED_H - 92.0).grow(1.0)),
		)
		.child(
			Row::new()
				.gap(8)
				.align(Align::Start)
				.style(Style::new().height(40.0))
				.child(clear_btn),
		)
}
