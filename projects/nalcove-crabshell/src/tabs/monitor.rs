//! Tab 9 — Monitor. Displays canvas + inspector, ported from
//! `MonitorTab.qml`. Outputs come from `niri msg -j outputs` with a
//! `wlr-randr` fallback. No session-lock APIs.
//!
//! Per-monitor brightness: each output has its own level stored in a
//! `HashMap<String, f32>`, seeded from `brightnessctl` (internal `eDP-*` /
//! `LVDS-*` panels) or `ddcutil` (external `DP-*` / `HDMI-*` displays) and
//! applied as the user drags the M3 slider in the right inspector.

use std::collections::HashMap;
use std::process::Command;
use std::time::Instant;

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;

const CANVAS_PADDING: f32 = 24.0;
const MIN_ZOOM: f32 = 0.4;
const MAX_ZOOM: f32 = 2.5;
const SNAP_THRESHOLD: f32 = 14.0;

/// Debounce interval for ddcutil brightness writes while dragging.
const DDC_DEBOUNCE_MS: u64 = 80;

const INSPECTOR_LABEL_W: f32 = 72.0;
const INSPECTOR_READOUT_W: f32 = 36.0;
const MODE_LABEL_W: f32 = 44.0;
const ORIENTATION_LABEL_W: f32 = 70.0;
const POSITION_LABEL_W: f32 = 70.0;
const OUTPUT_DROPDOWN_W: f32 = 196.0;
const SUBTITLE_W: f32 = 112.0;
const SWITCH_W: f32 = 44.0;
const ROW_HEIGHT: f32 = 32.0;
const PILL_HEIGHT: f32 = 26.0;
const COMPACT_BUTTON_H: f32 = 28.0;
const SLIDER_ROW_H: f32 = 24.0;
const LEFT_HEADER_H: f32 = 24.0;
const PENDING_BANNER_H: f32 = 40.0;
const PENDING_PAD: f32 = 8.0;
const CANVAS_OVERLAY_H: f32 = 20.0;
const CANVAS_OVERLAY_PAD: u32 = 6;
const INPUT_W: f32 = 64.0;
const INPUT_H: f32 = 24.0;
const PRESET_GAP: f32 = 6.0;
const INSPECTOR_GAP: f32 = 10.0;

fn dim_label(palette: &Palette) -> Color {
    tint(palette.text_muted, palette.bg, 0.35)
}

fn scrim(palette: &Palette) -> Color {
    with_alpha(mix(palette.bg, palette.text, 0.5), 160)
}

#[derive(Clone, Debug, PartialEq)]
struct Mode {
    width: u32,
    height: u32,
    refresh: f32,
}

impl Mode {
    fn label(&self) -> String {
        format!("{} × {} @ {:.2} Hz", self.width, self.height, self.refresh)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Output {
    name: String,
    make: String,
    model: String,
    serial: String,
    x: i32,
    y: i32,
    logical_width: u32,
    logical_height: u32,
    width: u32,
    height: u32,
    refresh: f32,
    scale: f32,
    transform: String,
    enabled: bool,
    modes: Vec<Mode>,
    current_mode: usize,
    index: usize,
}

impl Output {
    fn current_mode(&self) -> Mode {
        self.modes.get(self.current_mode).cloned().unwrap_or(Mode {
            width: self.width,
            height: self.height,
            refresh: self.refresh,
        })
    }

    /// Whether this output is an internal panel (`eDP-*` or `LVDS-*`).
    fn is_internal(&self) -> bool {
        self.name.starts_with("eDP-") || self.name.starts_with("LVDS-")
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PendingConfirm {
    snapshot: Vec<Output>,
    remaining_secs: u8,
    generation: u64,
}

#[derive(Clone, Debug, PartialEq)]
struct DragState {
    name: String,
    start_x: f32,
    start_y: f32,
    orig_x: i32,
    orig_y: i32,
    current_x: i32,
    current_y: i32,
}

#[derive(Clone, Debug, PartialEq)]
struct OutputInfo {
    name: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CanvasFit {
    base_scale: f32,
    center_x: f32,
    center_y: f32,
    canvas_w: f32,
    canvas_h: f32,
    canvas_padding: f32,
}

fn compute_canvas_fit(
    infos: &[OutputInfo],
    canvas_w: f32,
    canvas_h: f32,
    canvas_padding: f32,
) -> CanvasFit {
    if infos.is_empty() {
        return CanvasFit {
            base_scale: 1.0,
            center_x: 0.0,
            center_y: 0.0,
            canvas_w,
            canvas_h,
            canvas_padding,
        };
    }
    let min_x = infos.iter().map(|info| info.x).min().unwrap_or(0);
    let min_y = infos.iter().map(|info| info.y).min().unwrap_or(0);
    let max_x = infos
        .iter()
        .map(|info| info.x + info.width as i32)
        .max()
        .unwrap_or(min_x);
    let max_y = infos
        .iter()
        .map(|info| info.y + info.height as i32)
        .max()
        .unwrap_or(min_y);
    let bbox_w = (max_x - min_x).max(1) as f32;
    let bbox_h = (max_y - min_y).max(1) as f32;
    let base_scale = ((canvas_w - 2.0 * canvas_padding).max(1.0) / bbox_w)
        .min((canvas_h - 2.0 * canvas_padding).max(1.0) / bbox_h);
    CanvasFit {
        base_scale: base_scale.clamp(0.001, 4.0),
        center_x: (min_x + max_x) as f32 / 2.0,
        center_y: (min_y + max_y) as f32 / 2.0,
        canvas_w,
        canvas_h,
        canvas_padding,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct TileModel {
    name: String,
    index: usize,
    width: u32,
    height: u32,
    enabled: bool,
}

fn tile_items_from_outputs(outputs: &[Output]) -> Vec<TileModel> {
    outputs
        .iter()
        .map(|output| TileModel {
            name: output.name.clone(),
            index: output.index,
            width: output.logical_width,
            height: output.logical_height,
            enabled: output.enabled,
        })
        .collect()
}

fn trim_hz(hz: f32) -> String {
    let trimmed = format!("{:.3}", hz)
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string();
    if trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed
    }
}

fn niri_transform(label: &str) -> &'static str {
    match label {
        "90°" => "90",
        "180°" => "180",
        "270°" => "270",
        _ => "normal",
    }
}

fn wlr_transform(label: &str) -> &'static str {
    niri_transform(label)
}

fn normalize_transform(value: &str) -> String {
    match value.to_lowercase().as_str() {
        "90" | "90°" | "north" => "90°".to_string(),
        "180" | "180°" | "south" => "180°".to_string(),
        "270" | "270°" | "west" => "270°".to_string(),
        _ => "Normal".to_string(),
    }
}

fn output_subtitle(output: &Output) -> String {
    let model = if output.model.is_empty() {
        output.serial.as_str()
    } else {
        output.model.as_str()
    };
    format!("{} {}", output.make, model)
}

fn parse_enabled(value: &serde_json::Value) -> bool {
    let enabled = value
        .get("enabled")
        .or_else(|| value.get("is_enabled"))
        .or_else(|| value.get("active"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let disabled = value
        .get("disabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    enabled && !disabled
}

fn parse_niri_output(name: &str, value: &serde_json::Value) -> Option<Output> {
    let logical = value.get("logical")?;
    let x = logical.get("x")?.as_i64()? as i32;
    let y = logical.get("y")?.as_i64()? as i32;
    let logical_width = logical.get("width")?.as_u64()? as u32;
    let logical_height = logical.get("height")?.as_u64()? as u32;
    let scale = logical.get("scale").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
    let transform = normalize_transform(
        logical
            .get("transform")
            .and_then(|v| v.as_str())
            .unwrap_or("Normal"),
    );
    let modes: Vec<Mode> = value
        .get("modes")?
        .as_array()?
        .iter()
        .filter_map(|mode| {
            Some(Mode {
                width: mode.get("width")?.as_u64()? as u32,
                height: mode.get("height")?.as_u64()? as u32,
                refresh: (mode
                    .get("refresh_rate")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0)
                    / 1000.0) as f32,
            })
        })
        .collect();
    if modes.is_empty() {
        return None;
    }
    let current_mode = value
        .get("current_mode")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    let current_mode = current_mode.min(modes.len() - 1);
    let current = modes[current_mode].clone();
    Some(Output {
        name: name.to_string(),
        make: value
            .get("make")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        model: value
            .get("model")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        serial: value
            .get("serial")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        x,
        y,
        logical_width,
        logical_height,
        width: current.width,
        height: current.height,
        refresh: current.refresh,
        scale,
        transform,
        enabled: parse_enabled(value),
        modes,
        current_mode,
        index: 0,
    })
}

fn query_outputs_niri() -> Option<Vec<Output>> {
    let output = Command::new("niri")
        .args(["msg", "-j", "outputs"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let root: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let object = root.as_object()?;
    let mut outputs: Vec<Output> = object
        .iter()
        .filter_map(|(name, value)| parse_niri_output(name, value))
        .collect();
    outputs.sort_by_key(|a| (a.x, a.y));
    for (index, output) in outputs.iter_mut().enumerate() {
        output.index = index + 1;
    }
    Some(outputs)
}

fn parse_wlr_geometry(text: &str) -> Option<(u32, u32, i32, i32)> {
    for token in text.split_whitespace() {
        let Some((dim, pos)) = token.split_once('+') else {
            continue;
        };
        let Some((width, height)) = dim.split_once('x') else {
            continue;
        };
        let (Ok(width), Ok(height)) = (width.parse::<u32>(), height.parse::<u32>()) else {
            continue;
        };
        let mut parts = pos.split('+');
        let x = parts.next().and_then(|v| v.parse::<i32>().ok());
        let y = parts.next().and_then(|v| v.parse::<i32>().ok());
        let (Some(x), Some(y)) = (x, y) else {
            continue;
        };
        return Some((width, height, x, y));
    }
    None
}

fn parse_leading_f32(token: &str) -> Option<f32> {
    let end = token
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+'))
        .map(|(i, _)| i)
        .unwrap_or(token.len());
    token.get(..end)?.parse::<f32>().ok()
}

fn parse_wlr_mode(line: &str) -> Option<Mode> {
    let (width, height, _x, _y) = parse_wlr_geometry(line)?;
    let refresh = parse_leading_f32(line.split_whitespace().nth(1)?)?;
    Some(Mode {
        width,
        height,
        refresh,
    })
}

fn parse_wlr_outputs(text: &str) -> Vec<Output> {
    let mut outputs: Vec<Output> = Vec::new();
    let mut current: Option<Output> = None;
    let new_output = |name: String, x: i32, y: i32, width: u32, height: u32| Output {
        name,
        make: String::new(),
        model: String::new(),
        serial: String::new(),
        x,
        y,
        logical_width: width,
        logical_height: height,
        width,
        height,
        refresh: 0.0,
        scale: 1.0,
        transform: "Normal".to_string(),
        enabled: true,
        modes: Vec::new(),
        current_mode: 0,
        index: 0,
    };
    for line in text.lines() {
        if line.starts_with('\t') {
            let trimmed = line.trim();
            if trimmed.contains("connected") {
                if let (Some(output), Some((width, height, x, y))) =
                    (current.as_mut(), parse_wlr_geometry(trimmed))
                {
                    output.x = x;
                    output.y = y;
                    output.logical_width = width;
                    output.logical_height = height;
                    output.width = width;
                    output.height = height;
                }
            } else if let Some(mode) = parse_wlr_mode(trimmed) {
                let output = current.get_or_insert_with(|| new_output(String::new(), 0, 0, 0, 0));
                output.modes.push(mode.clone());
                if trimmed.contains('*') {
                    output.current_mode = output.modes.len().saturating_sub(1);
                    let current_mode = output.modes[output.current_mode].clone();
                    output.width = current_mode.width;
                    output.height = current_mode.height;
                    output.refresh = current_mode.refresh;
                }
            }
        } else {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.contains("connected") {
                if let Some(output) = current.take() {
                    outputs.push(output);
                }
                let name = trimmed.split_whitespace().next().unwrap_or("").to_string();
                let Some((width, height, x, y)) = parse_wlr_geometry(trimmed) else {
                    continue;
                };
                current = Some(new_output(name, x, y, width, height));
            } else {
                if let Some(output) = current.take() {
                    outputs.push(output);
                }
                let name = trimmed.split_whitespace().next().unwrap_or("").to_string();
                current = Some(new_output(name, 0, 0, 0, 0));
            }
        }
    }
    if let Some(output) = current.take() {
        outputs.push(output);
    }
    for output in outputs.iter_mut() {
        if output.modes.is_empty() {
            output.modes.push(Mode {
                width: output.width,
                height: output.height,
                refresh: output.refresh,
            });
            output.current_mode = 0;
        }
    }
    outputs.sort_by_key(|a| (a.x, a.y));
    for (index, output) in outputs.iter_mut().enumerate() {
        output.index = index + 1;
    }
    outputs
}

fn query_outputs_wlr() -> Option<Vec<Output>> {
    let output = Command::new("wlr-randr").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(parse_wlr_outputs(&text))
}

/// Map an external output to its 1-based ddcutil display index. ddcutil numbers
/// displays in detection order, which we approximate by the output's position
/// among the external outputs in the current output list.
fn ddc_display_for(outputs: &[Output], name: &str) -> Option<i32> {
    let externals: Vec<&Output> = outputs.iter().filter(|o| !o.is_internal()).collect();
    externals
        .iter()
        .position(|o| o.name == name)
        .map(|i| (i + 1) as i32)
}

/// Read current brightness percent (0..100) for an output using `brightnessctl`.
fn brightnessctl_percent(name: &str) -> Option<f32> {
    let output = Command::new("brightnessctl")
        .args(["-m", "-d", name, "b"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let trimmed = text.trim();
    // `brightnessctl -m` outputs: `dev:/proc/acpi/video/...,N,N,N,current,max`
    let parts: Vec<&str> = trimmed.split(',').collect();
    if parts.len() >= 6 {
        let current: f32 = parts[4].trim().parse().ok()?;
        let max: f32 = parts[5].trim().parse().ok()?;
        if max > 0.0 {
            return Some((current / max) * 100.0);
        }
    }
    None
}

/// Apply brightness percent via `brightnessctl set <pct>%`.
fn brightnessctl_set(name: &str, percent: f32) {
    let _ = Command::new("brightnessctl")
        .args([
            "-d",
            name,
            "set",
            &format!("{:.0}%", percent.clamp(0.0, 100.0)),
        ])
        .status();
}

/// Read current brightness percent for an external display via `ddcutil`.
fn ddcutil_percent(display: i32) -> Option<f32> {
    let output = match Command::new("ddcutil")
        .args(["--display", &display.to_string(), "getvcp", "10"])
        .output()
    {
        Ok(o) => o,
        Err(err) => {
            eprintln!("crabshell: ddcutil unavailable: {err}");
            return None;
        }
    };
    if !output.status.success() {
        eprintln!(
            "crabshell: ddcutil getvcp failed (i2c-dev/permissions?): {}",
            String::from_utf8_lossy(&output.stderr)
        );
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    // Output like: `VCP code 0x10 (Luminance): ... current = 75, max = 100`
    if let Some(rest) = text.split("current =").nth(1) {
        if let Some(num) = rest.split(',').next() {
            if let Ok(v) = num.trim().parse::<f32>() {
                if v >= 0.0 && v <= 100.0 {
                    return Some(v);
                }
            }
        }
    }
    None
}

/// Apply brightness percent via `ddcutil` (spawned, non-blocking).
fn ddcutil_set(display: i32, percent: f32) {
    let _ = Command::new("ddcutil")
        .args([
            "--display",
            &display.to_string(),
            "setvcp",
            "10",
            &format!("{:.0}", percent.clamp(0.0, 100.0)),
        ])
        .spawn();
}

fn apply_output_config(backend: &str, output: &Output) {
    let mode = output.current_mode();
    let mode_arg = format!("{}x{}@{}", mode.width, mode.height, trim_hz(mode.refresh));
    let scale_arg = output.scale.to_string();

    match backend {
        "wlr" => {
            let _ = Command::new("wlr-randr")
                .arg("--output")
                .arg(&output.name)
                .arg("--mode")
                .arg(&mode_arg)
                .arg("--scale")
                .arg(&scale_arg)
                .arg("--transform")
                .arg(wlr_transform(&output.transform))
                .arg("--pos")
                .arg(format!("{} {}", output.x, output.y))
                .status();
            let action = if output.enabled { "--on" } else { "--off" };
            let _ = Command::new("wlr-randr")
                .arg("--output")
                .arg(&output.name)
                .arg(action)
                .status();
        }
        _ => {
            let _ = Command::new("niri")
                .arg("msg")
                .arg("output")
                .arg(&output.name)
                .arg("mode")
                .arg(&mode_arg)
                .status();
            let _ = Command::new("niri")
                .arg("msg")
                .arg("output")
                .arg(&output.name)
                .arg("scale")
                .arg(&scale_arg)
                .status();
            let _ = Command::new("niri")
                .arg("msg")
                .arg("output")
                .arg(&output.name)
                .arg("transform")
                .arg(niri_transform(&output.transform))
                .status();
            let _ = Command::new("niri")
                .arg("msg")
                .arg("output")
                .arg(&output.name)
                .arg("position")
                .arg("set")
                .arg(output.x.to_string())
                .arg(output.y.to_string())
                .status();
            let action = if output.enabled { "on" } else { "off" };
            let _ = Command::new("niri")
                .arg("msg")
                .arg("output")
                .arg(&output.name)
                .arg(action)
                .status();
        }
    }
}

fn config_niri_dir() -> std::io::Result<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    Ok(base.join("niri"))
}

fn write_outputs_kdl(outputs: &[Output]) -> std::io::Result<()> {
    let dir = config_niri_dir()?;
    std::fs::create_dir_all(&dir)?;
    let mut kdl = String::from("// Managed by Crabshell monitor.\n");
    for output in outputs {
        let mode = output.current_mode();
        let transform = match output.transform.as_str() {
            "90°" => "90",
            "180°" => "180",
            "270°" => "270",
            _ => "normal",
        };
        kdl.push_str(&format!("output \"{}\" {{\n", output.name));
        if output.enabled {
            kdl.push_str(&format!(
                "    mode \"{}x{}@{}\"\n",
                mode.width,
                mode.height,
                trim_hz(mode.refresh)
            ));
            kdl.push_str(&format!("    scale {}\n", output.scale));
            kdl.push_str(&format!("    transform \"{}\"\n", transform));
            kdl.push_str(&format!("    position x={} y={}\n", output.x, output.y));
        } else {
            kdl.push_str("    off\n");
        }
        kdl.push_str("}\n");
    }
    std::fs::write(dir.join("crabshell-outputs.kdl"), kdl)
}

fn output_infos(outputs: &[Output]) -> Vec<OutputInfo> {
    outputs
        .iter()
        .map(|output| OutputInfo {
            name: output.name.clone(),
            x: output.x,
            y: output.y,
            width: output.logical_width,
            height: output.logical_height,
        })
        .collect()
}

fn sync_outputs_positions(outputs: &mut [Output], state: &[OutputInfo]) {
    for output in outputs.iter_mut() {
        if let Some(info) = state.iter().find(|info| info.name == output.name) {
            output.x = info.x;
            output.y = info.y;
        }
    }
}

fn normalize_output_state(state: &mut [OutputInfo]) -> (i32, i32) {
    let min_x = state.iter().map(|info| info.x).min().unwrap_or(0);
    let min_y = state.iter().map(|info| info.y).min().unwrap_or(0);
    for info in state.iter_mut() {
        info.x -= min_x;
        info.y -= min_y;
    }
    (min_x, min_y)
}

fn build_desired_from_state(
    outputs: &[Output],
    state: &[OutputInfo],
    selected_name: Option<&str>,
    mode: Option<&Mode>,
    scale: Option<f32>,
    transform: Option<&str>,
    enabled: Option<bool>,
) -> Vec<Output> {
    outputs
        .iter()
        .map(|output| {
            let mut next = output.clone();
            if let Some(info) = state.iter().find(|info| info.name == output.name) {
                next.x = info.x;
                next.y = info.y;
            }
            if selected_name == Some(output.name.as_str()) {
                if let Some(mode) = mode {
                    let mode_index = output
                        .modes
                        .iter()
                        .position(|candidate| {
                            candidate.width == mode.width
                                && candidate.height == mode.height
                                && (candidate.refresh - mode.refresh).abs() < 0.01
                        })
                        .unwrap_or(
                            output
                                .current_mode
                                .min(output.modes.len().saturating_sub(1)),
                        );
                    next.current_mode = mode_index;
                    next.width = mode.width;
                    next.height = mode.height;
                    next.refresh = mode.refresh;
                }
                if let Some(scale) = scale {
                    next.scale = scale;
                }
                if let Some(transform) = transform {
                    next.transform = normalize_transform(transform);
                }
                if let Some(enabled) = enabled {
                    next.enabled = enabled;
                }
            }
            next
        })
        .collect()
}

fn logical_size_ceil(output: &Output) -> (i32, i32) {
    let mode = output.current_mode();
    let scale = output.scale.max(0.01);
    let width = (mode.width as f32 / scale).ceil().max(1.0) as i32;
    let height = (mode.height as f32 / scale).ceil().max(1.0) as i32;
    (width, height)
}

/// Niri rejects overlapping outputs, even by one pixel. Scale/mode rounding
/// can make neighbours overlap by a pixel, so nudge them apart before
/// applying and writing the KDL. Shifts the rightmost monitor right (or the
/// lower one down when x matches) and repeats until the layout is clean.
fn resolve_output_overlaps(monitors: &mut [Output]) {
    for _ in 0..64 {
        let mut moved = false;
        for i in 0..monitors.len() {
            for j in 0..monitors.len() {
                if i == j || !monitors[i].enabled || !monitors[j].enabled {
                    continue;
                }
                let (aw, ah) = logical_size_ceil(&monitors[i]);
                let (bw, bh) = logical_size_ceil(&monitors[j]);
                let (ax, ay, ax2, ay2) = (
                    monitors[i].x,
                    monitors[i].y,
                    monitors[i].x + aw,
                    monitors[i].y + ah,
                );
                let (bx, by, bx2, by2) = (
                    monitors[j].x,
                    monitors[j].y,
                    monitors[j].x + bw,
                    monitors[j].y + bh,
                );
                let ox = ax2.min(bx2) - ax.max(bx);
                let oy = ay2.min(by2) - ay.max(by);
                if ox <= 0 || oy <= 0 {
                    continue;
                }
                if monitors[i].x > monitors[j].x {
                    monitors[i].x += ox;
                } else if monitors[j].x > monitors[i].x {
                    monitors[j].x += ox;
                } else if monitors[i].y > monitors[j].y {
                    monitors[i].y += oy;
                } else if monitors[j].y > monitors[i].y {
                    monitors[j].y += oy;
                } else {
                    monitors[j].x += ox;
                }
                moved = true;
                break;
            }
            if moved {
                break;
            }
        }
        if !moved {
            return;
        }
    }
}

fn monitor_screen_rect(
    mon: &OutputInfo,
    fit: CanvasFit,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> (f32, f32, f32, f32) {
    let effective_scale = fit.base_scale * zoom;
    let left = fit.canvas_w / 2.0 + (mon.x as f32 - fit.center_x) * effective_scale + pan_x;
    let top = fit.canvas_h / 2.0 + (mon.y as f32 - fit.center_y) * effective_scale + pan_y;
    let right = left + mon.width as f32 * effective_scale;
    let bottom = top + mon.height as f32 * effective_scale;
    (left, top, right, bottom)
}

fn output_at_canvas_point(
    point: Point,
    infos: &[OutputInfo],
    fit: CanvasFit,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> Option<String> {
    let mut hit = None;
    for info in infos {
        let (left, top, right, bottom) = monitor_screen_rect(info, fit, zoom, pan_x, pan_y);
        if point.x >= left && point.x < right && point.y >= top && point.y < bottom {
            hit = Some(info.name.clone());
        }
    }
    hit
}

fn snap_monitor_edges(
    x: i32,
    y: i32,
    self_w: u32,
    self_h: u32,
    infos: &[OutputInfo],
    self_name: &str,
    fit: CanvasFit,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
) -> (i32, i32) {
    let self_info = OutputInfo {
        name: self_name.to_string(),
        x,
        y,
        width: self_w,
        height: self_h,
    };
    let (self_left, self_top, self_right, self_bottom) =
        monitor_screen_rect(&self_info, fit, zoom, pan_x, pan_y);
    let self_cx = (self_left + self_right) / 2.0;
    let self_cy = (self_top + self_bottom) / 2.0;
    let mut best: Option<(f32, i32, i32)> = None;
    let mut consider = |candidate_x: i32, candidate_y: i32, delta: f32| {
        if delta <= SNAP_THRESHOLD && best.is_none_or(|(best_delta, _, _)| delta < best_delta) {
            best = Some((delta, candidate_x, candidate_y));
        }
    };
    for other in infos {
        if other.name == self_name {
            continue;
        }
        let (other_left, other_top, other_right, other_bottom) =
            monitor_screen_rect(other, fit, zoom, pan_x, pan_y);
        let y_overlap = (self_bottom.min(other_bottom) - self_top.max(other_top)).max(0.0);
        if y_overlap > 0.0 {
            consider(
                other.x + other.width as i32,
                y,
                (self_left - other_right).abs(),
            );
            consider(other.x - self_w as i32, y, (self_right - other_left).abs());
            consider(other.x, y, (self_left - other_left).abs());
            consider(
                other.x + other.width as i32 - self_w as i32,
                y,
                (self_right - other_right).abs(),
            );
            consider(
                other.x - (self_w / 2) as i32,
                y,
                (self_cx - other_left).abs(),
            );
            consider(
                other.x + other.width as i32 - (self_w / 2) as i32,
                y,
                (self_cx - other_right).abs(),
            );
        }
        let x_overlap = (self_right.min(other_right) - self_left.max(other_left)).max(0.0);
        if x_overlap > 0.0 {
            consider(
                x,
                other.y + other.height as i32,
                (self_top - other_bottom).abs(),
            );
            consider(x, other.y - self_h as i32, (self_bottom - other_top).abs());
            consider(x, other.y, (self_top - other_top).abs());
            consider(
                x,
                other.y + other.height as i32 - self_h as i32,
                (self_bottom - other_bottom).abs(),
            );
            consider(
                x,
                other.y - (self_h / 2) as i32,
                (self_cy - other_top).abs(),
            );
            consider(
                x,
                other.y + other.height as i32 - (self_h / 2) as i32,
                (self_cy - other_bottom).abs(),
            );
        }
    }
    match best {
        Some((_, x, y)) => (x, y),
        None => (x, y),
    }
}

fn load_output(
    output: &Output,
    selected_output: Signal<String>,
    mode_idx: Signal<usize>,
    scale: Signal<f32>,
    transform: Signal<String>,
    pos_x: Signal<String>,
    pos_y: Signal<String>,
    enabled: Signal<bool>,
    brightness_by_output: Signal<HashMap<String, f32>>,
) {
    selected_output.set(output.name.clone());
    mode_idx.set(
        output
            .current_mode
            .min(output.modes.len().saturating_sub(1)),
    );
    scale.set(output.scale);
    transform.set(output.transform.clone());
    pos_x.set(output.x.to_string());
    pos_y.set(output.y.to_string());
    enabled.set(output.enabled);
    let pct = brightness_by_output
        .get()
        .get(&output.name)
        .copied()
        .unwrap_or(100.0);
    // The selected brightness signal is derived from brightness_by_output via memo.
    _ = pct;
}

#[allow(clippy::too_many_arguments)]
fn install_outputs(
    found: Vec<Output>,
    outputs: Signal<Vec<Output>>,
    selected_output: Signal<String>,
    mode_idx: Signal<usize>,
    scale: Signal<f32>,
    transform: Signal<String>,
    pos_x: Signal<String>,
    pos_y: Signal<String>,
    enabled: Signal<bool>,
    brightness_by_output: Signal<HashMap<String, f32>>,
) {
    outputs.set(found.clone());

    // Seed per-monitor brightness from hardware.
    let mut map = brightness_by_output.get();
    let mut changed = false;
    for output in &found {
        let entry = map.entry(output.name.clone()).or_insert(100.0);
        let pct = if output.is_internal() {
            brightnessctl_percent(&output.name).unwrap_or(*entry)
        } else if let Some(display) = ddc_display_for(&found, &output.name) {
            ddcutil_percent(display).unwrap_or(*entry)
        } else {
            *entry
        };
        if (*entry - pct).abs() > 0.5 {
            *entry = pct;
            changed = true;
        }
    }
    if changed {
        brightness_by_output.set(map);
    }

    let selected = selected_output.get();
    let target = found
        .iter()
        .find(|output| output.name == selected)
        .or_else(|| found.first());
    match target {
        Some(output) => load_output(
            output,
            selected_output,
            mode_idx,
            scale,
            transform,
            pos_x,
            pos_y,
            enabled,
            brightness_by_output,
        ),
        None => selected_output.set(String::new()),
    }
}

#[allow(clippy::too_many_arguments)]
fn refresh_outputs(
    outputs: Signal<Vec<Output>>,
    backend: Signal<String>,
    selected_output: Signal<String>,
    mode_idx: Signal<usize>,
    scale: Signal<f32>,
    transform: Signal<String>,
    pos_x: Signal<String>,
    pos_y: Signal<String>,
    enabled: Signal<bool>,
    brightness_by_output: Signal<HashMap<String, f32>>,
) {
    match query_outputs_niri() {
        Some(found) => {
            backend.set("niri".to_string());
            install_outputs(
                found,
                outputs,
                selected_output,
                mode_idx,
                scale,
                transform,
                pos_x,
                pos_y,
                enabled,
                brightness_by_output,
            );
        }
        None => match query_outputs_wlr() {
            Some(found) => {
                backend.set("wlr".to_string());
                install_outputs(
                    found,
                    outputs,
                    selected_output,
                    mode_idx,
                    scale,
                    transform,
                    pos_x,
                    pos_y,
                    enabled,
                    brightness_by_output,
                );
            }
            None => {
                outputs.set(Vec::new());
                selected_output.set(String::new());
            }
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn select_output(
    name: &str,
    outputs: Signal<Vec<Output>>,
    selected_output: Signal<String>,
    mode_idx: Signal<usize>,
    scale: Signal<f32>,
    transform: Signal<String>,
    pos_x: Signal<String>,
    pos_y: Signal<String>,
    enabled: Signal<bool>,
    brightness_by_output: Signal<HashMap<String, f32>>,
) {
    if let Some(output) = outputs.get().into_iter().find(|output| output.name == name) {
        load_output(
            &output,
            selected_output,
            mode_idx,
            scale,
            transform,
            pos_x,
            pos_y,
            enabled,
            brightness_by_output,
        );
    }
}

fn monitor_panel(
    output: &Output,
    scale: impl Fn() -> f32 + Copy + 'static,
    selected_output: Signal<String>,
    theme: Memo<Theme>,
) -> Stack {
    let name = output.name.clone();
    let logical_width = output.logical_width;
    let logical_height = output.logical_height;
    let output_enabled = output.enabled;
    let size = move || {
        let scale = scale();
        let width = (logical_width as f32 * scale).max(1.0);
        let height = (logical_height as f32 * scale).max(1.0);
        (width, height)
    };
    let is_selected = move || selected_output.get() == name;

    let badge_bg = is_selected.clone();
    let badge_fg = is_selected.clone();
    let rect_bg = is_selected.clone();
    let rect_border = is_selected.clone();
    let border_width = is_selected.clone();

    let badge = Row::new()
        .justify(Justify::Center)
        .align(Align::Center)
        .style(move || {
            let t = theme.get();
            Style::new()
                .height(20.0)
                .padding(0, 8)
                .radius(RADIUS_PILL)
                .background(if badge_bg() {
                    t.palette.accent
                } else {
                    t.palette.surface_alt
                })
                .border(
                    1.0,
                    if badge_bg() {
                        t.palette.accent
                    } else {
                        t.palette.border
                    },
                )
        })
        .child(
            Text::new(format!("{} · {}", output.index, output.name))
                .elide(Elide::End)
                .selectable(false)
                .style(move || {
                    let t = theme.get();
                    Style::new().font(type_label_small()).color(if badge_fg() {
                        t.on_accent()
                    } else {
                        t.palette.text_muted
                    })
                }),
        );

    let rect = Column::new().style(move || {
        let t = theme.get();
        let (rect_w, rect_h) = size();
        Style::new()
            .width(rect_w)
            .height(rect_h)
            .background(if rect_bg() {
                tint(t.palette.accent, t.palette.bg, 0.18)
            } else if output_enabled {
                t.palette.surface_alt
            } else {
                t.palette.bg
            })
            .border(
                if border_width() { 1.5 } else { 1.0 },
                if rect_border() {
                    t.palette.accent
                } else if output_enabled {
                    t.palette.border
                } else {
                    tint(t.palette.border, t.palette.bg, 0.5)
                },
            )
            .radius(RADIUS_SM)
    });

    let label = Text::new(format!(
        "{}×{}",
        output.logical_width, output.logical_height
    ))
    .elide(Elide::End)
    .selectable(false)
    .style(move || {
        let t = theme.get();
        Style::new()
            .font(type_label_small())
            .color(t.palette.text_muted)
    });

    let overlay = Row::new()
        .gap(6)
        .align(Align::Center)
        .justify(Justify::SpaceBetween)
        .style(move || {
            let t = theme.get();
            let (rect_w, _) = size();
            Style::new()
                .width(rect_w)
                .height(CANVAS_OVERLAY_H)
                .padding(0, CANVAS_OVERLAY_PAD)
                .background(scrim(&t.palette))
                .radius(RADIUS_SM)
        })
        .child(badge)
        .child(label);

    Stack::new()
        .style(move || {
            let (rect_w, rect_h) = size();
            Style::new().width(rect_w).height(rect_h)
        })
        .child(rect)
        .child(overlay.style(move || {
            let (_, rect_h) = size();
            Style::new()
                .left(0.0)
                .top((rect_h - CANVAS_OVERLAY_H).max(0.0))
        }))
}

pub fn monitor_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let outputs = cx.signal(Vec::<Output>::new());
    let outputs_state = cx.signal(Vec::<OutputInfo>::new());
    let backend = cx.signal(String::new());
    let selected_output = cx.signal(String::new());
    let mode_idx = cx.signal(0usize);
    let scale = cx.signal(1.0f32);
    let transform = cx.signal("Normal".to_string());
    let pos_x = cx.signal("0".to_string());
    let pos_y = cx.signal("0".to_string());
    let enabled = cx.signal(true);

    // Per-monitor brightness: HashMap<String, f32> seeded from hardware.
    let brightness_by_output = cx.signal(HashMap::<String, f32>::new());
    let brightness_signal = cx.signal(100.0f32);

    // Sync brightness_signal when the selected output changes.
    let selected_output_for_sync = selected_output;
    let brightness_by_output_for_sync = brightness_by_output;
    cx.effect(move || {
        let name = selected_output_for_sync.get();
        let pct = brightness_by_output_for_sync
            .get()
            .get(&name)
            .copied()
            .unwrap_or(100.0);
        brightness_signal.set(pct);
    });

    let brightness_service = cx.brightness();
    let brightness_devices = brightness_service.devices();

    // Debounce state for ddcutil writes while dragging.
    let last_ddc_write = std::cell::Cell::new(None::<Instant>);

    let mut brightness_seeded = false;
    cx.effect(move || {
        if !brightness_seeded {
            let devs = brightness_devices.get();
            if let Some(device) = devs.first() {
                let pct = device.brightness as f32 * 100.0 / device.max_brightness.max(1) as f32;
                let mut map = brightness_by_output.get();
                map.insert(device.name.clone(), pct.clamp(0.0, 100.0));
                brightness_by_output.set(map);
                if device.name == selected_output.get() {
                    brightness_signal.set(pct.clamp(0.0, 100.0));
                }
                brightness_seeded = true;
            }
        }
    });

    // Apply brightness changes to hardware, debouncing ddcutil writes.
    // This effect deliberately does not write brightness_by_output: the sync
    // effect above reads that map and writes brightness_signal, so writing
    // both directions here creates a reactive dependency cycle.
    cx.effect(move || {
        let percent = brightness_signal.get().round().clamp(0.0, 100.0);
        let name = selected_output.get();
        if name.is_empty() {
            return;
        }
        let outputs = outputs.get();
        let Some(output) = outputs.iter().find(|o| o.name == name) else {
            return;
        };

        let now = Instant::now();
        let debounce = |display: i32, pct: f32| {
            let last = last_ddc_write.get();
            if let Some(t) = last {
                if now.duration_since(t).as_millis() < DDC_DEBOUNCE_MS as u128 {
                    return;
                }
            }
            last_ddc_write.set(Some(now));
            ddcutil_set(display, pct);
        };

        if output.is_internal() {
            brightnessctl_set(&name, percent);
        } else if let Some(display) = ddc_display_for(&outputs, &name) {
            debounce(display, percent);
        }
    });

    let mode_open = cx.signal(false);
    let output_open = cx.signal(false);
    let drag_state = cx.signal(Option::<DragState>::None);
    let drag_snapshot = cx.signal(Vec::<Output>::new());
    let drag_consumed = cx.signal(false);
    let pending = cx.signal(Option::<PendingConfirm>::None);
    let confirm_gen = cx.signal(0u64);
    let zoom = cx.signal(1.0f32);
    let pan_x = cx.signal(0.0f32);
    let pan_y = cx.signal(0.0f32);
    let pinch_start_zoom = cx.signal(1.0f32);
    let fit_outputs = cx.signal(Vec::<OutputInfo>::new());
    let tile_items = cx.signal(Vec::<TileModel>::new());
    let fitted_items = cx.signal(Vec::<TileModel>::new());
    let pan_dragging = cx.signal(false);
    let pan_start_pointer_x = cx.signal(0.0f32);
    let pan_start_pointer_y = cx.signal(0.0f32);
    let pan_start_pan_x = cx.signal(0.0f32);
    let pan_start_pan_y = cx.signal(0.0f32);
    let background_target = cx.signal(Option::<String>::None);

    refresh_outputs(
        outputs,
        backend,
        selected_output,
        mode_idx,
        scale,
        transform,
        pos_x,
        pos_y,
        enabled,
        brightness_by_output,
    );
    outputs_state.set(output_infos(&outputs.get()));
    fit_outputs.set(outputs_state.get());
    tile_items.set(tile_items_from_outputs(&outputs.get()));
    fitted_items.set(tile_items.get());
    cx.effect(move || {
        if drag_state.get().is_some() {
            return;
        }
        let current_outputs = outputs.get();
        let infos = output_infos(&current_outputs);
        if outputs_state.get() != infos {
            outputs_state.set(infos.clone());
        }
        let items = tile_items_from_outputs(&current_outputs);
        if tile_items.get() != items {
            tile_items.set(items.clone());
        }
        if items != fitted_items.get() {
            fitted_items.set(items.clone());
            fit_outputs.set(infos);
        }
    });
    cx.effect(move || {
        let name = selected_output.get();
        let x = pos_x.get().trim().parse::<i32>().ok();
        let y = pos_y.get().trim().parse::<i32>().ok();
        let Some((x, y)) = x.zip(y) else { return };
        if name.is_empty() {
            return;
        }
        let mut list = outputs.get();
        let Some(output) = list.iter_mut().find(|output| output.name == name) else {
            return;
        };
        if output.x == x && output.y == y {
            return;
        }
        output.x = x;
        output.y = y;
        outputs.set(list.clone());
        let mut state = outputs_state.get();
        if let Some(info) = state.iter_mut().find(|info| info.name == name) {
            info.x = x;
            info.y = y;
        }
        outputs_state.set(state);
    });

    let selected_data = cx.memo(move || {
        let name = selected_output.get();
        outputs.get().into_iter().find(|output| output.name == name)
    });
    let selected_modes = cx.memo(move || {
        let name = selected_output.get();
        match outputs.get().into_iter().find(|output| output.name == name) {
            Some(output) => output
                .modes
                .iter()
                .enumerate()
                .map(|(index, mode)| (index, mode.clone()))
                .collect(),
            None => Vec::new(),
        }
    });

    let left_w = if layout.is_compact() {
        (layout.content_width * 0.50).floor()
    } else {
        (layout.content_width * 0.58).floor()
    };
    let canvas_width = left_w;
    let right_w = (layout.content_width - canvas_width - PANE_GAP).max(1.0);
    let left_content_w = left_w - 2.0 * CARD_PADDING;
    let inspector_w = right_w - 2.0 * 16.0;
    const CANVAS_GAP: f32 = 8.0;
    let canvas_w = left_content_w;
    let canvas_h =
        (layout.content_height - 2.0 * CARD_PADDING - 24.0 - 28.0 - 2.0 * CANVAS_GAP).max(1.0);

    let canvas_fit =
        cx.memo(move || compute_canvas_fit(&fit_outputs.get(), canvas_w, canvas_h, CANVAS_PADDING));

    let effective_scale = cx.memo(move || canvas_fit.get().base_scale * zoom.get());

    let start_confirmation = {
        let backend = backend;
        let pending = pending;
        let confirm_gen = confirm_gen;
        move |snapshot: Vec<Output>, desired: Vec<Output>| {
            let backend_name = backend.get();
            for output in &desired {
                let old = snapshot.iter().find(|item| item.name == output.name);
                if old.map(|item| item != output).unwrap_or(true) {
                    apply_output_config(&backend_name, output);
                }
            }
            if let Err(e) = write_outputs_kdl(&desired) {
                eprintln!("[monitor] write crabshell-outputs.kdl: {e}");
            }
            let generation = confirm_gen.get() + 1;
            confirm_gen.set(generation);
            pending.set(Some(PendingConfirm {
                snapshot,
                remaining_secs: 15,
                generation,
            }));
        }
    };

    let revert_snapshot = {
        let outputs = outputs;
        let outputs_state = outputs_state;
        let backend = backend;
        let pending = pending;
        let confirm_gen = confirm_gen;
        let selected_output = selected_output;
        let mode_idx = mode_idx;
        let scale = scale;
        let transform = transform;
        let pos_x = pos_x;
        let pos_y = pos_y;
        let enabled = enabled;
        move |snapshot: Vec<Output>, refresh: bool| {
            let backend_name = backend.get();
            let current = outputs.get();
            for output in &snapshot {
                let old = current.iter().find(|item| item.name == output.name);
                if old.map(|item| item != output).unwrap_or(true) {
                    apply_output_config(&backend_name, output);
                }
            }
            if let Err(e) = write_outputs_kdl(&snapshot) {
                eprintln!("[monitor] write crabshell-outputs.kdl: {e}");
            }
            outputs.set(snapshot.clone());
            outputs_state.set(output_infos(&snapshot));
            let name = selected_output.get();
            let target = snapshot
                .iter()
                .find(|output| output.name == name)
                .or_else(|| snapshot.first());
            if let Some(output) = target {
                load_output(
                    output,
                    selected_output,
                    mode_idx,
                    scale,
                    transform,
                    pos_x,
                    pos_y,
                    enabled,
                    brightness_by_output,
                );
            }
            pending.set(None);
            confirm_gen.update(|generation| *generation = generation.wrapping_add(1));
            if refresh {
                refresh_outputs(
                    outputs,
                    backend,
                    selected_output,
                    mode_idx,
                    scale,
                    transform,
                    pos_x,
                    pos_y,
                    enabled,
                    brightness_by_output,
                );
                outputs_state.set(output_infos(&outputs.get()));
            }
        }
    };

    let apply_drag_release = {
        let outputs = outputs;
        let outputs_state = outputs_state;
        let drag_snapshot = drag_snapshot;
        let selected_output = selected_output;
        let pos_x = pos_x;
        let pos_y = pos_y;
        let start_confirmation = start_confirmation;
        move |name: &str, new_x: i32, new_y: i32| {
            let mut state = outputs_state.get();
            if let Some(info) = state.iter_mut().find(|info| info.name == name) {
                info.x = new_x;
                info.y = new_y;
            }
            normalize_output_state(&mut state);
            outputs_state.set(state.clone());
            let mut full = outputs.get();
            sync_outputs_positions(&mut full, &state);
            outputs.set(full.clone());
            if let Some(info) = state.iter().find(|info| info.name == selected_output.get()) {
                pos_x.set(info.x.to_string());
                pos_y.set(info.y.to_string());
            }
            let mut desired = build_desired_from_state(&full, &state, None, None, None, None, None);
            resolve_output_overlaps(&mut desired);
            outputs.set(desired.clone());
            outputs_state.set(output_infos(&desired));
            if let Some(info) = desired
                .iter()
                .find(|info| info.name == selected_output.get())
            {
                pos_x.set(info.x.to_string());
                pos_y.set(info.y.to_string());
            }
            start_confirmation(drag_snapshot.get(), desired);
        }
    };

    let begin_tile_drag = {
        let outputs = outputs;
        let drag_state = drag_state;
        let drag_snapshot = drag_snapshot;
        let drag_consumed = drag_consumed;
        let selected_output = selected_output;
        let mode_idx = mode_idx;
        let scale = scale;
        let transform = transform;
        let pos_x = pos_x;
        let pos_y = pos_y;
        let enabled = enabled;
        let canvas_fit = canvas_fit;
        let zoom = zoom;
        let pan_x = pan_x;
        let pan_y = pan_y;
        let brightness_by_output = brightness_by_output;
        move |name: &str, drag: Drag| {
            let Some(output) = outputs.get().into_iter().find(|output| output.name == name) else {
                return;
            };
            let fit = canvas_fit.get();
            let zoom = zoom.get();
            let pan_x = pan_x.get();
            let pan_y = pan_y.get();
            let info = OutputInfo {
                name: name.to_string(),
                x: output.x,
                y: output.y,
                width: output.logical_width,
                height: output.logical_height,
            };
            let (origin_x, origin_y, _, _) = monitor_screen_rect(&info, fit, zoom, pan_x, pan_y);
            let global_x = origin_x + drag.position.x;
            let global_y = origin_y + drag.position.y;
            drag_snapshot.set(outputs.get());
            drag_state.set(Some(DragState {
                name: name.to_string(),
                start_x: global_x,
                start_y: global_y,
                orig_x: output.x,
                orig_y: output.y,
                current_x: output.x,
                current_y: output.y,
            }));
            drag_consumed.set(false);
            selected_output.set(name.to_string());
            load_output(
                &output,
                selected_output,
                mode_idx,
                scale,
                transform,
                pos_x,
                pos_y,
                enabled,
                brightness_by_output,
            );
        }
    };

    let move_tile_drag = {
        let outputs = outputs;
        let outputs_state = outputs_state;
        let drag_state = drag_state;
        let drag_consumed = drag_consumed;
        let pos_x = pos_x;
        let pos_y = pos_y;
        let canvas_fit = canvas_fit;
        let zoom = zoom;
        let pan_x = pan_x;
        let pan_y = pan_y;
        move |name: &str, drag: Drag| {
            if drag_consumed.get() {
                return;
            }
            let Some(current) = drag_state.get() else {
                return;
            };
            if current.name != name {
                return;
            }
            let Some(info) = outputs_state
                .get()
                .iter()
                .find(|info| info.name == name)
                .cloned()
            else {
                return;
            };
            let fit = canvas_fit.get();
            let zoom = zoom.get();
            let pan_x = pan_x.get();
            let pan_y = pan_y.get();
            let (origin_x, origin_y, _, _) = monitor_screen_rect(&info, fit, zoom, pan_x, pan_y);
            let global_x = origin_x + drag.position.x;
            let global_y = origin_y + drag.position.y;
            let dx = global_x - current.start_x;
            let dy = global_y - current.start_y;
            let effective_scale = fit.base_scale * zoom;
            let new_x = current.orig_x + (dx / effective_scale).round() as i32;
            let new_y = current.orig_y + (dy / effective_scale).round() as i32;
            let (new_x, new_y) = snap_monitor_edges(
                new_x,
                new_y,
                info.width,
                info.height,
                &outputs_state.get(),
                &current.name,
                fit,
                zoom,
                pan_x,
                pan_y,
            );
            let mut state = outputs_state.get();
            if let Some(info) = state.iter_mut().find(|info| info.name == current.name) {
                info.x = new_x;
                info.y = new_y;
            }
            outputs_state.set(state.clone());
            let mut full = outputs.get();
            if let Some(output) = full.iter_mut().find(|output| output.name == current.name) {
                output.x = new_x;
                output.y = new_y;
            }
            outputs.set(full.clone());
            pos_x.set(new_x.to_string());
            pos_y.set(new_y.to_string());
            let mut next = current.clone();
            next.current_x = new_x;
            next.current_y = new_y;
            drag_state.set(Some(next));
        }
    };

    let end_tile_drag = {
        let outputs_state = outputs_state;
        let drag_state = drag_state;
        let drag_consumed = drag_consumed;
        let canvas_fit = canvas_fit;
        let zoom = zoom;
        let pan_x = pan_x;
        let pan_y = pan_y;
        move |name: &str, drag: Drag| {
            if drag_consumed.get() {
                return;
            }
            let Some(current) = drag_state.get() else {
                return;
            };
            if current.name != name {
                return;
            }
            let Some(info) = outputs_state
                .get()
                .iter()
                .find(|info| info.name == name)
                .cloned()
            else {
                drag_state.set(None);
                drag_consumed.set(true);
                return;
            };
            let fit = canvas_fit.get();
            let zoom = zoom.get();
            let pan_x = pan_x.get();
            let pan_y = pan_y.get();
            let (origin_x, origin_y, _, _) = monitor_screen_rect(&info, fit, zoom, pan_x, pan_y);
            let global_x = origin_x + drag.position.x;
            let global_y = origin_y + drag.position.y;
            let dx = global_x - current.start_x;
            let dy = global_y - current.start_y;
            let effective_scale = fit.base_scale * zoom;
            let new_x = current.orig_x + (dx / effective_scale).round() as i32;
            let new_y = current.orig_y + (dy / effective_scale).round() as i32;
            let (new_x, new_y) = snap_monitor_edges(
                new_x,
                new_y,
                info.width,
                info.height,
                &outputs_state.get(),
                &current.name,
                fit,
                zoom,
                pan_x,
                pan_y,
            );
            let travel = (dx * dx + dy * dy).sqrt();
            if travel < 4.0 {
                drag_state.set(None);
                drag_consumed.set(true);
            } else {
                apply_drag_release(name, new_x, new_y);
                drag_state.set(None);
                drag_consumed.set(true);
            }
        }
    };

    cx.interval(std::time::Duration::from_secs(1), move || {
        let Some(pending_confirm) = pending.get() else {
            return;
        };
        if pending_confirm.generation != confirm_gen.get() {
            return;
        }
        let remaining = pending_confirm.remaining_secs.saturating_sub(1);
        if remaining == 0 {
            revert_snapshot(pending_confirm.snapshot.clone(), false);
        } else {
            pending.set(Some(PendingConfirm {
                snapshot: pending_confirm.snapshot.clone(),
                remaining_secs: remaining,
                generation: pending_confirm.generation,
            }));
        }
    });

    let zoom_from_wheel = {
        let zoom = zoom;
        move |_cx: &Cx, wheel: Wheel| {
            let amount = wheel.y.notches * 0.15 + wheel.y.pixels * 0.002;
            if amount.abs() < 0.0001 {
                return;
            }
            let factor = (1.0 + amount).clamp(0.5, 2.0);
            zoom.set((zoom.get() * factor).clamp(MIN_ZOOM, MAX_ZOOM));
        }
    };

    let zoom_from_pinch = {
        let zoom = zoom;
        let pinch_start_zoom = pinch_start_zoom;
        move |_cx: &Cx, pinch: Pinch| match pinch.phase {
            PinchPhase::Begin => pinch_start_zoom.set(zoom.get()),
            PinchPhase::Update => {
                let base = pinch_start_zoom.get();
                zoom.set((base * pinch.scale).clamp(MIN_ZOOM, MAX_ZOOM));
            }
            PinchPhase::End | PinchPhase::Cancel => {}
        }
    };

    let begin_pan_drag = {
        let pan_dragging = pan_dragging;
        let pan_start_pointer_x = pan_start_pointer_x;
        let pan_start_pointer_y = pan_start_pointer_y;
        let pan_start_pan_x = pan_start_pan_x;
        let pan_start_pan_y = pan_start_pan_y;
        move |drag: Drag| {
            pan_dragging.set(true);
            pan_start_pointer_x.set(drag.position.x);
            pan_start_pointer_y.set(drag.position.y);
            pan_start_pan_x.set(pan_x.get());
            pan_start_pan_y.set(pan_y.get());
        }
    };

    let move_pan_drag = {
        let pan_dragging = pan_dragging;
        let pan_start_pointer_x = pan_start_pointer_x;
        let pan_start_pointer_y = pan_start_pointer_y;
        let pan_start_pan_x = pan_start_pan_x;
        let pan_start_pan_y = pan_start_pan_y;
        move |drag: Drag| {
            if !pan_dragging.get() {
                return;
            }
            let dx = drag.position.x - pan_start_pointer_x.get();
            let dy = drag.position.y - pan_start_pointer_y.get();
            pan_x.set(pan_start_pan_x.get() + dx);
            pan_y.set(pan_start_pan_y.get() + dy);
        }
    };

    let end_pan_drag = {
        let pan_dragging = pan_dragging;
        move |_: Drag| {
            pan_dragging.set(false);
        }
    };

    let reset_fit = {
        let outputs_state = outputs_state;
        let fit_outputs = fit_outputs;
        let tile_items = tile_items;
        let fitted_items = fitted_items;
        let zoom = zoom;
        let pan_x = pan_x;
        let pan_y = pan_y;
        move |_: &Cx| {
            fit_outputs.set(outputs_state.get());
            fitted_items.set(tile_items.get());
            zoom.set(1.0);
            pan_x.set(0.0);
            pan_y.set(0.0);
        }
    };

    let zoom_in = {
        let zoom = zoom;
        move |_: &Cx| {
            zoom.set((zoom.get() * 1.15).clamp(MIN_ZOOM, MAX_ZOOM));
        }
    };

    let zoom_out = {
        let zoom = zoom;
        move |_: &Cx| {
            zoom.set((zoom.get() / 1.15).clamp(MIN_ZOOM, MAX_ZOOM));
        }
    };

    let empty_state = Column::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(Style::new().width(canvas_w).height(canvas_h))
        .child(m3_subtitle(theme, "No connected outputs"));

    let background = {
        let outputs_state = outputs_state;
        let canvas_fit = canvas_fit;
        let zoom = zoom;
        let pan_x = pan_x;
        let pan_y = pan_y;
        let background_target = background_target;
        let begin_tile_drag = begin_tile_drag;
        let move_tile_drag = move_tile_drag;
        let end_tile_drag = end_tile_drag;
        let begin_pan_drag = begin_pan_drag;
        let move_pan_drag = move_pan_drag;
        let end_pan_drag = end_pan_drag;
        Button::new(Spacer::new().style(Style::new().width(1.0).height(1.0)))
            .style(
                Style::new()
                    .width(canvas_w)
                    .height(canvas_h)
                    .background(Color::rgba(0, 0, 0, 0))
                    .border(0.0, Color::rgba(0, 0, 0, 0)),
            )
            .cursor(CursorShape::Default)
            .on_wheel(zoom_from_wheel)
            .on_pinch(zoom_from_pinch)
            .on_drag(move |_cx, drag| {
                crate::notch::set_dragging(drag.phase != DragPhase::End);
                let target = if drag.phase == DragPhase::Start {
                    let target = output_at_canvas_point(
                        drag.position,
                        &outputs_state.get(),
                        canvas_fit.get(),
                        zoom.get(),
                        pan_x.get(),
                        pan_y.get(),
                    );
                    background_target.set(target.clone());
                    target
                } else {
                    background_target.get()
                };
                match target {
                    Some(name) => match drag.phase {
                        DragPhase::Start => begin_tile_drag(&name, drag),
                        DragPhase::Move => move_tile_drag(&name, drag),
                        DragPhase::End => {
                            end_tile_drag(&name, drag);
                            background_target.set(None);
                        }
                    },
                    None => match drag.phase {
                        DragPhase::Start => begin_pan_drag(drag),
                        DragPhase::Move => move_pan_drag(drag),
                        DragPhase::End => {
                            end_pan_drag(drag);
                            background_target.set(None);
                        }
                    },
                }
            })
    };

    let monitors_canvas = Stack::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(canvas_w)
                .height(canvas_h)
                .background(t.palette.bg)
                .border(1.0, t.palette.border)
                .radius(RADIUS_MD)
                .clip(true)
        })
        .child(background)
        .children_keyed(
            move || tile_items.get(),
            |item| item.name.clone(),
            move |_cx, item| {
                let model = item.get();
                let output = Output {
                    name: model.name.clone(),
                    make: String::new(),
                    model: String::new(),
                    serial: String::new(),
                    x: 0,
                    y: 0,
                    logical_width: model.width,
                    logical_height: model.height,
                    width: model.width,
                    height: model.height,
                    refresh: 0.0,
                    scale: 1.0,
                    transform: "Normal".to_string(),
                    enabled: model.enabled,
                    modes: Vec::new(),
                    current_mode: 0,
                    index: model.index,
                };
                let panel = monitor_panel(
                    &output,
                    move || effective_scale.get(),
                    selected_output,
                    theme,
                );
                let name = model.name.clone();
                let style_name = name.clone();
                let model_width = model.width;
                let model_height = model.height;
                Button::new(panel)
                    .style(move || {
                        let current = outputs_state
                            .get()
                            .iter()
                            .find(|info| info.name == style_name)
                            .cloned();
                        let (x, y) = current.map(|info| (info.x, info.y)).unwrap_or((0, 0));
                        let fit = canvas_fit.get();
                        let zoom = zoom.get();
                        let pan_x = pan_x.get();
                        let pan_y = pan_y.get();
                        let scale = fit.base_scale * zoom;
                        let left = fit.canvas_w / 2.0 + (x as f32 - fit.center_x) * scale + pan_x;
                        let top = fit.canvas_h / 2.0 + (y as f32 - fit.center_y) * scale + pan_y;
                        let width = model_width as f32 * scale;
                        let height = model_height as f32 * scale;
                        Style::new()
                            .left(left)
                            .top(top)
                            .width(width)
                            .height(height)
                            .background(Color::rgba(0, 0, 0, 0))
                            .border(0.0, Color::rgba(0, 0, 0, 0))
                    })
                    .cursor(CursorShape::Pointer)
                    .on_wheel(zoom_from_wheel)
                    .on_pinch(zoom_from_pinch)
                    .on_click({
                        let click_name = name.clone();
                        move |_: &Cx| {
                            select_output(
                                &click_name,
                                outputs,
                                selected_output,
                                mode_idx,
                                scale,
                                transform,
                                pos_x,
                                pos_y,
                                enabled,
                                brightness_by_output,
                            );
                        }
                    })
                    .on_drag(move |_cx, drag| match drag.phase {
                        DragPhase::Start => begin_tile_drag(&name, drag),
                        DragPhase::Move => move_tile_drag(&name, drag),
                        DragPhase::End => end_tile_drag(&name, drag),
                    })
            },
        )
        .child(empty_state.visible(move || outputs.get().is_empty()));

    let legend_row = Row::new()
        .gap(SPACE_SM as u32)
        .style(Style::new().width(left_content_w))
        .children_keyed(
            move || outputs.get(),
            move |output| format!("{}|{}", output.name, outputs.get().len()),
            move |_cx, output| {
                let output = output.get();
                let count = outputs.get().len();
                let pill_w = if count > 0 {
                    (left_content_w - SPACE_SM * (count as f32 - 1.0)) / count as f32
                } else {
                    left_content_w
                };
                let name = output.name.clone();
                let name_click = name.clone();
                let is_selected = move || selected_output.get() == name;
                let bg = is_selected.clone();
                let border = is_selected.clone();
                let fg = is_selected.clone();
                let pill_style = {
                    let bg = bg.clone();
                    let border = border.clone();
                    move || {
                        let t = theme.get();
                        Style::new()
                            .width(pill_w)
                            .height(28.0)
                            .padding(0, 6)
                            .radius(RADIUS_PILL)
                            .background(if bg() {
                                t.palette.accent
                            } else {
                                t.palette.surface_alt
                            })
                            .border(
                                1.0,
                                if border() {
                                    t.palette.accent
                                } else {
                                    t.palette.border
                                },
                            )
                    }
                };
                Button::new(
                    Text::new(format!("• {}. {}", output.index, output.name)).style(move || {
                        let t = theme.get();
                        Style::new().font(type_label_small()).color(if fg() {
                            t.on_accent()
                        } else {
                            t.palette.text_muted
                        })
                    }),
                )
                .style(pill_style)
                .cursor(CursorShape::Pointer)
                .on_click(move |_: &Cx| {
                    select_output(
                        &name_click,
                        outputs,
                        selected_output,
                        mode_idx,
                        scale,
                        transform,
                        pos_x,
                        pos_y,
                        enabled,
                        brightness_by_output,
                    )
                })
            },
        );

    let left_header = Row::new()
        .justify(Justify::SpaceBetween)
        .align(Align::Center)
        .style(Style::new().width(left_content_w).height(LEFT_HEADER_H))
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(m3_overline(theme, "Displays"))
                .child(
                    Row::new()
                        .align(Align::Center)
                        .style(
                            Style::new()
                                .height(20.0)
                                .padding(0, 8)
                                .radius(RADIUS_PILL)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border),
                        )
                        .child(
                            Text::new(move || format!("{}", outputs.get().len())).style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_label_small()),
                            ),
                        ),
                ),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(
                    Text::new("Drag screens to arrange").style(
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
                        12.0,
                    ))
                    .style(move || {
                        let t = theme.get();
                        Style::new()
                            .width(28.0)
                            .height(28.0)
                            .radius(RADIUS_SM)
                            .background(t.palette.surface_alt)
                            .border(1.0, t.palette.border)
                    })
                    .hover_style(move || {
                        let t = theme.get();
                        Style::new().background(tint(t.palette.accent, t.palette.bg, 0.22))
                    })
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_: &Cx| {
                        refresh_outputs(
                            outputs,
                            backend,
                            selected_output,
                            mode_idx,
                            scale,
                            transform,
                            pos_x,
                            pos_y,
                            enabled,
                            brightness_by_output,
                        );
                    }),
                )
                .child(
                    Row::new()
                        .gap(4)
                        .align(Align::Center)
                        .style(Style::new().height(LEFT_HEADER_H))
                        .child(
                            Button::new(
                                Text::new("-").style(
                                    Style::new()
                                        .font(type_label_small())
                                        .color(theme.get().palette.text_muted),
                                ),
                            )
                            .style(move || {
                                let t = theme.get();
                                Style::new()
                                    .width(22.0)
                                    .height(22.0)
                                    .radius(RADIUS_SM)
                                    .background(t.palette.surface_alt)
                                    .border(1.0, t.palette.border)
                            })
                            .cursor(CursorShape::Pointer)
                            .on_click(zoom_out),
                        )
                        .child(
                            Button::new(
                                Text::new(move || {
                                    format!("{}%", (zoom.get() * 100.0).round() as u32)
                                })
                                .style(
                                    Style::new()
                                        .font(type_label_small())
                                        .color(theme.get().palette.text_muted),
                                ),
                            )
                            .style(move || {
                                let t = theme.get();
                                Style::new()
                                    .width(46.0)
                                    .height(22.0)
                                    .padding(0, 4)
                                    .radius(RADIUS_SM)
                                    .background(t.palette.surface_alt)
                                    .border(1.0, t.palette.border)
                            })
                            .cursor(CursorShape::Pointer)
                            .on_click(reset_fit),
                        )
                        .child(
                            Button::new(
                                Text::new("Fit").style(
                                    Style::new()
                                        .font(type_label_small())
                                        .color(theme.get().palette.text_muted),
                                ),
                            )
                            .style(move || {
                                let t = theme.get();
                                Style::new()
                                    .width(38.0)
                                    .height(22.0)
                                    .padding(0, 4)
                                    .radius(RADIUS_SM)
                                    .background(t.palette.surface_alt)
                                    .border(1.0, t.palette.border)
                            })
                            .cursor(CursorShape::Pointer)
                            .on_click(reset_fit),
                        )
                        .child(
                            Button::new(
                                Text::new("+").style(
                                    Style::new()
                                        .font(type_label_small())
                                        .color(theme.get().palette.text_muted),
                                ),
                            )
                            .style(move || {
                                let t = theme.get();
                                Style::new()
                                    .width(22.0)
                                    .height(22.0)
                                    .radius(RADIUS_SM)
                                    .background(t.palette.surface_alt)
                                    .border(1.0, t.palette.border)
                            })
                            .cursor(CursorShape::Pointer)
                            .on_click(zoom_in),
                        ),
                ),
        );

    let left_card = m3_card(theme)
        .style(Style::new().width(left_w).height(layout.content_height))
        .gap(8)
        .child(left_header)
        .child(monitors_canvas)
        .child(legend_row);

    let apply = {
        let outputs = outputs;
        let outputs_state = outputs_state;
        let selected_output = selected_output;
        let mode_idx = mode_idx;
        let scale = scale;
        let transform = transform;
        let pos_x = pos_x;
        let pos_y = pos_y;
        let enabled = enabled;
        let start_confirmation = start_confirmation;
        move |_: &Cx| {
            let snapshot = outputs.get();
            let name = selected_output.get();
            if name.is_empty() {
                return;
            }
            let Some(output) = snapshot.iter().find(|output| output.name == name) else {
                return;
            };
            let mode = selected_modes
                .get()
                .get(mode_idx.get())
                .map(|(_, mode)| mode.clone())
                .unwrap_or_else(|| Mode {
                    width: output.width,
                    height: output.height,
                    refresh: output.refresh,
                });
            let scale_value = scale.get();
            let transform_value = transform.get();
            let on = enabled.get();
            let mut desired = build_desired_from_state(
                &snapshot,
                &outputs_state.get(),
                Some(&name),
                Some(&mode),
                Some(scale_value),
                Some(&transform_value),
                Some(on),
            );
            resolve_output_overlaps(&mut desired);
            outputs.set(desired.clone());
            outputs_state.set(output_infos(&desired));
            if let Some(info) = outputs_state.get().iter().find(|info| info.name == name) {
                pos_x.set(info.x.to_string());
                pos_y.set(info.y.to_string());
            }
            start_confirmation(snapshot, desired);
        }
    };

    // Brightness row using the M3 slider bound to per-monitor brightness.
    let brightness_row = {
        let inspector_w = inspector_w;
        let selected_output = selected_output;
        let brightness_by_output = brightness_by_output;

        let label_width = INSPECTOR_LABEL_W;
        let readout_width = INSPECTOR_READOUT_W;
        let slider_w = (inspector_w - label_width - readout_width - 3.0 * SPACE_SM).max(1.0);

        let label = Text::new("Brightness").style(move || {
            let t = theme.get();
            Style::new()
                .color(dim_label(&t.palette))
                .font(type_label_small())
                .width(label_width)
        });

        let slider = m3_slider(
            cx,
            theme,
            brightness_signal,
            0.0,
            100.0,
            slider_w,
            move |new_val| {
                // Write into the per-output map.
                let name = selected_output.get();
                let mut map = brightness_by_output.get();
                map.insert(name, new_val.clamp(0.0, 100.0));
                brightness_by_output.set(map);
                // Hardware apply happens via the brightness_signal effect above.
            },
        );

        let readout = Text::new(move || {
            let name = selected_output.get();
            let pct = brightness_by_output
                .get()
                .get(&name)
                .copied()
                .unwrap_or(100.0);
            format!("{:.0}%", pct.round())
        })
        .style(
            Style::new()
                .color(theme.get().palette.text)
                .font(type_body_small())
                .width(readout_width),
        );

        Row::new()
            .align(Align::Center)
            .gap(SPACE_SM as u32)
            .style(Style::new().width(inspector_w).height(SLIDER_ROW_H))
            .child(crate::ui::icon_text_fn(
                move || crate::icons::Icon::Settings,
                move || false,
                move || theme.get().palette.text_muted,
                14.0,
            ))
            .child(label)
            .child(slider)
            .child(readout)
    };

    let mode_row = {
        let label_width = MODE_LABEL_W;
        let dropdown_w = (inspector_w - label_width - SPACE_SM).max(1.0);
        Row::new()
            .align(Align::Center)
            .gap(SPACE_SM as u32)
            .style(Style::new().width(inspector_w).height(ROW_HEIGHT))
            .child(Text::new("Mode").style(move || {
                let t = theme.get();
                Style::new()
                    .color(dim_label(&t.palette))
                    .font(type_label_small())
                    .width(label_width)
            }))
            .child(m3_dropdown(
                cx,
                theme,
                mode_open,
                move || {
                    selected_modes
                        .get()
                        .get(mode_idx.get())
                        .map(|(_, mode)| mode.label())
                        .or_else(|| {
                            selected_data
                                .get()
                                .map(|output| output.current_mode().label())
                        })
                        .unwrap_or_else(|| "--".to_string())
                },
                move || {
                    selected_modes
                        .get()
                        .into_iter()
                        .map(|(index, mode)| (index.to_string(), mode.label()))
                        .collect()
                },
                dropdown_w,
                PILL_BTN_H,
                type_label_small,
                move |n| {
                    if let Ok(index) = n.parse::<usize>() {
                        mode_idx.set(index);
                    }
                    output_open.set(false);
                },
            ))
    };

    let orientation_row = {
        let label_width = ORIENTATION_LABEL_W;
        // gap/pad in 4-6 / 8-10px ranges; pill_w subtracts 2*pad per pill
        // because padding adds outside the content width, so the row fits on
        // one line. The row height is auto so a wrapped pill can never
        // overlap the next row.
        let gap = 6.0;
        let pill_pad_x = 10.0;
        let pill_w =
            ((inspector_w - label_width - 4.0 * gap - 4.0 * 2.0 * pill_pad_x) / 4.0).max(1.0);
        let mut row = Row::new()
            .gap(gap as u32)
            .align(Align::Center)
            .style(Style::new().width(inspector_w))
            .wrap(true)
            .child(Text::new("Orientation").style(move || {
                let t = theme.get();
                Style::new()
                    .color(dim_label(&t.palette))
                    .font(type_label_small())
                    .width(label_width)
            }));
        for option in ["Normal", "90°", "180°", "270°"] {
            row = row.child(
                Button::new(Text::new(option).style(move || {
                    let t = theme.get();
                    Style::new()
                        .font(type_label_small())
                        .color(if transform.get() == option {
                            t.on_accent()
                        } else {
                            t.muted_on(t.palette.surface_alt)
                        })
                }))
                .style(move || {
                    let t = theme.get();
                    let selected = transform.get() == option;
                    Style::new()
                        .width(pill_w)
                        .height(PILL_HEIGHT)
                        .padding(0, pill_pad_x as u32)
                        .radius(RADIUS_PILL)
                        .background(if selected {
                            t.palette.accent
                        } else {
                            t.palette.surface_alt
                        })
                        .border(
                            1.0,
                            if selected {
                                t.palette.accent
                            } else {
                                t.palette.border
                            },
                        )
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_: &Cx| transform.set(option.to_string())),
            );
        }
        row
    };

    let scale_row = {
        let label_width = MODE_LABEL_W;
        let gap = 6.0;
        let pill_pad_x = 10.0;
        let pill_w =
            ((inspector_w - label_width - 5.0 * gap - 5.0 * 2.0 * pill_pad_x) / 5.0).max(1.0);
        let options = [
            ("1×", 1.0f32),
            ("1.25×", 1.25),
            ("1.5×", 1.5),
            ("1.75×", 1.75),
            ("2×", 2.0),
        ];
        let mut row = Row::new()
            .gap(gap as u32)
            .align(Align::Center)
            .style(Style::new().width(inspector_w))
            .wrap(true)
            .child(Text::new("Scale").style(move || {
                let t = theme.get();
                Style::new()
                    .color(dim_label(&t.palette))
                    .font(type_label_small())
                    .width(label_width)
            }));
        for (label, value) in options {
            row = row.child(
                Button::new(Text::new(label).style(move || {
                    let t = theme.get();
                    Style::new().font(type_label_small()).color(
                        if (scale.get() - value).abs() < 0.001 {
                            t.on_accent()
                        } else {
                            t.muted_on(t.palette.surface_alt)
                        },
                    )
                }))
                .style(move || {
                    let t = theme.get();
                    let selected = (scale.get() - value).abs() < 0.001;
                    Style::new()
                        .width(pill_w)
                        .height(PILL_HEIGHT)
                        .padding(0, pill_pad_x as u32)
                        .radius(RADIUS_PILL)
                        .background(if selected {
                            t.palette.accent
                        } else {
                            t.palette.surface_alt
                        })
                        .border(
                            1.0,
                            if selected {
                                t.palette.accent
                            } else {
                                t.palette.border
                            },
                        )
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_: &Cx| scale.set(value)),
            );
        }
        row
    };

    let position_row = {
        Row::new()
            .gap(SPACE_SM as u32)
            .align(Align::Center)
            .style(Style::new().width(inspector_w).height(ROW_HEIGHT))
            .child(Text::new("Position").style(move || {
                let t = theme.get();
                Style::new()
                    .color(dim_label(&t.palette))
                    .font(type_label_small())
                    .width(POSITION_LABEL_W)
            }))
            .child(
                Text::new("X").style(
                    Style::new()
                        .font(type_label_small())
                        .color(theme.get().palette.text_muted)
                        .width(14.0),
                ),
            )
            .child(
                TextInput::new(pos_x)
                    .style(
                        Style::new()
                            .width(INPUT_W)
                            .height(INPUT_H)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text)
                            .font(type_body_small())
                            .padding(0, 6),
                    )
                    .on_accept(move |_cx, text| {
                        if let Ok(value) = text.trim().parse::<i32>() {
                            pos_x.set(value.to_string());
                        }
                    }),
            )
            .child(
                Text::new("Y").style(
                    Style::new()
                        .font(type_label_small())
                        .color(theme.get().palette.text_muted)
                        .width(14.0),
                ),
            )
            .child(
                TextInput::new(pos_y)
                    .style(
                        Style::new()
                            .width(INPUT_W)
                            .height(INPUT_H)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text)
                            .font(type_body_small())
                            .padding(0, 6),
                    )
                    .on_accept(move |_cx, text| {
                        if let Ok(value) = text.trim().parse::<i32>() {
                            pos_y.set(value.to_string());
                        }
                    }),
            )
            .child(Spacer::new().style(Style::new().grow(1.0)))
    };

    let inspector_content = Column::new()
        .style(Style::new().width(inspector_w))
        .gap(INSPECTOR_GAP as u32)
        .child(brightness_row)
        .child(mode_row)
        .child(orientation_row)
        .child(scale_row)
        .child(position_row);

    let inspector_header = Row::new()
        .align(Align::Center)
        .gap(SPACE_SM as u32)
        .style(Style::new().width(inspector_w).height(34.0))
        .child(m3_dropdown(
            cx,
            theme,
            output_open,
            move || selected_output.get(),
            move || {
                outputs
                    .get()
                    .iter()
                    .map(|output| (output.name.clone(), output.name.clone()))
                    .collect()
            },
            OUTPUT_DROPDOWN_W,
            PILL_BTN_H,
            type_label_small,
            move |name| {
                select_output(
                    &name,
                    outputs,
                    selected_output,
                    mode_idx,
                    scale,
                    transform,
                    pos_x,
                    pos_y,
                    enabled,
                    brightness_by_output,
                );
                mode_open.set(false);
            },
        ))
        .child(
            Text::new(move || {
                selected_data
                    .get()
                    .map(|output| output_subtitle(&output))
                    .unwrap_or_default()
            })
            .elide(Elide::End)
            .style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_body_small())
                    .width(SUBTITLE_W),
            ),
        )
        .child(Spacer::new().style(Style::new().grow(1.0)))
        .child(
            m3_switch(cx, theme, enabled, move |_on| {
                // Enabled state is applied via the footer Apply button.
            })
            .style(Style::new().width(SWITCH_W)),
        );

    let keep_confirmation = {
        let pending = pending;
        let confirm_gen = confirm_gen;
        move |_: &Cx| {
            confirm_gen.set(confirm_gen.get() + 1);
            pending.set(None);
        }
    };
    let revert_confirmation = {
        let pending = pending;
        let confirm_gen = confirm_gen;
        let revert_snapshot = revert_snapshot;
        move |_: &Cx| {
            if let Some(pending_confirm) = pending.get() {
                confirm_gen.set(confirm_gen.get() + 1);
                pending.set(None);
                revert_snapshot(pending_confirm.snapshot.clone(), true);
            }
        }
    };

    let apply_preset = std::rc::Rc::new({
        let outputs = outputs;
        let outputs_state = outputs_state;
        let selected_output = selected_output;
        let start_confirmation = start_confirmation;
        move |mode: u8| {
            let snapshot = outputs.get();
            let selected = selected_output.get();
            let mut desired = snapshot.clone();
            for output in desired.iter_mut() {
                output.enabled = match mode {
                    0 => true,
                    1 => output.name == selected,
                    2 => !output.is_internal(),
                    3 => output.is_internal(),
                    _ => output.enabled,
                };
            }
            if desired.iter().zip(snapshot.iter()).all(|(a, b)| a == b) {
                return;
            }
            resolve_output_overlaps(&mut desired);
            let state = output_infos(&desired);
            outputs.set(desired.clone());
            outputs_state.set(state.clone());
            start_confirmation(snapshot, desired);
        }
    });

    let reset_layout = {
        let pending = pending;
        let confirm_gen = confirm_gen;
        let revert_snapshot = revert_snapshot;
        let refresh_outputs = refresh_outputs;
        let outputs = outputs;
        let outputs_state = outputs_state;
        let selected_output = selected_output;
        let mode_idx = mode_idx;
        let scale = scale;
        let transform = transform;
        let pos_x = pos_x;
        let pos_y = pos_y;
        let enabled = enabled;
        let backend = backend;
        let brightness_by_output = brightness_by_output;
        move |_: &Cx| {
            if let Some(pending_confirm) = pending.get() {
                confirm_gen.set(confirm_gen.get() + 1);
                pending.set(None);
                revert_snapshot(pending_confirm.snapshot.clone(), true);
            } else {
                refresh_outputs(
                    outputs,
                    backend,
                    selected_output,
                    mode_idx,
                    scale,
                    transform,
                    pos_x,
                    pos_y,
                    enabled,
                    brightness_by_output,
                );
                outputs_state.set(output_infos(&outputs.get()));
            }
        }
    };

    let preset_w = ((inspector_w - 3.0 * PRESET_GAP) / 4.0).max(1.0);
    let presets_row = {
        let labels = ["All", "Selected", "External", "Internal"];
        let mut row = Row::new()
            .gap(PRESET_GAP as u32)
            .align(Align::Center)
            .style(Style::new().width(inspector_w).height(COMPACT_BUTTON_H))
            .wrap(true);
        for (index, label) in labels.iter().enumerate() {
            let index = index as u8;
            let preset = std::rc::Rc::clone(&apply_preset);
            row = row.child(
                Button::new(
                    Text::new(*label).style(
                        Style::new()
                            .font(type_label_small())
                            .color(theme.get().palette.text),
                    ),
                )
                .style(move || {
                    let t = theme.get();
                    Style::new()
                        .width(preset_w)
                        .height(COMPACT_BUTTON_H)
                        .padding(0, 4)
                        .radius(RADIUS_SM)
                        .background(t.palette.surface_alt)
                        .border(1.0, t.palette.border)
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_: &Cx| preset(index)),
            );
        }
        row
    }
    .visible(move || pending.get().is_none());

    let inspector_scroll = ScrollView::new(
        Column::new()
            .style(Style::new().width(inspector_w))
            .gap(INSPECTOR_GAP as u32)
            .child(inspector_content)
            .child(presets_row),
    )
    .style(
        Style::new()
            .width(inspector_w)
            .grow(1.0)
            .min_height(0.0)
            .clip(true),
    );

    let right_card = surface_card(theme, TonalElevation::High, 16, RADIUS_LG, None, None)
        .style(Style::new().width(right_w).height(layout.content_height))
        .gap(10)
        .child(inspector_header)
        .child(inspector_scroll)
        .child(
            Row::new()
                .gap(SPACE_SM as u32)
                .align(Align::Center)
                .visible(move || pending.get().is_some())
                .style(
                    Style::new()
                        .width(inspector_w)
                        .height(PENDING_BANNER_H)
                        .padding(0, PENDING_PAD as u32)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.accent)
                        .radius(RADIUS_SM),
                )
                .child(
                    Text::new("Unapplied").style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_label_small()),
                    ),
                )
                .child(
                    Text::new(move || match pending.get() {
                        Some(pending_confirm) => format!("{}s", pending_confirm.remaining_secs),
                        None => String::new(),
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_body_small())
                            .width(28.0),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Button::new(
                        Text::new("Keep").style(
                            Style::new()
                                .color(theme.get().on_accent())
                                .font(type_label_small()),
                        ),
                    )
                    .style(
                        Style::new()
                            .height(COMPACT_BUTTON_H)
                            .padding(0, 10)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.accent),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(keep_confirmation),
                )
                .child(
                    Button::new(
                        Text::new("Revert").style(
                            Style::new()
                                .color(theme.get().palette.danger)
                                .font(type_label_small()),
                        ),
                    )
                    .style(
                        Style::new()
                            .height(COMPACT_BUTTON_H)
                            .padding(0, 10)
                            .radius(RADIUS_SM)
                            .background(Color::rgba(0, 0, 0, 0))
                            .border(1.0, theme.get().palette.danger),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(revert_confirmation),
                ),
        )
        .child(
            Row::new()
                .gap(SPACE_SM as u32)
                .align(Align::Center)
                .visible(move || pending.get().is_none())
                .style(Style::new().width(inspector_w).height(ROW_HEIGHT))
                .child(
                    Button::new(
                        Text::new("Reset").style(
                            Style::new()
                                .font(type_label_small())
                                .color(theme.get().palette.text_muted),
                        ),
                    )
                    .style(move || {
                        let t = theme.get();
                        Style::new()
                            .height(COMPACT_BUTTON_H)
                            .padding(0, 12)
                            .radius(RADIUS_SM)
                            .background(t.palette.surface_alt)
                            .border(1.0, t.palette.border)
                    })
                    .cursor(CursorShape::Pointer)
                    .on_click(reset_layout),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Button::new(
                        Text::new("Apply").style(
                            Style::new()
                                .color(theme.get().on_accent())
                                .font(type_label_small()),
                        ),
                    )
                    .style(
                        Style::new()
                            .height(COMPACT_BUTTON_H)
                            .padding(0, 16)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.accent),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(apply),
                ),
        );

    // Use m3_tab_shell as the outer wrapper so nothing can overflow layout.content_width x layout.content_height.
    // m3_split_two gives the canvas ~58% of the width and lets the inspector
    // fill the remaining columns flush to the right edge.
    m3_tab_shell(
        m3_split_two(
            layout.content_width,
            layout.content_height,
            left_w,
            left_card,
            right_card,
        ),
        layout.content_width,
        layout.content_height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_overlaps_fixes_scale_rounding_overlap() {
        let mut monitors = vec![
            Output {
                name: "eDP-1".to_string(),
                x: 0,
                y: 0,
                width: 2560,
                height: 1440,
                scale: 1.5,
                ..Default::default()
            },
            Output {
                name: "HDMI-A-1".to_string(),
                x: 1706,
                y: 0,
                width: 1920,
                height: 1080,
                scale: 1.0,
                ..Default::default()
            },
        ];
        resolve_output_overlaps(&mut monitors);
        let (ew, eh) = logical_size_ceil(&monitors[0]);
        let (hw, hh) = logical_size_ceil(&monitors[1]);
        let e_right = monitors[0].x + ew;
        let h_right = monitors[1].x + hw;
        let e_bottom = monitors[0].y + eh;
        let h_bottom = monitors[1].y + hh;
        let separated = e_right <= monitors[1].x
            || h_right <= monitors[0].x
            || e_bottom <= monitors[1].y
            || h_bottom <= monitors[0].y;
        assert!(separated, "monitors still overlap: {monitors:?}");
    }

    #[test]
    fn parses_niri_outputs() {
        let value: serde_json::Value = serde_json::json!({
            "name": "eDP-1",
            "make": "Samsung Display Corp.",
            "model": "0x4179",
            "serial": null,
            "modes": [
                { "width": 2560, "height": 1440, "refresh_rate": 240000 },
                { "width": 2560, "height": 1440, "refresh_rate": 60000 }
            ],
            "current_mode": 0,
            "logical": {
                "x": 0,
                "y": 0,
                "width": 1706,
                "height": 960,
                "scale": 1.5,
                "transform": "Normal"
            }
        });
        let output = parse_niri_output("eDP-1", &value).unwrap();
        assert_eq!(output.name, "eDP-1");
        assert_eq!((output.logical_width, output.logical_height), (1706, 960));
        assert_eq!(output.scale, 1.5);
        assert_eq!(output.transform, "Normal");
        assert_eq!(output.modes.len(), 2);
        assert_eq!(output.current_mode, 0);
        assert_eq!(output.current_mode().width, 2560);
        assert_eq!(output.current_mode().refresh, 240.0);
        assert!(output.enabled);
    }

    #[test]
    fn tile_items_ignore_positions() {
        let value: serde_json::Value = serde_json::json!({
            "name": "eDP-1",
            "make": "Samsung Display Corp.",
            "model": "0x4179",
            "serial": null,
            "modes": [
                { "width": 2560, "height": 1440, "refresh_rate": 240000 },
                { "width": 2560, "height": 1440, "refresh_rate": 60000 }
            ],
            "current_mode": 0,
            "logical": { "x": 0, "y": 0, "width": 1706, "height": 960, "scale": 1.5, "transform": "Normal" }
        });
        let output = parse_niri_output("eDP-1", &value).unwrap();
        let before = tile_items_from_outputs(&[output.clone()]);
        let mut moved = output;
        moved.x = 123;
        moved.y = 45;
        let after = tile_items_from_outputs(&[moved]);
        assert_eq!(before, after);
    }

    #[test]
    fn snaps_to_neighbor_edge_within_fourteen_canvas_pixels() {
        let infos = vec![OutputInfo {
            name: "HDMI-A-1".to_string(),
            x: 0,
            y: 0,
            width: 1000,
            height: 1000,
        }];
        let fit = CanvasFit {
            base_scale: 1.0,
            center_x: 0.0,
            center_y: 0.0,
            canvas_w: 528.0,
            canvas_h: 180.0,
            canvas_padding: 24.0,
        };
        let gap = (SNAP_THRESHOLD - 1.0) as i32;
        let (x, y) = snap_monitor_edges(
            0,
            1000 + gap,
            1000,
            1000,
            &infos,
            "eDP-1",
            fit,
            1.0,
            0.0,
            0.0,
        );
        assert_eq!(x, 0);
        assert_eq!(y, 1000);
    }

    #[test]
    fn does_not_snap_beyond_fourteen_canvas_pixels() {
        let infos = vec![OutputInfo {
            name: "HDMI-A-1".to_string(),
            x: 0,
            y: 0,
            width: 1000,
            height: 1000,
        }];
        let fit = CanvasFit {
            base_scale: 1.0,
            center_x: 0.0,
            center_y: 0.0,
            canvas_w: 528.0,
            canvas_h: 180.0,
            canvas_padding: 24.0,
        };
        let gap = (SNAP_THRESHOLD + 100.0) as i32;
        let (x, y) = snap_monitor_edges(
            0,
            1000 + gap,
            1000,
            1000,
            &infos,
            "eDP-1",
            fit,
            1.0,
            0.0,
            0.0,
        );
        assert_eq!((x, y), (0, 1000 + gap));
    }

    #[test]
    fn auto_fit_centers_monitors_with_padding() {
        let infos = vec![
            OutputInfo {
                name: "eDP-1".to_string(),
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
            OutputInfo {
                name: "HDMI-A-1".to_string(),
                x: 1920,
                y: 0,
                width: 3840,
                height: 2160,
            },
            OutputInfo {
                name: "DP-1".to_string(),
                x: 0,
                y: 1080,
                width: 2560,
                height: 1440,
            },
        ];
        let fit = compute_canvas_fit(&infos, 528.0, 180.0, 24.0);
        let mut left = f32::INFINITY;
        let mut right = f32::NEG_INFINITY;
        let mut top = f32::INFINITY;
        let mut bottom = f32::NEG_INFINITY;
        for info in &infos {
            let (l, t, r, b) = monitor_screen_rect(info, fit, 1.0, 0.0, 0.0);
            left = left.min(l);
            right = right.max(r);
            top = top.min(t);
            bottom = bottom.max(b);
            assert!(l >= fit.canvas_padding - 0.1);
            assert!(t >= fit.canvas_padding - 0.1);
            assert!(r <= fit.canvas_w - fit.canvas_padding + 0.1);
            assert!(b <= fit.canvas_h - fit.canvas_padding + 0.1);
        }
        assert!(((left + right) / 2.0 - fit.canvas_w / 2.0).abs() < 0.1);
        assert!(((top + bottom) / 2.0 - fit.canvas_h / 2.0).abs() < 0.1);
    }

    #[test]
    fn canvas_point_picks_topmost_monitor() {
        let infos = vec![
            OutputInfo {
                name: "eDP-1".to_string(),
                x: 0,
                y: 0,
                width: 1000,
                height: 1000,
            },
            OutputInfo {
                name: "HDMI-A-1".to_string(),
                x: 100,
                y: 100,
                width: 1000,
                height: 1000,
            },
        ];
        let fit = CanvasFit {
            base_scale: 1.0,
            center_x: 0.0,
            center_y: 0.0,
            canvas_w: 528.0,
            canvas_h: 180.0,
            canvas_padding: 24.0,
        };
        assert_eq!(
            output_at_canvas_point(
                Point::new(fit.canvas_w / 2.0 + 500.0, fit.canvas_h / 2.0 + 500.0),
                &infos,
                fit,
                1.0,
                0.0,
                0.0,
            ),
            Some("HDMI-A-1".to_string())
        );
        assert_eq!(
            output_at_canvas_point(
                Point::new(264.0 + 50.0, 108.0 + 50.0),
                &infos,
                fit,
                1.0,
                0.0,
                0.0,
            ),
            Some("eDP-1".to_string())
        );
    }

    #[test]
    fn parses_wlr_outputs() {
        let text = "eDP-1\n\tconnected primary 1920x1080+0+0 (normal, enabled) 344mm x 194mm\n\t1920x1080+0+0  60.000*\nHDMI-A-1\n\tconnected 1920x1080+1920+0 (normal, enabled) 527mm x 296mm\n\t1920x1080+1920+0  120.000*\n";
        let outputs = parse_wlr_outputs(text);
        assert_eq!(outputs.len(), 2);
        assert_eq!(outputs[0].name, "eDP-1");
        assert_eq!(outputs[0].x, 0);
        assert_eq!(outputs[0].current_mode().refresh, 60.0);
        assert_eq!(outputs[1].name, "HDMI-A-1");
        assert_eq!(outputs[1].x, 1920);
        assert_eq!(outputs[1].current_mode().refresh, 120.0);
        assert_eq!(outputs[0].index, 1);
        assert_eq!(outputs[1].index, 2);
    }

    #[test]
    fn is_internal_detection() {
        let internal = Output {
            name: "eDP-1".to_string(),
            ..Default::default()
        };
        assert!(internal.is_internal());

        let external = Output {
            name: "HDMI-A-1".to_string(),
            ..Default::default()
        };
        assert!(!external.is_internal());
    }

    #[test]
    fn ddc_display_for_external() {
        let internal = Output {
            name: "eDP-1".to_string(),
            index: 0,
            ..Default::default()
        };
        let external = Output {
            name: "DP-1".to_string(),
            index: 1,
            ..Default::default()
        };
        let outputs = vec![internal.clone(), external.clone()];
        assert_eq!(ddc_display_for(&outputs, "DP-1"), Some(1));
        assert_eq!(ddc_display_for(&outputs, "eDP-1"), None);
    }
}

impl Default for Output {
    fn default() -> Self {
        Output {
            name: String::new(),
            make: String::new(),
            model: String::new(),
            serial: String::new(),
            x: 0,
            y: 0,
            logical_width: 0,
            logical_height: 0,
            width: 0,
            height: 0,
            refresh: 0.0,
            scale: 1.0,
            transform: "Normal".to_string(),
            enabled: true,
            modes: Vec::new(),
            current_mode: 0,
            index: 0,
        }
    }
}
