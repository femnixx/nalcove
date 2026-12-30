//! Tab 12 — Clipboard. Live clipboard history via `cx.clipboard()`:
//! newly copied text and image entries appear immediately, clicking an
//! entry copies it back (`cx.clipboard().copy(id)`), the search box filters
//! the list live, and `Clear` empties history. History is persisted to
//! `~/.config/notch-niri/clipboard/` so entries survive restarts.

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

const MAX_WORDS: usize = 240;
const MAX_PERSISTED: usize = 200;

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

fn app_config_dir() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var("HOME")
                .map(|h| PathBuf::from(h).join(".config"))
                .unwrap_or_else(|_| std::env::temp_dir())
        })
        .join("notch-niri")
}

fn clip_dir() -> PathBuf {
    let dir = app_config_dir().join("clipboard");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn clip_img_dir() -> PathBuf {
    let dir = app_config_dir().join("clipboard-images");
    let _ = fs::create_dir_all(&dir);
    dir
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum PersistentContent {
    Text(String),
    Image { path: String, file_name: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PersistentEntry {
    id: u64,
    content: PersistentContent,
    timestamp: u64,
}

fn save_entries(entries: &[crabshell::ClipboardEntry]) {
    let dir = clip_dir();
    let img_dir = clip_img_dir();
    let mut persisted: Vec<PersistentEntry> = Vec::new();
    let mut ordered: Vec<&crabshell::ClipboardEntry> = entries.iter().collect();
    while ordered.len() > MAX_PERSISTED {
        ordered.pop();
    }
    for entry in ordered {
        let content = match &entry.content {
            ClipboardContent::Text(text) => PersistentContent::Text(text.clone()),
            ClipboardContent::Image(path) => {
                let file_name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| format!("{}.png", entry.id));
                let dest = img_dir.join(&file_name);
                if let Ok(bytes) = fs::read(path) {
                    let _ = fs::write(&dest, &bytes);
                }
                PersistentContent::Image {
                    path: dest.to_string_lossy().to_string(),
                    file_name,
                }
            }
            _ => continue,
        };
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        persisted.push(PersistentEntry {
            id: entry.id,
            content,
            timestamp,
        });
    }
    if let Ok(json) = serde_json::to_string_pretty(&persisted) {
        let _ = fs::write(dir.join("history.json"), json);
    }
}

fn load_entries() -> Vec<PersistentEntry> {
    let path = clip_dir().join("history.json");
    let data = match fs::read_to_string(&path) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    serde_json::from_str(&data).unwrap_or_default()
}

fn now_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn persistent_content(entry: &crabshell::ClipboardEntry) -> Option<PersistentContent> {
    match &entry.content {
        ClipboardContent::Text(text) => Some(PersistentContent::Text(text.clone())),
        ClipboardContent::Image(path) => {
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("{}.png", entry.id));
            let dest = clip_img_dir().join(&file_name);
            if let Ok(bytes) = fs::read(path) {
                let _ = fs::write(&dest, &bytes);
            }
            Some(PersistentContent::Image {
                path: dest.to_string_lossy().to_string(),
                file_name,
            })
        }
        _ => None,
    }
}

fn cap_history(entries: &mut Vec<PersistentEntry>) {
    while entries.len() > MAX_PERSISTED {
        entries.pop();
    }
}

fn merge_persistent(
    live: &[crabshell::ClipboardEntry],
    restored: &[PersistentEntry],
) -> Vec<PersistentEntry> {
    let mut merged: Vec<PersistentEntry> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    let mut restored_only: Vec<PersistentEntry> = Vec::new();
    for entry in live.iter().rev() {
        if !seen.insert(entry.id) {
            continue;
        }
        if let Some(existing) = restored.iter().find(|r| r.id == entry.id) {
            merged.insert(0, existing.clone());
        } else if let Some(content) = persistent_content(entry) {
            merged.insert(
                0,
                PersistentEntry {
                    id: entry.id,
                    content,
                    timestamp: now_timestamp(),
                },
            );
        }
    }
    for entry in restored {
        if !seen.contains(&entry.id) {
            seen.insert(entry.id);
            restored_only.push(entry.clone());
        }
    }
    restored_only.sort_by(|a, b| b.id.cmp(&a.id));
    merged.extend(restored_only);
    cap_history(&mut merged);
    merged
}

#[derive(Clone, PartialEq)]
struct Clip {
    id: u64,
    preview: String,
    is_image: bool,
    image_path: Option<PathBuf>,
    restored: bool,
}

pub fn clipboard_tab(
    cx: &Cx,
    ocr_texts: Signal<HashMap<u64, String>>,
    theme: Memo<Theme>,
    layout: TabLayout,
) -> Column {
    let clipboard = cx.clipboard();
    let search = cx.signal(String::new());

    // Persistent history restored from disk, survives restarts.
    let persistent_history = cx.signal(load_entries());

    // Persist live history changes to disk.
    let clipboard_for_persist = clipboard.clone();
    cx.effect(move || {
        let entries = clipboard_for_persist.history().get();
        save_entries(&entries);
    });

    let clipboard_for_seed = clipboard.clone();
    cx.effect(move || {
        let live = clipboard_for_seed.history().get();
        let restored = persistent_history.get_untracked();
        let merged = merge_persistent(&live, &restored);
        if merged != restored {
            persistent_history.set(merged);
        }
    });

    let history = cx.memo(move || {
        let entries = clipboard.history().get();
        let s = search.get();
        let ocr = ocr_texts.get();
        let mut result: Vec<Clip> = Vec::new();
        for entry in entries.iter() {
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
                    restored: false,
                });
            }
        }
        // Append restored entries that aren't already in the live history.
        let live_ids: HashMap<u64, bool> = entries.iter().map(|e| (e.id, true)).collect();
        for pe in persistent_history.get().iter() {
            if live_ids.contains_key(&pe.id) {
                continue;
            }
            let preview = match &pe.content {
                PersistentContent::Text(text) => cap_words(text, MAX_WORDS),
                PersistentContent::Image { file_name, .. } => {
                    format!("[image] {}", file_name)
                }
            };
            if s.is_empty() || preview.to_lowercase().contains(&s.to_lowercase()) {
                result.push(Clip {
                    id: pe.id,
                    preview,
                    is_image: matches!(&pe.content, PersistentContent::Image { .. }),
                    image_path: match &pe.content {
                        PersistentContent::Image { path, .. } => Some(PathBuf::from(path)),
                        _ => None,
                    },
                    restored: true,
                });
            }
        }
        result
    });

    let copy_clip = move |id: u64, is_restored: bool, text: Option<String>| {
        if is_restored {
            // Restored entries aren't in crabshell's live history; copy text directly.
            if let Some(text) = text {
                clipboard.set_text(text);
            }
            return;
        }
        clipboard.copy(id);
    };

    let delete_clip = move |id: u64| {
        clipboard.remove(id);
    };

    let wipe_all = move || {
        clipboard.clear_history();
        persistent_history.set(Vec::new());
        let _ = fs::remove_file(clip_dir().join("history.json"));
    };

    let icon_glyph = |is_image: bool| {
        if is_image { "image" } else { "content_paste" }
    };

    let make_clip_row = move |clip: Clip| -> Column {
        let id_copy = clip.id;
        let id_del = clip.id;
        let preview = clip.preview.clone();
        let is_image = clip.is_image;
        let image_path = clip.image_path.clone();
        let restored = clip.restored;

        let text_content = if !is_image {
            Some(preview.clone())
        } else {
            None
        };

        let icon_bg = if is_image {
            theme.get().palette.accent
        } else {
            theme.get().palette.surface_alt
        };
        let icon_color = if is_image {
            theme.get().on_accent()
        } else {
            theme.get().palette.accent
        };

        let icon_col = match image_path {
            Some(ref path) => Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .width(36.0)
                        .height(36.0)
                        .radius(RADIUS_SM)
                        .background(theme.get().surface_container_high())
                        .clip(true),
                )
                .child(
                    Image::new(path.clone())
                        .fit(Fit::Cover)
                        .style(Style::new().width(36.0).height(36.0)),
                ),
            None => Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .width(28.0)
                        .height(28.0)
                        .radius(RADIUS_SM)
                        .background(icon_bg),
                )
                .child(
                    Text::glyph(icon_glyph(is_image))
                        .style(Style::new().font(icon(14.0)).color(icon_color)),
                ),
        };

        let text_col = Column::new()
            .align(Align::Start)
            .gap(0)
            .style(Style::new().grow(1.0))
            .child(m3_row_title(theme, preview).elide(Elide::End))
            .child(m3_subtitle(
                theme,
                if restored {
                    "Restored"
                } else if is_image {
                    "Image"
                } else {
                    "Text"
                },
            ));

        let copy_btn = Button::new(crate::ui::icon_text_fn(
            move || crate::icons::Icon::Settings,
            move || false,
            move || theme.get().palette.text_muted,
            12.0,
        ))
        .style(
            Style::new()
                .width(24.0)
                .height(24.0)
                .radius(RADIUS_MD)
                .background(Color::rgba(0, 0, 0, 0)),
        )
        .hover_style(
            Style::new()
                .background(theme.get().palette.surface_alt)
                .color(theme.get().palette.accent),
        )
        .cursor(CursorShape::Pointer)
        .on_click(move |_| copy_clip(id_copy, restored, text_content.clone()));

        let del_btn = Button::new(crate::ui::icon_text_fn(
            move || crate::icons::Icon::Settings,
            move || false,
            move || theme.get().palette.text_muted,
            12.0,
        ))
        .style(
            Style::new()
                .width(24.0)
                .height(24.0)
                .radius(RADIUS_MD)
                .background(Color::rgba(0, 0, 0, 0)),
        )
        .hover_style(
            Style::new()
                .background(Color::rgba(
                    theme.get().palette.danger.r,
                    theme.get().palette.danger.g,
                    theme.get().palette.danger.b,
                    0x3B,
                ))
                .color(theme.get().palette.danger),
        )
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
                    .width(layout.content_width - 32.0)
                    .background(theme.get().palette.surface_alt)
                    .border(1.0, theme.get().palette.border)
                    .radius(RADIUS_LG),
            )
            .padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
            .gap(8)
            .child(row)
    };

    let list_view = Column::new()
        .gap(4)
        .style(Style::new().grow(1.0))
        .children_keyed(
            move || history.get(),
            |c| format!("{}:{}", if c.restored { "r" } else { "l" }, c.id),
            move |_cx, clip| {
                let c = clip.get();
                make_clip_row(c.clone())
            },
        )
        .child(
            m3_subtitle(
                theme,
                "Clipboard history is empty — copy text or an image to test",
            )
            .visible(move || history.get().is_empty()),
        );

    let clear_btn = Button::new(
        Text::new("Clear").style(
            Style::new()
                .color(theme.get().palette.danger)
                .font(type_title_small()),
        ),
    )
    .style(
        Style::new()
            .grow(1.0)
            .height(40.0)
            .radius(RADIUS_SM)
            .background(theme.get().surface_container_high())
            .color(theme.get().palette.text),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |_| wipe_all());

    let search_row = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(
            Style::new()
                .height(40.0)
                .radius(RADIUS_MD)
                .background(theme.get().surface_container_high())
                .padding(0, CARD_PADDING_COMPACT as u32),
        )
        .child(crate::ui::icon_text_fn(
            move || crate::icons::Icon::Settings,
            move || false,
            move || theme.get().palette.text_muted,
            12.0,
        ))
        .child(
            TextInput::new(search.clone())
                .placeholder("Search clips…")
                .style(
                    Style::new()
                        .grow(1.0)
                        .color(theme.get().palette.text)
                        .font(type_body_medium())
                        .background(Color::rgba(0, 0, 0, 0))
                        .border(1.0, Color::rgba(0, 0, 0, 0)),
                ),
        );

    Column::new()
        .padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
        .gap(PANE_GAP as u32)
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height)
                .color(theme.get().palette.text),
        )
        .child(search_row)
        .child(
            ScrollView::new(list_view)
                .style(Style::new().height(layout.content_height - 92.0).grow(1.0)),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Start)
                .style(Style::new().height(40.0))
                .child(clear_btn),
        )
}
