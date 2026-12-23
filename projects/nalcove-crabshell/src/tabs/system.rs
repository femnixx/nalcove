//! Tab 10 — System. CPU, memory, network and storage ported from
//! `SystemTab.qml`, refreshed every 1.5 s while the shell runs.

use crabshell::prelude::*;
use crate::theme::*;

#[derive(Clone, PartialEq)]
struct DiskRow {
	mount: String,
	used: String,
	avail: String,
	size: String,
	pct: u32,
}

fn sparkline(data: Signal<Vec<f32>>, color: Color, width: f32, height: f32, fill: bool) -> Canvas {
	Canvas::new(move |pen| {
		let data = data.get();
		if data.len() < 2 {
			return;
		}
		let step_x = width / (data.len() - 1) as f32;
		let pad_y = 3.0;
		let draw_h = (height - pad_y * 2.0).max(1.0);
		let y_for = |v: f32| height - pad_y - (v.clamp(0.0, 1.0) * draw_h);
		let mut path = Path::new().move_to(Point::new(0.0, y_for(data[0])));
		for i in 1..data.len() {
			let px = (i - 1) as f32 * step_x;
			let py = y_for(data[i - 1]);
			let cx = i as f32 * step_x;
			let cy = y_for(data[i]);
			let mid_x = (px + cx) / 2.0;
			path = path.cubic_to(Point::new(mid_x, py), Point::new(mid_x, cy), Point::new(cx, cy));
		}
		if fill {
			let mut area = path.clone();
			area = area.line_to(Point::new(width, height)).line_to(Point::new(0.0, height)).close();
			pen.fill(&area, Color::rgba(102, 115, 230, 56));
		}
		pen.stroke(&path, &Stroke::new(1.8, color));
	})
}

fn read_cpu() -> Option<(u64, u64, u64, u64)> {
	let text = std::fs::read_to_string("/proc/stat").ok()?;
	let line = text.lines().find(|l| l.starts_with("cpu "))?;
	let v: Vec<u64> = line.split_whitespace().skip(1).filter_map(|n| n.parse().ok()).collect();
	if v.len() < 5 {
		return None;
	}
	let user = v[0].saturating_add(v[1]);
	let sys = v[2].saturating_add(v[3]);
	let idle = v[3].saturating_add(v[4]);
	let total = user.saturating_add(sys).saturating_add(idle);
	Some((total, idle, user, sys))
}

fn read_mem() -> Option<(u64, u64, u64, u64)> {
	let text = std::fs::read_to_string("/proc/meminfo").ok()?;
	let mut total = 0u64;
	let mut available = 0u64;
	let mut swap_total = 0u64;
	let mut swap_free = 0u64;
	for line in text.lines() {
		if let Some(rest) = line.strip_prefix("MemTotal:") {
			total = rest.split_whitespace().next()?.parse().ok()?;
		} else if let Some(rest) = line.strip_prefix("MemAvailable:") {
			available = rest.split_whitespace().next()?.parse().ok()?;
		} else if let Some(rest) = line.strip_prefix("SwapTotal:") {
			swap_total = rest.split_whitespace().next()?.parse().ok()?;
		} else if let Some(rest) = line.strip_prefix("SwapFree:") {
			swap_free = rest.split_whitespace().next()?.parse().ok()?;
		}
	}
	Some((total, available, swap_total, swap_free))
}

fn read_net() -> Option<(String, u64, u64)> {
	let text = std::fs::read_to_string("/proc/net/dev").ok()?;
	let mut best: Option<(String, u64, u64)> = None;
	for line in text.lines() {
		let (iface, rest) = line.split_once(':')?;
		if iface.trim() == "lo" {
			continue;
		}
		let v: Vec<u64> = rest.split_whitespace().filter_map(|n| n.parse().ok()).collect();
		if v.len() < 8 {
			continue;
		}
		let rx = v[0];
		let tx = v[4];
		let better = best.as_ref().map_or(true, |(_, brx, btx)| rx + tx >= brx + btx);
		if better {
			best = Some((iface.trim().to_string(), rx, tx));
		}
	}
	best
}

fn read_disks() -> Vec<DiskRow> {
	let output = match std::process::Command::new("sh")
		.arg("-c")
		.arg("df -h --output=target,pcent,used,avail,size -x tmpfs -x devtmpfs -x squashfs -x efivarfs 2>/dev/null | tail -n +2")
		.output()
	{
		Ok(o) => o,
		Err(_) => return Vec::new(),
	};
	let mut out = Vec::new();
	let text = String::from_utf8_lossy(&output.stdout);
	for line in text.lines() {
		let parts: Vec<&str> = line.split_whitespace().collect();
		if parts.len() < 5 {
			continue;
		}
		let pct = parts[1].trim_end_matches('%').parse::<u32>().unwrap_or(0);
		out.push(DiskRow {
			mount: parts[0].to_string(),
			used: parts[2].to_string(),
			avail: parts[3].to_string(),
			size: parts[4].to_string(),
			pct,
		});
	}
	out
}

fn human_bytes(bytes: f64) -> String {
	if bytes >= 1024.0 * 1024.0 * 1024.0 {
		format!("{:.1} GB", bytes / (1024.0 * 1024.0 * 1024.0))
	} else if bytes >= 1024.0 * 1024.0 {
		format!("{:.1} MB", bytes / (1024.0 * 1024.0))
	} else if bytes >= 1024.0 {
		format!("{:.0} KB", bytes / 1024.0)
	} else {
		format!("{:.0} B", bytes)
	}
}

fn speed(bps: f32) -> String {
	if bps >= 1024.0 * 1024.0 {
		format!("{:.1} MB/s", bps / (1024.0 * 1024.0))
	} else if bps >= 1024.0 {
		format!("{:.1} KB/s", bps / 1024.0)
	} else {
		format!("{:.0} B/s", bps)
	}
}

pub fn system_tab(cx: &Cx) -> Column {
	let cpu = cx.signal(0.0f32);
	let cpu_user = cx.signal(0.0f32);
	let cpu_sys = cx.signal(0.0f32);
	let cpu_idle = cx.signal(100.0f32);
	let mem_pct = cx.signal(0.0f32);
	let mem_used = cx.signal(String::new());
	let mem_total = cx.signal(String::new());
	let swap_pct = cx.signal(0.0f32);
	let rx_rate = cx.signal(0.0f32);
	let tx_rate = cx.signal(0.0f32);
	let net_iface = cx.signal(String::new());
	let net_total = cx.signal(0.0f64);
	let disks = cx.signal(Vec::<DiskRow>::new());
	let cpu_hist = cx.signal(vec![0.0f32; 30]);
	let mem_hist = cx.signal(vec![0.0f32; 30]);
	let rx_hist = cx.signal(vec![0.0f32; 30]);
	let tx_hist = cx.signal(vec![0.0f32; 30]);

	let mut prev_cpu: Option<(u64, u64, u64, u64)> = None;
	let mut prev_net: Option<(String, u64, u64)> = None;

	let poll = cx.interval(Duration::from_millis(1500), move || {
		if let Some(now) = read_cpu() {
			match prev_cpu {
				Some(prev) => {
					let dt = now.0.saturating_sub(prev.0);
					let di = now.1.saturating_sub(prev.1);
					let du = now.2.saturating_sub(prev.2);
					let ds = now.3.saturating_sub(prev.3);
					if dt > 0 {
						let total = dt as f32;
						cpu.set((1.0 - di as f32 / total) * 100.0);
						cpu_user.set(du as f32 / total * 100.0);
						cpu_sys.set(ds as f32 / total * 100.0);
						cpu_idle.set(di as f32 / total * 100.0);
						let mut h = cpu_hist.get();
						h.push((1.0 - di as f32 / total) * 100.0);
						h.drain(0..1);
						cpu_hist.set(h);
					}
				}
				None => {
					cpu_hist.set(vec![0.0f32; 30]);
				}
			}
			prev_cpu = Some(now);
		}

		if let Some((total, available, swap_total, swap_free)) = read_mem() {
			if total > 0 {
				let used = total.saturating_sub(available);
				let pct = used as f32 / total as f32 * 100.0;
				mem_pct.set(pct);
				mem_used.set(human_bytes(used as f64));
				mem_total.set(human_bytes(total as f64));
				let sp = if swap_total > 0 { (swap_total - swap_free) as f32 / swap_total as f32 * 100.0 } else { 0.0 };
				swap_pct.set(sp);
				let mut h = mem_hist.get();
				h.push(pct);
				h.drain(0..1);
				mem_hist.set(h);
			}
		}

		if let Some((iface, rx, tx)) = read_net() {
			let rate = match &prev_net {
				Some((piface, prx, ptx)) if piface == &iface => {
					let dt = 1.5f32;
					((rx.saturating_sub(*prx) as f32) / dt, (tx.saturating_sub(*ptx) as f32) / dt)
				}
				_ => (0.0, 0.0),
			};
			rx_rate.set(rate.0);
			tx_rate.set(rate.1);
			net_iface.set(iface.clone());
			net_total.set(rx as f64 + tx as f64);
			let mut rh = rx_hist.get();
			rh.push(rate.0);
			rh.drain(0..1);
			rx_hist.set(rh);
			let mut th = tx_hist.get();
			th.push(rate.1);
			th.drain(0..1);
			tx_hist.set(th);
			prev_net = Some((iface, rx, tx));
		}

		disks.set(read_disks());
	});
	let _ = poll;

	let cpu_card = Column::new()
		.style(Style::new().grow(1.0).background(CARD_BG).border(1.0, CARD_BORDER).radius(16.0))
		.padding(10, 12)
		.gap(6)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new("\u{f2db}").style(Style::new().font(icon(11.0)).color(ACCENT)))
				.child(Text::new("CPU").style(Style::new().color(TEXT_MUTED).font(text_bold(10.0))))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Text::new(move || format!("{}%", cpu.get().round() as u32)).style(Style::new().color(TEXT).font(text_bold(14.0)))),
		)
		.child(Column::new().style(Style::new().height(70.0).radius(7.0).background(Color::hex("#0E0E12")).border(1.0, Color::hex("#1C1C23"))).child(sparkline(cpu_hist, if cpu.get() >= 80.0 { Color::hex("#F87171") } else if cpu.get() >= 50.0 { Color::hex("#FBBF24") } else { ACCENT }, 1000.0, 70.0, true)))
		.child(
			Row::new()
				.gap(8)
				.child(Text::new(move || format!("USER {}%", cpu_user.get().round() as u32)).style(Style::new().color(TEXT_DIM).font(text(8.0))))
				.child(Text::new(move || format!("SYS {}%", cpu_sys.get().round() as u32)).style(Style::new().color(TEXT_DIM).font(text(8.0))))
				.child(Text::new(move || format!("IDLE {}%", cpu_idle.get().round() as u32)).style(Style::new().color(TEXT_DIM).font(text(8.0)))),
		);

	let mem_card = Column::new()
		.style(Style::new().grow(1.0).background(CARD_BG).border(1.0, CARD_BORDER).radius(16.0))
		.padding(10, 12)
		.gap(6)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new("\u{f538}").style(Style::new().font(icon(11.0)).color(Color::hex("#60A5FA"))))
				.child(Text::new("MEMORY").style(Style::new().color(TEXT_MUTED).font(text_bold(10.0))))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Text::new(move || format!("{}%", mem_pct.get().round() as u32)).style(Style::new().color(TEXT).font(text_bold(14.0)))),
		)
		.child(Column::new().style(Style::new().height(70.0).radius(7.0).background(Color::hex("#0E0E12")).border(1.0, Color::hex("#1C1C23"))).child(sparkline(mem_hist, if mem_pct.get() >= 85.0 { Color::hex("#F87171") } else if mem_pct.get() >= 60.0 { Color::hex("#FBBF24") } else { Color::hex("#60A5FA") }, 1000.0, 70.0, true)))
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new(move || format!("{} / {}", mem_used.get(), mem_total.get())).style(Style::new().color(TEXT_MUTED).font(text(9.0))))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Row::new().gap(4).align(Align::Center).child(Text::new("SWAP").style(Style::new().color(TEXT_DIM).font(text(8.0)))).child(Text::new(move || format!("{}%", swap_pct.get().round() as u32)).style(Style::new().color(TEXT_MUTED).font(text(9.0))))),
		);

	let net_card = Column::new()
		.style(Style::new().background(CARD_BG).border(1.0, CARD_BORDER).radius(16.0))
		.padding(10, 12)
		.gap(8)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new("\u{f1eb}").style(Style::new().font(icon(11.0)).color(ACCENT)))
				.child(
					Column::new()
						.gap(1)
						.child(Text::new("NETWORK").style(Style::new().color(TEXT_DIM).font(text_bold(8.0))))
						.child(Text::new(move || if net_iface.get().is_empty() { "Offline".to_string() } else { net_iface.get() }).style(Style::new().color(TEXT).font(text_bold(11.0)))),
				)
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Column::new().style(Style::new().width(1000.0).height(34.0).radius(7.0).background(Color::hex("#0E0E12")).border(1.0, Color::hex("#1C1C23")))
					.child(Column::new().style(Style::new().width(1000.0).height(34.0)).child(
						Row::new()
							.gap(6)
							.align(Align::Center)
							.child(Text::new("\u{f063}").style(Style::new().font(icon(10.0)).color(Color::hex("#34D399"))))
							.child(Column::new().child(Text::new("DOWN").style(Style::new().color(TEXT_DIM).font(text(8.0)))).child(Text::new(move || speed(rx_rate.get())).style(Style::new().color(TEXT).font(text_bold(11.0)))))
							.child(Spacer::new().style(Style::new().grow(1.0)))
							.child(Text::new("\u{f062}").style(Style::new().font(icon(10.0)).color(Color::hex("#FBBF24"))))
							.child(Column::new().child(Text::new("UP").style(Style::new().color(TEXT_DIM).font(text(8.0)))).child(Text::new(move || speed(tx_rate.get())).style(Style::new().color(TEXT).font(text_bold(11.0))))),
					)))
				.child(
					Column::new()
						.gap(1)
						.child(Text::new("SESSION").style(Style::new().color(TEXT_DIM).font(text(8.0))))
						.child(Text::new(move || human_bytes(net_total.get())).style(Style::new().color(TEXT_MUTED).font(text(10.0)))),
				),
		)
		.child(
			Column::new()
				.style(Style::new().height(40.0).radius(7.0).background(Color::hex("#0E0E12")).border(1.0, Color::hex("#1C1C23")))
				.child(
					Row::new()
						.gap(6)
						.align(Align::Center)
						.child(Text::new("\u{f063}").style(Style::new().font(icon(10.0)).color(Color::hex("#34D399"))))
						.child(sparkline(rx_hist, Color::hex("#34D399"), 1000.0, 40.0, false))
						.child(Spacer::new().style(Style::new().grow(1.0)))
						.child(Text::new("\u{f062}").style(Style::new().font(icon(10.0)).color(Color::hex("#FBBF24"))))
						.child(sparkline(tx_hist, Color::hex("#FBBF24"), 1000.0, 40.0, false)),
				),
		);

	let disk_rows = {
		let disks_memo = cx.memo(move || disks.get());
		Column::new()
			.gap(5)
			.style(Style::new().grow(1.0))
			.children_keyed(
				move || disks_memo.get(),
				|d| d.mount.clone(),
				move |_cx, d| {
					let d = d.get();
					let pct = d.pct as f32 / 100.0;
					let color = if d.pct >= 90 { Color::hex("#F87171") } else if d.pct >= 70 { Color::hex("#FBBF24") } else { ACCENT };
					Row::new()
						.gap(10)
						.align(Align::Center)
						.style(Style::new().height(28.0).padding(0, 10).background(Color::hex("#18181E")).border(1.0, Color::hex("#24242C")).radius(8.0))
						.child(Text::new(d.mount.clone()).elide(Elide::End).style(Style::new().color(TEXT).font(text_bold(10.0))).style(Style::new().width(80.0)))
						.child(
							Column::new()
								.style(Style::new().width(1000.0).height(5.0).radius(3.0).background(Color::hex("#25252E")))
								.child(Column::new().style(Style::new().width((pct * 100.0).min(100.0)).height(5.0).radius(3.0).background(color))),
						)
						.child(Text::new(move || format!("{} / {} ({}%)^", d.used.clone(), d.size.clone(), d.pct)).style(Style::new().color(TEXT_MUTED).font(text(9.0))).style(Style::new().width(150.0).text_align(TextAlign::End)))
				},
			)
	};

	let storage_card = Column::new()
		.style(Style::new().background(CARD_BG).border(1.0, CARD_BORDER).radius(16.0))
		.padding(10, 12)
		.gap(6)
		.child(
			Row::new()
				.align(Align::Center)
				.child(Text::new("\u{f0a0}").style(Style::new().font(icon(10.0)).color(TEXT_MUTED)))
				.child(Text::new("STORAGE").style(Style::new().color(TEXT_MUTED).font(text_bold(9.0))))
				.child(Spacer::new().style(Style::new().grow(1.0)))
				.child(Text::new(move || format!("{} mounts", disks.get().len())).style(Style::new().color(TEXT_DIM).font(text(9.0)))),
		)
		.child(disk_rows);

	Column::new()
		.padding(16, 20)
		.gap(8)
		.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
		.child(
			Row::new()
				.gap(8)
				.style(Style::new().height(170.0))
				.child(cpu_card)
				.child(mem_card),
		)
		.child(net_card)
		.child(storage_card)
}
