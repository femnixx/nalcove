//! Tab 3 — Shelf. Staged files with quick actions ported from
//! `ShelfTab.qml`: Add, Zip/multi-select, Unzip, Convert, Capture and
//! Clear, over the shared shelf manifest. Items are pure path references
//! persisted to `~/.local/share/nalcove-shelf.json`, shared with the Tray
//! peek so nothing is copied or deleted on disk. `~/Downloads` remains the
//! default output directory for new `.zip` archives and `Capture`
//! screenshots, which are auto-staged as references.

use crate::shelf_store::*;
use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;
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
        shq(path),
        shq(&out),
        shq(path),
        shq(&out),
        shq(path),
        shq(&out)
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

fn select_shelf_index(
    items: Signal<Vec<ShelfItem>>,
    selected_index: Signal<usize>,
    selected_path: Signal<String>,
    selected: Signal<Vec<String>>,
    zip_mode: Signal<bool>,
    idx: usize,
) {
    let list = items.get();
    let Some(item) = list.get(idx) else { return };
    selected_index.set(idx);
    selected_path.set(item.path.clone());
    if !zip_mode.get() {
        selected.set(vec![item.path.clone()]);
    }
}

fn select_first_shelf(
    items: Signal<Vec<ShelfItem>>,
    selected_index: Signal<usize>,
    selected_path: Signal<String>,
    selected: Signal<Vec<String>>,
    zip_mode: Signal<bool>,
) {
    let list = items.get();
    if let Some(first) = list.first() {
        selected_index.set(0);
        selected_path.set(first.path.clone());
        if !zip_mode.get() {
            selected.set(vec![first.path.clone()]);
        }
    } else {
        selected_index.set(0);
        selected_path.set(String::new());
        selected.set(Vec::new());
    }
}

fn sync_shelf_selection(
    items: Signal<Vec<ShelfItem>>,
    selected_index: Signal<usize>,
    selected_path: Signal<String>,
    selected: Signal<Vec<String>>,
    zip_mode: Signal<bool>,
) {
    let list = items.get();
    let current = selected_path.get();
    let pos = if current.is_empty() {
        None
    } else {
        list.iter().position(|it| it.path == current)
    };
    match pos {
        Some(i) => {
            selected_index.set(i);
            selected_path.set(list[i].path.clone());
            if !zip_mode.get() {
                selected.set(vec![list[i].path.clone()]);
            }
        }
        None => select_last_shelf(items, selected_index, selected_path, selected, zip_mode),
    }
}

fn select_added_shelf(
    items: Signal<Vec<ShelfItem>>,
    selected_index: Signal<usize>,
    selected_path: Signal<String>,
    selected: Signal<Vec<String>>,
    zip_mode: Signal<bool>,
    added: &[ShelfItem],
) {
    let list = items.get();
    let Some(last) = list.last() else { return };
    selected_index.set(list.len() - 1);
    selected_path.set(last.path.clone());
    if zip_mode.get() {
        for item in added {
            if !selected.get().iter().any(|p| p == &item.path) {
                selected.update(|list| list.push(item.path.clone()));
            }
        }
    } else {
        selected.set(vec![last.path.clone()]);
    }
}

fn select_last_shelf(
    items: Signal<Vec<ShelfItem>>,
    selected_index: Signal<usize>,
    selected_path: Signal<String>,
    selected: Signal<Vec<String>>,
    zip_mode: Signal<bool>,
) {
    let list = items.get();
    let Some(last) = list.last() else {
        selected_index.set(0);
        selected_path.set(String::new());
        selected.set(Vec::new());
        return;
    };
    selected_index.set(list.len() - 1);
    selected_path.set(last.path.clone());
    if zip_mode.get() {
        selected.update(|list| {
            if !list.iter().any(|p| p == &last.path) {
                list.push(last.path.clone());
            }
        });
    } else {
        selected.set(vec![last.path.clone()]);
    }
}

fn run(cmd: &str) {
    let _ = std::process::Command::new("sh").arg("-c").arg(cmd).spawn();
}

pub fn shelf_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Stack {
    let drop_hovered = cx.signal(false);
    // The shelf holds references to dropped files, never copies. It starts
    // empty and grows as files are dropped; removal only clears the list.
    let items = cx.signal(load_shelf_items());
    let selected = cx.signal(Vec::<String>::new());
    let selected_index = cx.signal(0usize);
    let selected_path = cx.signal(String::new());
    let zip_mode = cx.signal(false);
    let convert_open = cx.signal(false);

    let selected_paths = {
        let selected = selected;
        move || selected.get()
    };

    let zip_selected = {
        let selected = selected;
        let zip_mode = zip_mode;
        let items = items;
        let selected_index = selected_index;
        let selected_path = selected_path;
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
                cmd.push_str(&format!(
                    "(cd {} && zip -r {} {}) && ",
                    shq(&dir),
                    shq(&out),
                    shq(&name)
                ));
            }
            cmd.pop();
            run(&cmd);
            // Auto-stage the newly created archive as a shelf reference.
            add_shelf_uris(vec![out.clone()]);
            items.set(load_shelf_items());
            zip_mode.set(false);
            select_last_shelf(items, selected_index, selected_path, selected, zip_mode);
        }
    };

    let unzip_selected = {
        let selected = selected;
        let items = items;
        let zip_mode = zip_mode;
        let selected_index = selected_index;
        let selected_path = selected_path;
        move || {
            let Some(path) = selected.get().first().cloned() else {
                return;
            };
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
            run(&format!(
                "mkdir -p {} && unzip -o {} -d {}",
                shq(&dest),
                shq(&path),
                shq(&dest)
            ));
            select_first_shelf(items, selected_index, selected_path, selected, zip_mode);
        }
    };

    let capture = {
        let items = items;
        let zip_mode = zip_mode;
        let selected_index = selected_index;
        let selected_path = selected_path;
        let selected = selected;
        move || {
            let downloads = format!("{}/Downloads", home());
            let filename = format!(
                "Screenshot-{}.png",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            );
            let out = format!("{downloads}/{filename}");
            run(&crate::tabs::screenshot_capture_command(
                &filename,
                "~/Downloads",
                &out,
            ));
            // Auto-stage the newly captured screenshot as a shelf reference.
            add_shelf_uris(vec![out.clone()]);
            items.set(load_shelf_items());
            select_last_shelf(items, selected_index, selected_path, selected, zip_mode);
        }
    };

    let clear = {
        let items = items;
        let selected = selected;
        let zip_mode = zip_mode;
        let selected_index = selected_index;
        let selected_path = selected_path;
        move || {
            items.set(clear_shelf());
            select_first_shelf(items, selected_index, selected_path, selected, zip_mode);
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
        move || {
            selected
                .get()
                .first()
                .map(|path| path.to_lowercase().ends_with(".zip"))
                .unwrap_or(false)
        }
    };

    // Start on the newest card and keep the primary selection in sync when
    // the manifest is reloaded (drops, generated files, or external changes).
    cx.effect(move || {
        if selected_path.get().is_empty() && !items.get().is_empty() {
            select_last_shelf(items, selected_index, selected_path, selected, zip_mode);
        }
    });

    // Re-read the shared manifest so the Shelf and Tray peek stay live when
    // files are added or removed outside this tab.
    cx.interval(std::time::Duration::from_millis(500), move || {
        let loaded = load_shelf_items();
        if loaded != items.get() {
            items.set(loaded.clone());
            sync_shelf_selection(items, selected_index, selected_path, selected, zip_mode);
        }
    });

    let convert_dropdown = {
        let selected = selected;
        let convert_open = convert_open;
        move |_: &Cx| {
            let mut dropdown = Column::new()
                .gap(SPACE_XS as u32)
                .padding(SPACE_XS as u32, SPACE_XS as u32)
                .style(
                    Style::new()
                        .background(theme.get().surface_container_high())
                        .radius(RADIUS_SM),
                );
            for ext in ["png", "jpg", "webp", "gif"] {
                let ext = ext.to_string();
                dropdown = dropdown.child(
                    Button::new(
                        Row::new()
                            .gap(8)
                            .align(Align::Center)
                            .child(m3_row_title(theme, format!("To {}", ext.to_uppercase()))),
                    )
                    .style(
                        Style::new()
                            .height(26.0)
                            .padding(0, 10)
                            .radius(8.0)
                            .background(Color::rgba(0, 0, 0, 0)),
                    )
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
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Settings,
                    move || false,
                    move || theme.get().palette.text,
                    11.0,
                ))
                .child(
                    Text::new("Add").style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_small()),
                    ),
                ),
        )
        .style(
            Style::new()
                .height(PILL_BTN_H)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .radius(RADIUS_LG)
                .background(theme.get().surface_container_high())
                .color(theme.get().palette.text),
        )
        .cursor(CursorShape::Pointer)
        .on_click(move |_| run(&format!("xdg-open {}", shq(&home())))),
    );
    toolbar = toolbar.child(
        Button::new(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Settings,
                    move || false,
                    move || theme.get().palette.text,
                    11.0,
                ))
                .child(
                    Text::new(if zip_mode.get() { "Cancel" } else { "Zip" }).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_small()),
                    ),
                ),
        )
        .style(
            Style::new()
                .height(PILL_BTN_H)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .radius(RADIUS_LG)
                .background(theme.get().surface_container_high())
                .color(theme.get().palette.text),
        )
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
                    .child(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Settings,
                        move || false,
                        move || theme.get().on_accent(),
                        11.0,
                    ))
                    .child(
                        Text::new(move || {
                            format!(
                                "Zip ({}) {}",
                                selected_paths().len(),
                                if selected_paths().len() == 1 {
                                    "item"
                                } else {
                                    "items"
                                }
                            )
                        })
                        .style(
                            Style::new()
                                .color(theme.get().on_accent())
                                .font(type_title_small()),
                        ),
                    ),
            )
            .style(move || {
                let enabled = !selected.get().is_empty();
                Style::new()
                    .height(PILL_BTN_H)
                    .padding(0, CARD_PADDING_COMPACT as u32)
                    .radius(RADIUS_LG)
                    .background(theme.get().palette.accent)
                    .border(1.0, theme.get().palette.accent)
                    .opacity(if enabled { 1.0 } else { 0.40 })
                    .color(theme.get().palette.text)
            })
            .enabled(move || !selected.get().is_empty())
            .cursor(move || {
                if !selected.get().is_empty() {
                    CursorShape::Pointer
                } else {
                    CursorShape::Default
                }
            })
            .on_click(move |_| zip_selected()),
        );
    }
    toolbar = toolbar.child(
        Button::new(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Settings,
                    move || false,
                    move || {
                        if selected.with(|s| {
                            s.first()
                                .map(|p| p.to_lowercase().ends_with(".zip"))
                                .unwrap_or(false)
                        }) {
                            theme.get().palette.text
                        } else {
                            theme.get().palette.text_muted
                        }
                    },
                    11.0,
                ))
                .child(
                    Text::new("Unzip").style(
                        Style::new()
                            .color(
                                if selected.with(|s| {
                                    s.first()
                                        .map(|p| p.to_lowercase().ends_with(".zip"))
                                        .unwrap_or(false)
                                }) {
                                    theme.get().palette.text
                                } else {
                                    theme.get().palette.text_muted
                                },
                            )
                            .font(type_title_small()),
                    ),
                ),
        )
        .style(move || {
            let enabled = has_zip();
            Style::new()
                .height(PILL_BTN_H)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .radius(RADIUS_LG)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .opacity(if enabled { 1.0 } else { 0.40 })
                .color(theme.get().palette.text)
        })
        .enabled(move || has_zip())
        .cursor(move || {
            if has_zip() {
                CursorShape::Pointer
            } else {
                CursorShape::Default
            }
        })
        .on_click(move |_| unzip_selected()),
    );
    toolbar = toolbar.child(
        Button::new(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Settings,
                    move || false,
                    move || theme.get().palette.text,
                    11.0,
                ))
                .child(
                    Text::new("Convert").style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_small()),
                    ),
                )
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Settings,
                    move || false,
                    move || theme.get().palette.text_muted,
                    11.0,
                )),
        )
        .style(move || {
            let enabled = has_image();
            Style::new()
                .height(PILL_BTN_H)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .radius(RADIUS_LG)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .opacity(if enabled { 1.0 } else { 0.40 })
                .color(theme.get().palette.text)
        })
        .enabled(move || has_image())
        .cursor(move || {
            if has_image() {
                CursorShape::Pointer
            } else {
                CursorShape::Default
            }
        })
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
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Settings,
                    move || false,
                    move || theme.get().palette.text,
                    11.0,
                ))
                .child(
                    Text::new("Capture").style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_small()),
                    ),
                ),
        )
        .style(
            Style::new()
                .height(PILL_BTN_H)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .radius(RADIUS_LG)
                .background(theme.get().surface_container_high())
                .color(theme.get().palette.text),
        )
        .cursor(CursorShape::Pointer)
        .on_click(move |_| capture()),
    );
    toolbar = toolbar.child(
        Button::new(
            Text::new("Clear").style(
                Style::new()
                    .color(theme.get().palette.text)
                    .font(type_title_small()),
            ),
        )
        .style(move || {
            let enabled = has_items();
            Style::new()
                .height(PILL_BTN_H)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .radius(RADIUS_LG)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .opacity(if enabled { 1.0 } else { 0.40 })
                .color(theme.get().palette.text)
        })
        .enabled(move || has_items())
        .cursor(move || {
            if has_items() {
                CursorShape::Pointer
            } else {
                CursorShape::Default
            }
        })
        .on_click(move |_| clear()),
    );

    // One card for a staged file: a thumbnail or icon, name and size. The
    // card holds a reference to the file where it lives — dragging it offers
    // that path, and clicking opens it (or selects it in zip mode). Nothing
    // is copied or deleted.
    let make_card = move |index: usize, item: ShelfItem| {
        let path = item.path.clone();
        let image_path = path.clone();
        let name = item.name.clone();
        let is_zip = item.is_zip;
        let is_image = item.is_image;
        let size = item.size.clone();
        let is_selected = index == selected_index.get();
        let checked = zip_mode.get() && selected.get().iter().any(|p| *p == path);
        let thumb_frame = Column::new()
            .align(Align::Center)
            .justify(Justify::Center)
            .style(
                Style::new()
                    .width(128.0)
                    .height(112.0)
                    .radius(RADIUS_SM)
                    .clip(true)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(0.0, Color::rgba(0, 0, 0, 0)),
            )
            .child_when(
                move || is_image,
                move |_cx| {
                    Image::new(PathBuf::from(&image_path))
                        .fit(Fit::Cover)
                        .style(Style::new().width(128.0).height(112.0))
                },
            )
            .child_when(
                move || !is_image,
                move |_cx| {
                    Column::new()
                        .align(Align::Center)
                        .justify(Justify::Center)
                        .style(
                            Style::new()
                                .width(44.0)
                                .height(44.0)
                                .radius(RADIUS_SM)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border),
                        )
                        .child(
                            Text::new(if is_zip { "archive" } else { "description" }).style(
                                Style::new()
                                    .font(icon(20.0))
                                    .color(theme.get().palette.accent),
                            ),
                        )
                },
            );
        let path_rm = path.clone();
        let remove_btn = Button::new(crate::ui::icon_text_fn(
            move || crate::icons::Icon::Settings,
            move || false,
            move || theme.get().palette.danger,
            9.0,
        ))
        .style(
            Style::new()
                .width(18.0)
                .height(18.0)
                .radius(RADIUS_PILL)
                .background(Color::rgba(
                    theme.get().palette.danger.r,
                    theme.get().palette.danger.g,
                    theme.get().palette.danger.b,
                    0x3B,
                ))
                .border(1.0, theme.get().palette.danger)
                .color(theme.get().palette.text),
        )
        .cursor(CursorShape::Pointer)
        .on_click(move |_| {
            let old_idx = items
                .get()
                .iter()
                .position(|it| it.path == path_rm)
                .unwrap_or(0);
            let new_items = remove_shelf_path(&path_rm);
            items.set(new_items.clone());
            selected.update(|list| list.retain(|p| p != &path_rm));
            if selected_path.get() == path_rm {
                let new_idx = old_idx.min(new_items.len().saturating_sub(1));
                if let Some(item) = new_items.get(new_idx) {
                    selected_index.set(new_idx);
                    selected_path.set(item.path.clone());
                    if !zip_mode.get() {
                        selected.set(vec![item.path.clone()]);
                    }
                } else {
                    selected_index.set(0);
                    selected_path.set(String::new());
                }
            } else {
                let current_path = selected_path.get();
                if let Some(pos) = new_items.iter().position(|it| it.path == current_path) {
                    selected_index.set(pos);
                    selected_path.set(new_items[pos].path.clone());
                }
            }
        });
        let active = is_selected || checked;
        let card = Column::new()
            .align(Align::Center)
            .justify(Justify::SpaceBetween)
            .gap(0)
            .style(
                Style::new()
                    .width(148.0)
                    .height(166.0)
                    .padding(8u32, 8u32)
                    .radius(RADIUS_MD)
                    .background(if active {
                        theme.get().palette.surface_alt
                    } else {
                        theme.get().palette.surface_alt
                    })
                    .border(
                        if active { 1.5 } else { 1.0 },
                        if active {
                            theme.get().palette.accent
                        } else {
                            theme.get().palette.border
                        },
                    ),
            )
            .child(thumb_frame)
            .child(
                Text::new(name.clone()).elide(Elide::Middle).style(
                    Style::new()
                        .width(124.0)
                        .height(18.0)
                        .color(theme.get().palette.text)
                        .font(type_title_small())
                        .text_align(TextAlign::Center),
                ),
            )
            .child(
                Text::new(size).style(
                    Style::new()
                        .width(124.0)
                        .height(14.0)
                        .color(theme.get().palette.text_muted)
                        .font(type_label_small())
                        .text_align(TextAlign::Center),
                ),
            );
        let stacked = Stack::new()
            .style(Style::new().width(148.0).height(166.0))
            .child(card)
            .child(
                Column::new()
                    .align(Align::End)
                    .justify(Justify::Start)
                    .style(Style::new().width(148.0).height(166.0).padding(6u32, 6u32))
                    .child(remove_btn),
            );
        Button::new(stacked)
            .style(
                Style::new()
                    .width(148.0)
                    .height(166.0)
                    .padding(0, 0)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(0.0, Color::rgba(0, 0, 0, 0))
                    .color(theme.get().palette.text),
            )
            .cursor(CursorShape::Pointer)
            .focus(move || index == selected_index.get())
            .drag_content(Some(DragContent::Uris(vec![path.clone()])))
            .on_drag(move |_cx, drag| {
                crate::notch::set_dragging(drag.phase != DragPhase::End);
            })
            .on_drag(move |_cx, drag| {
                crate::notch::set_dragging(drag.phase != DragPhase::End);
            })
            .on_click(move |_| {
                if zip_mode.get() {
                    selected.update(|list| {
                        if let Some(pos) = list.iter().position(|p| *p == path) {
                            list.remove(pos);
                        } else {
                            list.push(path.clone());
                        }
                    });
                    select_shelf_index(
                        items,
                        selected_index,
                        selected_path,
                        selected,
                        zip_mode,
                        index,
                    );
                } else {
                    select_shelf_index(
                        items,
                        selected_index,
                        selected_path,
                        selected,
                        zip_mode,
                        index,
                    );
                    run(&format!("xdg-open {}", shq(&path)));
                    if crate::tabs::load_config().general.close_on_app_launch {
                        crate::notch::collapse_on_launch();
                    }
                }
            })
            .on_key(move |_, e| {
                let len = items.get().len();
                if len == 0 {
                    return false;
                }
                let mut idx = selected_index.get();
                match e.key {
                    Key::Left => idx = idx.saturating_sub(1),
                    Key::Right => idx = (idx + 1).min(len - 1),
                    Key::Up => idx = idx.saturating_sub(1),
                    Key::Down => idx = (idx + 1).min(len - 1),
                    Key::Home => idx = 0,
                    Key::End => idx = len - 1,
                    _ => return false,
                }
                select_shelf_index(
                    items,
                    selected_index,
                    selected_path,
                    selected,
                    zip_mode,
                    idx,
                );
                true
            })
    };
    let add_dropped = {
        let items = items;
        let selected_index = selected_index;
        let selected_path = selected_path;
        let selected = selected;
        let zip_mode = zip_mode;
        move |_cx: &Cx, content: DragContent| {
            eprintln!("[shelf drop] {:?}", content);
            let before: Vec<String> = items.get().iter().map(|it| it.path.clone()).collect();
            let new_items = match content {
                DragContent::Uris(uris) => add_shelf_uris(uris),
                DragContent::Text(text) => add_shelf_uris(vec![text]),
                _ => return,
            };
            let added: Vec<ShelfItem> = new_items
                .iter()
                .filter(|it| !before.contains(&it.path))
                .cloned()
                .collect();
            items.set(new_items);
            select_added_shelf(
                items,
                selected_index,
                selected_path,
                selected,
                zip_mode,
                &added,
            );
        }
    };

    let files_container = Column::new()
		.style(
			Style::new()
				.width(layout.content_width)
				.height(192.0)
				.padding(12u32, 16u32)
				.background(theme.get().palette.surface_alt)
				.border(1.0, theme.get().palette.border)
				.radius(RADIUS_LG),
		)
		.child_when(
			move || items.get().is_empty(),
			move |_cx| {
				Column::new()
					.style(Style::new().width(layout.content_width - 32.0).height(168.0))
					.align(Align::Center)
					.justify(Justify::Center)
					.child(
						Button::new(
							Column::new()
								.align(Align::Center)
								.justify(Justify::Center)
								.gap(8)
								.child(crate::ui::icon_text_fn(move || crate::icons::Icon::Settings, move || false, move || theme.get().palette.accent, 18.0))
								.child(
									m3_subtitle(theme, "Drop files here, click + Add to open Files, or Capture a screenshot")
								),
							)
							.style(move || {
								let hovering = drop_hovered.get();
								Style::new()
									.width(layout.content_width - 32.0)
									.height(168.0)
									.padding(0, 0)
									.background(if hovering { theme.get().primary_container() } else { Color::rgba(0, 0, 0, 0) })
									.border(if hovering { 2.0 } else { 0.0 }, theme.get().palette.accent)
							})
							.cursor(CursorShape::Default)
							.drop_hovered(drop_hovered)
							.on_drop_content(add_dropped)
					)
			}
		)
		.child_when(
			move || !items.get().is_empty(),
			move |_| {
				Column::new()
					.style(Style::new().width(layout.content_width - 32.0).height(168.0))
					.align(Align::Center)
					.justify(Justify::Center)
					.child(
						Button::new(
							ScrollView::new(
								Row::new()
									.gap(8)
									.align(Align::Center)
									.style(move || {
										let list = items.get();
										let cards_w = list.len() as f32 * 148.0
											+ (list.len().saturating_sub(1) as f32) * 8.0;
										let w = (layout.content_width - 32.0).max(cards_w);
										Style::new().width(w).height(166.0)
									})
									.children_keyed(
										move || items.get(),
										|item: &ShelfItem| item.path.clone(),
										move |_cx: &Cx, item| {
											let item = item.get();
											let index = items.get().iter().position(|it| it.path == item.path).unwrap_or(0);
											make_card(index, item)
										},
									),
								)
								.horizontal(true)
								.style(Style::new().width(layout.content_width - 32.0).height(166.0)),
							)
							.style(
								Style::new()
									.padding(0, 0)
									.background(Color::rgba(0, 0, 0, 0))
									.border(0.0, Color::rgba(0, 0, 0, 0))
									.width(layout.content_width - 32.0)
									.height(166.0)
									.color(theme.get().palette.text),
							)
							.cursor(CursorShape::Default)
							.on_drop_content(add_dropped)
							.on_key(move |_, e| {
								let len = items.get().len();
								if len == 0 {
									return false;
								}
								let mut idx = selected_index.get();
								match e.key {
									Key::Left => idx = idx.saturating_sub(1),
									Key::Right => idx = (idx + 1).min(len - 1),
									Key::Up => idx = idx.saturating_sub(1),
									Key::Down => idx = (idx + 1).min(len - 1),
									Key::Home => idx = 0,
									Key::End => idx = len - 1,
									_ => return false,
								}
								select_shelf_index(items, selected_index, selected_path, selected, zip_mode, idx);
								true
							})
					)
			}
		);
    Stack::new()
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height),
        )
        .child(
            Column::new()
                .gap(12)
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .height(layout.content_height)
                        .color(theme.get().palette.text),
                )
                .child(toolbar)
                .child_when(move || convert_open.get(), convert_dropdown)
                .child(files_container),
        )
}
