//! Tab 10 — System & Network Monitor. Live CPU / memory / network telemetry
//! sampled from `/proc` and `/sys`, with sparklines and a static system /
//! resources breakdown. No external crates: every value is read straight from
//! the kernel interfaces.

use std::collections::VecDeque;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::m3_card;
use crabshell::prelude::*;

const HISTORY_LEN: usize = 60;
const POLL_INTERVAL: Duration = Duration::from_millis(2000);
const DISK_INTERVAL: u32 = 30;

const ROW1_H: f32 = 76.0;
const ROW2_H: f32 = 80.0;
const CARD_PAD_V: u32 = 8;
const CARD_PAD_H: u32 = 14;
const CARD_GAP: f32 = PANE_GAP;
// Symmetric 12dp outer margins inside the 658/716dp content budget.
const OUTER_PAD_LR: f32 = 12.0;

const CPU_GAUGE: &str = "speed";
const THERMOMETER: &str = "thermostat";
const MEMORY_CHIP: &str = "memory";
const NETWORK: &str = "wifi";
const DOWNLOAD: &str = "download";
const UPLOAD: &str = "upload";
const CPU_ICON: &str = "memory";
const GPU_ICON: &str = "videogame_asset";
const OS_ICON: &str = "desktop_windows";
const KERNEL_ICON: &str = "computer";
const WM_ICON: &str = "window";
const UPTIME_ICON: &str = "schedule";
const SYSTEM_ICON: &str = "computer";
const RESOURCES_ICON: &str = "monitoring";

// ---- Static system information (read once, cached for the process lifetime) ----

struct SystemInfo {
    cpu_model: String,
    gpu: String,
    os: String,
    kernel: String,
    compositor: String,
}

fn system_info() -> &'static SystemInfo {
    static INFO: OnceLock<SystemInfo> = OnceLock::new();
    INFO.get_or_init(|| SystemInfo {
        cpu_model: read_cpu_model(),
        gpu: read_gpu(),
        os: read_os_release(),
        kernel: read_kernel(),
        compositor: read_compositor(),
    })
}

fn read_cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let (key, value) = line.split_once(':')?;
                key.trim()
                    .eq_ignore_ascii_case("model name")
                    .then(|| value.trim().to_string())
                    .filter(|value| !value.is_empty())
            })
        })
        .unwrap_or_else(|| "Unknown CPU".to_string())
}

fn read_gpu() -> String {
    if let Ok(output) = std::process::Command::new("lspci").arg("-nn").output() {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let is_gpu = line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller");
            if !is_gpu {
                continue;
            }
            if let Some((_, name)) = line.split_once(": ") {
                let name = name.split(" [").next().unwrap_or(name).trim();
                if !name.is_empty() {
                    return name.to_string();
                }
            }
        }
    }
    "Unknown GPU".to_string()
}

fn read_os_release() -> String {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let (key, value) = line.split_once('=')?;
                if key.trim() != "PRETTY_NAME" {
                    return None;
                }
                let value = value.trim().trim_matches('"');
                if value.is_empty() {
                    None
                } else {
                    Some(value.to_string())
                }
            })
        })
        .unwrap_or_else(|| "Unknown OS".to_string())
}

fn read_kernel() -> String {
    std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn read_compositor() -> String {
    if let Ok(desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
        let desktop = desktop.trim();
        if !desktop.is_empty() {
            return match desktop.to_lowercase().as_str() {
                _ if desktop.to_lowercase().contains("hyprland") => "Hyprland".to_string(),
                _ if desktop.to_lowercase().contains("niri") => "niri".to_string(),
                _ if desktop.to_lowercase().contains("sway") => "Sway".to_string(),
                _ if desktop.to_lowercase().contains("gnome") => "GNOME".to_string(),
                _ if desktop.to_lowercase().contains("kde")
                    || desktop.to_lowercase().contains("plasma") =>
                {
                    "KDE Plasma".to_string()
                }
                _ if desktop.to_lowercase().contains("cinnamon") => "Cinnamon".to_string(),
                _ if desktop.to_lowercase().contains("mate") => "MATE".to_string(),
                _ if desktop.to_lowercase().contains("xfce") => "Xfce".to_string(),
                _ => desktop.to_string(),
            };
        }
    }
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNAL").is_some() {
        return "Hyprland".to_string();
    }
    if std::env::var_os("NIRI_SOCKET").is_some() {
        return "niri".to_string();
    }
    if std::env::var_os("SWAYSOCK").is_some() {
        return "Sway".to_string();
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return "Wayland".to_string();
    }
    "Unknown".to_string()
}

// ---- Kernel telemetry readers ----

#[derive(Clone, Copy)]
struct CpuTimes {
    total: u64,
    idle: u64,
}

fn read_cpu_times() -> Option<CpuTimes> {
    let text = std::fs::read_to_string("/proc/stat").ok()?;
    let line = text.lines().find(|line| line.starts_with("cpu "))?;
    let values: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|value| value.parse().ok())
        .collect();
    // user, nice, system, idle, iowait, irq, softirq, steal
    if values.len() < 5 {
        return None;
    }
    let user = values[0];
    let nice = values.get(1).copied().unwrap_or(0);
    let system = values[2];
    let idle = values[3];
    let iowait = values.get(4).copied().unwrap_or(0);
    let irq = values.get(5).copied().unwrap_or(0);
    let softirq = values.get(6).copied().unwrap_or(0);
    let steal = values.get(7).copied().unwrap_or(0);
    let total = user
        .saturating_add(nice)
        .saturating_add(system)
        .saturating_add(idle)
        .saturating_add(iowait)
        .saturating_add(irq)
        .saturating_add(softirq)
        .saturating_add(steal);
    Some(CpuTimes {
        total,
        idle: idle.saturating_add(iowait),
    })
}

fn read_cpu_temp_c() -> Option<f32> {
    let zones = std::fs::read_dir("/sys/class/thermal").ok()?;
    let mut fallback: Option<f32> = None;
    for entry in zones.flatten() {
        let zone = entry.path();
        let kind = std::fs::read_to_string(zone.join("type"))
            .ok()
            .map(|value| value.trim().to_lowercase())
            .unwrap_or_default();
        let temp = match std::fs::read_to_string(zone.join("temp"))
            .ok()
            .and_then(|value| value.trim().parse::<f32>().ok())
        {
            Some(value) => value,
            None => continue,
        };
        if !temp.is_finite() {
            continue;
        }
        let preferred = kind.contains("x86_pkg_temp")
            || kind.contains("k10temp")
            || kind.contains("coretemp")
            || kind.contains("acpitz");
        if preferred {
            return Some(temp / 1000.0);
        }
        if fallback.is_none() && temp > -5000.0 && temp < 200000.0 {
            fallback = Some(temp / 1000.0);
        }
    }
    fallback
}

#[derive(Clone, Copy)]
struct MemInfo {
    total: u64,
    available: u64,
    swap_total: u64,
    swap_free: u64,
}

fn read_mem() -> Option<MemInfo> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = 0u64;
    let mut available = 0u64;
    let mut swap_total = 0u64;
    let mut swap_free = 0u64;
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let Some(kib) = value
            .split_whitespace()
            .next()
            .and_then(|value| value.parse().ok())
        else {
            continue;
        };
        match key.trim() {
            "MemTotal" => total = kib,
            "MemAvailable" => available = kib,
            "SwapTotal" => swap_total = kib,
            "SwapFree" => swap_free = kib,
            _ => {}
        }
    }
    Some(MemInfo {
        total: total.saturating_mul(1024),
        available: available.saturating_mul(1024),
        swap_total: swap_total.saturating_mul(1024),
        swap_free: swap_free.saturating_mul(1024),
    })
}

#[derive(Clone, PartialEq, Eq)]
struct NetTotals {
    iface: String,
    rx: u64,
    tx: u64,
}

fn is_virtual_iface(iface: &str) -> bool {
    iface == "lo"
        || iface.starts_with("veth")
        || iface.starts_with("docker")
        || iface.starts_with("br-")
        || iface.starts_with("virbr")
        || iface.starts_with("tun")
        || iface.starts_with("tap")
        || iface.starts_with("wg")
        || iface == "dummy0"
}

fn is_wired_or_wireless(iface: &str) -> bool {
    iface.starts_with("wlan")
        || iface.starts_with("wlp")
        || iface.starts_with("eno")
        || iface.starts_with("ens")
        || iface.starts_with("enp")
        || iface.starts_with("eth")
        || iface.starts_with("en")
}

fn read_net() -> Option<NetTotals> {
    let text = std::fs::read_to_string("/proc/net/dev").ok()?;
    let mut physical: Option<NetTotals> = None;
    let mut any: Option<NetTotals> = None;
    for line in text.lines() {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
        let iface = iface.trim();
        if iface.is_empty() {
            continue;
        }
        let values: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|value| value.parse().ok())
            .collect();
        // rx_bytes, rx_packets, ... tx_bytes is the ninth field.
        if values.len() < 9 {
            continue;
        }
        let candidate = NetTotals {
            iface: iface.to_string(),
            rx: values[0],
            tx: values[8],
        };
        if is_virtual_iface(iface) {
            continue;
        }
        let better = |current: &Option<NetTotals>| {
            current
                .as_ref()
                .map_or(true, |old| candidate.rx + candidate.tx > old.rx + old.tx)
        };
        if is_wired_or_wireless(iface) && better(&physical) {
            physical = Some(candidate.clone());
        }
        if better(&any) {
            any = Some(candidate);
        }
    }
    physical.or(any)
}

fn read_loadavg() -> (f32, f32, f32) {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|text| {
            let mut parts = text.split_whitespace();
            let one = parts.next()?.parse().ok()?;
            let five = parts.next()?.parse().ok()?;
            let fifteen = parts.next()?.parse().ok()?;
            Some((one, five, fifteen))
        })
        .unwrap_or((0.0, 0.0, 0.0))
}

fn read_uptime_secs() -> f64 {
    std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| text.split_whitespace().next()?.parse().ok())
        .unwrap_or(0.0)
}

fn parse_df_output(text: &str) -> Option<(f64, f64, f32)> {
    let line = text.lines().nth(1)?;
    let mut parts = line.split_whitespace();
    let total: f64 = parts.next()?.parse().ok()?;
    let used: f64 = parts.next()?.parse().ok()?;
    let pct: f32 = parts.next()?.trim_end_matches('%').parse().ok()?;
    Some((total / 1e9, used / 1e9, pct))
}

fn read_disk_root() -> Option<(f64, f64, f32)> {
    // `df -B1 --output=...` is precise and avoids parsing the mount point.
    if let Ok(output) = std::process::Command::new("df")
        .args(["-B1", "--output=size,used,pcent", "/"])
        .output()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        if let Some(disk) = parse_df_output(&text) {
            return Some(disk);
        }
    }
    // Fallback for non-coreutils df: parse the data line for `/`.
    let output = std::process::Command::new("df")
        .args(["-B1", "/"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().find(|line| line.trim_end().ends_with('/'))?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 6 {
        return None;
    }
    let total = parts[1].parse::<f64>().ok()?;
    let used = parts[2].parse::<f64>().ok()?;
    let pct = parts[4].trim_end_matches('%').parse::<f32>().ok()?;
    Some((total / 1e9, used / 1e9, pct))
}

// ---- Formatting ----

fn gib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

fn speed(bytes_per_sec: f32) -> String {
    if bytes_per_sec >= 1024.0 * 1024.0 {
        format!("{:.1} MB/s", bytes_per_sec / (1024.0 * 1024.0))
    } else if bytes_per_sec >= 1024.0 {
        format!("{:.1} kB/s", bytes_per_sec / 1024.0)
    } else {
        format!("{:.0} B/s", bytes_per_sec)
    }
}

fn format_uptime(secs: f64) -> String {
    let secs = secs.max(0.0) as u64;
    format!("Up {}h {:02}m", secs / 3600, (secs % 3600) / 60)
}

fn format_disk(disk: (f64, f64, f32)) -> String {
    let (total, used, pct) = disk;
    if total <= 0.0 {
        return "-- / -- GB (--%)".to_string();
    }
    format!("{:.1} / {:.1} GB ({:.0}%)", used, total, pct)
}

// ---- Sparklines ----

fn push_history(series: Signal<VecDeque<f32>>, value: f32) {
    let mut history = series.get();
    history.push_back(value);
    while history.len() > HISTORY_LEN {
        history.pop_front();
    }
    series.set(history);
}

fn sparkline(
    series: Signal<VecDeque<f32>>,
    line: Color,
    fill: Color,
    width: f32,
    height: f32,
    max: f32,
    threshold: Option<f32>,
) -> Canvas {
    Canvas::new(move |pen| {
        let size = pen.size();
        let width = size.width;
        let height = size.height;
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let data = series.get();
        if data.len() < 2 {
            return;
        }
        let step = width / (data.len() - 1) as f32;
        let pad = 2.0;
        let draw_h = (height - pad * 2.0).max(1.0);
        let y = |value: f32| height - pad - (value / max).clamp(0.0, 1.0) * draw_h;
        let mut path = Path::new().move_to(Point::new(0.0, y(data[0])));
        for index in 1..data.len() {
            let x0 = (index - 1) as f32 * step;
            let x1 = index as f32 * step;
            let y0 = y(data[index - 1]);
            let y1 = y(data[index]);
            let mid_x = (x0 + x1) / 2.0;
            path = path.cubic_to(
                Point::new(mid_x, y0),
                Point::new(mid_x, y1),
                Point::new(x1, y1),
            );
        }
        if let Some(threshold) = threshold {
            let threshold_y = y(threshold);
            let threshold_path = Path::new()
                .move_to(Point::new(0.0, threshold_y))
                .line_to(Point::new(width, threshold_y));
            pen.stroke(
                &threshold_path,
                &Stroke::new(1.0, Color::rgba(line.r, line.g, line.b, 18)),
            );
        }
        let mut area = path.clone();
        area = area
            .line_to(Point::new(width, height))
            .line_to(Point::new(0.0, height))
            .close();
        pen.fill(&area, fill);
        pen.stroke(&path, &Stroke::new(1.8, line));
    })
    .style(Style::new().width(width).height(height))
}

fn network_sparkline(
    rx: Signal<VecDeque<f32>>,
    tx: Signal<VecDeque<f32>>,
    width: f32,
    height: f32,
    theme: Memo<Theme>,
) -> Canvas {
    Canvas::new(move |pen| {
        let size = pen.size();
        let width = size.width;
        let height = size.height;
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let (rx, tx) = (rx.get(), tx.get());
        let peak = rx.iter().chain(tx.iter()).copied().fold(1.0f32, f32::max);
        if peak <= 0.0 {
            return;
        }
        let build = |data: &VecDeque<f32>| -> Option<Path> {
            if data.len() < 2 {
                return None;
            }
            let step = width / (data.len() - 1) as f32;
            let pad = 2.0;
            let draw_h = (height - pad * 2.0).max(1.0);
            let y = |value: f32| height - pad - (value / peak).clamp(0.0, 1.0) * draw_h;
            let mut path = Path::new().move_to(Point::new(0.0, y(data[0])));
            for index in 1..data.len() {
                let x0 = (index - 1) as f32 * step;
                let x1 = index as f32 * step;
                let y0 = y(data[index - 1]);
                let y1 = y(data[index]);
                let mid_x = (x0 + x1) / 2.0;
                path = path.cubic_to(
                    Point::new(mid_x, y0),
                    Point::new(mid_x, y1),
                    Point::new(x1, y1),
                );
            }
            Some(path)
        };
        let fill = |path: &Path| {
            let mut area = path.clone();
            area = area
                .line_to(Point::new(width, height))
                .line_to(Point::new(0.0, height))
                .close();
            area
        };
        if let Some(tx_path) = build(&tx) {
            pen.fill(
                &fill(&tx_path),
                Color::rgba(
                    theme.get().palette.accent.r,
                    theme.get().palette.accent.g,
                    theme.get().palette.accent.b,
                    30,
                ),
            );
            pen.stroke(&tx_path, &Stroke::new(1.5, theme.get().palette.accent));
        }
        if let Some(rx_path) = build(&rx) {
            pen.fill(
                &fill(&rx_path),
                Color::rgba(
                    theme.get().palette.success.r,
                    theme.get().palette.success.g,
                    theme.get().palette.success.b,
                    26,
                ),
            );
            pen.stroke(&rx_path, &Stroke::new(1.8, theme.get().palette.success));
        }
    })
    .style(Style::new().width(width).height(height))
}

// ---- Widget builders ----

fn title_row(theme: Memo<Theme>, glyph: &str, title: &str) -> Row {
    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().height(14.0))
        .child(
            Text::new(glyph).style(
                Style::new()
                    .font(icon(10.0))
                    .color(theme.get().palette.accent),
            ),
        )
        .child(
            Text::new(title).style(
                Style::new()
                    .color(theme.get().palette.text)
                    .font(type_title_small()),
            ),
        )
}

fn info_row(
    theme: Memo<Theme>,
    glyph: &str,
    label: &str,
    value: impl Fn() -> String + Copy + 'static,
) -> Row {
    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().height(9.0))
        .child(
            Text::new(glyph).style(
                Style::new()
                    .font(icon(9.0))
                    .color(theme.get().palette.text_muted),
            ),
        )
        .child(
            Text::new(label).style(
                Style::new()
                    .font(type_label_small())
                    .color(theme.get().palette.text_muted),
            ),
        )
        .child(
            Text::new(value).elide(Elide::End).style(
                Style::new()
                    .font(type_body_small())
                    .color(theme.get().palette.text_muted)
                    .grow(1.0),
            ),
        )
}

fn resource_row(
    theme: Memo<Theme>,
    label: &'static str,
    value: impl Fn() -> String + Copy + 'static,
) -> Row {
    Row::new()
        .justify(Justify::SpaceBetween)
        .align(Align::Center)
        .style(Style::new().height(12.0))
        .child(
            Text::new(label).style(
                Style::new()
                    .font(type_body_small())
                    .color(theme.get().palette.text_muted),
            ),
        )
        .child(
            Text::new(value).elide(Elide::End).style(
                Style::new()
                    .font(type_body_small())
                    .color(theme.get().palette.text),
            ),
        )
}

// ---- Tab ----

pub fn system_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Stack {
    let content_w = layout.content_width - 2.0 * OUTER_PAD_LR;
    let split_w = (content_w - CARD_GAP) / 2.0;
    let split_inner_w = split_w - 2.0 * CARD_PAD_H as f32;
    let full_inner_w = content_w - 2.0 * CARD_PAD_H as f32;
    let cpu_pct = cx.signal(0.0f32);
    let cpu_temp_c = cx.signal(0.0f32);
    let cpu_history = cx.signal(VecDeque::from(vec![0.0f32; HISTORY_LEN]));
    let mem_used_gib = cx.signal(0.0f32);
    let mem_total_gib = cx.signal(0.0f32);
    let mem_pct = cx.signal(0.0f32);
    let swap_used_gib = cx.signal(0.0f32);
    let swap_total_gib = cx.signal(0.0f32);
    let mem_history = cx.signal(VecDeque::from(vec![0.0f32; HISTORY_LEN]));
    let rx_bytes_per_sec = cx.signal(0.0f32);
    let tx_bytes_per_sec = cx.signal(0.0f32);
    let rx_history = cx.signal(VecDeque::from(vec![0.0f32; HISTORY_LEN]));
    let tx_history = cx.signal(VecDeque::from(vec![0.0f32; HISTORY_LEN]));
    let active_iface = cx.signal(String::new());
    let load = cx.signal((0.0f32, 0.0f32, 0.0f32));
    let uptime_secs = cx.signal(0.0f64);
    let disk = cx.signal((0.0f64, 0.0f64, 0.0f32));

    let mut previous_cpu: Option<CpuTimes> = None;
    let mut previous_net: Option<(String, u64, u64, Instant)> = None;
    let mut tick = 0u32;

    let poll = cx.interval(POLL_INTERVAL, move || {
        tick = tick.wrapping_add(1);

        if let Some(times) = read_cpu_times() {
            match previous_cpu {
                Some(previous) => {
                    let dt = times.total.saturating_sub(previous.total);
                    let idle = times.idle.saturating_sub(previous.idle);
                    if dt > 0 {
                        let busy = dt.saturating_sub(idle);
                        let pct = (busy as f32 / dt as f32 * 100.0).clamp(0.0, 100.0);
                        cpu_pct.set(pct);
                        push_history(cpu_history, pct);
                    }
                }
                None => push_history(cpu_history, 0.0),
            }
            previous_cpu = Some(times);
        }

        if let Some(temp) = read_cpu_temp_c() {
            cpu_temp_c.set(temp);
        }

        if let Some(mem) = read_mem() {
            if mem.total > 0 {
                let used = mem.total.saturating_sub(mem.available);
                let pct = used as f32 / mem.total as f32 * 100.0;
                mem_used_gib.set(gib(used) as f32);
                mem_total_gib.set(gib(mem.total) as f32);
                mem_pct.set(pct);
                let swap_used = if mem.swap_total > 0 {
                    mem.swap_total.saturating_sub(mem.swap_free)
                } else {
                    0
                };
                swap_used_gib.set(gib(swap_used) as f32);
                swap_total_gib.set(gib(mem.swap_total) as f32);
                push_history(mem_history, pct);
            }
        }

        if let Some(net) = read_net() {
            let now = Instant::now();
            let (rx, tx) = match &previous_net {
                Some((iface, previous_rx, previous_tx, previous_at)) if iface == &net.iface => {
                    let elapsed = now.duration_since(*previous_at).as_secs_f32();
                    if elapsed > 0.0 {
                        (
                            net.rx.saturating_sub(*previous_rx) as f32 / elapsed,
                            net.tx.saturating_sub(*previous_tx) as f32 / elapsed,
                        )
                    } else {
                        (0.0, 0.0)
                    }
                }
                _ => (0.0, 0.0),
            };
            rx_bytes_per_sec.set(rx);
            tx_bytes_per_sec.set(tx);
            active_iface.set(net.iface.clone());
            push_history(rx_history, rx);
            push_history(tx_history, tx);
            previous_net = Some((net.iface, net.rx, net.tx, now));
        }

        let (one, five, fifteen) = read_loadavg();
        load.set((one, five, fifteen));
        uptime_secs.set(read_uptime_secs());

        if tick % DISK_INTERVAL == 0 {
            if let Some(root) = read_disk_root() {
                disk.set(root);
            }
        }
    });
    let _ = poll;

    let info = system_info();
    if let Some(root) = read_disk_root() {
        disk.set(root);
    }

    let cpu_card = m3_card(theme)
        .gap(2)
        .style(Style::new().grow(1.0).width(split_w))
        .padding(CARD_PAD_V, CARD_PAD_H)
        .child(title_row(theme, CPU_ICON, "CPU"))
        .child(sparkline(
            cpu_history,
            theme.get().palette.accent,
            Color::rgba(
                theme.get().palette.accent.r,
                theme.get().palette.accent.g,
                theme.get().palette.accent.b,
                34,
            ),
            split_inner_w,
            28.0,
            100.0,
            Some(50.0),
        ))
        .child(
            Row::new()
                .gap(PANE_GAP as u32)
                .justify(Justify::Center)
                .align(Align::Center)
                .style(Style::new().height(14.0))
                .child(
                    Text::new(CPU_GAUGE).style(
                        Style::new()
                            .font(icon(10.0))
                            .color(theme.get().palette.accent),
                    ),
                )
                .child(
                    Text::new(move || format!("{}%", cpu_pct.get().round())).style(
                        Style::new()
                            .font(text_bold(11.0))
                            .color(theme.get().palette.text),
                    ),
                )
                .child(
                    Text::new(THERMOMETER).style(
                        Style::new()
                            .font(icon(10.0))
                            .color(theme.get().palette.text_muted),
                    ),
                )
                .child(
                    Text::new(move || {
                        if cpu_temp_c.get() > 0.0 {
                            format!("{:.0}°C", cpu_temp_c.get())
                        } else {
                            "--°C".to_string()
                        }
                    })
                    .style(
                        Style::new()
                            .font(text_bold(11.0))
                            .color(theme.get().palette.text),
                    ),
                ),
        );

    let memory_card = m3_card(theme)
        .gap(2)
        .style(Style::new().grow(1.0).width(split_w))
        .padding(CARD_PAD_V, CARD_PAD_H)
        .child(title_row(theme, MEMORY_CHIP, "Memory"))
        .child(sparkline(
            mem_history,
            theme.get().palette.accent,
            Color::rgba(
                theme.get().palette.accent.r,
                theme.get().palette.accent.g,
                theme.get().palette.accent.b,
                34,
            ),
            split_inner_w,
            28.0,
            100.0,
            None,
        ))
        .child(
            Row::new()
                .gap(8)
                .justify(Justify::Center)
                .align(Align::Center)
                .style(Style::new().height(14.0))
                .child(
                    Text::new(MEMORY_CHIP).style(
                        Style::new()
                            .font(icon(10.0))
                            .color(theme.get().palette.accent),
                    ),
                )
                .child(
                    Text::new(move || {
                        format!("{:.1} GiB · {}%", mem_used_gib.get(), mem_pct.get().round())
                    })
                    .style(
                        Style::new()
                            .font(text_bold(11.0))
                            .color(theme.get().palette.text),
                    ),
                ),
        );

    let network_card = m3_card(theme)
        .gap(2)
        .style(Style::new().width(content_w))
        .padding(CARD_PAD_V, CARD_PAD_H)
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().height(14.0))
                .child(
                    Text::new(NETWORK).style(
                        Style::new()
                            .font(icon(10.0))
                            .color(theme.get().palette.accent),
                    ),
                )
                .child(
                    Text::new("Network").style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_small()),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Row::new()
                        .gap(4)
                        .align(Align::Center)
                        .style(
                            Style::new()
                                .padding(SPACE_XS as u32, 8)
                                .radius(RADIUS_SM)
                                .background(theme.get().surface_container_highest())
                                .border(0.0, Color::rgba(0, 0, 0, 0)),
                        )
                        .child(
                            Text::new(move || {
                                if active_iface.get().is_empty() {
                                    "--".to_string()
                                } else {
                                    active_iface.get()
                                }
                            })
                            .style(
                                Style::new()
                                    .font(type_body_small())
                                    .color(theme.get().palette.text_muted),
                            ),
                        ),
                ),
        )
        .child(network_sparkline(
            rx_history,
            tx_history,
            full_inner_w,
            32.0,
            theme,
        ))
        .child(
            Row::new()
                .gap(SPACE_LG as u32)
                .justify(Justify::Center)
                .align(Align::Center)
                .style(Style::new().height(14.0))
                .child(
                    Row::new()
                        .gap(4)
                        .align(Align::Center)
                        .child(
                            Text::new(DOWNLOAD).style(
                                Style::new()
                                    .font(icon(10.0))
                                    .color(theme.get().palette.success),
                            ),
                        )
                        .child(
                            Text::new(move || speed(rx_bytes_per_sec.get())).style(
                                Style::new()
                                    .font(text_bold(11.0))
                                    .color(theme.get().palette.success),
                            ),
                        ),
                )
                .child(
                    Row::new()
                        .gap(4)
                        .align(Align::Center)
                        .child(
                            Text::new(UPLOAD).style(
                                Style::new()
                                    .font(icon(10.0))
                                    .color(theme.get().palette.accent),
                            ),
                        )
                        .child(
                            Text::new(move || speed(tx_bytes_per_sec.get())).style(
                                Style::new()
                                    .font(text_bold(11.0))
                                    .color(theme.get().palette.accent),
                            ),
                        ),
                ),
        );

    let system_card = m3_card(theme)
        .gap(2)
        .style(Style::new().grow(1.0).width(split_w))
        .padding(CARD_PAD_V, CARD_PAD_H)
        .child(title_row(theme, SYSTEM_ICON, "System"))
        .child(
            Column::new()
                .gap(4)
                .child(info_row(theme, CPU_ICON, "CPU", move || {
                    info.cpu_model.clone()
                }))
                .child(info_row(theme, GPU_ICON, "GPU", move || info.gpu.clone()))
                .child(info_row(theme, OS_ICON, "OS", move || info.os.clone()))
                .child(info_row(theme, KERNEL_ICON, "Kernel", move || {
                    info.kernel.clone()
                }))
                .child(info_row(theme, WM_ICON, "WM", move || {
                    info.compositor.clone()
                }))
                .child(info_row(theme, UPTIME_ICON, "Up", move || {
                    format_uptime(uptime_secs.get())
                })),
        );

    let resources_card = m3_card(theme)
        .gap(8)
        .style(Style::new().grow(1.0).width(split_w))
        .padding(CARD_PAD_V, CARD_PAD_H)
        .child(title_row(theme, RESOURCES_ICON, "Resources"))
        .child(
            Column::new()
                .gap(4)
                .child(resource_row(theme, "CPU Load", move || {
                    let (one, five, fifteen) = load.get();
                    format!("{one:.2} / {five:.2} / {fifteen:.2}")
                }))
                .child(resource_row(theme, "RAM", move || {
                    format!("{:.1} / {:.1} GiB", mem_used_gib.get(), mem_total_gib.get())
                }))
                .child(resource_row(theme, "Swap", move || {
                    format!(
                        "{:.1} / {:.1} GiB",
                        swap_used_gib.get(),
                        swap_total_gib.get()
                    )
                }))
                .child(resource_row(theme, "/", move || format_disk(disk.get()))),
        );

    let top_row = Row::new()
        .gap(PANE_GAP as u32)
        .style(Style::new().width(content_w).height(ROW1_H))
        .child(cpu_card)
        .child(memory_card);

    let network_row = Row::new()
        .style(Style::new().width(content_w).height(ROW2_H))
        .child(network_card);

    let bottom_row = Row::new()
        .gap(PANE_GAP as u32)
        .style(Style::new().width(content_w).grow(1.0))
        .child(system_card)
        .child(resources_card);

    Stack::new()
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height),
        )
        .child(
            Column::new()
                .gap(8)
                // The rows are `content_width - 2 * OUTER_PAD_LR` wide; centre
                // them so the tab keeps symmetric OUTER_PAD_LR margins instead
                // of stacking every pixel of slack on the right edge.
                .align(Align::Center)
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .height(layout.content_height)
                        .color(theme.get().palette.text),
                )
                .child(top_row)
                .child(network_row)
                .child(bottom_row),
        )
}
