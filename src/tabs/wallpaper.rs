//! Tab 9 — Wallpaper. Folder browser ported from `WallpaperTab.qml`: image
//! thumbnails, quick folders, filtering and applying via `feh`/`swaybg`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;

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
        Some(e) => matches!(
            e.to_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "bmp"
        ),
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
                out.push(WallEntry {
                    name,
                    path: path.display().to_string(),
                    is_dir: true,
                });
            } else if is_image(&path) {
                out.push(WallEntry {
                    name,
                    path: path.display().to_string(),
                    is_dir: false,
                });
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

pub(crate) fn apply_wallpaper(path: &str) {
    let config_dir = format!("{}/.config/notch-niri", home());
    let _ = std::fs::create_dir_all(&config_dir);
    let _ = std::fs::write(format!("{}/wallpaper", config_dir), path);

    if std::process::Command::new("swww")
        .args([
            "img",
            path,
            "--transition-type",
            "cloud",
            "--transition-duration",
            "0.4",
        ])
        .spawn()
        .is_ok()
    {
        return;
    }

    SWAYBG.with(|cell| {
        if let Some(mut old) = cell.borrow_mut().take() {
            let _ = old.kill();
        }
        if let Ok(child) = std::process::Command::new("swaybg")
            .args(["-i", path, "-m", "fill"])
            .spawn()
        {
            cell.borrow_mut().replace(child);
        }
    });
}

fn apply_with_anim(cx: &Cx, applying: Signal<Option<String>>, path: &str) {
    applying.set(Some(path.to_string()));
    apply_wallpaper(path);
    let applying = applying;
    cx.after(Duration::from_millis(400), move || {
        applying.set(None);
    });
}

/// Re-apply the wallpaper saved in `~/.config/notch-niri/wallpaper` so it
/// survives restarts. Reads the persisted path and (if it is still an image)
/// runs the same swww/swaybg apply; the write-back is idempotent.
pub fn restore_wallpaper() {
    let path = format!("{}/.config/notch-niri/wallpaper", home());
    if let Ok(saved) = std::fs::read_to_string(&path) {
        let saved = saved.trim();
        if is_image(Path::new(saved)) {
            apply_wallpaper(saved);
        }
    }
}

thread_local! {
    static SWAYBG: std::cell::RefCell<Option<std::process::Child>> =
        std::cell::RefCell::new(None);
}

pub fn wallpaper_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let home_dir = home();
    let pictures_dir = format!("{}/Pictures", home_dir);
    let downloads_dir = format!("{}/Downloads", home_dir);
    let start_dir = if std::path::Path::new(&pictures_dir).is_dir() {
        pictures_dir.clone()
    } else {
        home_dir.clone()
    };
    let current_dir = cx.signal(start_dir.clone());
    let root = start_dir;
    let entries = cx.signal(scan(&root));
    let filter = cx.signal(String::new());
    let selected = cx.signal(Option::<String>::None);
    let applying = cx.signal(Option::<String>::None);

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
        let select_path = path.clone();
        let pop_path = path.clone();
        let pop_scale = _cx
            .animation(
                move || {
                    if selected.get().as_deref() == Some(pop_path.as_str()) {
                        1.0_f32
                    } else {
                        0.0_f32
                    }
                },
                move || Transition::spring(expressive_spring(theme.get().reduced_motion)),
            )
            .value();
        let content = if is_dir {
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .gap(2)
                .style(
                    Style::new()
                        .width(140.0)
                        .height(100.0)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.border)
                        .radius(RADIUS_LG),
                )
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Folder,
                    move || false,
                    move || theme.get().palette.text_muted,
                    28.0,
                ))
                .child(m3_subtitle(theme, name).elide(Elide::End))
        } else {
            Column::new()
                .align(Align::Center)
                .gap(2)
                .style(Style::new().width(140.0))
                .child(
                    Column::new()
                        .style(
                            Style::new()
                                .width(128.0)
                                .height(88.0)
                                .clip(true)
                                .radius(RADIUS_SM)
                                .background(theme.get().palette.surface_alt),
                        )
                        .child(
                            Image::new(PathBuf::from(&path))
                                .decode_size((128, 88))
                                .fit(Fit::Cover)
                                .style(move || {
                                    Style::new()
                                        .width(128.0)
                                        .height(88.0)
                                        .radius(RADIUS_SM)
                                        .origin(0.5, 0.5)
                                        .scale(1.0 + 0.045 * pop_scale.get())
                                        .background(theme.get().palette.surface_alt)
                                }),
                        ),
                )
                .child(Text::new(name).elide(Elide::End).style(move || {
                    Style::new()
                        .color(if selected.get().as_deref() == Some(select_path.as_str()) {
                            theme.get().palette.text
                        } else {
                            theme.get().palette.text_muted
                        })
                        .font(type_label_small())
                }))
        };
        let memo_path = path.clone();
        let is_applying = _cx.memo(move || applying.get().as_deref() == Some(memo_path.as_str()));
        let glow = fade(_cx, move || is_applying.get());
        let ring_path = path.clone();
        let ring = _cx
            .animation(
                move || {
                    if selected.get().as_deref() == Some(ring_path.as_str()) {
                        1.0_f32
                    } else {
                        0.0_f32
                    }
                },
                move || Transition::new(120).easing(Easing::OutCubic),
            )
            .value();
        Button::new(content)
            .style(move || {
                let applying_now = is_applying.get();
                let g = glow.get();
                let ring_a = ring.get();
                let primary = theme.get().primary();
                let accent = theme.get().palette.accent;
                Style::new()
                    .padding(6, 6)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(
                        if applying_now {
                            1.5 + g * 2.0
                        } else {
                            2.0 * ring_a
                        },
                        if applying_now {
                            accent
                        } else {
                            primary.with_alpha(ring_a)
                        },
                    )
                    .radius(RADIUS_SM)
                    .color(theme.get().palette.text)
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| choose(entry.clone()))
            .on_double_click(move |_cx| {
                apply_with_anim(_cx, applying, &path);
            })
    };

    let grid_w = (layout.content_width - 24.0).max(1.0);
    let grid = Column::new()
        .gap(PANE_GAP as u32)
        .style(Style::new().width(grid_w).grow(1.0))
        .child(
            Grid::new()
                .columns(4)
                .gap(8)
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
        .style(Style::new().width(layout.content_width).grow(1.0))
        .child(m3_subtitle(theme, "No images here"));

    let folder_button = {
        let current_dir = current_dir.clone();
        let navigate = navigate.clone();
        move |label: &'static str, target: String| -> Button {
            let target_style = target.clone();
            let target_text = target.clone();
            let target_click = target.clone();
            Button::new(Text::new(label).style(move || {
                Style::new()
                    .color(if current_dir.get() == target_text {
                        theme.get().on_accent()
                    } else {
                        theme.get().palette.text_muted
                    })
                    .font(type_label_small())
            }))
            .style(move || {
                let active = current_dir.get() == target_style;
                Style::new()
                    .height(28.0)
                    .padding(0, CARD_PADDING_COMPACT as u32)
                    .radius(RADIUS_SM)
                    .background(if active {
                        theme.get().palette.accent
                    } else {
                        theme.get().palette.surface_alt
                    })
                    .border(
                        1.0,
                        if active {
                            theme.get().palette.accent
                        } else {
                            theme.get().palette.border
                        },
                    )
                    .color(theme.get().palette.text)
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| navigate(target_click.clone()))
        }
    };

    Column::new()
        .gap(PANE_GAP as u32)
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height)
                .color(theme.get().palette.text),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(layout.content_width).height(28.0))
                .child(Text::new("Wallpaper").style(move || {
                    Style::new()
                        .color(theme.get().palette.text)
                        .font(type_title_medium())
                }))
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(Text::new("Double-click or Apply").style(move || {
                    let t = theme.get();
                    Style::new()
                        .color(t.palette.text_muted)
                        .font(type_label_medium())
                }))
                .child_when(
                    move || selected.get().is_some(),
                    move |_cx| {
                        let selected = selected.clone();
                        Button::new(
                            Text::new("Apply").style(
                                Style::new()
                                    .color(theme.get().on_accent())
                                    .font(type_label_small()),
                            ),
                        )
                        .style(
                            Style::new()
                                .height(26.0)
                                .padding(0, 12)
                                .radius(RADIUS_SM)
                                .background(theme.get().palette.accent)
                                .color(theme.get().on_accent()),
                        )
                        .cursor(CursorShape::Pointer)
                        .enabled(move || selected.get().is_some())
                        .on_click(move |_cx| {
                            if let Some(path) = selected.get() {
                                apply_with_anim(_cx, applying, &path);
                            }
                        })
                    },
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Close,
                        move || false,
                        move || theme.get().palette.text_muted,
                        12.0,
                    ))
                    .style(
                        Style::new()
                            .width(24.0)
                            .height(24.0)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text_muted),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| selected.set(None)),
                ),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(layout.content_width).height(30.0))
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Settings,
                        move || false,
                        move || theme.get().palette.text,
                        12.0,
                    ))
                    .style(
                        Style::new()
                            .width(30.0)
                            .height(30.0)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| {
                        let current = current_dir.get();
                        let idx = current.rfind('/').unwrap_or(0);
                        let parent = if idx == 0 {
                            "/".to_string()
                        } else {
                            current[..idx].to_string()
                        };
                        navigate(parent);
                    }),
                )
                .child(
                    TextInput::new(filter.clone())
                        .placeholder("Filter images...")
                        .style(
                            Style::new()
                                .grow(1.0)
                                .min_width(0.0)
                                .height(30.0)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border)
                                .radius(RADIUS_SM)
                                .color(theme.get().palette.text)
                                .font(type_body_small())
                                .padding(0, CARD_PADDING_COMPACT as u32),
                        ),
                )
                .child(folder_button("Pictures", pictures_dir.clone()))
                .child(folder_button("Downloads", downloads_dir.clone()))
                .child(folder_button("Home", home_dir.clone())),
        )
        .child(
            m3_surface_card(
                theme,
                TonalElevation::Default,
                0,
                14.0,
                Some(layout.content_width),
                None,
            )
            .style(Style::new().grow(1.0).min_height(0.0))
            .child(
                ScrollView::new(
                    Column::new()
                        .gap(0)
                        .padding(22, 22)
                        .style(Style::new().grow(1.0))
                        .child(grid.visible(move || !filtered.get().is_empty()))
                        .child(empty.visible(move || filtered.get().is_empty())),
                )
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .grow(1.0)
                        .min_height(0.0)
                        .clip(true),
                ),
            ),
        )
}
