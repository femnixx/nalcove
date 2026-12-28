//! Tab 16 — Notifications. Grouped by app, with urgency color, time ago,
//! dismiss-all, dismiss-app, and Do Not Disturb toggle. Uses
//! `cx.notifications()` (D-Bus notification server via crabshell-services).
//! No session-lock or screen-lock APIs.

use crate::shell::TabLayout;
use crate::tabs::settings::{config_path, load_config, save_config_at};
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;

#[derive(Clone, PartialEq)]
struct NotifGroup {
    app_name: String,
    items: Vec<NotifItem>,
    latest_time: u64,
    expanded: bool,
}

#[derive(Clone, PartialEq)]
struct NotifItem {
    id: u32,
    summary: String,
    body: String,
    urgency: u8,
    timestamp: u64,
}

fn time_ago(ts: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let diff = now.saturating_sub(ts);
    if diff < 60 {
        "Just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86400)
    }
}

pub fn notifs_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let notifications = cx.notifications();
    let list = notifications.list();
    let dnd = cx.signal(load_config().general.do_not_disturb);
    let time_filter = cx.signal("All".to_string());
    let expanded_groups = cx.signal(std::collections::HashMap::<String, bool>::new());

    let now_ms = cx.memo(move || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            * 1000
    });

    let grouped = cx.memo(move || {
        let items = list.get();
        let now = now_ms.get();
        let day_ms = 86400000u64;
        let filter = time_filter.get();

        let mut groups: std::collections::HashMap<String, NotifGroup> =
            std::collections::HashMap::new();
        let mut order: Vec<String> = Vec::new();

        for n in items.iter() {
            let ts = n
                .received
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            let age = now.saturating_sub(ts);
            match filter.as_str() {
                "Today" if age > day_ms => continue,
                "Yesterday" if !(age > day_ms && age <= day_ms * 2) => continue,
                "Older" if age <= day_ms * 2 => continue,
                _ => {}
            }
            let app = if n.app_name.is_empty() {
                "System".to_string()
            } else {
                n.app_name.clone()
            };
            if !groups.contains_key(&app) {
                groups.insert(
                    app.clone(),
                    NotifGroup {
                        app_name: app.clone(),
                        items: Vec::new(),
                        latest_time: ts,
                        expanded: false,
                    },
                );
                order.push(app.clone());
            }
            if let Some(g) = groups.get_mut(&app) {
                g.items.push(NotifItem {
                    id: n.id,
                    summary: n.summary.clone(),
                    body: n.body.clone(),
                    urgency: match n.urgency {
                        Urgency::Critical => 2,
                        Urgency::Low => 0,
                        _ => 1,
                    },
                    timestamp: ts,
                });
                if ts > g.latest_time {
                    g.latest_time = ts;
                }
            }
        }

        let mut result: Vec<NotifGroup> = order
            .into_iter()
            .map(|app| groups.remove(&app).unwrap())
            .collect();
        result.sort_by(|a, b| b.latest_time.cmp(&a.latest_time));

        let exp = expanded_groups.get();
        for g in result.iter_mut() {
            g.expanded = exp.get(&g.app_name).copied().unwrap_or(false);
        }
        result
    });

    let dnd_toggle = {
        move || {
            let next = !dnd.get();
            dnd.set(next);
            let mut cfg = load_config();
            cfg.general.do_not_disturb = next;
            let _ = save_config_at(&cfg, &config_path());
        }
    };

    let clear_all = {
        let notifications = notifications.clone();
        move || {
            notifications.clear();
        }
    };

    let dismiss_app = {
        let notifications = notifications.clone();
        let expanded_groups = expanded_groups.clone();
        move |app_name: String| {
            let to_dismiss: Vec<u32> = list
                .get()
                .iter()
                .filter(|n| n.app_name == app_name)
                .map(|n| n.id)
                .collect();
            for id in to_dismiss {
                notifications.dismiss(id);
            }
            expanded_groups.update(|m| {
                m.remove(&app_name);
            });
        }
    };

    let toggle_group = {
        let expanded_groups = expanded_groups.clone();
        move |app_name: String| {
            expanded_groups.update(|m| {
                if m.contains_key(&app_name) {
                    m.remove(&app_name);
                } else {
                    m.insert(app_name.clone(), true);
                }
            });
        }
    };

    let header = Row::new()
        .gap(PANE_GAP as u32)
        .align(Align::Center)
        .style(Style::new().width(layout.content_width).height(32.0))
        .child(m3_title(theme, "Notifications"))
        .child(
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .height(20.0)
                        .radius(RADIUS_SM)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.border),
                )
                .child(
                    Text::new(move || list.get().len().to_string()).style(
                        Style::new()
                            .color(theme.get().palette.accent)
                            .font(type_label_small()),
                    ),
                )
                .visible(move || !list.get().is_empty()),
        )
        .child(Spacer::new().style(Style::new().grow(1.0)))
        .child(
            Button::new(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .child(
                        Text::new(move || {
                            if dnd.get() {
                                "notifications".to_string()
                            } else {
                                "notifications".to_string()
                            }
                        })
                        .style(Style::new().font(icon(10.0)).color(
                            if dnd.get() {
                                theme.get().palette.accent
                            } else {
                                theme.get().palette.text_muted
                            },
                        )),
                    )
                    .child(
                        Text::new(move || {
                            if dnd.get() {
                                "Focus".to_string()
                            } else {
                                "Alerts".to_string()
                            }
                        })
                        .style(
                            Style::new()
                                .color(if dnd.get() {
                                    theme.get().palette.accent
                                } else {
                                    theme.get().palette.text_muted
                                })
                                .font(type_label_small()),
                        ),
                    ),
            )
            .style(move || {
                Style::new()
                    .height(28.0)
                    .padding(0, 12)
                    .radius(RADIUS_PILL)
                    .background(if dnd.get() {
                        Color::rgba(
                            theme.get().palette.accent.r,
                            theme.get().palette.accent.g,
                            theme.get().palette.accent.b,
                            0x2D,
                        )
                    } else {
                        theme.get().palette.surface_alt
                    })
                    .border(
                        1.0,
                        if dnd.get() {
                            Color::rgba(
                                theme.get().palette.accent.r,
                                theme.get().palette.accent.g,
                                theme.get().palette.accent.b,
                                0x73,
                            )
                        } else {
                            theme.get().palette.border
                        },
                    )
                    .color(theme.get().palette.text)
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| dnd_toggle()),
        )
        .child(
            Button::new(crate::ui::icon_text_fn(
                move || crate::icons::Icon::Settings,
                move || false,
                move || theme.get().palette.text_muted,
                11.0,
            ))
            .style(
                Style::new()
                    .width(28.0)
                    .height(26.0)
                    .radius(RADIUS_LG)
                    .background(theme.get().palette.surface_alt)
                    .border(1.0, theme.get().palette.border)
                    .color(theme.get().palette.text),
            )
            .hover_style(
                Style::new()
                    .background(Color::rgba(
                        theme.get().palette.danger.r,
                        theme.get().palette.danger.g,
                        theme.get().palette.danger.b,
                        0x3A,
                    ))
                    .border(1.0, theme.get().palette.danger)
                    .color(theme.get().palette.danger),
            )
            .cursor(CursorShape::Pointer)
            .visible(move || !list.get().is_empty())
            .on_click(move |_| clear_all()),
        );

    let filter_row = Row::new()
        .gap(4)
        .align(Align::Center)
        .padding(3, 3)
        .style(
            Style::new()
                .width(layout.content_width)
                .height(34.0)
                .radius(RADIUS_MD)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border),
        )
        .children_keyed(
            move || vec!["All", "Today", "Yesterday", "Older"],
            |s| s.to_string(),
            move |_cx, filter| {
                let f = filter.get();
                let label = f.to_string();
                let active = move || time_filter.get() == f;
                Button::new(Text::new(label.clone()).style(move || {
                    let active = active();
                    Style::new()
                        .color(if active {
                            theme.get().on_accent()
                        } else {
                            theme.get().palette.text_muted
                        })
                        .font(Font::new(UI_FONT, 11.0).weight(if active { 700 } else { 400 }))
                }))
                .style(move || {
                    let active = active();
                    Style::new()
                        .height(28.0)
                        .grow(1.0)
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
                        .color(theme.get().palette.text)
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_| time_filter.set(label.clone()))
            },
        );

    let empty_state = Column::new()
        .gap(PANE_GAP as u32)
        .justify(Justify::Center)
        .align(Align::Center)
        .style(Style::new().width(layout.content_width).grow(1.0))
        .child(
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .width(52.0)
                        .height(52.0)
                        .radius(RADIUS_PILL)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.border),
                )
                .child(
                    Text::new(move || {
                        if dnd.get() {
                            "notifications".to_string()
                        } else {
                            "notifications".to_string()
                        }
                    })
                    .style(Style::new().font(icon(20.0)).color(
                        if dnd.get() {
                            theme.get().palette.accent
                        } else {
                            theme.get().palette.text_muted
                        },
                    )),
                ),
        )
        .child(
            Text::new(move || {
                if dnd.get() {
                    "Focus is on".to_string()
                } else {
                    "No New Notifications".to_string()
                }
            })
            .style(
                Style::new()
                    .color(theme.get().palette.text)
                    .font(type_title_medium()),
            ),
        )
        .child(
            Text::new(move || {
                if dnd.get() {
                    "Alerts are muted while Do Not Disturb is enabled.".to_string()
                } else {
                    "You're all caught up.".to_string()
                }
            })
            .style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_body_small())
                    .text_align(TextAlign::Center),
            ),
        )
        .visible(move || grouped.get().is_empty());

    let list_view = Column::new()
        .gap(8)
        .align(Align::Stretch)
        .style(Style::new().width(layout.content_width))
        .children_keyed(
            move || grouped.get(),
            |g| g.app_name.clone(),
            move |_cx, group| {
                let group = group.clone();
                let app_name = group.get().app_name.clone();
                let dismiss_name = app_name.clone();
                let dismiss_app = dismiss_app.clone();
                let toggle_group = toggle_group.clone();

                m3_card_compact(theme)
                    .gap(8)
                    .child(
                        Row::new()
                            .gap(PANE_GAP as u32)
                            .align(Align::Start)
                            .child(
                                Column::new()
                                    .align(Align::Center)
                                    .justify(Justify::Center)
                                    .style(
                                        Style::new()
                                            .width(34.0)
                                            .height(34.0)
                                            .radius(RADIUS_SM)
                                            .background(theme.get().palette.surface_alt)
                                            .border(1.0, theme.get().palette.border),
                                    )
                                    .child(crate::ui::icon_text_fn(
                                        move || crate::icons::Icon::Settings,
                                        move || false,
                                        move || theme.get().palette.accent,
                                        13.0,
                                    )),
                            )
                            .child(
                                Column::new()
                                    .align(Align::Start)
                                    .gap(2)
                                    .style(Style::new().grow(1.0))
                                    .child(
                                        Row::new()
                                            .gap(8)
                                            .align(Align::Center)
                                            .style(Style::new().height(16.0))
                                            .child(
                                                Text::new(move || group.get().app_name.clone())
                                                    .elide(Elide::End)
                                                    .style(
                                                        Style::new()
                                                            .color(theme.get().palette.text)
                                                            .font(type_title_small())
                                                            .grow(1.0),
                                                    ),
                                            )
                                            .child(
                                                Text::new(move || {
                                                    let g = group.clone();
                                                    g.get()
                                                        .items
                                                        .first()
                                                        .map(|h| time_ago(h.timestamp))
                                                        .unwrap_or_default()
                                                })
                                                .style(
                                                    Style::new()
                                                        .color(theme.get().palette.text_muted)
                                                        .font(type_label_small()),
                                                ),
                                            ),
                                    )
                                    .child(
                                        Text::new(move || {
                                            let g = group.clone();
                                            g.get()
                                                .items
                                                .first()
                                                .map(|h| h.summary.clone())
                                                .unwrap_or_else(|| "Notification".to_string())
                                        })
                                        .elide(Elide::End)
                                        .style(
                                            Style::new()
                                                .color(theme.get().palette.text)
                                                .font(type_title_small())
                                                .grow(1.0),
                                        ),
                                    )
                                    .child_when(
                                        move || {
                                            let g = group.clone();
                                            g.get()
                                                .items
                                                .first()
                                                .map_or(true, |h| !h.body.is_empty())
                                        },
                                        move |_cx| {
                                            Text::new(move || {
                                                let g = group.clone();
                                                g.get()
                                                    .items
                                                    .first()
                                                    .and_then(|h| {
                                                        (!h.body.is_empty())
                                                            .then_some(h.body.clone())
                                                    })
                                                    .unwrap_or_default()
                                            })
                                            .style(
                                                Style::new()
                                                    .color(theme.get().palette.text_muted)
                                                    .font(type_label_small()),
                                            )
                                            .visible(move || {
                                                let g = group.clone();
                                                g.get()
                                                    .items
                                                    .first()
                                                    .map_or(true, |h| !h.body.is_empty())
                                            })
                                            .max_lines(move || {
                                                let g = group.clone();
                                                if g.get().expanded { 8 } else { 2 }
                                            })
                                            .elide(Elide::End)
                                        },
                                    ),
                            ),
                    )
                    .child(
                        Row::new()
                            .gap(8)
                            .align(Align::Start)
                            .style(Style::new().height(20.0))
                            .child_when(
                                move || {
                                    let g = group.clone();
                                    g.get().items.len() > 1
                                },
                                move |_cx| {
                                    let label = move || {
                                        let g = group.clone();
                                        let g = g.get();
                                        if g.expanded {
                                            "Show less".to_string()
                                        } else {
                                            format!("{} more", g.items.len().saturating_sub(1))
                                        }
                                    };
                                    let arrow = move || {
                                        let g = group.clone();
                                        if g.get().expanded {
                                            "expand_less".to_string()
                                        } else {
                                            "expand_more".to_string()
                                        }
                                    };
                                    let toggle_group_btn = {
                                        let app = app_name.clone();
                                        let tg = toggle_group.clone();
                                        move || tg(app.clone())
                                    };
                                    Button::new(
                                        Row::new()
                                            .gap(5)
                                            .align(Align::Center)
                                            .style(
                                                Style::new()
                                                    .height(20.0)
                                                    .radius(RADIUS_SM)
                                                    .background(theme.get().palette.surface_alt)
                                                    .border(1.0, theme.get().palette.border),
                                            )
                                            .child(
                                                Text::new(label).style(
                                                    Style::new()
                                                        .color(theme.get().palette.text_muted)
                                                        .font(type_label_small()),
                                                ),
                                            )
                                            .child(
                                                Text::new(arrow).style(
                                                    Style::new()
                                                        .font(icon(8.0))
                                                        .color(theme.get().palette.text_muted),
                                                ),
                                            ),
                                    )
                                    .style(
                                        Style::new()
                                            .height(20.0)
                                            .radius(RADIUS_SM)
                                            .background(theme.get().palette.surface_alt)
                                            .border(1.0, theme.get().palette.border)
                                            .color(theme.get().palette.text),
                                    )
                                    .cursor(CursorShape::Pointer)
                                    .on_click(move |_| toggle_group_btn())
                                },
                            )
                            .child(Spacer::new().style(Style::new().grow(1.0)))
                            .child(
                                Text::new("Clear").style(
                                    Style::new()
                                        .color(theme.get().palette.text_muted)
                                        .font(type_label_small()),
                                ),
                            )
                            .child(
                                Button::new(crate::ui::icon_text_fn(
                                    move || crate::icons::Icon::Settings,
                                    move || false,
                                    move || theme.get().palette.text_muted,
                                    10.0,
                                ))
                                .style(
                                    Style::new()
                                        .width(22.0)
                                        .height(20.0)
                                        .radius(RADIUS_SM)
                                        .background(Color::rgba(0, 0, 0, 0)),
                                )
                                .hover_style(
                                    Style::new()
                                        .background(Color::rgba(
                                            theme.get().palette.danger.r,
                                            theme.get().palette.danger.g,
                                            theme.get().palette.danger.b,
                                            0x3A,
                                        ))
                                        .border(1.0, theme.get().palette.danger)
                                        .color(theme.get().palette.danger),
                                )
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_| dismiss_app(dismiss_name.clone())),
                            ),
                    )
                    .child_when(
                        move || {
                            let g = group.clone();
                            let g = g.get();
                            g.expanded && g.items.len() > 1
                        },
                        move |_cx| {
                            let group = group.clone();
                            Column::new()
                                .gap(4)
                                .child(
                                    Row::new().style(
                                        Style::new()
                                            .height(1.0)
                                            .background(theme.get().palette.border),
                                    ),
                                )
                                .children_keyed(
                                    move || group.get().items[1..].to_vec(),
                                    |i| i.id.to_string(),
                                    move |_cx, extra| {
                                        let item = extra.get();
                                        let has_body = !item.body.is_empty();
                                        let summary = {
                                            let e = item.clone();
                                            move || e.summary.clone()
                                        };
                                        let body = {
                                            let e = item.clone();
                                            move || e.body.clone()
                                        };
                                        let timestamp = item.timestamp;
                                        Column::new()
                                            .gap(0)
                                            .child(
                                                Row::new()
                                                    .gap(8)
                                                    .align(Align::Start)
                                                    .style(Style::new().height(16.0))
                                                    .child(
                                                        Text::new(move || summary())
                                                            .elide(Elide::End)
                                                            .style(
                                                                Style::new()
                                                                    .color(theme.get().palette.text)
                                                                    .font(type_label_small())
                                                                    .grow(1.0),
                                                            ),
                                                    )
                                                    .child(
                                                        Text::new(move || time_ago(timestamp))
                                                            .style(
                                                                Style::new()
                                                                    .color(
                                                                        theme
                                                                            .get()
                                                                            .palette
                                                                            .text_muted,
                                                                    )
                                                                    .font(type_label_small()),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                Text::new(move || body())
                                                    .style(
                                                        Style::new()
                                                            .color(theme.get().palette.text_muted)
                                                            .font(type_label_small()),
                                                    )
                                                    .visible(has_body)
                                                    .max_lines(4)
                                                    .elide(Elide::End),
                                            )
                                    },
                                )
                        },
                    )
            },
        );

    Column::new()
        .gap(PANE_GAP as u32)
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height)
                .padding_top(TAB_MARGIN_TOP as u32)
                .padding_bottom(TAB_MARGIN_BOTTOM as u32)
                .padding_left(TAB_MARGIN_X as u32)
                .padding_right(TAB_MARGIN_X as u32)
                .color(theme.get().palette.text),
        )
        .child(header)
        .child(filter_row)
        .child(
            Column::new()
                .style(Style::new().width(layout.content_width).grow(1.0))
                .child(empty_state)
                .child(
                    ScrollView::new(list_view)
                        .style(Style::new().width(layout.content_width).grow(1.0))
                        .visible(move || !grouped.get().is_empty()),
                ),
        )
}
