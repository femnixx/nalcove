//! Tab 12 — Clipboard. Live clipboard history via `cx.clipboard()`:
//! newly copied text and image entries appear immediately, clicking an
//! entry copies it back (`cx.clipboard().copy(id)`), the search box filters
//! the list live, and `Clear` empties history. No session-lock APIs.

use crabshell::prelude::*;
use crate::theme::*;
use std::collections::HashMap;
use std::path::PathBuf;

const MAX_WORDS: usize = 240;

fn cap_words(text: &str, max: usize) -> String {
	let mut out = String::new();
	let mut count = 0;
	let mut truncated = false;
	for word in text.split_whitespace() {
		if count == max {
			truncated = true;
			break;
		}
		if count > 0 {
			out.push(' ');
		}
		out.push_str(word);
		count += 1;
	}
	if truncated {
		out.push('…');
	}
	out
}

#[derive(Clone, PartialEq)]
struct Clip {
	id: u64,
	preview: String,
	is_image: bool,
	image_path: Option<PathBuf>,
}

pub fn clipboard_tab(
	cx: &Cx,
	ocr_texts: Signal<HashMap<u64, String>>,
	theme: Signal<Theme>,
) -> Column {
	let clipboard = cx.clipboard();
	let search = cx.signal(String::new());

	let history = cx.memo(move || {
		let entries = clipboard.history().get();
		let s = search.get();
		let ocr = ocr_texts.get();
		let mut result: Vec<Clip> = Vec::new();
		for entry in entries.iter().rev() {
			let ocr_text = ocr
				.get(&entry.id)
				.map(|text| cap_words(text, MAX_WORDS))
				.filter(|text| !text.is_empty())
				.unwrap_or_default();
			let preview = match &entry.content {
				ClipboardContent::Text(text) => cap_words(text, MAX_WORDS),
				ClipboardContent::Image(_) => {
					if ocr_text.is_empty() {
						"[image]".to_string()
					} else {
						ocr_text.clone()
					}
				}
				_ => "[item]".to_string(),
			};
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

		let icon_bg = if is_image { theme.get().palette.accent } else { theme.get().palette.surface_alt };
		let icon_color = if is_image { theme.get().on_accent() } else { theme.get().palette.accent };

		let icon_col = match image_path {
			Some(ref path) => {
				Column::new()
					.align(Align::Center)
					.justify(Justify::Center)
					.style(Style::new().width(36.0).height(36.0).radius(RADIUS_SM).background(theme.get().palette.surface_alt).border(1.0, theme.get().palette.border).clip(true))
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
					Style::new().color(theme.get().palette.text).font(type_title_small()),
				),
			)
			.child(
				Text::new(if is_image { "Image" } else { "Text" }).style(
					Style::new().color(theme.get().palette.text_muted).font(type_label_small()),
				),
			);

		let copy_btn = Button::new(Text::glyph("\u{f0c5}").style(
			Style::new().font(icon(12.0)).color(theme.get().palette.text_muted),
		))
		.style(Style::new().width(24.0).height(24.0).radius(RADIUS_MD).background(Color::hex("#00000000")))
		.hover_style(Style::new().background(theme.get().palette.surface_alt).color(theme.get().palette.accent))
		.cursor(CursorShape::Pointer)
		.on_click(move |_| copy_clip(id_copy));

		let del_btn = Button::new(Text::glyph("\u{f1f8}").style(
			Style::new().font(icon(12.0)).color(theme.get().palette.text_muted),
		))
		.style(Style::new().width(24.0).height(24.0).radius(RADIUS_MD).background(Color::hex("#00000000")))
		.hover_style(Style::new().background(Color::rgba(theme.get().palette.danger.r, theme.get().palette.danger.g, theme.get().palette.danger.b, 0x3B)).color(theme.get().palette.danger))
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
					.background(theme.get().palette.surface_alt)
					.border(1.0, theme.get().palette.border)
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
				.style(Style::new().color(theme.get().palette.text_muted).font(type_body_medium()))
				.visible(move || history.get().is_empty()),
		);

	let clear_btn = Button::new(Text::new("Clear").style(
		Style::new().color(theme.get().palette.danger).font(type_title_small()),
	))
	.style(Style::new().grow(1.0).height(40.0).radius(RADIUS_SM).background(theme.get().palette.surface_alt).border(1.0, theme.get().palette.border).color(theme.get().palette.text))
	.cursor(CursorShape::Pointer)
	.on_click(move |_| wipe_all());

	let search_row = Row::new()
		.gap(8)
		.align(Align::Center)
		.style(Style::new().height(40.0).radius(RADIUS_MD).background(theme.get().palette.surface_alt).border(1.0, theme.get().palette.border).padding(0, CARD_PADDING_COMPACT as u32))
		.child(Text::glyph("\u{f002}").style(Style::new().font(icon(12.0)).color(theme.get().palette.text_muted)))
		.child(
			TextInput::new(search.clone())
				.placeholder("Search clips…")
				.style(
					Style::new()
						.grow(1.0)
						.color(theme.get().palette.text)
						.font(type_body_medium())
						.background(Color::hex("#00000000"))
						.border(1.0, Color::hex("#00000000")),
				),
		);

	Column::new()
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H).color(theme.get().palette.text))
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
