//! Tab 5 — Calendar. Month grid, selected-day reminders, and a local/custom
//! time picker. Ported from `CalendarTab.qml`.

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::{m3_card, m3_card_compact};
use crabshell::prelude::*;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
            if leap { 29 } else { 28 }
        }
        _ => 30,
    }
}

/// Sakamoto's algorithm; 0 = Sunday.
fn weekday(year: i32, month: u32, day: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    (y + y / 4 - y / 100 + y / 400 + T[(month - 1) as usize] + day as i32).rem_euclid(7) as u32
}

fn pad2(v: u32) -> String {
    format!("{v:02}")
}

fn date_key(year: i32, month: u32, day: u32) -> String {
    format!("{year}-{}-{}", pad2(month + 1), pad2(day))
}

#[derive(Clone, PartialEq)]
struct Reminder {
    id: u64,
    date: String,
    title: String,
    time: String,
}

#[derive(Clone, PartialEq)]
struct Cell {
    key: String,
    day: u32,
    in_month: bool,
    is_today: bool,
    events: usize,
}

fn events_path() -> String {
    format!(
        "{}/.local/share/glossy-notch-events.json",
        std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
    )
}

fn persist_reminders(date: &str, reminders: &[Reminder]) {
    let path = events_path();
    let mut map: serde_json::Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|d| serde_json::from_str(&d).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    let arr: Vec<serde_json::Value> = reminders
        .iter()
        .filter(|r| r.date == date)
        .map(|r| serde_json::json!({"id": r.id.to_string(), "title": r.title, "time": r.time}))
        .collect();
    map[date] = serde_json::Value::Array(arr);
    let _ = std::fs::write(path, serde_json::to_string_pretty(&map).unwrap_or_default());
}

fn load_reminders() -> Vec<Reminder> {
    let path = events_path();
    let data = match std::fs::read_to_string(&path) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let map: serde_json::Value = match serde_json::from_str(&data) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let mut out: Vec<Reminder> = Vec::new();
    if let Some(obj) = map.as_object() {
        for (date, arr) in obj {
            if let Some(items) = arr.as_array() {
                for v in items {
                    let id = v
                        .get("id")
                        .and_then(|i| i.as_str())
                        .and_then(|s| s.parse::<u64>().ok())
                        .or_else(|| v.get("id").and_then(|i| i.as_u64()))
                        .unwrap_or(0);
                    out.push(Reminder {
                        id,
                        date: date.clone(),
                        title: v
                            .get("title")
                            .and_then(|t| t.as_str())
                            .unwrap_or("")
                            .to_string(),
                        time: v
                            .get("time")
                            .and_then(|t| t.as_str())
                            .unwrap_or("")
                            .to_string(),
                    });
                }
            }
        }
    }
    out
}

fn effective_time(
    clock: impl Fn() -> crabshell::jiff::Zoned,
    use24: impl Fn() -> bool + Copy,
    selected: impl Fn() -> bool + Copy,
    hour: impl Fn() -> i32 + Copy,
    minute: impl Fn() -> i32 + Copy,
) -> String {
    let fmt = |h: i32, m: i32| {
        if use24() {
            format!("{:02}:{:02}", h.rem_euclid(24), m.rem_euclid(60))
        } else {
            let h12 = match h % 12 {
                0 => 12,
                x => x,
            };
            let ampm = if h < 12 { "AM" } else { "PM" };
            format!("{}:{:02} {}", h12, m.rem_euclid(60), ampm)
        }
    };
    if selected() {
        fmt(hour(), minute())
    } else {
        let z = clock();
        let h: i32 = z.strftime("%H").to_string().parse::<i32>().unwrap_or(0);
        let m: i32 = z.strftime("%M").to_string().parse::<i32>().unwrap_or(0);
        fmt(h, m)
    }
}

fn submit_reminder(
    reminders: Signal<Vec<Reminder>>,
    next_id: Signal<u64>,
    selected: Signal<String>,
    clock: impl Fn() -> crabshell::jiff::Zoned + Copy,
    use24: Signal<bool>,
    time_selected: Signal<bool>,
    picked_hour: Signal<i32>,
    picked_minute: Signal<i32>,
    title: &str,
) {
    let title = title.trim();
    if title.is_empty() {
        return;
    }
    let id = next_id.get();
    next_id.set(id + 1);
    let time = effective_time(
        clock,
        move || use24.get(),
        move || time_selected.get(),
        move || picked_hour.get(),
        move || picked_minute.get(),
    );
    reminders.update(|v| {
        v.push(Reminder {
            id,
            date: selected.get(),
            title: title.to_string(),
            time,
        })
    });
    let sel = selected.get();
    let all = reminders.get();
    persist_reminders(&sel, &all);
}

fn step_button(
    glyph: &'static str,
    signal: Signal<i32>,
    delta: i32,
    max: i32,
    theme: Memo<Theme>,
) -> Button {
    Button::new(
        Text::new(glyph).style(
            Style::new()
                .font(icon(10.0))
                .color(theme.get().palette.text_muted),
        ),
    )
    .style(
        Style::new()
            .width(22.0)
            .height(28.0)
            .radius(RADIUS_XS)
            .background(theme.get().palette.surface_alt)
            .color(theme.get().palette.text),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |_| {
        let v = signal.get();
        let nv = if delta > 0 {
            (v + delta).rem_euclid(max)
        } else {
            (v + max - 1).rem_euclid(max)
        };
        signal.set(nv);
    })
}

fn time_panel(
    use24: Signal<bool>,
    time_selected: Signal<bool>,
    picked_hour: Signal<i32>,
    picked_minute: Signal<i32>,
    time_open: Signal<bool>,
    theme: Memo<Theme>,
) -> Column {
    Column::new()
        .padding(SPACE_SM as u32, SPACE_SM as u32)
        .gap(8)
        .style(
            Style::new()
                .width(226.0)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.accent)
                .radius(RADIUS_LG),
        )
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .child(
                    Button::new(
                        Text::new("24H").style(
                            Style::new()
                                .color(if use24.get() {
                                    theme.get().on_accent()
                                } else {
                                    theme.get().palette.text_muted
                                })
                                .font(text_bold(10.0))
                                .text_align(TextAlign::Center),
                        ),
                    )
                    .style(
                        Style::new()
                            .width(48.0)
                            .height(22.0)
                            .radius(RADIUS_XS)
                            .background(if use24.get() {
                                theme.get().palette.accent
                            } else {
                                theme.get().palette.surface_alt
                            })
                            .color(theme.get().palette.text),
                    )
                    .on_click(move |_| use24.set(true)),
                )
                .child(
                    Button::new(
                        Text::new("AM/PM").style(
                            Style::new()
                                .color(if use24.get() {
                                    theme.get().palette.text_muted
                                } else {
                                    theme.get().on_accent()
                                })
                                .font(text_bold(10.0))
                                .text_align(TextAlign::Center),
                        ),
                    )
                    .style(
                        Style::new()
                            .width(56.0)
                            .height(22.0)
                            .radius(RADIUS_XS)
                            .background(if use24.get() {
                                theme.get().palette.surface_alt
                            } else {
                                theme.get().palette.accent
                            })
                            .color(theme.get().palette.text),
                    )
                    .on_click(move |_| use24.set(false)),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Button::new(
                        Text::new("Local").style(
                            Style::new()
                                .color(theme.get().palette.danger)
                                .font(text_bold(10.0))
                                .text_align(TextAlign::Center),
                        ),
                    )
                    .style(
                        Style::new()
                            .background(Color::rgba(0, 0, 0, 0))
                            .border(0.0, Color::rgba(0, 0, 0, 0)),
                    )
                    .on_click(move |_| {
                        time_selected.set(false);
                        time_open.set(false);
                    }),
                ),
        )
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .child(step_button("remove", picked_hour, -1, 24, theme))
                .child(
                    Text::new(move || {
                        if use24.get() {
                            format!("{:02}", picked_hour.get())
                        } else {
                            let h = picked_hour.get() % 12;
                            format!("{}", if h == 0 { 12 } else { h })
                        }
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_medium())
                            .width(34.0)
                            .text_align(TextAlign::Center),
                    ),
                )
                .child(step_button("add", picked_hour, 1, 24, theme))
                .child(
                    Text::new(":").style(
                        Style::new()
                            .width(12.0)
                            .color(theme.get().palette.accent)
                            .font(text_bold(16.0)),
                    ),
                )
                .child(step_button("remove", picked_minute, -1, 60, theme))
                .child(
                    Text::new(move || format!("{:02}", picked_minute.get())).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_medium())
                            .width(34.0)
                            .text_align(TextAlign::Center),
                    ),
                )
                .child(step_button("add", picked_minute, 1, 60, theme)),
        )
        .child(
            Button::new(
                Text::new("Set Time").style(
                    Style::new()
                        .color(theme.get().on_accent())
                        .font(type_label_small())
                        .text_align(TextAlign::Center),
                ),
            )
            .style(
                Style::new()
                    .width(206.0)
                    .height(26.0)
                    .radius(RADIUS_SM)
                    .background(theme.get().palette.accent)
                    .color(theme.get().palette.text),
            )
            .on_click(move |_| {
                time_selected.set(true);
                time_open.set(false);
            }),
        )
}

pub fn calendar_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Stack {
    let clock = cx.clock(Precision::Minute);
    let today = cx.memo(move || {
        let z = clock.get();
        (
            z.strftime("%Y").to_string().parse::<i32>().unwrap_or(2026),
            z.strftime("%m").to_string().parse::<u32>().unwrap_or(12) - 1,
            z.strftime("%d").to_string().parse::<u32>().unwrap_or(22),
            z.strftime("%Y-%m-%d").to_string(),
        )
    });

    let view_year = cx.signal(today.get().0);
    let view_month = cx.signal(today.get().1);
    let selected = cx.signal(today.get().3.clone());
    let loaded_reminders = load_reminders();
    let max_id = loaded_reminders.iter().map(|r| r.id).max().unwrap_or(0);
    let reminders = cx.signal(loaded_reminders);
    let next_id = cx.signal(max_id + 1);
    let time_selected = cx.signal(false);
    let time_open = cx.signal(false);
    let use24 = cx.signal(true);
    let picked_hour = cx.signal(11);
    let picked_minute = cx.signal(52);
    let reminder_input = cx.signal(String::new());

    let month_label =
        cx.memo(move || format!("{} {}", MONTHS[view_month.get() as usize], view_year.get()));

    let selected_label = cx.memo(move || {
        let sel = selected.get();
        let parts: Vec<&str> = sel.split('-').collect();
        if parts.len() != 3 {
            return sel;
        }
        let y: i32 = parts[0].parse().unwrap_or(2026);
        let m: u32 = parts[1].parse().unwrap_or(12) - 1;
        let d: u32 = parts[2].parse().unwrap_or(1);
        format!(
            "{} {} {}",
            WEEKDAY_NAMES[weekday(y, m + 1, d) as usize],
            d,
            MONTHS[m as usize]
        )
    });

    let today_label = cx.memo(move || {
        let z = clock.get();
        let d = z.strftime("%d").to_string().parse::<u32>().unwrap_or(1);
        let m = z.strftime("%m").to_string().parse::<u32>().unwrap_or(1) - 1;
        let y = z.strftime("%Y").to_string().parse::<i32>().unwrap_or(2026);
        format!(
            "{}, {}/{} {}",
            WEEKDAY_NAMES[weekday(y, m + 1, d) as usize],
            d,
            m + 1,
            y
        )
    });

    let cells = cx.memo(move || {
        let y = view_year.get();
        let m = view_month.get();
        let tkey = today.get().3;
        let mut out = Vec::new();
        let first = weekday(y, m + 1, 1) as usize;
        let dim = days_in_month(y, m) as usize;
        let prev_dim = if m == 0 {
            days_in_month(y - 1, 11) as usize
        } else {
            days_in_month(y, m - 1) as usize
        };
        for i in 0..42usize {
            let (cy, cm, cd, in_month) = if i < first {
                let (mm, yy) = if m == 0 { (11, y - 1) } else { (m - 1, y) };
                (yy, mm, (prev_dim - (first - i)) as u32, false)
            } else if i < first + dim {
                (y, m, (i - first + 1) as u32, true)
            } else {
                let (mm, yy) = if m == 11 { (0, y + 1) } else { (m + 1, y) };
                (yy, mm, (i - (first + dim) + 1) as u32, false)
            };
            let key = date_key(cy, cm, cd);
            let is_today = key == tkey;
            let events = reminders.get().iter().filter(|r| r.date == key).count();
            out.push(Cell {
                key,
                day: cd,
                in_month,
                is_today,
                events,
            });
        }
        out
    });

    let selected_reminders = cx.memo(move || {
        let key = selected.get();
        let mut list: Vec<Reminder> = reminders
            .get()
            .iter()
            .filter(|r| r.date == key)
            .cloned()
            .collect();
        list.sort_by(|a, b| b.id.cmp(&a.id));
        list
    });

    let nav = move |delta: i32| {
        let y = view_year.get();
        let m = view_month.get();
        let (ny, nm) = if delta < 0 {
            if m == 0 { (y - 1, 11) } else { (y, m - 1) }
        } else if m == 11 {
            (y + 1, 0)
        } else {
            (y, m + 1)
        };
        view_year.set(ny);
        view_month.set(nm);
    };

    let left = m3_card_compact(theme)
        .style(
            Style::new()
                .width(330.0)
                .height(layout.content_height - 22.0),
        )
        .gap(8)
        .child(
            Text::new(move || today_label.get()).style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_label_small()),
            ),
        )
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .style(Style::new().height(26.0))
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::ChevronLeft,
                        move || false,
                        move || theme.get().palette.text_muted,
                        11.0,
                    ))
                    .style(
                        Style::new()
                            .width(24.0)
                            .height(24.0)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| nav(-1)),
                )
                .child(
                    Text::new(move || month_label.get()).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_medium())
                            .text_align(TextAlign::Center),
                    ),
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::ChevronRight,
                        move || false,
                        move || theme.get().palette.text_muted,
                        11.0,
                    ))
                    .style(
                        Style::new()
                            .width(24.0)
                            .height(24.0)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| nav(1)),
                ),
        )
        .child(
            Grid::new()
                .columns(7)
                .column_gap(4)
                .row_gap(SPACE_XS as u32)
                .style(Style::new().height(16.0))
                .children_keyed(
                    move || WEEKDAYS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                    |n| n.clone(),
                    move |_cx, name| {
                        let name = name.get();
                        Button::new(
                            Text::new(name).style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_label_small())
                                    .text_align(TextAlign::Center),
                            ),
                        )
                        .style(
                            Style::new()
                                .width(39.0)
                                .height(16.0)
                                .background(Color::rgba(0, 0, 0, 0))
                                .border(0.0, Color::rgba(0, 0, 0, 0))
                                .radius(RADIUS_XS),
                        )
                    },
                ),
        )
        .child(
            Grid::new()
                .columns(7)
                .column_gap(4)
                .row_gap(SPACE_XS as u32)
                .style(Style::new().height(255.0))
                .children_keyed(
                    move || cells.get(),
                    |c| c.key.clone(),
                    move |_cx, cell| {
                        let cell = cell.get();
                        let cell_key = cell.key.clone();
                        let cell_key_text = cell_key.clone();
                        let is_today = cell.is_today;
                        let in_month = cell.in_month;
                        let _border = if cell.is_today {
                            theme.get().palette.accent
                        } else {
                            Color::rgba(0, 0, 0, 0)
                        };
                        Button::new(
                            Column::new()
                                .align(Align::Center)
                                .gap(1)
                                .child(Text::new(cell.day.to_string()).style(move || {
                                    Style::new()
                                        .color(if selected.get() == cell_key_text {
                                            theme.get().on_accent()
                                        } else if in_month {
                                            theme.get().palette.text
                                        } else {
                                            theme.get().palette.text_muted
                                        })
                                        .font(if selected.get() == cell_key_text || is_today {
                                            type_label_small()
                                        } else {
                                            type_body_small()
                                        })
                                }))
                                .child(
                                    Column::new()
                                        .gap(2)
                                        .justify(Justify::Center)
                                        .style(Style::new().height(5.0))
                                        .children_keyed(
                                            move || (0..cell.events.min(3)).collect::<Vec<usize>>(),
                                            |n| *n,
                                            move |_cx, _i| {
                                                let _i = _i.get();
                                                Column::new().style(
                                                    Style::new()
                                                        .width(4.0)
                                                        .height(4.0)
                                                        .radius(2.0)
                                                        .background(theme.get().palette.accent),
                                                )
                                            },
                                        ),
                                ),
                        )
                        .style(move || {
                            let is_sel = selected.get() == cell_key;
                            let bg = if is_sel && is_today {
                                theme.get().palette.accent
                            } else if is_sel {
                                theme.get().palette.accent
                            } else if is_today {
                                theme.get().palette.surface_alt
                            } else {
                                Color::rgba(0, 0, 0, 0)
                            };
                            let border = if is_today && !is_sel {
                                theme.get().palette.accent
                            } else {
                                Color::rgba(0, 0, 0, 0)
                            };
                            Style::new()
                                .width(39.0)
                                .height(28.0)
                                .radius(RADIUS_SM)
                                .background(bg)
                                .border(1.0, border)
                                .color(theme.get().palette.text)
                        })
                        .cursor(CursorShape::Pointer)
                        .on_click(move |_| selected.set(cell.key.clone()))
                    },
                ),
        );

    let right = m3_card(theme)
        .style(
            Style::new()
                .width(layout.content_width - 330.0 - 12.0 - 32.0)
                .height(layout.content_height - 22.0),
        )
        .gap(PANE_GAP as u32)
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().height(24.0))
                .child(
                    Text::new(move || selected_label.get()).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(text_bold(16.0)),
                    ),
                ),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().height(INPUT_H))
                .child(
                    TextInput::new(reminder_input.clone())
                        .placeholder("Add a reminder and press Enter...")
                        .style(
                            Style::new()
                                .grow(1.0)
                                .height(INPUT_H)
                                .padding(0, 14)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border)
                                .radius(RADIUS_MD)
                                .color(theme.get().palette.text)
                                .font(type_body_medium()),
                        )
                        .on_accept(move |_cx, text| {
                            submit_reminder(
                                reminders,
                                next_id,
                                selected,
                                || clock.get(),
                                use24,
                                time_selected,
                                picked_hour,
                                picked_minute,
                                text,
                            );
                            reminder_input.set(String::new());
                        }),
                )
                .child(
                    Button::new(
                        Row::new()
                            .gap(4)
                            .align(Align::Center)
                            .justify(Justify::Center)
                            .child(crate::ui::icon_text_fn(
                                move || crate::icons::Icon::Clock,
                                move || false,
                                move || {
                                    if time_selected.get() {
                                        theme.get().palette.accent
                                    } else {
                                        theme.get().palette.text_muted
                                    }
                                },
                                11.0,
                            ))
                            .child(
                                Text::new(move || {
                                    effective_time(
                                        || clock.get(),
                                        move || use24.get(),
                                        move || time_selected.get(),
                                        move || picked_hour.get(),
                                        move || picked_minute.get(),
                                    )
                                })
                                .style(
                                    Style::new()
                                        .color(if time_selected.get() {
                                            theme.get().palette.accent
                                        } else {
                                            theme.get().palette.text_muted
                                        })
                                        .font(type_body_small()),
                                ),
                            ),
                    )
                    .style(move || {
                        Style::new()
                            .background(if time_selected.get() {
                                theme.get().palette.surface_alt
                            } else {
                                theme.get().palette.surface_alt
                            })
                            .border(
                                1.0,
                                if time_selected.get() {
                                    theme.get().palette.accent
                                } else {
                                    theme.get().palette.border
                                },
                            )
                            .radius(RADIUS_MD)
                            .padding(0, 10)
                            .height(INPUT_H)
                            .color(theme.get().palette.text)
                    })
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| {
                        if time_open.get() {
                            time_open.set(false);
                        } else if !time_selected.get() {
                            let z = clock.get();
                            picked_hour
                                .set(z.strftime("%H").to_string().parse::<i32>().unwrap_or(11));
                            picked_minute
                                .set(z.strftime("%M").to_string().parse::<i32>().unwrap_or(0));
                            time_selected.set(true);
                            time_open.set(true);
                        } else {
                            time_selected.set(false);
                        }
                    }),
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Send,
                        move || false,
                        move || theme.get().on_accent(),
                        13.0,
                    ))
                    .style(
                        Style::new()
                            .width(38.0)
                            .height(INPUT_H)
                            .radius(RADIUS_MD)
                            .background(theme.get().palette.accent)
                            .color(theme.get().palette.text),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| {
                        let text = reminder_input.get();
                        submit_reminder(
                            reminders,
                            next_id,
                            selected,
                            || clock.get(),
                            use24,
                            time_selected,
                            picked_hour,
                            picked_minute,
                            &text,
                        );
                        reminder_input.set(String::new());
                    }),
                ),
        )
        .child_when(
            move || time_open.get(),
            move |_cx| {
                time_panel(
                    use24,
                    time_selected,
                    picked_hour,
                    picked_minute,
                    time_open,
                    theme,
                )
            },
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .justify(Justify::Center)
                .style(Style::new().grow(1.0))
                .visible(move || selected_reminders.get().is_empty())
                .child(
                    Text::new(move || {
                        if selected_reminders.get().is_empty() {
                            format!("No reminders for {}", selected_label.get())
                        } else {
                            String::new()
                        }
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_body_medium()),
                    ),
                ),
        )
        .child(
            ScrollView::new(
                Column::new()
                    .gap(8)
                    .style(Style::new().grow(1.0))
                    .children_keyed(
                        move || selected_reminders.get(),
                        |r| r.id,
                        move |_cx, rem| {
                            let rem = rem.get();
                            let reminders = reminders;
                            let id = rem.id;
                            Row::new()
                                .gap(10)
                                .align(Align::Center)
                                .style(
                                    Style::new()
                                        .height(44.0)
                                        .padding(0, 12)
                                        .background(theme.get().palette.surface_alt)
                                        .border(1.0, theme.get().palette.border)
                                        .radius(RADIUS_MD),
                                )
                                .child(
                                    Column::new().style(
                                        Style::new()
                                            .width(6.0)
                                            .height(6.0)
                                            .radius(RADIUS_XS)
                                            .background(theme.get().palette.accent),
                                    ),
                                )
                                .child(
                                    Column::new().style(Style::new().grow(1.0)).child(
                                        Text::new(rem.title.clone()).elide(Elide::End).style(
                                            Style::new()
                                                .color(theme.get().palette.text)
                                                .font(type_title_small()),
                                        ),
                                    ),
                                )
                                .child(
                                    Row::new()
                                        .gap(4)
                                        .align(Align::Center)
                                        .style(
                                            Style::new()
                                                .height(22.0)
                                                .padding(0, 7)
                                                .background(theme.get().palette.surface_alt)
                                                .radius(RADIUS_XS),
                                        )
                                        .child(
                                            Text::new(rem.time.clone()).style(
                                                Style::new()
                                                    .color(theme.get().palette.accent)
                                                    .font(text_bold(10.0)),
                                            ),
                                        ),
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
                                            .width(24.0)
                                            .height(24.0)
                                            .radius(RADIUS_SM)
                                            .background(Color::rgba(0, 0, 0, 0))
                                            .border(0.0, Color::rgba(0, 0, 0, 0)),
                                    )
                                    .cursor(CursorShape::Pointer)
                                    .on_click(move |_| {
                                        reminders.update(|v| v.retain(|r| r.id != id));
                                        let sel = selected.get_untracked();
                                        let all = reminders.get();
                                        persist_reminders(&sel, &all);
                                    }),
                                )
                        },
                    ),
            )
            .style(Style::new().grow(1.0))
            .visible(move || !selected_reminders.get().is_empty()),
        );

    Stack::new()
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height),
        )
        .child(
            Row::new()
                .gap(PANE_GAP as u32)
                .align(Align::Start)
                .style(
                    Style::new()
                        .height(layout.content_height)
                        .padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32)
                        .color(theme.get().palette.text),
                )
                .child(left)
                .child(right),
        )
}
