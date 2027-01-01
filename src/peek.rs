//! The hover peek (state 1): top header row + 2-column NotchNook body
//! (media left, calendar right), pinned via the lock/pin button. A subset of
//! `PeekPill.qml`. No gear/settings tile here.

use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use crate::globals::RwSignal;
use crate::icons::Icon;
use crate::shelf_store::*;
use crate::theme::*;
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;

thread_local! {
    static REMINDER_CACHE: RefCell<HashMap<String, Vec<(String, String, String)>>> =
        RefCell::new(HashMap::new());
}

fn home() -> String {
    std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
}

fn calendar_events_path() -> String {
    format!("{}/.local/share/glossy-notch-events.json", home())
}

/// Read reminders for today from the same JSON file the QML shell writes:
/// `~/.local/share/glossy-notch-events.json` — a map of `yyyy-MM-dd` → array
/// of `{id, title, time?}` objects. Cached by date key so we don't block the
/// UI thread re-reading the file every minute (the clock memo fires each
/// minute, but the date only changes at midnight). Mirrors calendar.rs's
/// `load_reminders` parsing so entries without an `id` field are kept
/// instead of silently dropped.
fn read_today_reminders(date_key: &str) -> Vec<(String, String, String)> {
    let path = calendar_events_path();
    let data = match std::fs::read_to_string(&path) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let map: Value = match serde_json::from_str(&data) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = match map.get(date_key).and_then(|v| v.as_array()) {
        Some(a) => a,
        None => return Vec::new(),
    };
    let mut out: Vec<(String, String, String)> = Vec::new();
    for v in arr {
        let id = v
            .get("id")
            .and_then(|i| i.as_str())
            .and_then(|s| s.parse::<u64>().ok())
            .or_else(|| v.get("id").and_then(|i| i.as_u64()))
            .unwrap_or(0);
        let title = v
            .get("title")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        let time = v
            .get("time")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        out.push((id.to_string(), title, time));
    }
    out
}

pub fn peek(
    cx: &Cx,
    peek_locked: RwSignal<bool>,
    toggle_pin: Rc<dyn Fn()>,
    expand: impl Fn(&Cx) + 'static + Clone,
    force_peek: impl Fn() + 'static + Clone,
    theme: Memo<Theme>,
) -> Stack {
    let clock = cx.clock(Precision::Minute);
    let peek_mode = cx.signal("Nook".to_string());
    let tray_refresh = cx.signal(0u32);
    let active_path = cx.signal(None::<String>);
    let tray_index = cx.signal(0usize);

    let _nook_on = move || peek_mode.get() == "Nook";
    let force_peek_cb = force_peek.clone();
    // The shared toggle (from `main`) flips the lock and saves the config;
    // here it additionally stops the grace collapse and opens the peek when
    // the lock turns on, so a pinned peek stays open on every output.
    let shared_toggle_pin = toggle_pin.clone();
    let locked_for_toggle = peek_locked.clone();
    let toggle_pin = move || {
        shared_toggle_pin();
        if locked_for_toggle.get_untracked() {
            force_peek_cb();
        }
    };

    let mpris = cx.mpris();
    let players = mpris.players();
    // Show the playing track, or the paused one if nothing is playing (so the
    // user can hit play to resume). Only when there is no playing/paused
    // player at all do we show the "Nothing playing" placeholder. This is the
    // same selection the pill and home mini player use, so all three agree.
    let active_player =
        cx.memo(move || players.with(|list| crate::tabs::media::select_display_player(list)));
    let has_media = cx.memo(move || active_player.with(|p| p.is_some()));
    let art_url = cx.memo(move || {
        active_player.with(|p| p.as_ref().map_or_else(String::new, |p| p.art_url.clone()))
    });
    let art_identity = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref().map_or_else(String::new, |p| {
                format!("{}\u{1f}{}", p.title, p.artists.join(", "))
            })
        })
    });
    let art_signal = crate::art::track(cx, art_url, art_identity);
    let art_path = cx.memo(move || art_signal.get());
    let playing = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .map_or(false, |p| p.status == PlaybackStatus::Playing)
        })
    });
    let track_title = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .map_or_else(|| "Nothing playing".into(), |p| p.title.clone())
        })
    });
    let track_artist = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref().map_or_else(String::new, |p| {
                if p.artists.is_empty() {
                    "Unknown Artist".into()
                } else {
                    p.artists.join(", ")
                }
            })
        })
    });

    let play_pause = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    mpris.play_pause(&p.id);
                }
            });
        }
    };
    let previous = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    mpris.previous(&p.id);
                }
            });
        }
    };
    let next = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    mpris.next(&p.id);
                }
            });
        }
    };

    let expand_catcher = expand.clone();

    // Today's reminders, read from the QML shell's events file.
    let today_reminders = cx.memo(move || {
        let date_key = clock.with(|c| c.strftime("%Y-%m-%d").to_string());
        read_today_reminders(&date_key)
    });

    Stack::new()
        .style(Style::new().width(PEEK_W).height(PEEK_H))
        // Transparent click catcher behind the content: empty space expands
        // into State 2 (the expand button does the same). Interactive buttons
        // above consume their own clicks.
        .child(
            Button::new(Spacer::new())
                .style(Style::new().width(PEEK_W).height(PEEK_H))
                .cursor(CursorShape::Default)
                .on_click(move |cx| {
                    if peek_mode.get() != "Tray" {
                        expand_catcher(cx);
                    }
                })
                .on_drop_content(move |_cx, content| {
                    if peek_mode.get() == "Tray" {
                        match content {
                            DragContent::Uris(uris) => {
                                let list = add_shelf_uris(uris.clone());
                                if let Some(first) = list.first() {
                                    active_path.set(Some(first.path.clone()));
                                }
                                tray_refresh.update(|t| *t += 1);
                                tray_index.set(0);
                            }
                            DragContent::Text(text) => {
                                let lines: Vec<String> = text
                                    .split(|c| c == '\n' || c == '\r')
                                    .filter(|s| !s.is_empty())
                                    .map(|s| s.to_string())
                                    .collect();
                                let list = add_shelf_uris(lines.clone());
                                if let Some(first) = list.first() {
                                    active_path.set(Some(first.path.clone()));
                                }
                                tray_refresh.update(|t| *t += 1);
                                tray_index.set(0);
                            }
                            _ => {}
                        }
                    }
                }),
        )
        .child(
            Column::new()
                .style(
                    Style::new()
                        .width(PEEK_W)
                        .height(PEEK_H)
                        .padding(SPACE_SM as u32, SPACE_SM as u32),
                )
                .child(
                    // Top Header Row: Nook/Tray pills left; pin + expand right.
                    Row::new()
                        .gap(SPACE_LG as u32)
                        .align(Align::Start)
                        .style(Style::new().width(PEEK_W - 20.0).height(26.0))
                        .child(mode_pill(
                            cx,
                            theme,
                            "Nook",
                            Icon::Home,
                            peek_mode.clone(),
                            None,
                        ))
                        .child(mode_pill(
                            cx,
                            theme,
                            "Tray",
                            Icon::Shelf,
                            peek_mode.clone(),
                            Some(tray_refresh.clone()),
                        ))
                        .child(Spacer::new().style(Style::new().grow(1.0)))
                        .child(pin_button(cx, theme, peek_locked, toggle_pin))
                        .child(expand_button(cx, theme, expand)),
                )
                .child(
                    // Nook body: media + calendar side by side
                    Row::new()
                        .visible(move || peek_mode.get() == "Nook")
                        .gap(SPACE_XXL as u32)
                        .justify(Justify::Center)
                        .align(Align::Start)
                        .style(
                            Style::new()
                                .width(PEEK_W - 20.0)
                                .height(PEEK_H - 50.0)
                                .padding_top(SPACE_SM as u32)
                                .grow(1.0),
                        )
                        .child(media_column(
                            cx,
                            theme,
                            has_media,
                            playing,
                            track_title,
                            track_artist,
                            art_path,
                            play_pause,
                            previous,
                            next,
                        ))
                        .child(calendar_column(today_reminders, theme)),
                )
                .child(
                    // Tray body: full-width drop-zone card
                    tray_column(cx, theme, tray_refresh, active_path, tray_index)
                        .visible(move || peek_mode.get() == "Tray"),
                ),
        )
}

/// One Nook / Tray mode chip.
fn mode_pill(
    _cx: &Cx,
    theme: Memo<Theme>,
    label: &'static str,
    icon: Icon,
    mode: Signal<String>,
    on_activate: Option<Signal<u32>>,
) -> Button {
    let active = move || mode.get() == label;
    let on_activate = on_activate.map(|r| r.clone());
    Button::new(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .justify(Justify::Center)
            .style(Style::new().height(24.0))
            .child(m3_icon_fn(
                move || icon,
                move || active(),
                move || theme.get().palette.text,
                10.0,
            ))
            .child(Text::new(label).style(move || {
                let t = theme.get();
                text_style(&t, active())
            })),
    )
    .style(move || {
        let t = theme.get();
        let on = active();
        Style::new()
            .width(72.0)
            .height(24.0)
            .radius(RADIUS_MD)
            .background(if on {
                t.palette.accent
            } else {
                t.palette.surface_alt
            })
            .color(if on {
                t.on_accent()
            } else {
                t.palette.text_muted
            })
            .font(type_body_small().weight(if on { 700 } else { 400 }))
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| {
        mode.set(label.to_string());
        if let Some(r) = on_activate {
            r.update(|t| *t += 1);
        }
    })
}

fn text_style(theme: &Theme, active: bool) -> Style {
    if active {
        Style::new()
            .color(theme.palette.text)
            .font(type_title_small())
    } else {
        Style::new()
            .color(theme.palette.text_muted)
            .font(type_body_small())
    }
}

/// Pin / lock button: keeps the peek open (suppresses hover-leave collapse).
/// Highlights when pinned. Strictly a notch-pin — no Wayland session lock.
fn pin_button(
    _cx: &Cx,
    theme: Memo<Theme>,
    peek_locked: RwSignal<bool>,
    toggle_pin: impl Fn() + 'static,
) -> Button {
    let locked_icon = peek_locked.clone();
    let active_locked = peek_locked.clone();
    let style_locked = peek_locked.clone();
    Button::new(m3_icon_fn(
        move || {
            if locked_icon.get() {
                Icon::Lock
            } else {
                Icon::Unlock
            }
        },
        move || active_locked.get(),
        move || {
            let t = theme.get();
            if active_locked.get() {
                t.on_secondary_container()
            } else {
                t.palette.text_muted
            }
        },
        11.0,
    ))
    .style(move || {
        let t = theme.get();
        let on = style_locked.get();
        Style::new()
            .width(28.0)
            .height(28.0)
            .radius(RADIUS_PILL)
            .background(if on {
                t.secondary_container()
            } else {
                t.palette.surface_alt
            })
            .border(
                1.0,
                if on {
                    t.secondary_container()
                } else {
                    t.palette.border
                },
            )
            .color(if on {
                t.on_secondary_container()
            } else {
                t.palette.text_muted
            })
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| {
        toggle_pin();
    })
}

/// Expand button: opens the full notch (state 2).
fn expand_button(_cx: &Cx, theme: Memo<Theme>, expand: impl Fn(&Cx) + 'static) -> Button {
    Button::new(m3_icon_fn(
        move || Icon::Expand,
        move || false,
        move || theme.get().palette.text_muted,
        11.0,
    ))
    .style(move || {
        let t = theme.get();
        Style::new()
            .width(28.0)
            .height(28.0)
            .radius(RADIUS_LG)
            .background(Color::rgba(0, 0, 0, 0))
            .border(1.0, t.palette.border)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |cx| {
        expand(cx);
    })
}

/// One transport control. Borderless icon buttons so pointer hit-testing
/// stops at the control and never reaches the background click-to-expand
/// catcher behind it.
fn transport_button(
    theme: Memo<Theme>,
    icon: Icon,
    on_click: impl Fn(&Cx) + 'static + Clone,
) -> Button {
    Button::new(m3_icon_fn(
        move || icon,
        move || false,
        move || theme.get().palette.text,
        13.0,
    ))
    .style(Style::new().width(24.0).height(24.0).radius(0.0))
    .cursor(CursorShape::Pointer)
    .on_click(move |cx| on_click(cx))
}

/// Left column (Media): album art + title/artist + transport controls. Shows
/// the live track when MPRIS reports one playing, else the placeholder. The
/// title is ellipsized and the column is width-constrained so a long track
/// title can never collide with the calendar column to its right.
fn media_column(
    _cx: &Cx,
    theme: Memo<Theme>,
    has_media: Memo<bool>,
    playing: Memo<bool>,
    title: Memo<String>,
    artist: Memo<String>,
    art_path: Memo<Option<PathBuf>>,
    play_pause: impl Fn(&Cx) + 'static + Clone,
    previous: impl Fn(&Cx) + 'static + Clone,
    next: impl Fn(&Cx) + 'static + Clone,
) -> Column {
    let art_side = 82.0;
    let art = Stack::new()
        .style(Style::new().width(art_side).height(art_side))
        .child(
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(move || {
                    let t = theme.get();
                    Style::new()
                        .width(art_side)
                        .height(art_side)
                        .background(t.palette.surface_alt)
                        .border(1.0, t.palette.border)
                        .radius(RADIUS_LG)
                        .clip(true)
                })
                .child_when(
                    move || art_path.get().is_some(),
                    move |_cx| {
                        let path = art_path.get().unwrap();
                        Image::new(path)
                            .fit(Fit::Cover)
                            .width(art_side as u32)
                            .height(art_side as u32)
                    },
                )
                .child_when(
                    move || art_path.get().is_none(),
                    move |_cx| {
                        m3_icon_fn(
                            || Icon::Media,
                            move || false,
                            move || theme.get().palette.accent,
                            24.0,
                        )
                    },
                ),
        )
        .child(
            // Small purple app badge at bottom-right corner of the cover art.
            Column::new()
                .style(move || {
                    let t = theme.get();
                    Style::new()
                        .left(56.0)
                        .top(56.0)
                        .width(22.0)
                        .height(22.0)
                        .radius(RADIUS_XS)
                        .background(t.palette.accent)
                        .border(2.0, t.on_accent())
                })
                .child(m3_icon_fn(
                    move || Icon::Star,
                    move || true,
                    move || theme.get().on_accent(),
                    9.0,
                )),
        );

    let play = Button::new(m3_icon_fn(
        move || {
            if playing.get() {
                Icon::Pause
            } else {
                Icon::Play
            }
        },
        move || true,
        move || theme.get().palette.text,
        13.0,
    ))
    .style(Style::new().width(24.0).height(24.0).radius(0.0))
    .cursor(CursorShape::Pointer)
    .on_click(move |cx| play_pause(cx));

    let controls = Row::new()
        .gap(SPACE_LG as u32)
        .align(Align::Center)
        .justify(Justify::Center)
        .style(Style::new().height(24.0))
        .child(transport_button(theme, Icon::SkipPrevious, previous))
        .child(play)
        .child(transport_button(theme, Icon::SkipNext, next))
        .visible(move || has_media.get());

    Column::new()
        .align(Align::Start)
        .gap(SPACE_XS as u32)
        .style(Style::new().width(PEEK_MEDIA_W).height(86.0))
        .child(
            Row::new()
                .gap(PANE_GAP as u32)
                .justify(Justify::Start)
                .align(Align::Start)
                .style(Style::new().height(82.0))
                .child(art)
                .child(
                    Column::new()
                        .align(Align::Start)
                        .gap(SPACE_XS as u32)
                        .style(Style::new().height(82.0).width(PEEK_MEDIA_TEXT_W))
                        .child(
                            Text::new(move || title.get())
                                .elide(Elide::End)
                                .style(move || {
                                    let t = theme.get();
                                    Style::new().color(t.palette.text).font(type_title_medium())
                                }),
                        )
                        .child(
                            Text::new(move || artist.get())
                                .elide(Elide::End)
                                .style(move || {
                                    let t = theme.get();
                                    Style::new()
                                        .color(t.palette.text_muted)
                                        .font(type_body_small())
                                }),
                        )
                        .child(Spacer::new())
                        .child(controls),
                ),
        )
}

/// Right column (Tray): drag-scrollable recent shelf preview showing staged
/// files from the shared shelf manifest. Cards show a thumbnail/file icon,
/// elided name and size. Clicking the × removes only the shelf reference —
/// never the real file on disk. Dropping files stages their path references.
fn tray_column(
    cx: &Cx,
    theme: Memo<Theme>,
    tray_refresh: Signal<u32>,
    active_path: Signal<Option<String>>,
    tray_index: Signal<usize>,
) -> Column {
    let refresh = cx.signal(0u32);
    let poll_tick = cx.signal(0u32);
    let last_sig = cx.signal(serde_json::to_string(&load_shelf_items()).unwrap_or_default());
    let items = cx.memo(move || {
        let _ = refresh.get();
        let _ = tray_refresh.get();
        let _ = poll_tick.get();
        load_shelf_items()
    });
    cx.interval(std::time::Duration::from_millis(500), move || {
        let loaded = load_shelf_items();
        let sig = serde_json::to_string(&loaded).unwrap_or_default();
        if sig != last_sig.get() {
            last_sig.set(sig);
            poll_tick.update(|t| *t += 1);
        }
    });
    cx.effect(move || {
        let list = items.get();
        let active = active_path.get();
        let target = active
            .as_ref()
            .and_then(|ap| list.iter().position(|it| it.path == *ap))
            .unwrap_or(0);
        if !list.is_empty() && tray_index.get() != target {
            tray_index.set(target);
        } else if list.is_empty() && tray_index.get() != 0 {
            tray_index.set(0);
        }
    });

    const CHIP_W: f32 = 76.0;
    const CHIP_H: f32 = 88.0;
    const PREVIEW: f32 = 40.0;
    const CONTENT_W: f32 = 64.0;
    let tray_content_w = PEEK_W - 20.0 - 24.0;

    let chips = move || {
        let current = items.get();
        if current.is_empty() {
            return None;
        }
        Some(
            Button::new(
                ScrollView::new(
                    Row::new()
                        .gap(8)
                        .align(Align::Center)
                        .style(move || {
                            let list = items.get();
                            let chips_w = list.len() as f32 * CHIP_W
                                + (list.len().saturating_sub(1) as f32) * 8.0;
                            let w = tray_content_w.max(chips_w);
                            Style::new().width(w).height(CHIP_H)
                        })
                        .children_keyed(
                            move || items.get(),
                            |item: &ShelfItem| item.path.clone(),
                            move |_cx: &Cx, item| {
                                let item = item.get();
                                let index = items
                                    .get()
                                    .iter()
                                    .position(|it| it.path == item.path)
                                    .unwrap_or(0);
                                let path = item.path.clone();
                                let path_image = path.clone();
                                let path_rm = path.clone();
                                let path_open = path.clone();
                                let path_drag = path.clone();
                                let path_active = path.clone();
                                let is_img = item.is_image;
                                let is_zip = item.is_zip;
                                let name = item.name.clone();
                                let size = item.size.clone();

                                let preview = Column::new()
                                    .align(Align::Center)
                                    .justify(Justify::Center)
                                    .style(
                                        Style::new()
                                            .width(PREVIEW)
                                            .height(PREVIEW)
                                            .radius(RADIUS_SM)
                                            .clip(true)
                                            .background(Color::rgba(0, 0, 0, 0))
                                            .border(0.0, Color::rgba(0, 0, 0, 0)),
                                    )
                                    .child_when(
                                        move || is_img,
                                        move |_cx| {
                                            Image::new(PathBuf::from(&path_image))
                                                .fit(Fit::Cover)
                                                .style(Style::new().width(PREVIEW).height(PREVIEW))
                                        },
                                    )
                                    .child_when(
                                        move || !is_img,
                                        move |_cx| {
                                            Column::new()
                                                .align(Align::Center)
                                                .justify(Justify::Center)
                                                .style(move || {
                                                    let t = theme.get();
                                                    Style::new()
                                                        .width(PREVIEW)
                                                        .height(PREVIEW)
                                                        .radius(RADIUS_SM)
                                                        .background(t.palette.surface_alt)
                                                        .border(1.0, t.palette.border)
                                                })
                                                .child(m3_icon_fn(
                                                    move || {
                                                        if is_zip {
                                                            Icon::Archive
                                                        } else {
                                                            Icon::File
                                                        }
                                                    },
                                                    move || false,
                                                    move || theme.get().palette.accent,
                                                    16.0,
                                                ))
                                        },
                                    );

                                let remove = Button::new(m3_icon_fn(
                                    move || Icon::Close,
                                    move || false,
                                    move || theme.get().palette.danger,
                                    8.0,
                                ))
                                .style(move || {
                                    let t = theme.get();
                                    Style::new()
                                        .width(16.0)
                                        .height(16.0)
                                        .radius(RADIUS_PILL)
                                        .background(Color::rgba(
                                            t.palette.danger.r,
                                            t.palette.danger.g,
                                            t.palette.danger.b,
                                            0x3B,
                                        ))
                                        .border(1.0, t.palette.danger)
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_cx| {
                                    remove_shelf_path(&path_rm);
                                    tray_refresh.update(|t| *t += 1);
                                });

                                let card = Column::new()
                                    .align(Align::Center)
                                    .justify(Justify::SpaceBetween)
                                    .gap(2)
                                    .style(move || {
                                        let active = active_path.get().as_deref()
                                            == Some(path_active.as_str());
                                        let focused = index == tray_index.get();
                                        let t = theme.get();
                                        Style::new()
                                            .width(CHIP_W)
                                            .height(CHIP_H)
                                            .padding(6u32, 6u32)
                                            .radius(RADIUS_MD)
                                            .background(if active || focused {
                                                t.palette.surface_alt
                                            } else {
                                                t.palette.surface
                                            })
                                            .border(
                                                if active || focused { 1.5 } else { 1.0 },
                                                if active || focused {
                                                    t.palette.accent
                                                } else {
                                                    t.palette.border
                                                },
                                            )
                                    })
                                    .child(preview)
                                    .child(Text::new(name.clone()).elide(Elide::Middle).style(
                                        move || {
                                            let t = theme.get();
                                            Style::new()
                                                .width(CONTENT_W)
                                                .height(12.0)
                                                .color(t.palette.text)
                                                .font(Font::new(UI_FONT, 10.0).weight(700))
                                                .text_align(TextAlign::Center)
                                        },
                                    ))
                                    .child(Text::new(size).style(move || {
                                        let t = theme.get();
                                        Style::new()
                                            .width(CONTENT_W)
                                            .height(10.0)
                                            .color(t.palette.text_muted)
                                            .font(Font::new(UI_FONT, 9.0))
                                            .text_align(TextAlign::Center)
                                    }));

                                Button::new(
                                    Stack::new()
                                        .style(Style::new().width(CHIP_W).height(CHIP_H))
                                        .child(card)
                                        .child(
                                            Column::new()
                                                .align(Align::End)
                                                .justify(Justify::Start)
                                                .style(
                                                    Style::new()
                                                        .width(CHIP_W)
                                                        .height(CHIP_H)
                                                        .padding(4u32, 4u32),
                                                )
                                                .child(remove),
                                        ),
                                )
                                .style(
                                    Style::new()
                                        .padding(0, 0)
                                        .background(Color::rgba(0, 0, 0, 0))
                                        .border(0.0, Color::rgba(0, 0, 0, 0))
                                        .width(CHIP_W)
                                        .height(CHIP_H),
                                )
                                .cursor(CursorShape::Pointer)
                                .focus(move || index == tray_index.get())
                                .drag_content(Some(DragContent::Uris(vec![path_drag])))
                                .on_drag(move |_cx, drag| {
                                    crate::notch::set_dragging(drag.phase != DragPhase::End);
                                })
                                .on_click(move |_cx| {
                                    tray_index.set(index);
                                    active_path.set(Some(path_open.clone()));
                                    let _ = std::process::Command::new("xdg-open")
                                        .arg(path_open.clone())
                                        .spawn();
                                })
                                .on_key(move |_, e| {
                                    let list = items.get();
                                    let len = list.len();
                                    if len == 0 {
                                        return false;
                                    }
                                    let mut idx = tray_index.get();
                                    match e.key {
                                        Key::Left => idx = idx.saturating_sub(1),
                                        Key::Right => idx = (idx + 1).min(len - 1),
                                        Key::Up => idx = idx.saturating_sub(1),
                                        Key::Down => idx = (idx + 1).min(len - 1),
                                        Key::Home => idx = 0,
                                        Key::End => idx = len - 1,
                                        _ => return false,
                                    }
                                    tray_index.set(idx);
                                    if let Some(it) = list.get(idx) {
                                        active_path.set(Some(it.path.clone()));
                                    }
                                    true
                                })
                            },
                        ),
                )
                .horizontal(true)
                .style(Style::new().width(tray_content_w).height(CHIP_H)),
            )
            .style(
                Style::new()
                    .padding(0, 0)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(0.0, Color::rgba(0, 0, 0, 0))
                    .width(tray_content_w)
                    .height(CHIP_H),
            ),
        )
    };

    let tray_inner_h = PEEK_H - 46.0 - 16.0;
    Column::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(PEEK_W - 20.0)
                .height(PEEK_H - 46.0)
                .padding(8u32, 12u32)
                .background(t.palette.bg)
                .border(1.0, t.palette.border)
                .radius(RADIUS_LG)
                .clip(true)
        })
        .child_when(
            move || items.get().is_empty(),
            move |_cx| {
                Column::new()
                    .style(Style::new().width(tray_content_w).height(tray_inner_h))
                    .align(Align::Center)
                    .justify(Justify::Center)
                    .child(
                        Row::new()
                            .align(Align::Center)
                            .justify(Justify::Center)
                            .gap(PANE_GAP as u32)
                            .child(m3_icon_fn(
                                move || Icon::FolderOpen,
                                move || false,
                                move || theme.get().palette.accent,
                                16.0,
                            ))
                            .child(Text::new("Drop files here to stage in Tray").style(
                                move || {
                                    let t = theme.get();
                                    Style::new()
                                        .color(t.palette.text_muted)
                                        .font(type_body_medium())
                                },
                            )),
                    )
            },
        )
        .child_when(
            move || !items.get().is_empty(),
            move |_| {
                Column::new()
                    .style(Style::new().width(tray_content_w).height(tray_inner_h))
                    .align(Align::Center)
                    .justify(Justify::Center)
                    .child(chips().unwrap())
            },
        )
}

const REMINDER_MAX_WORDS: usize = 4;
const REMINDER_ROW_W: f32 = 202.0;
const REMINDER_PAD: f32 = CARD_PADDING_COMPACT;
const REMINDER_GAP: f32 = 8.0;
const REMINDER_DOT_W: f32 = 7.0;
const REMINDER_TITLE_GAP: f32 = 8.0;
const REMINDER_TIME_W: f32 = 44.0;

fn fit_reminder_title(title: &str, max_words: usize) -> String {
    let words: Vec<&str> = title.split_whitespace().collect();
    if words.len() <= max_words {
        title.to_string()
    } else if max_words == 0 {
        "…".to_string()
    } else {
        format!("{}…", words[..max_words].join(" "))
    }
}

/// Center column (Calendar): bold month beside a 5-day week strip, with
/// today's reminders listed beneath Dec.
fn calendar_column(reminders: Memo<Vec<(String, String, String)>>, theme: Memo<Theme>) -> Column {
    let week = week_days();
    let reminder_title_w =
        REMINDER_ROW_W - 2.0 * REMINDER_PAD - 2.0 * REMINDER_GAP - REMINDER_DOT_W - REMINDER_TIME_W;

    Column::new()
        .align(Align::Start)
        .gap(8)
        .style(Style::new().width(202.0).height(108.0).padding_top(0))
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .justify(Justify::Start)
                .style(Style::new().height(36.0))
                .child(Text::new("Dec").style(move || {
                    let t = theme.get();
                    Style::new()
                        .color(t.palette.text)
                        .font(type_display_small())
                }))
                .child(week_strip(week, theme)),
        )
        .child(
            Stack::new()
                .style(Style::new().width(202.0).height(64.0).grow(1.0).clip(true))
                .child(
                    ScrollView::new(
                        Column::new()
                            .align(Align::Center)
                            .justify(Justify::Start)
                            .gap(SPACE_XS as u32)
                            .style(Style::new().padding_top(2))
                            .child_when(
                                move || !reminders.get().is_empty(),
                                move |_cx| {
                                    Column::new()
                                        .gap(SPACE_XS as u32)
                                        .style(Style::new().padding_bottom(6))
                                        .children_keyed(
                                            move || reminders.get(),
                                            |r| format!("{}-{}", r.0, r.1),
                                            move |_cx, r| {
                                                let r = r.get();
                                                Row::new()
                                                    .gap(REMINDER_GAP as u32)
                                                    .align(Align::Center)
                                                    .justify(Justify::SpaceBetween)
                                                    .style(move || {
                                                        let t = theme.get();
                                                        Style::new()
                                                            .width(REMINDER_ROW_W)
                                                            .height(22.0)
                                                            .padding(0, REMINDER_PAD as u32)
                                                            .background(t.palette.surface_alt)
                                                            .border(1.0, t.palette.border)
                                                            .radius(RADIUS_SM)
                                                    })
                                                    .child(
                                                        Row::new()
                                                            .gap(REMINDER_TITLE_GAP as u32)
                                                            .align(Align::Center)
                                                            .child(m3_icon_fn(
                                                                move || Icon::Circle,
                                                                move || true,
                                                                move || theme.get().palette.accent,
                                                                7.0,
                                                            ))
                                                            .child(
                                                                Text::new(fit_reminder_title(
                                                                    &r.1,
                                                                    REMINDER_MAX_WORDS,
                                                                ))
                                                                .elide(Elide::End)
                                                                .style(move || {
                                                                    let t = theme.get();
                                                                    Style::new()
                                                                        .color(t.palette.text)
                                                                        .font(type_label_small())
                                                                        .width(reminder_title_w)
                                                                }),
                                                            ),
                                                    )
                                                    .child(Text::new(r.2.clone()).style(
                                                        move || {
                                                            let t = theme.get();
                                                            Style::new()
                                                                .color(t.palette.accent)
                                                                .font(type_label_small())
                                                                .width(REMINDER_TIME_W)
                                                                .text_align(TextAlign::End)
                                                        },
                                                    ))
                                            },
                                        )
                                },
                            )
                            .child_when(
                                move || reminders.get().is_empty(),
                                move |_cx| {
                                    Column::new()
                                        .align(Align::Center)
                                        .justify(Justify::Center)
                                        .style(Style::new().height(60.0))
                                        .child(Text::new("Nothing for today").style(move || {
                                            let t = theme.get();
                                            Style::new()
                                                .color(t.palette.text_muted)
                                                .font(type_label_small())
                                                .line_height(0.85)
                                        }))
                                },
                            ),
                    )
                    .style(Style::new().width(202.0).height(64.0)),
                )
                .child_when(
                    move || reminders.get().len() > 2,
                    move |_cx| {
                        Stack::new().style(
                            Style::new()
                                .left(0.0)
                                .top(50.0)
                                .width(202.0)
                                .height(12.0)
                                .background(Color::rgba(0, 0, 0, 0))
                                .gradient(Gradient::linear(
                                    180.0,
                                    Color::rgba(0, 0, 0, 0),
                                    Color::rgba(0, 0, 0, 217),
                                )),
                        )
                    },
                ),
        )
}

/// Five days centered on today with their distance from today, where
/// `0` is today. Day numbers are real calendar dates, so they roll over
/// month boundaries correctly.
fn week_days() -> Vec<(String, String, i32)> {
    let today = crabshell::jiff::Zoned::now().date();
    let names = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
    let mut out = Vec::with_capacity(5);
    for offset in -2..=2i32 {
        let d = if offset >= 0 {
            today
                .checked_add(crabshell::jiff::Span::new().days(offset as i64))
                .unwrap_or(today)
        } else {
            today
                .checked_sub(crabshell::jiff::Span::new().days(-offset as i64))
                .unwrap_or(today)
        };
        let idx = d.weekday().to_sunday_zero_offset() as usize;
        out.push((names[idx].to_string(), d.day().to_string(), offset));
    }
    out
}

/// 5-day horizontal week strip: a tapered depth carousel around today.
/// Today is a filled accent badge, adjacent days are smaller and dimmer,
/// and the outer two days fade into shadow previews.
fn week_strip(week: Vec<(String, String, i32)>, theme: Memo<Theme>) -> Row {
    let mut row = Row::new()
        .gap(4)
        .align(Align::Center)
        .style(Style::new().height(36.0));
    for (name, num, offset) in week {
        row = row.child(match offset {
            0 => Column::new()
                .justify(Justify::Center)
                .align(Align::Center)
                .gap(2)
                .style(move || {
                    let t = theme.get();
                    Style::new()
                        .width(32.0)
                        .height(36.0)
                        .radius(RADIUS_SM)
                        .background(t.palette.accent)
                        .padding(4, 2)
                })
                .child(Text::new(name.clone()).style(move || {
                    let t = theme.get();
                    Style::new().color(t.on_accent()).font(text_bold(8.0))
                }))
                .child(Text::new(num).style(move || {
                    let t = theme.get();
                    Style::new().color(t.on_accent()).font(text_bold(13.0))
                })),
            _ if offset.abs() == 1 => Column::new()
                .justify(Justify::Center)
                .align(Align::Center)
                .style(Style::new().width(24.0).height(30.0).opacity(0.75))
                .child(Text::new(num).style(move || {
                    let t = theme.get();
                    Style::new()
                        .color(t.palette.text_muted)
                        .font(text(11.5).weight(500))
                })),
            _ => Column::new()
                .justify(Justify::Center)
                .align(Align::Center)
                .style(Style::new().width(20.0).height(26.0).opacity(0.45))
                .child(Text::new(num).style(move || {
                    let t = theme.get();
                    Style::new().color(t.palette.text_muted).font(text(9.5))
                })),
        });
    }
    row
}
