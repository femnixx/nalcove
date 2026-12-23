//! Tab 7 — Timer / focus. Ported from `TimerTab.qml`: five modes, a 156px
//! circular progress ring around the countdown, transport controls and a
//! seven-day focus card. Session stats persist to
//! `~/.config/notch-niri/focus-stats.txt`. Fits inside `EXPANDED_W` ×
//! `EXPANDED_H` with zero bottom overflow.

use std::time::Duration;

use crabshell::prelude::*;
use crate::theme::*;

const GOAL_MINUTES: u32 = 120;
const STATS_PATH: &str = ".config/notch-niri/focus-stats.txt";

fn home() -> String {
	std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
}

fn stats_path() -> String {
	format!("{}/{}", home(), STATS_PATH)
}

fn load_stats() -> Vec<(String, u32)> {
	let mut out = Vec::new();
	if let Ok(text) = std::fs::read_to_string(stats_path()) {
		for line in text.lines() {
			let mut it = line.splitn(2, '=');
			let (Some(day), Some(mins)) = (it.next(), it.next()) else { continue };
			if let Ok(mins) = mins.trim().parse::<u32>() {
				out.push((day.trim().to_string(), mins));
			}
		}
	}
	out
}

fn save_stats(stats: &[(String, u32)]) {
	if let Some(dir) = stats_path().rsplit_once('/') {
		let _ = std::fs::create_dir_all(format!("{}/{}", home(), dir.0));
	}
	let mut text = String::new();
	for (day, mins) in stats {
		text.push_str(day);
		text.push('=');
		text.push_str(&mins.to_string());
		text.push('\n');
	}
	let _ = std::fs::write(stats_path(), text);
}

fn format_clock(secs: u32) -> String {
	let s = secs;
	let h = s / 3600;
	let m = (s % 3600) / 60;
	let r = s % 60;
	let mm = if m < 10 { format!("0{m}") } else { m.to_string() };
	let ss = if r < 10 { format!("0{r}") } else { r.to_string() };
	if h > 0 { format!("{h}:{mm}:{ss}") } else { format!("{mm}:{ss}") }
}

fn mode_minutes(mode: &str) -> u32 {
	match mode {
		"Short" => 5 * 60,
		"Long" => 15 * 60,
		"Focus" => 25 * 60,
		_ => 1500,
	}
}

pub fn timer_tab(cx: &Cx) -> Column {
	let mode = cx.signal("Focus".to_string());
	let running = cx.signal(false);
	let total = cx.signal(1500u32);
	let remaining = cx.signal(1500u32);
	let elapsed = cx.signal(0u32);
	let sessions = cx.signal(0u32);
	let stats = cx.signal(load_stats());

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
	let days: Vec<(String, u32, bool)> = {
		let mut out = Vec::new();
		for offset in (0..7).rev() {
			let d = today
				.checked_sub(crabshell::jiff::Span::new().days(offset as i64))
				.unwrap_or(today);
			let key = d.to_string();
			let mins = stats.with(|s| s.iter().find(|(day, _)| *day == key).map(|(_, m)| *m).unwrap_or(0));
			let label = match d.weekday().to_sunday_zero_offset() {
				0 => "Su",
				1 => "Mo",
				2 => "Tu",
				3 => "We",
				4 => "Th",
				5 => "Fr",
				_ => "Sa",
			};
			out.push((label.to_string(), mins, key == today_key));
		}
		out
	};
	let week_minutes: u32 = days.iter().map(|(_, m, _)| *m).sum();
	let today_minutes = stats
		.with(|s| s.iter().find(|(day, _)| *day == today_key).map(|(_, m)| *m).unwrap_or(0));
	let mut streak = 0u32;
	for offset in 0..40 {
		let d = today
			.checked_sub(crabshell::jiff::Span::new().days(offset as i64))
			.unwrap_or(today);
		let key = d.to_string();
		let has = stats.with(|s| s.iter().any(|(day, m)| *day == key && *m > 0));
		if has {
			streak += 1;
		} else if offset > 0 {
			break;
		}
	}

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
			if mode.get() == "Focus" {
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
				.args(["-a", "Notch Timer", "Session complete", "Your focus session is finished."])
				.spawn();
			if mode.get() == "Stopwatch" {
				elapsed.set(0);
			} else {
				remaining.set(total.get());
			}
		}
	});
	let _ = tick;

	let set_mode = {
		let mode = mode;
		let total = total;
		let remaining = remaining;
		let elapsed = elapsed;
		let running = running;
		move |m: String| {
			running.set(false);
			if m == "Custom" {
				return;
			}
			if m == "Stopwatch" {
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
			if mode.get() == "Focus" {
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
				.args(["-a", "Notch Timer", "Session complete", "Your focus session is finished."])
				.spawn();
			if mode.get() == "Stopwatch" {
				elapsed.set(0);
			} else {
				remaining.set(total.get());
			}
		}
	};

	// ---- Left column: mode pills ----

	let mut mode_row = Row::new().gap(8).align(Align::Center).style(Style::new().height(PILL_BTN_H));
	for m in ["Focus", "Short", "Long", "Custom", "Stopwatch"] {
		let active = mode.get() == m;
		let m = m.to_string();
		mode_row = mode_row.child(
			Button::new(Text::new(m.clone()).style(Style::new().color(if active { Color::hex("#050505") } else { TEXT_MUTED }).font(text_bold(11.0))))
				.style(Style::new().height(PILL_BTN_H).padding(0, 12).radius(RADIUS_PILL).background(if active { ACCENT } else { SURFACE_LITE }))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| set_mode(m.clone())),
		);
	}

	// ---- Left column: circular progress ring ----

	let ring_size = 156.0;
	let ring_stroke = 5.5;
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
		let track = Path::new().move_to(Point::new(start_x, start_y)).arc(Point::new(cxp, cyp), ring_radius, -90.0, 360.0);
		pen.stroke(&track, &Stroke::new(ring_stroke, Color::hex("#26262E")));
		if progress > 0.001 {
			let arc = Path::new().move_to(Point::new(start_x, start_y)).arc(Point::new(cxp, cyp), ring_radius, -90.0, progress * 360.0);
			pen.stroke(&arc, &Stroke::new(ring_stroke, ACCENT).cap(Cap::Round));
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
	.style(Style::new().color(TEXT).font(text_bold(32.0)));
	let sub_text = Text::new(move || format!("{} · {}", mode.get(), if running.get() { "running" } else { "paused" }))
		.style(Style::new().color(TEXT_MUTED).font(type_body_small()));

	let ring_stack = Stack::new()
		.child(ring)
		.child(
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
			Button::new(Text::new("\u{f0e2}").style(Style::new().font(icon(13.0)).color(TEXT_MUTED)))
				.style(Style::new().width(32.0).height(PILL_BTN_H).radius(RADIUS_PILL).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| reset()),
		)
		.child(
			Button::new(Text::new(if running.get() { "\u{f04c}" } else { "\u{f04b}" }).style(Style::new().font(icon(16.0)).color(if running.get() { Color::hex("#050505") } else { TEXT })))
				.style(Style::new().width(34.0).height(34.0).radius(RADIUS_PILL).background(if running.get() { ACCENT } else { Color::hex("#1C1C22") }).border(1.0, Color::hex("#2E2E38")))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| running.update(|v| *v = !*v)),
		)
		.child(
			Button::new(Text::new("\u{f051}").style(Style::new().font(icon(13.0)).color(TEXT_MUTED)))
				.style(Style::new().width(32.0).height(PILL_BTN_H).radius(RADIUS_PILL).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| complete()),
		);

	let left = Column::new()
		.align(Align::Center)
		.justify(Justify::SpaceBetween)
		.style(Style::new().width(260.0).height(TAB_CONTENT_H))
		.child(mode_row)
		.child(ring_stack)
		.child(transport);

	// ---- Right column: 7-day stats card ----

	let mut chart = Row::new().gap(PANE_GAP as u32).justify(Justify::SpaceBetween);
	for (label, _mins, _is_today) in &days {
		let label = label.clone();
		let mins = *_mins;
		let fill_h = ((mins as f32 / GOAL_MINUTES as f32) * 88.0).clamp(0.0, 88.0);
		chart = chart.child(
			Column::new()
				.align(Align::Center)
				.gap(8)
				.child(
					Stack::new()
						.child(
							Column::new()
								.style(Style::new().width(14.0).height(88.0).radius(RADIUS_SM).background(Color::hex("#24242C"))),
						)
						.child(
							Column::new()
								.style(Style::new().width(14.0).height(fill_h).radius(RADIUS_SM).background(ACCENT).align_self(Align::End).justify_self(Align::Center)),
						),
				)
				.child(Text::new(label).style(Style::new().color(TEXT_MUTED).font(type_label_small()))),
		);
	}

	let goal_pct = ((today_minutes as f32 / GOAL_MINUTES as f32) * 100.0).clamp(0.0, 100.0);
	let summary = Column::new()
		.gap(4)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new(move || format!("Today: {} / {} min", today_minutes, GOAL_MINUTES)).style(Style::new().color(TEXT).font(text_bold(11.0))))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Text::new(move || format!("{}%", goal_pct as u32)).style(Style::new().color(ACCENT).font(text_bold(11.0))))
		)
		.child(
			Row::new()
				.align(Align::Center)
				.child(
					Column::new()
						.style(Style::new().width(180.0).height(4.0).radius(RADIUS_XS).background(Color::hex("#24242C")))
						.child(Column::new().style(Style::new().width(goal_pct / 100.0 * 180.0).height(4.0).radius(RADIUS_XS).background(ACCENT))),
				),
		)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new("Streak: ").style(Style::new().color(TEXT_MUTED).font(type_body_small())))
				.child(Text::new(move || format!("{}d", streak)).style(Style::new().color(TEXT).font(type_body_small())))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Text::new("Run: ").style(Style::new().color(TEXT_MUTED).font(type_body_small())))
				.child(Text::new(move || format!("{} · Week: {:.1}h", sessions.get(), week_minutes as f32 / 60.0)).style(Style::new().color(TEXT).font(type_body_small()))),
		);

	let right = Column::new()
		.style(Style::new().width(320.0).height(TAB_CONTENT_H).grow(1.0).background(Color::hex("#0E0E11")).border(1.0, Color::hex("#1F1F24")).radius(RADIUS_PILL))
		.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
		.justify(Justify::SpaceBetween)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new("FOCUS · LAST 7 DAYS").style(Style::new().color(TEXT_MUTED).font(type_label_small())))
		)
		.child(chart)
		.child(summary);

	// ---- Outer bounds: strictly EXPANDED_W × EXPANDED_H ----

	Column::new()
		.child(
			Stack::new()
				.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
				.child(
					Column::new()
						.style(Style::new().padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32).padding_bottom(TAB_MARGIN_BOTTOM as u32).width(EXPANDED_W).height(EXPANDED_H))
						.child(
							Row::new()
								.gap(24)
								.align(Align::Stretch)
								.style(Style::new().grow(1.0))
								.child(left)
								.child(right),
						),
				),
		)
}
