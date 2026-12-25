//! Tab 4 — Notes. Full-width quick-add input over stacked note rows, each
//! with a lavender pill toggle, copy, and trash. Ported from `NotesTab.qml`.

use crabshell::prelude::*;
use crate::tabs::{notes_path, small_icon_button};
use crate::theme::*;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PICK_IMAGE_SCRIPT: &str = include_str!("../pick_image.py");

#[derive(Clone, PartialEq)]
struct Note {
	id: u64,
	text: String,
	done: bool,
}

fn parse_notes(raw: &str, next_id: &mut u64) -> Vec<Note> {
	raw.lines()
		.filter(|l| !l.trim().is_empty())
		.map(|line| {
			let (done, text) = match line.strip_prefix("! ") {
				Some(t) => (true, t.to_string()),
				None => (false, line.to_string()),
			};
			let id = *next_id;
			*next_id += 1;
			Note { id, text, done }
		})
		.collect()
}

fn render_notes(notes: &[Note]) -> String {
	notes
		.iter()
		.map(|n| if n.done { format!("! {}", n.text) } else { n.text.clone() })
		.collect::<Vec<_>>()
		.join("\n")
}

fn toggle_switch(
	done: impl Fn() -> bool + Copy + 'static,
	on_click: impl Fn() + 'static + Clone,
) -> Button {
	Button::new(
		Stack::new()
			.style(Style::new().width(42.0).height(22.0))
			.child(
				Column::new()
					.style(move || {
						Style::new()
							.left(if done() { 23.0 } else { 3.0 })
							.top(3.0)
							.width(16.0)
							.height(16.0)
							.radius(RADIUS_SM)
							.background(Color::hex("#FFFFFF"))
					}),
			),
	)
	.style(move || {
		let on = done();
		Style::new()
			.width(42.0)
			.height(22.0)
			.radius(RADIUS_MD)
			.background(if on { ACCENT } else { Color::hex("#2A2A32") })
			.border(1.0, if on { ACCENT } else { Color::hex("#3A3A42") })
	})
	.cursor(CursorShape::Pointer)
	.on_click(move |_| on_click())
}

fn note_image(body: &str) -> Option<String> {
	if let Some(rest) = body.strip_prefix("img:") {
		let path = rest.split('|').next().unwrap_or(rest).trim();
		if path.is_empty() { None } else { Some(path.to_string()) }
	} else {
		None
	}
}

fn note_text(body: &str) -> String {
	if let Some(rest) = body.strip_prefix("img:") {
		if let Some(idx) = rest.find('|') {
			rest[idx + 1..].trim().to_string()
		} else {
			String::new()
		}
	} else {
		body.to_string()
	}
}

fn pick_image() -> String {
	match std::process::Command::new("python3")
		.arg(PICK_IMAGE_SCRIPT_PATH)
		.output()
	{
		Ok(output) if output.status.success() => {
			String::from_utf8_lossy(&output.stdout).trim().to_string()
		}
		Ok(output) if output.status.code() == Some(3) => String::new(),
		_ => pick_image_terminal(),
	}
}

fn pick_image_terminal() -> String {
	let _ = std::fs::write("/tmp/nalcove_imgpick", "");
	let _ = std::process::Command::new("alacritty")
		.args(["-e", "sh", "-c", "find \"$HOME\" -type f \\( -iname '*.png' -o -iname '*.jpg' -o -iname '*.jpeg' -o -iname '*.webp' -o -iname '*.gif' \\) 2>/dev/null | fzf > /tmp/nalcove_imgpick"])
		.output();
	std::fs::read_to_string("/tmp/nalcove_imgpick")
		.map(|s| s.trim().to_string())
		.unwrap_or_default()
}

const PICK_IMAGE_SCRIPT_PATH: &str = "/tmp/nalcove_imgpick.py";

pub fn notes_tab(cx: &Cx) -> Column {
	let path = notes_path();
	let raw = std::fs::read_to_string(&path).unwrap_or_default();
	let mut next_id = 1u64;
	let initial = parse_notes(&raw, &mut next_id);
	let notes = cx.signal(initial);
	let next_id = cx.signal(next_id);

	// Persist on every change.
	let write_path = path.clone();
	cx.effect(move || {
		let _ = std::fs::write(&write_path, render_notes(&notes.get()));
	});

	let input = cx.signal(String::new());
	crate::notch::track_text(cx, input.clone());
	let picked_image = cx.signal(Option::<String>::None);
	let picking = cx.signal(false);
	let pick_slot: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
	let poll_timer: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
	let confirm_clear = cx.signal(false);
	let add_note = {
		let notes = notes;
		let next_id = next_id;
		move |_cx: &Cx, text: &str| {
			let text = text.trim().to_string();
			if text.is_empty() {
				return;
			}
			let id = next_id.get();
			next_id.set(id + 1);
			notes.update(|v| v.push(Note { id, text, done: false }));
		}
	};

	let build_list = move || {
		Column::new()
			.gap(8)
			.style(Style::new().width(EXPANDED_W - 32.0))
			.children_keyed(
			move || notes.get(),
			|n| n.id,
			move |_cx, note| {
				let id = note.get().id;
				let body = note.get().text.clone();
				let notes = notes;
				let expanded = _cx.signal(false);
				let toggle_done = move || {
					let next = !note.get().done;
					notes.update(|v| {
						if let Some(n) = v.iter_mut().find(|n| n.id == id) {
							n.done = next;
						}
					});
				};
				let copy_text = body.clone();
				let copy = move || {
					let _ = std::process::Command::new("wl-copy")
						.arg(&copy_text)
						.spawn();
				};
				let trash = move || {
					notes.update(|v| v.retain(|n| n.id != id));
				};
				let is_image = body.starts_with("img:");
				let image_path = note_image(&body).unwrap_or_default();
				let display_text = note_text(&body);
				let display_text_cond = display_text.clone();
				let body_expanded = body.clone();
				let expanded_has_image = note_image(&body_expanded).is_some();
				let expanded_image_path = note_image(&body_expanded).unwrap_or_default();
				let expanded_text = note_text(&body_expanded);
				let expanded_has_text = !expanded_text.is_empty();
				Column::new()
					.gap(4)
					.style(Style::new().grow(0.0))
.child(
						Button::new(
							Row::new()
								.gap(8)
								.align(Align::Center)
								.style(
									Style::new()
										.height(40.0)
										.padding(0, CARD_PADDING_COMPACT as u32)
										.background(CARD_LIFT)
										.border(1.0, CARD_BORDER)
										.radius(RADIUS_MD)
										.grow(1.0),
								)
								.child_when(
									move || is_image,
									move |_cx| {
										Image::new(std::path::PathBuf::from(&image_path))
											.fit(Fit::Cover)
											.style(Style::new().width(48.0).height(32.0).radius(RADIUS_XS))
									},
								)
								.child_when(
									move || is_image && !display_text_cond.is_empty(),
									move |_cx| {
										let t = display_text.clone();
										Text::new(move || t.clone())
											.elide(Elide::End)
											.style(move || {
												Style::new()
													.color(if note.get().done { TEXT_DIM } else { TEXT })
													.font(crate::theme::type_body_medium())
													.strikethrough(note.get().done)
											})
									},
								)
								.child_when(
									move || !is_image,
									move |_cx| {
										let body_for_text = body.clone();
										Text::new(move || body_for_text.clone())
											.elide(Elide::End)
											.style(move || {
												Style::new()
													.color(if note.get().done { TEXT_DIM } else { TEXT })
													.font(crate::theme::type_body_medium())
													.strikethrough(note.get().done)
											})
									},
								)
								.child(Spacer::new().style(Style::new().grow(1.0)))
								.child(
									Row::new()
										.gap(8)
										.align(Align::Center)
										.child(small_icon_button("\u{f0c5}", copy))
										.child(small_icon_button("\u{f1f8}", trash))
										.child(toggle_switch(move || note.get().done, toggle_done)),
								),
						)
						.style(Style::new().padding(0, 0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)).grow(1.0))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| expanded.update(|v| *v = !*v)),
					)
					.child_when(
						move || expanded.get(),
						move |_cx| {
							let img = expanded_image_path.clone();
							let txt = expanded_text.clone();
							Column::new()
								.padding(CARD_PADDING_COMPACT as u32, CARD_PADDING as u32)
								.style(
									Style::new()
										.background(CARD_LIFT)
										.border(1.0, CARD_BORDER)
										.radius(RADIUS_MD),
								)
								.child_when(
									move || expanded_has_image,
									move |_cx| {
										Image::new(std::path::PathBuf::from(&img))
											.fit(Fit::Contain)
											.style(Style::new().width(TAB_CONTENT_W - 2.0 * SPACE_XL).height(120.0).radius(RADIUS_SM))
									},
								)
								.child_when(
									move || expanded_has_text,
									move |_cx| {
										Text::new(txt.clone()).style(Style::new().color(TEXT).font(crate::theme::type_body_medium()))
									},
								)
						},
					)
			},
		)
	};

	Column::new()
		.align(Align::Start)
		.justify(Justify::Start)
		.gap(8)
		.padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H).grow(1.0))
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().width(EXPANDED_W - 32.0))
				.child_when(
					move || picked_image.get().is_some(),
					move |_cx| {
						let img = picked_image.get().unwrap_or_default();
						Image::new(std::path::PathBuf::from(&img))
							.fit(Fit::Cover)
							.style(Style::new().width(34.0).height(30.0).radius(RADIUS_XS))
					},
				)
				.child_when(
					move || picked_image.get().is_some(),
					move |_cx| {
						Column::new().style(Style::new().width(1.0).height(28.0).background(INPUT_BORDER))
					},
				)
				.child(
					TextInput::new(input)
						.placeholder("Jot something down and press Enter...")
						.style(
							Style::new()
								.height(INPUT_H)
								.padding_left(12)
								.background(INPUT_BG)
								.border(1.0, INPUT_BORDER)
								.radius(RADIUS_MD)
								.color(TEXT)
								.font(type_body_medium())
								.grow(1.0),
						)
						.on_accept(move |cx, text| {
							let text = text.trim().to_string();
							let img = picked_image.get();
							let combined = match img {
								Some(p) if !text.is_empty() => format!("img:{}|{}", p, text),
								Some(p) => format!("img:{}", p),
								None if !text.is_empty() => text,
								None => {
									input.set(String::new());
									return;
								}
							};
							add_note(cx, &combined);
							picked_image.set(None);
							input.set(String::new());
						}),
				)
				.child(
					Button::new(Text::new("\u{f03e}").style(Style::new().font(icon(12.0)).color(TEXT)))
						.style(Style::new().width(38.0).height(INPUT_H).radius(RADIUS_MD).background(INPUT_BG).border(1.0, INPUT_BORDER))
						.cursor(CursorShape::Pointer)
						.on_click(move |cx| {
							if picking.get() {
								return;
							}
							picking.set(true);
							let _ = std::fs::write(PICK_IMAGE_SCRIPT_PATH, PICK_IMAGE_SCRIPT);
							let slot = pick_slot.clone();
							std::thread::spawn(move || {
								let result = pick_image();
								if let Ok(mut slot) = slot.lock() {
									*slot = Some(result);
								}
							});
							let slot_poll = pick_slot.clone();
							let picking_poll = picking.clone();
							let picked_poll = picked_image.clone();
							let poll_timer_poll = poll_timer.clone();
							let timer = cx.interval(Duration::from_millis(100), move || {
								let result = slot_poll.lock().ok().and_then(|mut slot| slot.take());
								if let Some(result) = result {
									picking_poll.set(false);
									if !result.is_empty() {
										picked_poll.set(Some(result));
									}
									if let Some(timer) = poll_timer_poll.borrow().as_ref() {
										timer.stop();
									}
									*poll_timer_poll.borrow_mut() = None;
								}
							});
							*poll_timer.borrow_mut() = Some(timer);
						}),
				)
				.child(
					Button::new(Text::new(move || if confirm_clear.get() { "Confirm?" } else { "\u{f1f8}" }.to_string()).style(move || {
							if confirm_clear.get() {
								Style::new().font(type_body_small()).color(Color::hex("#F87171"))
							} else {
								Style::new().font(icon(12.0)).color(TEXT)
							}
						}))
						.style(move || {
							Style::new()
								.width(if confirm_clear.get() { 70.0 } else { 38.0 })
								.height(INPUT_H)
								.radius(RADIUS_MD)
								.background(if confirm_clear.get() { Color::hex("#2E151B") } else { INPUT_BG })
								.border(1.0, if confirm_clear.get() { Color::hex("#F87171") } else { INPUT_BORDER })
						})
						.cursor(CursorShape::Pointer)
						.on_click(move |_| {
							if confirm_clear.get() {
								notes.set(Vec::new());
								confirm_clear.set(false);
							} else {
								confirm_clear.set(true);
							}
						}),
				),
		)
		.child_when(
			move || notes.get().is_empty(),
			move |_cx| {
				Column::new()
					.style(Style::new().grow(1.0).width(EXPANDED_W - 32.0))
					.align(Align::Center)
					.justify(Justify::Center)
					.child(
						Text::new("No notes yet")
							.style(Style::new().color(TEXT_MUTED).font(text(18.0))),
					)
			},
		)
		.child_when(
			move || !notes.get().is_empty(),
			move |_cx| {
				ScrollView::new(build_list())
					.style(Style::new().grow(1.0))
					.scroll_bar(Style::new().width(6.0).radius(RADIUS_XS).background(RIM_LIGHT))
			},
		)
}
