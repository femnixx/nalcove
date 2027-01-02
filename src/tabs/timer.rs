//! Tab 7 — Timer / focus. Ported from `TimerTab.qml`: five modes, a 156px
//! circular progress ring around the countdown, transport controls and a
//! seven-day focus card. Session stats persist to
//! `~/.config/notch-niri/focus-stats.txt`. Fits inside `layout.content_width` ×
//! `layout.content_height` with zero bottom overflow.

use std::time::Duration;

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::m3_card;
use crabshell::prelude::*;

const GOAL_MINUTES: u32 = 120;
const STATS_PATH: &str = ".config/notch-niri/focus-stats.txt";

fn home() -> String {
    std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
}

fn stats_path() -> String {
    format!("{}/{}", home(), STATS_PATH)
}

fn parse_stats(text: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut it = line.splitn(2, '=');
        let (Some(day), Some(mins)) = (it.next(), it.next()) else {
            continue;
        };
        if let Ok(mins) = mins.trim().parse::<u32>() {
            out.push((day.trim().to_string(), mins));
        }
    }
    out
}

fn format_stats(stats: &[(String, u32)]) -> String {
    let mut text = String::new();
    for (day, mins) in stats {
        text.push_str(day);
        text.push('=');
        text.push_str(&mins.to_string());
        text.push('\n');
    }
    text
}

fn parse_stats_json(text: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        if let Some(map) = value.as_object() {
            for (day, mins) in map {
                if let Some(mins) = mins.as_u64() {
                    out.push((day.clone(), mins as u32));
                }
            }
        }
    }
    out
}

fn summarize_stats(
    stats: &[(String, u32)],
    today_key: &str,
    day_keys: &[String],
    date_key: impl Fn(u32) -> String,
) -> (u32, u32, u32) {
    let today_minutes = stats
        .iter()
        .find(|(day, _)| day.as_str() == today_key)
        .map(|(_, m)| *m)
        .unwrap_or(0);
    let week_minutes: u32 = day_keys
        .iter()
        .map(|key| {
            stats
                .iter()
                .find(|(day, _)| day.as_str() == key.as_str())
                .map(|(_, m)| *m)
                .unwrap_or(0)
        })
        .sum();
    let mut streak = 0u32;
    for offset in 0..40 {
        let key = date_key(offset);
        let has = stats.iter().any(|(day, m)| day.as_str() == key && *m > 0);
        if has {
            streak += 1;
        } else if offset > 0 {
            break;
        }
    }
    (today_minutes, week_minutes, streak)
}

fn load_stats_from(path: &str) -> Vec<(String, u32)> {
    std::fs::read_to_string(path)
        .map(|text| parse_stats(&text))
        .unwrap_or_default()
}

fn save_stats_to(path: &str, stats: &[(String, u32)]) {
    if let Some(parent) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, format_stats(stats));
}

fn merge_stats(base: Vec<(String, u32)>, extra: Vec<(String, u32)>) -> Vec<(String, u32)> {
    let mut out = base;
    for (day, mins) in extra {
        if let Some(slot) = out.iter_mut().find(|(current, _)| current == &day) {
            slot.1 = slot.1.max(mins);
        } else {
            out.push((day, mins));
        }
    }
    out
}

fn load_stats() -> Vec<(String, u32)> {
    let txt = load_stats_from(&stats_path());
    let json_path = format!("{}/.config/notch-niri/focus-stats.json", home());
    let json = std::fs::read_to_string(&json_path)
        .ok()
        .map(|text| parse_stats_json(&text))
        .unwrap_or_default();
    merge_stats(txt, json)
}

fn save_stats(stats: &[(String, u32)]) {
    let json_path = format!("{}/.config/notch-niri/focus-stats.json", home());
    let mut merged = stats.to_vec();
    if let Ok(text) = std::fs::read_to_string(&json_path) {
        merged = merge_stats(merged, parse_stats_json(&text));
    }
    merged = merge_stats(merged, load_stats_from(&stats_path()));
    save_stats_to(&stats_path(), &merged);
    if let Some(parent) = std::path::Path::new(&json_path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let map: serde_json::Map<String, serde_json::Value> = merged
        .iter()
        .map(|(day, mins)| (day.clone(), serde_json::Value::from(*mins)))
        .collect();
    let _ = std::fs::write(&json_path, serde_json::to_string(&map).unwrap_or_default());
}

#[cfg(test)]
mod stats_tests {
    use super::*;

    #[test]
    fn text_roundtrip_and_filtering() {
        let input = "2026-12-20=30\n2026-12-21=90\nnot a row\n2026-12-22=abc\n2026-12-23=0\n";
        let parsed = parse_stats(input);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0], ("2026-12-20".to_string(), 30));
        assert_eq!(parsed[1], ("2026-12-21".to_string(), 90));
        assert_eq!(parsed[2], ("2026-12-23".to_string(), 0));
        assert_eq!(parse_stats(&format_stats(&parsed)), parsed);
    }

    #[test]
    fn json_fallback_parses_object() {
        let json = r#"{"2026-12-21": 90, "2026-12-20": 30}"#;
        let mut parsed = parse_stats_json(json);
        parsed.sort();
        let mut expected = vec![
            ("2026-12-20".to_string(), 30),
            ("2026-12-21".to_string(), 90),
        ];
        expected.sort();
        assert_eq!(parsed, expected);
    }

    #[test]
    fn stats_file_roundtrip() {
        let path = std::env::temp_dir().join(format!("nalcove-stats-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let stats = vec![
            ("2026-12-20".to_string(), 30),
            ("2026-12-21".to_string(), 90),
        ];
        save_stats_to(path.to_str().unwrap(), &stats);
        assert_eq!(load_stats_from(path.to_str().unwrap()), stats);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn summary_today_week_streak() {
        let today = crabshell::jiff::Zoned::now().date();
        let mut day_keys = Vec::new();
        for offset in 0..7 {
            let d = today
                .checked_sub(crabshell::jiff::Span::new().days(offset as i64))
                .unwrap_or(today);
            day_keys.push(d.to_string());
        }
        let date_key = |offset: u32| {
            let d = today
                .checked_sub(crabshell::jiff::Span::new().days(offset as i64))
                .unwrap_or(today);
            d.to_string()
        };
        let mut stats = Vec::new();
        stats.push((day_keys[0].clone(), 50));
        stats.push((day_keys[1].clone(), 70));
        stats.push((day_keys[3].clone(), 20));
        let (today_m, week, streak) = summarize_stats(&stats, &day_keys[0], &day_keys, date_key);
        assert_eq!(today_m, 50);
        assert_eq!(week, 140);
        assert_eq!(streak, 2);
    }

    #[test]
    fn format_clock_uses_days_hours_minutes_seconds() {
        assert_eq!(format_clock(0), "00:00:00:00");
        assert_eq!(format_clock(59), "00:00:00:59");
        assert_eq!(format_clock(60), "00:00:01:00");
        assert_eq!(format_clock(3_600), "00:01:00:00");
        assert_eq!(format_clock(86_400), "01:00:00:00");
        assert_eq!(format_clock(90_061), "01:01:01:01");
    }

    #[test]
    fn merge_stats_keeps_max_per_day() {
        let base = vec![
            ("2026-12-24".to_string(), 30),
            ("2026-12-23".to_string(), 10),
        ];
        let extra = vec![
            ("2026-12-24".to_string(), 45),
            ("2026-12-22".to_string(), 5),
        ];
        let merged = merge_stats(base, extra);
        assert_eq!(merged.len(), 3);
        assert_eq!(
            merged.iter().find(|(d, _)| d == "2026-12-24").unwrap().1,
            45
        );
        assert_eq!(
            merged.iter().find(|(d, _)| d == "2026-12-23").unwrap().1,
            10
        );
        assert_eq!(merged.iter().find(|(d, _)| d == "2026-12-22").unwrap().1, 5);
    }

    #[test]
    fn today_pct_is_clamped_to_goal() {
        assert_eq!(today_pct(0) as u32, 0);
        assert_eq!(today_pct(60) as u32, 50);
        assert_eq!(today_pct(120) as u32, 100);
        assert_eq!(today_pct(500) as u32, 100);
    }
}

fn format_clock(secs: u32) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let minutes = (secs % 3_600) / 60;
    let seconds = secs % 60;
    format!("{:02}:{:02}:{:02}:{:02}", days, hours, minutes, seconds)
}

fn today_pct(today: u32) -> f32 {
    ((today as f32 / GOAL_MINUTES as f32) * 100.0).clamp(0.0, 100.0)
}

fn custom_duration(days: u32, hours: u32, minutes: u32, seconds: u32) -> u32 {
    let secs = days * 86_400 + hours * 3_600 + minutes * 60 + seconds;
    if secs == 0 { 60 } else { secs }
}

fn apply_custom_duration(
    total: Signal<u32>,
    remaining: Signal<u32>,
    days: u32,
    hours: u32,
    minutes: u32,
    seconds: u32,
) {
    let secs = custom_duration(days, hours, minutes, seconds);
    total.set(secs);
    remaining.set(secs);
}

fn custom_stepper(
    label: &'static str,
    value: Signal<u32>,
    max: u32,
    apply: impl Fn() + Clone + 'static,
    theme: Memo<Theme>,
) -> Column {
    let apply_minus = apply.clone();
    let apply_plus = apply;
    Column::new()
        .align(Align::Center)
        .style(Style::new().height(28.0))
        .child(
            Row::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .gap(6)
                .style(
                    Style::new()
                        .width(200.0)
                        .height(28.0)
                        .radius(RADIUS_SM)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.border),
                )
                .child(
                    Text::new(label).style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_body_small())
                            .width(56.0),
                    ),
                )
                .child(
                    Button::new(
                        Text::new("\u{2212}").style(
                            Style::new()
                                .font(text(12.0))
                                .color(theme.get().palette.text_muted),
                        ),
                    )
                    .style(
                        Style::new()
                            .width(24.0)
                            .height(24.0)
                            .radius(RADIUS_XS)
                            .background(Color::rgba(0, 0, 0, 0))
                            .border(0.0, Color::rgba(0, 0, 0, 0)),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| {
                        value.set(value.get().saturating_sub(1));
                        apply_minus();
                    }),
                )
                .child(
                    Text::new(move || format!("{:02}", value.get())).style(
                        Style::new()
                            .color(theme.get().palette.accent)
                            .font(text_bold(12.0))
                            .width(34.0)
                            .text_align(TextAlign::Center),
                    ),
                )
                .child(
                    Button::new(
                        Text::new("+").style(
                            Style::new()
                                .font(text(12.0))
                                .color(theme.get().palette.text_muted),
                        ),
                    )
                    .style(
                        Style::new()
                            .width(24.0)
                            .height(24.0)
                            .radius(RADIUS_XS)
                            .background(Color::rgba(0, 0, 0, 0))
                            .border(0.0, Color::rgba(0, 0, 0, 0)),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| {
                        value.set((value.get() + 1).min(max));
                        apply_plus();
                    }),
                ),
        )
}

fn custom_popup(
    custom_days: Signal<u32>,
    custom_hours: Signal<u32>,
    custom_minutes: Signal<u32>,
    custom_seconds: Signal<u32>,
    total: Signal<u32>,
    remaining: Signal<u32>,
    theme: Memo<Theme>,
) -> PopupWindow {
    let apply = {
        let custom_days = custom_days;
        let custom_hours = custom_hours;
        let custom_minutes = custom_minutes;
        let custom_seconds = custom_seconds;
        let total = total;
        let remaining = remaining;
        move || {
            apply_custom_duration(
                total,
                remaining,
                custom_days.get(),
                custom_hours.get(),
                custom_minutes.get(),
                custom_seconds.get(),
            );
        }
    };

    let mut list = Column::new()
        .align(Align::Center)
        .padding(SPACE_MD as u32, SPACE_MD as u32)
        .gap(SPACE_XS as u32)
        .style(Style::new().width(240.0))
        .child(
            Text::new("Custom duration").style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_label_small()),
            ),
        );
    list = list.child(custom_stepper(
        "Days",
        custom_days,
        99,
        apply.clone(),
        theme,
    ));
    list = list.child(custom_stepper(
        "Hours",
        custom_hours,
        23,
        apply.clone(),
        theme,
    ));
    list = list.child(custom_stepper(
        "Minutes",
        custom_minutes,
        59,
        apply.clone(),
        theme,
    ));
    list = list.child(custom_stepper(
        "Seconds",
        custom_seconds,
        59,
        apply.clone(),
        theme,
    ));
    list = list.child(
        Button::new(
            Text::new("Done").style(
                Style::new()
                    .color(theme.get().palette.text)
                    .font(text_bold(11.0)),
            ),
        )
        .style(
            Style::new()
                .height(28.0)
                .radius(RADIUS_SM)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .color(theme.get().palette.text),
        )
        .cursor(CursorShape::Pointer)
        .on_click(move |cx| cx.close_popup()),
    );

    PopupWindow::new()
        .style(
            Style::new()
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.accent)
                .radius(RADIUS_MD),
        )
        .child(list)
}

fn mode_minutes(mode: &str) -> u32 {
    match mode {
        "Short" => 5 * 60,
        "Long" => 15 * 60,
        "Focus" => 25 * 60,
        _ => 1500,
    }
}

pub fn timer_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let mode = cx.signal("Focus".to_string());
    let running = cx.signal(false);
    let total = cx.signal(1500u32);
    let remaining = cx.signal(1500u32);
    let elapsed = cx.signal(0u32);
    let sessions = cx.signal(0u32);
    let stats = cx.signal(load_stats());
    let custom_days = cx.signal(0u32);
    let custom_hours = cx.signal(0u32);
    let custom_minutes = cx.signal(10u32);
    let custom_seconds = cx.signal(0u32);

    cx.effect(move || {
        let m = mode.get();
        if m == "Custom" {
            return;
        }
        let v = mode_minutes(&m);
        total.set(v);
        remaining.set(v);
    });

    let today = crabshell::jiff::Zoned::now().date();
    let today_key = today.to_string();
    let days: Vec<(String, String, bool)> = {
        let mut out = Vec::new();
        for offset in (0..7).rev() {
            let d = today
                .checked_sub(crabshell::jiff::Span::new().days(offset as i64))
                .unwrap_or(today);
            let key = d.to_string();
            let label = match d.weekday().to_sunday_zero_offset() {
                0 => "Su",
                1 => "Mo",
                2 => "Tu",
                3 => "We",
                4 => "Th",
                5 => "Fr",
                _ => "Sa",
            };
            let is_today = key == today_key;
            out.push((key, label.to_string(), is_today));
        }
        out
    };
    let today_key_memo = today_key.clone();
    let day_keys: Vec<String> = days.iter().map(|(key, _, _)| key.clone()).collect();
    let stats_summary = cx.memo(move || {
        summarize_stats(&stats.get(), &today_key_memo, &day_keys, |offset| {
            let d = today
                .checked_sub(crabshell::jiff::Span::new().days(offset as i64))
                .unwrap_or(today);
            d.to_string()
        })
    });

    let today_key_tick = today_key.clone();
    let today_key_complete = today_key.clone();
    let tick = cx.interval(Duration::from_secs(1), move || {
        if !running.get() {
            return;
        }
        if mode.get() == "Stopwatch" {
            elapsed.set(elapsed.get().saturating_add(1));
        } else if remaining.get() > 1 {
            remaining.set(remaining.get() - 1);
        } else {
            running.set(false);
            if mode.get() != "Stopwatch" {
                let mins = (total.get() / 60).max(1);
                let mut list = stats.get();
                if let Some(slot) = list.iter_mut().find(|(day, _)| *day == today_key_tick) {
                    slot.1 += mins;
                } else {
                    list.push((today_key_tick.clone(), mins));
                }
                save_stats(&list);
                stats.set(list);
                sessions.set(sessions.get().saturating_add(1));
            }
            let _ = std::process::Command::new("notify-send")
                .args([
                    "-a",
                    "Notch Timer",
                    "Session complete",
                    "Your focus session is finished.",
                ])
                .spawn();
            if mode.get() == "Stopwatch" {
                elapsed.set(0);
            } else {
                remaining.set(total.get());
            }
        }
    });
    let _ = tick;

    let _ = cx.interval(Duration::from_secs(2), move || {
        let loaded = load_stats();
        if loaded != stats.get() {
            stats.set(loaded);
        }
    });

    let set_mode = {
        let mode = mode;
        let total = total;
        let remaining = remaining;
        let elapsed = elapsed;
        let running = running;
        let custom_days = custom_days;
        let custom_hours = custom_hours;
        let custom_minutes = custom_minutes;
        let custom_seconds = custom_seconds;
        move |m: String| {
            running.set(false);
            if m == "Custom" {
                apply_custom_duration(
                    total,
                    remaining,
                    custom_days.get(),
                    custom_hours.get(),
                    custom_minutes.get(),
                    custom_seconds.get(),
                );
            } else if m == "Stopwatch" {
                elapsed.set(0);
                total.set(0);
                remaining.set(0);
            } else {
                let v = mode_minutes(&m);
                total.set(v);
                remaining.set(v);
            }
            mode.set(m);
        }
    };

    let reset = {
        let running = running;
        let remaining = remaining;
        let elapsed = elapsed;
        let mode = mode;
        move || {
            running.set(false);
            if mode.get() == "Stopwatch" {
                elapsed.set(0);
            } else {
                remaining.set(total.get());
            }
        }
    };

    let complete = {
        let running = running;
        let remaining = remaining;
        let elapsed = elapsed;
        let total = total;
        let mode = mode;
        move || {
            running.set(false);
            if mode.get() != "Stopwatch" {
                let mins = (total.get() / 60).max(1);
                let mut list = stats.get();
                if let Some(slot) = list.iter_mut().find(|(day, _)| *day == today_key_complete) {
                    slot.1 += mins;
                } else {
                    list.push((today_key_complete.clone(), mins));
                }
                save_stats(&list);
                stats.set(list);
                sessions.set(sessions.get().saturating_add(1));
            }
            let _ = std::process::Command::new("notify-send")
                .args([
                    "-a",
                    "Notch Timer",
                    "Session complete",
                    "Your focus session is finished.",
                ])
                .spawn();
            if mode.get() == "Stopwatch" {
                elapsed.set(0);
            } else {
                remaining.set(total.get());
            }
        }
    };

    // ---- Left column: mode pills ----

    let mut mode_row = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().height(PILL_BTN_H));
    for m in ["Focus", "Short", "Long", "Custom", "Stopwatch"] {
        let label = m.to_string();
        let pill_label = m.to_string();
        let click_label = m.to_string();
        mode_row = mode_row.child(
            Button::new(Text::new(label.clone()).style(move || {
                let active = mode.get() == label;
                Style::new()
                    .color(if active {
                        theme.get().on_accent()
                    } else {
                        theme.get().palette.text_muted
                    })
                    .font(text_bold(11.0))
            }))
            .style(move || {
                let active = mode.get() == pill_label;
                Style::new()
                    .height(PILL_BTN_H)
                    .padding(0, 12)
                    .radius(RADIUS_PILL)
                    .background(if active {
                        theme.get().palette.accent
                    } else {
                        theme.get().palette.surface_alt
                    })
                    .color(theme.get().palette.text)
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| set_mode(click_label.clone())),
        );
    }

    // ---- Left column: circular progress ring ----

    let ring_size = 168.0;
    let ring_stroke = 6.0;
    let ring_radius = (ring_size - ring_stroke) / 2.0;

    let ring = Canvas::new(move |pen| {
        let cxp = ring_size / 2.0;
        let cyp = ring_size / 2.0;
        let progress = if mode.get() == "Stopwatch" {
            (elapsed.get() % 60) as f32 / 60.0
        } else if total.get() == 0 {
            0.0
        } else {
            (remaining.get() as f32 / total.get() as f32).clamp(0.0, 1.0)
        };
        let start_x = cxp;
        let start_y = cyp - ring_radius;
        let track = Path::new().move_to(Point::new(start_x, start_y)).arc(
            Point::new(cxp, cyp),
            ring_radius,
            -90.0,
            360.0,
        );
        pen.stroke(
            &track,
            &Stroke::new(ring_stroke, theme.get().surface_container_highest()).cap(Cap::Round),
        );
        if progress > 0.001 {
            let arc = Path::new().move_to(Point::new(start_x, start_y)).arc(
                Point::new(cxp, cyp),
                ring_radius,
                -90.0,
                progress * 360.0,
            );
            pen.stroke(
                &arc,
                &Stroke::new(ring_stroke, theme.get().primary()).cap(Cap::Round),
            );
        }
    })
    .style(Style::new().width(ring_size).height(ring_size));

    let time_text = Text::new(move || {
        if mode.get() == "Stopwatch" {
            format_clock(elapsed.get())
        } else {
            format_clock(remaining.get())
        }
    })
    .style(
        Style::new()
            .color(theme.get().palette.text)
            .font(text_display(28.0)),
    );
    let sub_text = Text::new(move || {
        format!(
            "{} · {}",
            mode.get(),
            if running.get() { "running" } else { "paused" }
        )
    })
    .style(
        Style::new()
            .color(theme.get().palette.text_muted)
            .font(type_body_small()),
    );

    let ring_stack = Stack::new().child(ring).child(
        Column::new()
            .align(Align::Center)
            .justify(Justify::Center)
            .gap(2)
            .style(Style::new().width(ring_size).height(ring_size))
            .child(time_text)
            .child(sub_text),
    );

    // ---- Left column: transport controls ----

    let transport = Row::new()
        .gap(SPACE_XXL as u32)
        .align(Align::Center)
        .style(Style::new().height(PILL_BTN_H))
        .child(
            Button::new(crate::ui::m3_icon_fn(
                move || crate::icons::Icon::Refresh,
                move || false,
                move || theme.get().palette.text_muted,
                14.0,
            ))
            .style(
                Style::new()
                    .width(36.0)
                    .height(36.0)
                    .radius(RADIUS_PILL)
                    .background(theme.get().surface_container_highest())
                    .border(0.0, Color::rgba(0, 0, 0, 0))
                    .color(theme.get().palette.text_muted),
            )
            .cursor(CursorShape::Pointer)
            .on_click(move |_| reset()),
        )
        .child(
            Button::new(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .child(crate::ui::m3_icon_fn(
                        move || {
                            if running.get() {
                                crate::icons::Icon::Pause
                            } else {
                                crate::icons::Icon::Play
                            }
                        },
                        move || true,
                        move || theme.get().on_primary(),
                        16.0,
                    ))
                    .child(
                        Text::new(move || {
                            if running.get() {
                                "Pause".to_string()
                            } else {
                                "Play".to_string()
                            }
                        })
                        .style(move || {
                            Style::new()
                                .color(theme.get().on_primary())
                                .font(text_bold(11.0))
                        }),
                    ),
            )
            .style(move || {
                Style::new()
                    .height(40.0)
                    .padding(0, 16)
                    .radius(RADIUS_PILL)
                    .background(if running.get() {
                        theme.get().palette.accent
                    } else {
                        theme.get().primary()
                    })
                    .border(0.0, Color::rgba(0, 0, 0, 0))
                    .color(theme.get().on_primary())
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| running.update(|v| *v = !*v)),
        )
        .child(
            Button::new(crate::ui::m3_icon_fn(
                move || crate::icons::Icon::SkipNext,
                move || false,
                move || theme.get().palette.text_muted,
                14.0,
            ))
            .style(
                Style::new()
                    .width(36.0)
                    .height(36.0)
                    .radius(RADIUS_PILL)
                    .background(theme.get().surface_container_highest())
                    .border(0.0, Color::rgba(0, 0, 0, 0))
                    .color(theme.get().palette.text_muted),
            )
            .cursor(CursorShape::Pointer)
            .on_click(move |_| complete()),
        );

    const ROW_GAP: f32 = 24.0;

    let custom_open = cx.signal(false);
    let custom_button = Button::new(
        Row::new()
            .gap(6)
            .align(Align::Center)
            .child(
                Text::new(move || format!("Custom · {}", format_clock(total.get()))).style(
                    Style::new()
                        .color(theme.get().palette.text_muted)
                        .font(type_label_small()),
                ),
            )
            .child(crate::ui::icon_text_fn(
                move || crate::icons::Icon::Settings,
                move || false,
                move || theme.get().palette.accent,
                9.0,
            )),
    )
    .style(
        Style::new()
            .height(28.0)
            .padding(0, 10)
            .radius(RADIUS_SM)
            .background(theme.get().palette.surface_alt)
            .border(1.0, theme.get().palette.border)
            .color(theme.get().palette.text),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |cx| {
        if custom_open.get() {
            cx.close_popup();
            return;
        }
        custom_open.set(true);
        let popup = custom_popup(
            custom_days,
            custom_hours,
            custom_minutes,
            custom_seconds,
            total,
            remaining,
            theme,
        )
        .on_close(move || custom_open.set(false));
        cx.open_popup(move |_| popup);
    });
    let custom_row = Stack::new()
        .child(custom_button)
        .visible(move || mode.get() == "Custom" && !running.get());

    let left_w = ((layout.content_width - ROW_GAP) * 3.0 / 5.0).max(0.0);
    let right_w = (layout.content_width - ROW_GAP - left_w).max(0.0);

    let left = Column::new()
        .align(Align::Center)
        .justify(Justify::SpaceBetween)
        .gap(6)
        .style(Style::new().width(left_w).height(layout.content_height))
        .child(mode_row)
        .child(ring_stack)
        .child(custom_row)
        .child(transport);

    // ---- Right column: 7-day stats card ----

    // The right card stretches to fill the remaining width; derive its
    // content width so the chart and bar reach the container edges. The
    // envelope (notch body padding + content_width) already provides the
    // outer margins, so no additional inset is subtracted here.
    let chart_w = (right_w - (CARD_PADDING * 2.0)).max(0.0);
    let chart_col_w = ((chart_w - (8.0 * 6.0)) / 7.0).max(0.0);
    let chart = Row::new()
        .gap(8)
        .justify(Justify::SpaceBetween)
        .align(Align::Center)
        .style(Style::new().width(chart_w).grow(1.0))
        .children_keyed(
            move || {
                days.iter()
                    .map(|(key, label, is_today)| {
                        let mins = stats.with(|s| {
                            s.iter()
                                .find(|(day, _)| *day == *key)
                                .map(|(_, m)| *m)
                                .unwrap_or(0)
                        });
                        (key.clone(), label.clone(), *is_today, mins)
                    })
                    .collect()
            },
            |(key, _, _, _)| key.clone(),
            move |_cx, item| {
                Column::new()
                    .align(Align::Center)
                    .gap(6)
                    .child(
                        Column::new()
                            .justify(Justify::End)
                            .style(
                                Style::new()
                                    .width(chart_col_w)
                                    .height(64.0)
                                    .radius(RADIUS_SM)
                                    .background(theme.get().surface_container_highest()),
                            )
                            .child(Column::new().style(move || {
                                let mins = item.with(|d| d.3);
                                let fill_h =
                                    ((mins as f32 / GOAL_MINUTES as f32) * 64.0).clamp(0.0, 64.0);
                                Style::new()
                                    .width(chart_col_w)
                                    .height(fill_h)
                                    .radius(RADIUS_SM)
                                    .background(theme.get().palette.accent)
                            })),
                    )
                    .child(
                        Text::new(move || item.with(|d| d.1.clone())).style(
                            Style::new()
                                .color(if item.with(|d| d.2) {
                                    theme.get().palette.accent
                                } else {
                                    theme.get().palette.text_muted
                                })
                                .font(type_label_small()),
                        ),
                    )
            },
        );

    let summary = Column::new()
        .align(Align::Stretch)
        .gap(4)
        .child(
            Row::new()
                .align(Align::Center)
                .child(
                    Text::new(move || {
                        let (today, _, _) = stats_summary.get();
                        format!("Today: {} / {} min", today, GOAL_MINUTES)
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(text_bold(11.0)),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Text::new(move || {
                        let (today, _, _) = stats_summary.get();
                        let pct = today_pct(today);
                        format!("{}%", pct as u32)
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.accent)
                            .font(text_bold(11.0)),
                    ),
                ),
        )
        .child(
            Row::new()
                .align(Align::Center)
                .style(Style::new().width(chart_w).grow(1.0))
                .child(
                    Column::new()
                        .align(Align::Start)
                        .style(
                            Style::new()
                                .width(chart_w)
                                .height(4.0)
                                .radius(RADIUS_XS)
                                .background(theme.get().palette.border),
                        )
                        .child(Column::new().style(move || {
                            let (today, _, _) = stats_summary.get();
                            let pct = today_pct(today);
                            Style::new()
                                .width(chart_w * pct / 100.0)
                                .height(4.0)
                                .radius(RADIUS_XS)
                                .background(theme.get().palette.accent)
                        })),
                ),
        )
        .child(
            Row::new()
                .align(Align::Center)
                .child(
                    Text::new("Streak: ").style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_body_small()),
                    ),
                )
                .child(
                    Text::new(move || format!("{}d", stats_summary.get().2)).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_body_small()),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Text::new("Run: ").style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_body_small()),
                    ),
                )
                .child(
                    Text::new(move || {
                        let (_, week, _) = stats_summary.get();
                        format!("{} · Week: {:.1}h", sessions.get(), week as f32 / 60.0)
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_body_small()),
                    ),
                ),
        );

    let right = m3_card(theme)
        .style(
            Style::new()
                .width(right_w)
                .height(layout.content_height)
                .grow(1.0),
        )
        .align(Align::Stretch)
        .justify(Justify::SpaceBetween)
        .child(
            Row::new().align(Align::Center).child(
                Text::new("Focus · Last 7 days").style(
                    Style::new()
                        .color(theme.get().palette.text_muted)
                        .font(type_label_small()),
                ),
            ),
        )
        .child(chart)
        .child(summary);

    // ---- Outer bounds: strictly layout.content_width × layout.content_height ----

    Column::new().child(
        Stack::new()
            .style(
                Style::new()
                    .width(layout.content_width)
                    .height(layout.content_height),
            )
            .child(
                Column::new()
                    .style(
                        Style::new()
                            .width(layout.content_width)
                            .height(layout.content_height)
                            .color(theme.get().palette.text),
                    )
                    .child(
                        Row::new()
                            .gap(ROW_GAP as u32)
                            .align(Align::Stretch)
                            .style(Style::new().grow(1.0))
                            .child(left)
                            .child(right),
                    ),
            ),
    )
}
