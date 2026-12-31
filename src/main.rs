//! Nalcove notch ported to Crabshell: collapsed pill + hover peek, concave
//! "vampire ears", multi-monitor overlay panels, and a Material Design 3
//! session lock screen driven by `ext-session-lock-v1`.

mod art;
mod bar;
mod control_center;
mod globals;
mod header;
mod icons;
mod ipc;
mod lockscreen;
mod notch;
mod osd;
mod peek;
mod pill;
mod shape;
mod shelf_store;
mod shell;
mod surfaces;
mod tabs;
mod theme;
#[allow(dead_code)]
mod ui;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

use crabshell::prelude::*;

fn main() {
    crabshell::run(|cx| {
        let peek = cx.signal(false);
        let expanded = cx.signal(false);
        // True while any output's notch is hovered. The peek/expanded state is
        // shared by the per-output windows, but each output must not collapse
        // it while another output is being hovered (that loop is the bug).
        let any_hovered = cx.signal(false);
        let hovereds: Rc<RefCell<Vec<Signal<bool>>>> = Rc::new(RefCell::new(Vec::new()));
        // Clipboard history and OCR live for the shell, not the Clipboard tab:
        // the service keeps recording and the shared OCR map stays valid after
        // the tab closes. Recording starts after a short grace period so the
        // clipboard already present at startup isn't logged as a copy.
        let clipboard = cx.clipboard();
        let ocr_texts = cx.signal(HashMap::<u64, String>::new());
        let ocr_texts_for_ocr = ocr_texts;
        let root = cx.clone();
        cx.after(Duration::from_millis(500), move || {
            let root = root.clone();
            let ocr_texts = ocr_texts_for_ocr;
            clipboard.history();
            root.effect(move || {
                let entries = clipboard.history().get();
                let ocr = ocr_texts.get();
                let mut updates = HashMap::new();
                for entry in entries.iter() {
                    if let ClipboardContent::Image(path) = &entry.content
                        && !ocr.contains_key(&entry.id)
                        && let Ok(output) = Command::new("tesseract")
                            .arg(path)
                            .arg("stdout")
                            .arg("--oem")
                            .arg("1")
                            .arg("-l")
                            .arg("eng")
                            .stderr(Stdio::null())
                            .output()
                    {
                        let text = String::from_utf8_lossy(&output.stdout)
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" ");
                        if !text.is_empty() {
                            updates.insert(entry.id, text);
                        }
                    }
                }
                if !updates.is_empty() {
                    ocr_texts.update(|map| {
                        for (id, text) in updates {
                            map.insert(id, text);
                        }
                    });
                }
            });
        });
        let osd = crate::osd::Osd::new(cx);
        let osd_for_output = osd.clone();
        // Restore the persisted wallpaper after a short delay so the
        // swww/swaybg daemon is ready and the desktop has a background from
        // the start (it survives restarts via ~/.config/notch-niri/wallpaper).
        let restore = crate::tabs::restore_wallpaper;
        cx.after(Duration::from_millis(500), restore);
        cx.after(Duration::from_millis(100), || crate::pill::prime_weather());
        let cfg0 = crate::tabs::load_config();
        // The pin lock is one shared signal, like `peek` and `expanded`:
        // `peek` and `expanded` are shared across outputs, so a per-output
        // lock let another output's grace timer collapse a locked peek.
        // One signal plus one toggle (which also saves `pin_on_open`) keeps
        // every output — and the pin button, IPC and config in agreement.
        let peek_locked = cx.signal(cfg0.general.pin_on_open);
        let peek_for_pin = peek.clone();
        let toggle_pin: Rc<dyn Fn()> = Rc::new(move || {
            let new_val = !peek_locked.get_untracked();
            peek_locked.update(|v| *v = new_val);
            if new_val {
                // Pinning opens the peek and keeps it open; the grace
                // collapse only fires while unlocked, so no timer stop is
                // needed here.
                peek_for_pin.set(true);
            }
            let mut cfg = crate::tabs::load_config();
            cfg.general.pin_on_open = new_val;
            let _ = crate::tabs::settings::save_config(&cfg);
        });
        // Keep the wanted lock state across shell reloads/crashes in the
        // runtime dir; ext-session-lock-v1 is session-scoped, so a new shell
        // should re-lock rather than silently wake up unlocked.
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"));
        let locked = cx.json_file(runtime.join("crabshell/lock.json"), false);
        let window_layer = cx.signal(cfg0.general.window_layer);
        let hide_on_fullscreen = cx.signal(cfg0.general.hide_on_fullscreen);
        let exclusive_zone = cx.signal(cfg0.general.exclusive_zone);
        let top_margin_px = cx.signal(cfg0.general.top_margin_px);
        let osd_enabled = cx.signal(cfg0.general.osd_enabled);
        let control_center_enabled = cx.signal(cfg0.general.control_center_enabled);
        let launcher_enabled = cx.signal(cfg0.general.launcher_enabled);
        let wallpaper_strip_enabled = cx.signal(cfg0.general.wallpaper_strip_enabled);
        // Concave top bar: config-backed visibility, the opt-in taskbar
        // switcher and compact-label modes, plus the shared clock-dropdown
        // state, exposed over IPC as `crabshell ipc bar ...`.
        // Shell layout dispatch: `shell_style` decides which shell surface is
        // spawned. `Notch` keeps the pill-only behaviour (bar visible only when
        // `bar_enabled` is set); every bar-style mode force-shows the concave
        // bar so it is always reachable. Compact/Minimal additionally force
        // their label/widget variants.
        let shell_style = cfg0.general.shell_style;
        eprintln!("[DEBUG] cfg shell_style={:?} bar_enabled={} concave_radius={}", cfg0.general.shell_style, cfg0.general.bar_enabled, cfg0.general.concave_radius);
        let bar_mode = !matches!(shell_style, crate::tabs::settings::ShellStyle::Notch);
        let bar_compact_forced = matches!(
            shell_style,
            crate::tabs::settings::ShellStyle::Compact
                | crate::tabs::settings::ShellStyle::Minimal
        );
        let bar_widgets_hidden = matches!(shell_style, crate::tabs::settings::ShellStyle::Minimal);
        let bar_enabled = cx.signal(cfg0.general.bar_enabled || bar_mode);
        let bar_taskbar = cx.signal(cfg0.general.bar_taskbar_switcher);
        let bar_compact =
            cx.signal(cfg0.general.bar_compact_labels || bar_compact_forced);
        let concave_radius = cx.signal(cfg0.general.concave_radius);
        let card_attach_mode = cx.signal(cfg0.general.card_attach_mode);
        let expand_notch_on_click = cx.signal(cfg0.general.expand_notch_on_click);
        let bar_widgets = cx.signal(
            cfg0.general.bar_widgets_enabled && !bar_widgets_hidden,
        );
        let clock_24h = cx.signal(cfg0.general.clock_24h);
        let bar_menu = cx.signal(false);
        // The bar's overview tiles open the notch hub; `expanded` itself is
        // moved into the per-output closure below, so keep a clone for the bar.
        let expanded_for_bar = expanded.clone();
        cx.ipc_toggle("bar", bar_menu);
        let fullscreen = cx.signal(false);
        let appearance = &cfg0.appearance;
        let globals = crate::globals::AppearanceGlobals::new(
            cx,
            &appearance.theme,
            &appearance.wallpaper_path,
            appearance.wallpaper_mode,
            appearance.tone,
            appearance.polarity,
            appearance.accent.as_deref(),
            appearance.custom_accent,
            appearance.blur,
            appearance.notch_opacity,
            appearance.background_opacity,
            appearance.high_contrast,
            appearance.reduce_motion,
            appearance.night_light,
            appearance.night_light_temp,
            locked.clone(),
            cfg0.modules.lock,
        );
        lockscreen::register_lock_ipc(cx, locked.clone());
        let lock_globals = globals.clone();
        let lock_locked = locked.clone();
        let _ = lockscreen::mount(cx, &lock_globals, lock_locked);
        cx.interval(Duration::from_millis(2000), move || {
            let cfg = crate::tabs::load_config();
            window_layer.set(cfg.general.window_layer);
            hide_on_fullscreen.set(cfg.general.hide_on_fullscreen);
            exclusive_zone.set(cfg.general.exclusive_zone);
            top_margin_px.set(cfg.general.top_margin_px);
            osd_enabled.set(cfg.general.osd_enabled);
            control_center_enabled.set(cfg.general.control_center_enabled);
            launcher_enabled.set(cfg.general.launcher_enabled);
            wallpaper_strip_enabled.set(cfg.general.wallpaper_strip_enabled);
            let style = cfg.general.shell_style;
            let bar_mode = !matches!(style, crate::tabs::settings::ShellStyle::Notch);
            let compact_forced = matches!(
                style,
                crate::tabs::settings::ShellStyle::Compact
                    | crate::tabs::settings::ShellStyle::Minimal
            );
            let widgets_hidden = matches!(style, crate::tabs::settings::ShellStyle::Minimal);
            bar_enabled.set(cfg.general.bar_enabled || bar_mode);
            bar_taskbar.set(cfg.general.bar_taskbar_switcher);
            bar_compact.set(cfg.general.bar_compact_labels || compact_forced);
            concave_radius.set(cfg.general.concave_radius);
            card_attach_mode.set(cfg.general.card_attach_mode);
            expand_notch_on_click.set(cfg.general.expand_notch_on_click);
            bar_widgets.set(cfg.general.bar_widgets_enabled && !widgets_hidden);
            clock_24h.set(cfg.general.clock_24h);
        });
        cx.interval(Duration::from_millis(2000), move || {
            if let Ok(output) = Command::new("niri").args(["msg", "-j", "windows"]).output() {
                let text = String::from_utf8_lossy(&output.stdout);
                fullscreen.set(text.contains("\"is_fullscreen\":true"));
            }
        });
        let windows_hovereds = Rc::clone(&hovereds);
        let placement = notch::WindowPlacement {
            window_layer,
            hide_on_fullscreen,
            exclusive_zone,
            top_margin_px,
            fullscreen,
            bar_on: bar_enabled,
        };
        cx.per_output(move |cx, o| {
            let placement = placement;
            let globals = globals.clone();
            let toggle_pin = Rc::clone(&toggle_pin);
            vec![
                notch::window(
                    cx,
                    o,
                    peek,
                    expanded,
                    peek_locked,
                    toggle_pin,
                    any_hovered,
                    Rc::clone(&windows_hovereds),
                    ocr_texts,
                    placement,
                    globals.clone(),
                ),
                osd_for_output.window(cx, o, osd_enabled),
                crate::control_center::ControlCenter::new(cx, &globals).window(
                    cx,
                    o,
                    control_center_enabled,
                ),
                bar::window(
                    cx,
                    o,
                    placement,
                    globals.clone(),
                    bar_enabled,
                    bar_menu,
                    expanded_for_bar,
                    clock_24h,
                    bar_compact,
                    bar_taskbar,
                    concave_radius.clone(),
                    card_attach_mode.clone(),
                    expand_notch_on_click.clone(),
                    bar_widgets.clone(),
                ),
            ]
        });
    })
}
