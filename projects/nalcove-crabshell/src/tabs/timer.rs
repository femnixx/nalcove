//! Tab 7 — Timer / focus. Ported from `TimerTab.qml`: five modes, a ring
//! clock, transport controls and a seven-day focus card with daily goal
//! and streak. Session stats persist to `~/.config/notch-niri/focus-stats.txt`.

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
		let total = total;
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

	let ring = Canvas::new(move |pen| {
		let size = 180.0;
		let cxp = size / 2.0;
		let cyp = size / 2.0;
		let radius = size / 2.0 - 9.0;
		let progress = if mode.get() == "Stopwatch" {
			(elapsed.get() % 60) as f32 / 60.0
		} else if total.get() == 0 {
			0.0
		} else {
			(remaining.get() as f32 / total.get() as f32).clamp(0.0, 1.0)
		};
		let track = Path::new().move_to(Point::new(cxp + radius, cyp)).arc(Point::new(cxp, cyp), radius, 0.0, 360.0).close();
		pen.stroke(&track, &Stroke::new(6.0, Color::hex("#26262E")));
		if progress > 0.001 {
			let start = -90.0;
			let sweep = progress * 360.0;
			let arc = Path::new().move_to(Point::new(cxp + radius, cyp)).arc(Point::new(cxp, cyp), radius, start, sweep).close();
			pen.stroke(&arc, &Stroke::new(6.0, ACCENT));
		}
	});

	let custom_visible = mode.get() == "Custom" && !running.get();
	let custom_h = cx.signal(0u32);
	let custom_m = cx.signal(10u32);
	let custom_s = cx.signal(0u32);
	let apply_custom = {
		let total = total;
		let remaining = remaining;
		let h = custom_h;
		let m = custom_m;
		let s = custom_s;
		move || {
			let v = h.get() * 3600 + m.get() * 60 + s.get();
			let v = if v == 0 { 60 } else { v };
			total.set(v);
			remaining.set(v);
		}
	};
	let custom_unit = |label: &'static str, value: Signal<u32>, max: u32, step: u32| -> Row {
		let v = value;
		let commit = {
			let h = custom_h;
			let m = custom_m;
			let s = custom_s;
			let apply = apply_custom;
			move || {
				if label == "h" {
					h.set(v.get());
				} else if label == "m" {
					m.set(v.get());
				} else {
					s.set(v.get());
				}
				apply();
			}
		};
		Row::new()
			.gap(4)
			.align(Align::Center)
			.style(Style::new().width(76.0).height(24.0).radius(8.0).background(Color::hex("#18181E")).border(1.0, Color::hex("#2A2A34")))
			.child(
				Button::new(Text::new("-").style(Style::new().font(text_bold(11.0)).color(TEXT_MUTED)))
					.style(Style::new().width(18.0).height(20.0).radius(6.0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
					.on_click({
						let v = v;
						let commit = commit.clone();
						move |_| {
							let next = (v.get() + max + 1 - step) % (max + 1);
							v.set(next);
							commit();
						}
					}),
			)
			.child(Text::new(move || format!("{:02}{}", v.get(), label)).style(Style::new().color(ACCENT).font(text_bold(11.0))))
			.child(
				Button::new(Text::new("+").style(Style::new().font(text_bold(11.0)).color(TEXT_MUTED)))
					.style(Style::new().width(18.0).height(20.0).radius(6.0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
					.on_click({
						let v = v;
						let commit = commit.clone();
						move |_| {
							let next = (v.get() + step) % (max + 1);
							v.set(next);
							commit();
						}
					}),
			)
	};
	let custom_row = Row::new()
		.gap(6)
		.align(Align::Center)
		.child(custom_unit("h", custom_h, 23, 1))
		.child(custom_unit("m", custom_m, 59, 5))
		.child(custom_unit("s", custom_s, 59, 15));

	let time_text = Text::new(move || {
		if mode.get() == "Stopwatch" {
			format_clock(elapsed.get())
		} else {
			format_clock(remaining.get())
		}
	})
	.style(Style::new().color(TEXT).font(text_bold(if custom_visible { 30.0 } else { 34.0 })));
	let sub_text = Text::new(move || format!("{} · {}", mode.get(), if running.get() { "running" } else { "paused" }))
		.style(Style::new().color(TEXT_MUTED).font(text(11.0)));

	let transport = Row::new()
		.gap(20)
		.align(Align::Center)
		.child(
			Button::new(Text::new("\u{f021}").style(Style::new().font(icon(13.0)).color(TEXT_MUTED)))
				.style(Style::new().width(32.0).height(32.0).radius(16.0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| reset()),
		)
		.child(
			Button::new(Text::new(if running.get() { "\u{f04c}" } else { "\u{f04b}" }).style(Style::new().font(icon(16.0)).color(if running.get() { Color::hex("#050505") } else { TEXT })))
				.style(Style::new().width(42.0).height(42.0).radius(21.0).background(if running.get() { ACCENT } else { Color::hex("#26262E") }).border(1.0, Color::hex("#383844")))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| running.update(|v| *v = !*v)),
		)
		.child(
			Button::new(Text::new("\u{f051}").style(Style::new().font(icon(13.0)).color(TEXT_MUTED)))
				.style(Style::new().width(32.0).height(32.0).radius(16.0).background(Color::rgba(0, 0, 0, 0)).border(0.0, Color::rgba(0, 0, 0, 0)))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| complete()),
		);

	let mut mode_row = Row::new().gap(6).align(Align::Center);
	for m in ["Focus", "Short", "Long", "Custom", "Stopwatch"] {
		let active = mode.get() == m;
		let m = m.to_string();
		mode_row = mode_row.child(
			Button::new(Text::new(m.clone()).style(Style::new().color(if active { Color::hex("#111114") } else { TEXT_MUTED }).font(text_bold(11.0))))
				.style(Style::new().height(26.0).padding(0, 10).radius(13.0).background(if active { Color::hex("#E7E7EC") } else { Color::hex("#18181D") }).border(1.0, if active { Color::hex("#F2F2F5") } else { Color::hex("#2C2C33") }))
				.cursor(CursorShape::Pointer)
				.on_click(move |_| set_mode(m.clone())),
		);
	}

	let mut bars = Row::new().gap(12).align(Align::Center);
	for (label, mins, is_today) in &days {
		let height = ((*mins as f32 / GOAL_MINUTES as f32) * 60.0).clamp(6.0, 60.0) as u32;
		let mins = *mins;
		let label = label.clone();
		let is_today = *is_today;
		bars = bars.child(
			Column::new()
				.align(Align::Center)
				.gap(4)
				.style(Style::new().width(30.0))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Column::new().style(Style::new().width(30.0).height(height as f32).radius(5.0).background(if is_today { ACCENT } else { Color::hex("#2D2D35") })))
				.child(Text::new(label).style(Style::new().color(if is_today { ACCENT } else { TEXT_MUTED }).font(if is_today { text_bold(10.0) } else { text(10.0) }))),
		);
		let _ = mins;
	}

	let goal_pct = ((today_minutes as f32 / GOAL_MINUTES as f32) * 100.0).clamp(0.0, 100.0);
	let right = Column::new()
		.style(Style::new().width(320.0).height(EXPANDED_H - 8.0).background(CARD_BG).border(1.0, CARD_BORDER).radius(16.0))
		.padding(14, 14)
		.gap(8)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new("FOCUS · LAST 7 DAYS").style(Style::new().color(TEXT_MUTED).font(text_bold(10.0))))
				.child(Spacer::new().style(Style::new().grow(1.0))),
		)
		.child(
			Row::new()
				.align(Align::Center)
				.style(Style::new().height(82.0))
				.child(bars),
		)
		.child(
			Column::new()
				.gap(4)
				.child(
					Row::new()
						.align(Align::Center)
						.child(Text::new(move || format!("Today: {} / {} min", today_minutes, GOAL_MINUTES)).style(Style::new().color(TEXT).font(text_bold(11.0))))
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(Text::new(move || format!("{}%", goal_pct as u32)).style(Style::new().color(ACCENT).font(text_bold(10.0)))),
				)
				.child(
					Column::new()
						.style(Style::new().height(5.0).radius(3.0).background(Color::hex("#26262E")))
						.child(Column::new().style(Style::new().width((goal_pct / 100.0 * 100.0).min(100.0)).height(5.0).radius(3.0).background(ACCENT)))
						.style(Style::new().height(5.0).radius(3.0).background(Color::hex("#26262E"))),
				),
		)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new(move || format!("Streak: {}d \u{f06d}", streak)).style(Style::new().color(TEXT_MUTED).font(text(10.0))))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Text::new(move || format!("Run: {} · Week: {:.1}h", sessions.get(), week_minutes as f32 / 60.0)).style(Style::new().color(TEXT_MUTED).font(text(10.0)))),
		);

	Column::new()
		.padding(16, 20)
		.gap(10)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Row::new()
				.gap(14)
				.align(Align::Center)
				.child(
					Column::new()
						.align(Align::Center)
						.gap(8)
						.style(Style::new().grow(1.0))
						.child(mode_row)
						.child(if custom_visible { Column::new().child(custom_row) } else { Column::new() })
						.child(
							Column::new()
								.align(Align::Center)
								.gap(2)
								.child(ring)
								.child(time_text)
								.child(sub_text),
						)
						.child(transport),
				)
				.child(right),
		)
}
