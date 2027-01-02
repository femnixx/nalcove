//! Tab 8 — Apps. Launcher ported from `AppsTab.qml`: Recent/All/Categories
//! filters, live search, a grid of desktop entries and launch through the
//! desktop-entry service.

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::{TonalElevation, m3_surface_card};
use crabshell::prelude::*;
use std::path::{Path, PathBuf};

const FALLBACK_GLYPH: &str = "settings";
const GENERIC_ICON: &str = "application-x-executable";

// The app list card uses an 8dp padding and a 1dp outline. Budgeting the
// rows and grid from the full tab width makes them spill past the card.
const APP_CARD_PADDING: f32 = 8.0;
const APP_CARD_BORDER: f32 = 1.0;

fn app_list_width(content_width: f32) -> f32 {
    crate::global_bar::card_inner_width(content_width, APP_CARD_PADDING, APP_CARD_BORDER)
}

fn recent_apps_path() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("nalcove/recent-apps.json")
}

fn load_recent_apps() -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(recent_apps_path()) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&text).unwrap_or_default()
}

fn save_recent_apps(list: &[String]) {
    let path = recent_apps_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(list) {
        let _ = std::fs::write(path, json);
    }
}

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
/// Candidate icon names for an app id / desktop id. Window app ids such as
/// `org.mozilla.firefox` or `org.telegram.desktop` usually differ from the
/// icon name (`firefox`, `telegram`), so try the full id, its `.desktop`
/// suffix, the last `.`/`.` and `-` segment, and lowercase before giving up.
fn icon_candidates(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let push = |v: &mut Vec<String>, s: String| {
        if !s.is_empty() && !v.contains(&s) {
            v.push(s);
        }
    };
    push(&mut out, name.to_string());
    let bare = name.strip_suffix(".desktop").unwrap_or(name);
    push(&mut out, bare.to_string());
    for base in [bare, name] {
        if let Some((_, last)) = base.rsplit_once('.') {
            push(&mut out, last.to_string());
            // `org.telegram.desktop` -> `telegram`, `org.mozilla.firefox`
            // already yields `firefox`.
            if matches!(last, "desktop" | "app" | "binary") {
                if let Some((prior, _)) = base.rsplit_once('.') {
                    push(&mut out, prior.to_string());
                }
            }
        }
        if let Some((_, last)) = base.rsplit_once('-') {
            push(&mut out, last.to_string());
        }
    }
    push(&mut out, name.to_lowercase());
    out
}

/// A shared 5s tick so icon sources can re-scan and recover icons that
/// were missing when first resolved (icon theme not loaded, file appearing).
fn icon_refresh(cx: &Cx) -> Signal<u64> {
    thread_local! {
        static REFRESH: std::cell::RefCell<Option<Signal<u64>>> = std::cell::RefCell::new(None);
    }
    REFRESH.with(|cell| {
        if let Some(s) = cell.borrow().as_ref() {
            // The cached signal is owned by whoever created it. When its
            // owner was disposed (e.g. the tab was closed and re-opened) it
            // can no longer be read, so drop it and build a fresh one bound
            // to the current cx instead of panicking on get().
            if s.try_get().is_some() {
                return *s;
            }
        }
        let s = cx.signal(0u64);
        let ticker = s;
        cx.interval(std::time::Duration::from_millis(5000), move || {
            ticker.update(|v| *v = v.wrapping_add(1));
        });
        *cell.borrow_mut() = Some(s);
        s
    })
}

fn icon_sources(
    cx: &Cx,
    name: &str,
    size: u32,
) -> (
    impl Fn() -> IconSource + 'static,
    impl Fn() -> bool + Clone + 'static,
) {
    let tick = icon_refresh(cx);
    let candidates = std::rc::Rc::new(icon_candidates(name));
    let scanned: std::rc::Rc<std::cell::RefCell<Vec<Option<std::path::PathBuf>>>> =
        std::rc::Rc::new(std::cell::RefCell::new(
            candidates.iter().map(|c| scan_icon_file(c)).collect(),
        ));
    let last_tick = std::rc::Rc::new(std::cell::Cell::new(0u64));
    let refresh = {
        let candidates = candidates.clone();
        let scanned = scanned.clone();
        let last_tick = last_tick.clone();
        let tick = tick;
        move || {
            let t = tick.get();
            if last_tick.get() != t {
                last_tick.set(t);
                for (i, c) in candidates.iter().enumerate() {
                    scanned.borrow_mut()[i] = scan_icon_file(c);
                }
            }
        }
    };
    let cx_source = cx.clone();
    let source = {
        let candidates = candidates.clone();
        let scanned = scanned.clone();
        let refresh = refresh.clone();
        move || {
            refresh();
            for (i, c) in candidates.iter().enumerate() {
                if let Some(src) = cx_source.app_icon(c, size) {
                    return src;
                }
                if let Some(IconSource::File(path)) = IconSource::parse(c)
                    && path.is_file()
                {
                    return IconSource::File(path);
                }
                if let Some(Some(path)) = scanned.borrow().get(i)
                    && path.is_file()
                {
                    return IconSource::File(path.clone());
                }
            }
            IconSource::Name(GENERIC_ICON.into())
        }
    };
    let cx_missing = cx.clone();
    let missing = {
        let candidates = candidates.clone();
        let scanned = scanned.clone();
        let refresh = refresh.clone();
        move || {
            refresh();
            !candidates.iter().enumerate().any(|(i, c)| {
				cx_missing.app_icon(c, size).is_some()
					|| matches!(IconSource::parse(c), Some(IconSource::File(path)) if path.is_file())
					|| matches!(scanned.borrow().get(i), Some(Some(path)) if path.is_file())
			})
        }
    };
    (source, missing)
}

fn app_icon_row(
    cx: &Cx,
    name: &str,
    size: u32,
    selected: impl Fn() -> bool + Clone + 'static,
    theme: Memo<Theme>,
) -> Box<dyn Widget> {
    let (source, missing) = icon_sources(cx, name, size);
    let missing_icon = missing.clone();
    let missing_fallback = missing;
    let selected_icon = selected.clone();
    let icon_node = Icon::new(source)
        .size(size)
        .tint(move || {
            if selected_icon() {
                Some(theme.get().on_accent())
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
                    theme.get().on_accent()
                } else {
                    theme.get().palette.accent
                })
        })
        .visible(move || missing_fallback());
    Box::new(Stack::new().child(icon_node).child(fallback))
}

fn app_icon_widget(cx: &Cx, name: &str, size: u32, theme: Memo<Theme>) -> Box<dyn Widget> {
    let (source, missing) = icon_sources(cx, name, size);
    let missing_icon = missing.clone();
    let missing_fallback = missing;
    let icon_node = Icon::new(source)
        .size(size)
        .visible(move || !missing_icon());
    let fallback = Text::glyph(FALLBACK_GLYPH)
        .style(
            Style::new()
                .font(icon(size as f32))
                .color(theme.get().palette.accent),
        )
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

pub fn apps_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Button {
    let entries = cx.desktop_entries();
    let apps = entries.applications();
    let loaded = entries.loaded();
    let query = cx.signal(String::new());
    crate::notch::track_text(cx, query.clone());
    let mode = cx.signal("All".to_string());
    let category = cx.signal("All".to_string());
    // The recently launched app ids, newest first, persisted so the tab
    // reliably shows and updates them across restarts.
    let recent = cx.signal(load_recent_apps());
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
            // Resolve each recent id against the current entry list, so a
            // launched app appears here even before its entry is watched,
            // and in launch order. Ids no longer installed are skipped.
            let mut out: Vec<DesktopEntry> = Vec::new();
            for name in recent.iter() {
                if let Some(app) = all
                    .iter()
                    .find(|a| a.id == *name || a.name == *name)
                    .cloned()
                {
                    out.push(app);
                }
            }
            if out.is_empty() { all } else { out }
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
            // Track the launch before collapsing, so the Recent list is
            // updated even when the tab closes with the launch.
            recent.update(|list| {
                list.retain(|n| n != &app.id);
                list.insert(0, app.id.clone());
                list.truncate(20);
            });
            save_recent_apps(&recent.get_untracked());
        }
    };

    let launch_for_keys = launch.clone();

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
                                theme.get().on_accent()
                            } else {
                                theme.get().palette.text_muted
                            })
                        }
                    }))
                    .child(Text::new(label.clone()).style({
                        let active = active.clone();
                        move || {
                            Style::new().font(type_label_small()).color(if active() {
                                theme.get().on_accent()
                            } else {
                                theme.get().palette.text_muted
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
                            theme.get().palette.accent
                        } else {
                            Color::rgba(0, 0, 0, 0)
                        })
                        .border(
                            1.0,
                            if active {
                                theme.get().palette.accent
                            } else {
                                Color::rgba(0, 0, 0, 0)
                            },
                        )
                        .color(if active {
                            theme.get().on_accent()
                        } else {
                            theme.get().palette.text_muted
                        })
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
                        theme.get().palette.text
                    } else {
                        theme.get().palette.text_muted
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
                            theme.get().palette.surface_alt
                        } else {
                            Color::rgba(0, 0, 0, 0)
                        })
                        .border(
                            1.0,
                            if active {
                                theme.get().palette.border
                            } else {
                                Color::rgba(0, 0, 0, 0)
                            },
                        )
                        .color(if active {
                            theme.get().palette.text
                        } else {
                            theme.get().palette.text_muted
                        })
                }
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| category.set(label_click.clone()))
        }
    };

    let view_btn = Button::new(
        Text::new(move || {
            if view.get() == "list" {
                "list".to_string()
            } else {
                "grid_view".to_string()
            }
        })
        .style(
            Style::new()
                .font(icon(11.0))
                .color(theme.get().palette.text_muted),
        ),
    )
    .style(
        Style::new()
            .width(28.0)
            .height(28.0)
            .radius(RADIUS_SM)
            .background(theme.get().palette.surface_alt)
            .border(1.0, theme.get().palette.border)
            .color(theme.get().palette.text),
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

    let refresh_btn = Button::new(crate::ui::icon_text_fn(
        move || crate::icons::Icon::Settings,
        move || false,
        move || theme.get().palette.text_muted,
        11.0,
    ))
    .style(
        Style::new()
            .width(28.0)
            .height(28.0)
            .radius(RADIUS_SM)
            .background(theme.get().palette.surface_alt)
            .border(1.0, theme.get().palette.border)
            .color(theme.get().palette.text),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |_| refresh.update(|v| *v = v.wrapping_add(1)));

    let top_row = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().height(40.0).width(layout.content_width))
        .child(
            Row::new()
                .align(Align::Center)
                .style(
                    Style::new()
                        .height(PILL_BTN_H + 8.0)
                        .padding(4, 6)
                        .radius(RADIUS_LG)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.border),
                )
                .child(
                    Row::new()
                        .gap(6)
                        .align(Align::Center)
                        .child(filter_pill("Recent", "add"))
                        .child(filter_pill("All", "grid_view"))
                        .child(filter_pill("Categories", "apps"))
                        .child(filter_pill("Providers", "flash_on")),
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
        .style(Style::new().height(28.0).width(layout.content_width))
        .child(category_pill("All"))
        .child(category_pill("Network"))
        .child(category_pill("AudioVideo"))
        .child(category_pill("Development"))
        .child(category_pill("System"))
        .child(category_pill("Utility"))
        .visible(move || mode.get() == "Categories");

    // The app list lives in a surface card, so rows and the grid budget the
    // card's inner width (padding + border) instead of the full tab width.
    let list_w = app_list_width(layout.content_width);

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
            let icon_widget = app_icon_row(cx, &icon_name, 30, sel_icon, theme);

            let sel_name = is_selected.clone();
            let title = Text::new(name.clone()).elide(Elide::End).style(move || {
                Style::new()
                    .color(if sel_name() {
                        theme.get().on_accent()
                    } else {
                        theme.get().palette.text
                    })
                    .font(type_title_small())
            });

            let sel_desc = is_selected.clone();
            let comment = Text::new(desc.clone()).elide(Elide::End).style(move || {
                Style::new()
                    .color(if sel_desc() {
                        theme.get().on_accent()
                    } else {
                        theme.get().palette.text_muted
                    })
                    .font(type_body_small())
            });

            let sel_badge = is_selected.clone();
            let badge_icon = crate::ui::icon_text_fn(
                move || crate::icons::Icon::Settings,
                move || false,
                move || {
                    if sel_badge() {
                        theme.get().on_accent()
                    } else {
                        theme.get().palette.text_muted
                    }
                },
                11.0,
            )
            .visible(move || has_badge);

            Button::new(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .justify(Justify::Start)
                    .style(
                        Style::new()
                            .width(list_w)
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
                        .width(list_w)
                        .height(LIST_ROW_H)
                        .padding(0, 0)
                        .radius(RADIUS_MD)
                        .background(if sel() {
                            theme.get().palette.accent
                        } else {
                            Color::rgba(0, 0, 0, 0)
                        })
                        .border(
                            1.0,
                            if sel() {
                                theme.get().palette.accent
                            } else {
                                Color::rgba(0, 0, 0, 0)
                            },
                        )
                        .color(theme.get().palette.text)
                }
            })
            .hover_style({
                let sel = is_selected.clone();
                move || {
                    Style::new().background(if sel() {
                        theme.get().palette.accent
                    } else {
                        theme.get().palette.surface_alt
                    })
                }
            })
            .pressed_style(move || {
                let sel = is_selected.clone();
                Style::new().background(if sel() {
                    theme.get().palette.accent
                } else {
                    theme.get().palette.border
                })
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
        .style(Style::new().width(list_w))
        .children_keyed(
            move || filtered.get(),
            |app| app.id.clone(),
            move |cx, app| row_for(cx, app),
        );

    let grid_view = Column::new().style(Style::new().width(list_w)).child(
        Row::new()
            .wrap(true)
            .gap(SPACE_SM as u32)
            .align(Align::Center)
            .justify(Justify::Center)
            .style(Style::new().width(list_w))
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
                                    .background(theme.get().palette.surface_alt)
                                    .border(1.0, theme.get().palette.border),
                            )
                            .child(app_icon_widget(cx, &app.icon, 32, theme))
                            .child(
                                Text::new(app.name.clone()).elide(Elide::End).style(
                                    Style::new()
                                        .color(theme.get().palette.text)
                                        .font(type_body_small()),
                                ),
                            ),
                    )
                    .style(
                        Style::new()
                            .width(96.0)
                            .height(74.0)
                            .color(theme.get().palette.text),
                    )
                    .hover_style(move || Style::new().background(theme.get().palette.surface_alt))
                    .pressed_style(move || Style::new().background(theme.get().palette.border))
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
                .width(list_w)
                .padding(SPACE_LG as u32, SPACE_MD as u32)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .radius(RADIUS_LG),
        )
        .child(crate::ui::icon_text_fn(
            move || crate::icons::Icon::Settings,
            move || false,
            move || theme.get().palette.accent,
            24.0,
        ))
        .child(
            Text::new(move || {
                if loaded.get() {
                    "No applications match this filter".to_string()
                } else {
                    "Loading applications...".to_string()
                }
            })
            .style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_body_small()),
            ),
        );

    let viewport = Column::new()
        .style(Style::new().width(list_w))
        .child(list_view.visible(move || !filtered.get().is_empty() && view.get() == "list"))
        .child(grid_view.visible(move || !filtered.get().is_empty() && view.get() == "grid"))
        .child(empty_view.visible(move || filtered.get().is_empty()));

    let app_card = m3_surface_card(
        theme,
        TonalElevation::Default,
        8,
        14.0,
        Some(layout.content_width),
        None,
    )
    .style(Style::new().grow(1.0).min_height(0.0))
    .child(
        ScrollView::new(viewport).style(
            Style::new()
                .width(list_w)
                .grow(1.0)
                .min_height(0.0)
                .clip(true),
        ),
    );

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
                .width(layout.content_width)
                .height(40.0)
                .padding(0, 10)
                .background(theme.get().palette.bg)
                .border(1.0, theme.get().palette.border)
                .radius(RADIUS_MD),
        )
        .child(
            Button::new(crate::ui::icon_text_fn(
                move || crate::icons::Icon::Settings,
                move || false,
                move || theme.get().palette.accent,
                12.0,
            ))
            .style(
                Style::new()
                    .width(26.0)
                    .height(26.0)
                    .radius(RADIUS_PILL)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(1.5, theme.get().palette.accent)
                    .color(theme.get().palette.text),
            )
            .cursor(CursorShape::Pointer)
            .on_click(move |_| cycle_mode()),
        )
        .child(
            Row::new()
                .gap(6)
                .align(Align::Center)
                .style(
                    Style::new()
                        .grow(1.0)
                        .height(30.0)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.accent)
                        .radius(RADIUS_SM)
                        .padding(0, 8),
                )
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::Search,
                    move || false,
                    move || theme.get().palette.text_muted,
                    12.0,
                ))
                .child(
                    TextInput::new(query.clone())
                        .placeholder("Search applications...")
                        .style(
                            Style::new()
                                .grow(1.0)
                                .min_width(0.0)
                                .height(30.0)
                                .padding(0, 8)
                                .radius(0.0)
                                .background(Color::rgba(0, 0, 0, 0))
                                .border(0.0, Color::rgba(0, 0, 0, 0))
                                .color(theme.get().palette.text)
                                .font(text(11.0)),
                        ),
                ),
        )
        .child(
            Button::new(crate::ui::icon_text_fn(
                move || crate::icons::Icon::Settings,
                move || false,
                move || theme.get().palette.text_muted,
                12.0,
            ))
            .style(
                Style::new()
                    .width(26.0)
                    .height(26.0)
                    .radius(RADIUS_PILL)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(0.0, Color::rgba(0, 0, 0, 0))
                    .color(theme.get().palette.text_muted),
            )
            .cursor(CursorShape::Pointer)
            .on_click(|_| suspend_session()),
        );

    let key_launch = launch_for_keys.clone();
    let key_filtered = filtered.clone();
    let key_selected = selected_index.clone();
    Button::new(
        Stack::new()
            .style(
                Style::new()
                    .width(layout.content_width)
                    .height(layout.content_height),
            )
            .child(
                Column::new()
                    .gap(8)
                    .style(
                        Style::new()
                            .width(layout.content_width)
                            .height(layout.content_height)
                            .color(theme.get().palette.text),
                    )
                    .child(top_row)
                    .child(category_bar)
                    .child(app_card)
                    .child(dock),
            ),
    )
    .style(
        Style::new()
            .width(layout.content_width)
            .height(layout.content_height)
            .background(Color::rgba(0, 0, 0, 0))
            .border(0.0, Color::rgba(0, 0, 0, 0)),
    )
    .on_key(move |_cx, e| {
        let items = key_filtered.get();
        let len = items.len();
        if len == 0 {
            return false;
        }
        let mut idx = key_selected.get();
        match e.key {
            Key::Up | Key::Left => idx = idx.saturating_sub(1),
            Key::Down | Key::Right => idx = (idx + 1).min(len - 1),
            Key::Enter => {
                if let Some(app) = items.get(idx) {
                    key_launch(app.clone());
                }
                return true;
            }
            _ => return false,
        }
        key_selected.set(idx);
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID_ITEM: f32 = 96.0;
    const GRID_GAP: f32 = 8.0;

    #[test]
    fn app_list_width_respects_card_padding_and_border() {
        for content_width in [658.0, 716.0] {
            let inner = app_list_width(content_width);
            let expected = content_width - 2.0 * (APP_CARD_PADDING + APP_CARD_BORDER);
            assert_eq!(inner, expected);
            assert!(inner <= content_width - 2.0 * APP_CARD_PADDING);
        }
    }

    #[test]
    fn app_grid_still_fits_inner_width() {
        // Six 96dp tiles plus five 8dp gaps fit in the narrow bar-hub card.
        let six_across = 6.0 * GRID_ITEM + 5.0 * GRID_GAP;
        assert!(app_list_width(658.0) >= six_across);
        assert!(app_list_width(716.0) >= six_across);
    }

    #[test]
    fn app_list_width_clamps_for_tiny_content() {
        assert_eq!(app_list_width(0.0), 1.0);
        // 20dp content leaves 2dp once the 8dp padding + 1dp border is removed.
        assert_eq!(app_list_width(20.0), 2.0);
        assert_eq!(app_list_width(10.0), 1.0);
    }
}
