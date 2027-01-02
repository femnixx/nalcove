//! Simple top bar: quick-action icons on the left, a status pill in the
//! center (weather, notification badge, volume, Bluetooth, network), and
//! date/clock/notification bell on the right. Dark MD3 surface with rounded
//! "vampire" corners and a hairline rim.

use crate::globals::AppearanceGlobals;
use crate::icons::Icon;
use crate::pill::WEATHER_CACHE;
use crate::shell::WindowPlacement;
use crate::theme::*;
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;
use crabshell_ui::{Elide, TextAlign};

const BAR_PILL_W: f32 = 250.0;
const BAR_PILL_H: f32 = 26.0;

/// A raw Material Symbols ligature glyph (no typed `Icon` variant needed),
/// with the color reactive to the theme.
fn raw_icon(glyph: &'static str, size: f32, color: impl Fn() -> Color + 'static + Clone) -> Text {
    Text::new(glyph).selectable(false).style(move || {
        Style::new()
            .width(size)
            .height(size)
            .font(crate::icons::icon_font(size, false))
            .color(color())
    })
}

pub fn window(
    cx: &Cx,
    o: &Output,
    placement: WindowPlacement,
    globals: AppearanceGlobals,
    expanded: Signal<bool>,
    bar_expanded: Signal<bool>,
    peek: Signal<bool>,
    current_tab: Signal<String>,
    bar_enabled: Signal<bool>,
) -> PanelWindow {
    let theme = globals.current_theme;
    let output_name = o.name().to_owned();
    let outputs = cx.outputs();
    let output_w = cx.memo(move || {
        outputs.with(|all| {
            all.iter()
                .find(|info| info.name == output_name)
                .map(|info| info.width as f32)
                .unwrap_or(1280.0)
        })
    });
    let bar_ratio = globals.signals.bar_width_ratio;
    let bar_height_signal = globals.signals.bar_height;
    let bar_w = cx.memo(move || {
        (output_w.get() * bar_ratio.get().clamp(0.50, 1.00))
            .round()
            .max(1.0)
    });
    let bar_h = cx.memo(move || bar_height_signal.get().round().clamp(16.0, 64.0));

    // Clock: "Sun, Jul 19" date and "11·53" time (middle dot like the
    // reference).
    let clock = cx.clock(Precision::Minute);
    let date_text = move || clock.with(|c| c.strftime("%a, %b %-d").to_string());
    let time_text = move || clock.with(|c| c.strftime("%H:%M").to_string().replace(':', "·"));

    // Weather: seed from the shared cache, refresh in the background, then
    // mirror the cache into signals (same pattern as the notch pill).
    let weather_temp = cx.signal(
        WEATHER_CACHE
            .lock()
            .map(|g| g.0.clone())
            .unwrap_or_else(|_| "--°".to_string()),
    );
    let weather_cond = cx.signal(
        WEATHER_CACHE
            .lock()
            .map(|g| g.1.clone())
            .unwrap_or_else(|_| "--".to_string()),
    );
    std::thread::spawn(|| {
        let (t, c, city) = crate::tabs::weather::fetch_current_now();
        if let Ok(mut g) = WEATHER_CACHE.lock() {
            *g = (t, c, city);
        }
    });
    let frame = cx.frames(move || true);
    let wt = weather_temp;
    let wc = weather_cond;
    cx.effect(move || {
        let _ = frame.get();
        if let Ok(g) = WEATHER_CACHE.lock() {
            wt.set(g.0.clone());
            wc.set(g.1.clone());
        }
    });

    // Status memos live on AppearanceSignals.
    let volume = globals.signals.volume;
    let bluetooth = globals.signals.bluetooth;
    let network = globals.signals.network;
    let notifications = cx.notifications();
    let notif_list = notifications.list();
    let notif_count = cx.memo(move || notif_list.get().len());

    // Quick actions open the matching tab in the bar-extension hub and
    // close the notch hub so the two hubs never overlap.
    let open_tab = {
        let expanded = expanded.clone();
        let bar_expanded = bar_expanded.clone();
        let peek = peek.clone();
        let current_tab = current_tab.clone();
        move |label: &str| {
            current_tab.set(label.to_owned());
            bar_expanded.set(true);
            expanded.set(false);
            peek.set(false);
        }
    };
    let open_settings = move |_: &Cx| open_tab("Settings");
    let open_clipboard = move |_: &Cx| open_tab("Clipboard");
    let open_notifs = move |_: &Cx| open_tab("Notifs");
    let open_bluetooth = move |_: &Cx| open_tab("Bluetooth");
    let open_network = move |_: &Cx| open_tab("Network");
    let screenshot = {
        move |_: &Cx| {
            let home = std::env::home_dir().unwrap_or_default();
            let downloads = home.join("Downloads");
            let filename = format!(
                "Screenshot-{}.png",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            );
            let out = downloads.join(&filename);
            let cmd = crate::tabs::screenshot_capture_command(
                &filename,
                "~/Downloads",
                &out.to_string_lossy(),
            );
            let _ = std::process::Command::new("sh").arg("-c").arg(cmd).spawn();
        }
    };

    // Left cluster: pencil / clipboard / camera quick actions.
    let h_edit = cx.signal(false);
    let h_paste = cx.signal(false);
    let h_camera = cx.signal(false);
    let left = Row::new()
        .gap(SPACE_SM as u32)
        .align(Align::Center)
        .style(move || {
            Style::new()
                .left(SPACE_MD as f32)
                .top(0.0)
                .height(bar_h.get())
        })
        .child(
            Button::new(raw_icon("edit", 16.0, move || {
                theme.get().palette.text_muted
            }))
            .style(Style::new().padding(4, 4))
            .hovered(h_edit)
            .cursor(CursorShape::Pointer)
            .on_click(open_settings),
        )
        .child(
            Button::new(raw_icon("content_paste", 16.0, move || {
                theme.get().palette.text_muted
            }))
            .style(Style::new().padding(4, 4))
            .hovered(h_paste)
            .cursor(CursorShape::Pointer)
            .on_click(open_clipboard),
        )
        .child(
            Button::new(raw_icon("photo_camera", 16.0, move || {
                theme.get().palette.text_muted
            }))
            .style(Style::new().padding(4, 4))
            .hovered(h_camera)
            .cursor(CursorShape::Pointer)
            .on_click(screenshot),
        );

    // Center status pill: opens or closes the bar-extension hub.
    let toggle_bar_hub = {
        let expanded = expanded.clone();
        let bar_expanded = bar_expanded.clone();
        let peek = peek.clone();
        let current_tab = current_tab.clone();
        move |_: &Cx| {
            if bar_expanded.get_untracked() {
                bar_expanded.set(false);
                expanded.set(false);
                peek.set(false);
            } else {
                bar_expanded.set(true);
                expanded.set(false);
                peek.set(false);
                current_tab.set(current_tab.get_untracked());
            }
        }
    };

    // Center status pill.
    let pill = Stack::new()
        .style(move || {
            Style::new()
                .width(BAR_PILL_W)
                .height(BAR_PILL_H)
                .left((bar_w.get() - BAR_PILL_W) / 2.0)
                .top((bar_h.get() - BAR_PILL_H) / 2.0)
                .background(Color::rgba(0, 0, 0, 0))
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(0.0)
        })
        .child(
            Button::new(Spacer::new().style(Style::new().width(1.0).height(1.0)))
                .style(
                    Style::new()
                        .width(BAR_PILL_W)
                        .height(BAR_PILL_H)
                        .background(Color::rgba(0, 0, 0, 0))
                        .border(0.0, Color::rgba(0, 0, 0, 0)),
                )
                .on_click(toggle_bar_hub),
        )
        .child(
            Row::new()
                .gap(SPACE_SM as u32)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .align(Align::Center)
                .style(Style::new().width(BAR_PILL_W).height(BAR_PILL_H))
                .child(
                    Text::new(move || format!("{}  {}", wt.get(), wc.get()))
                        .elide(Elide::End)
                        .style(move || {
                            let t = theme.get();
                            Style::new().color(t.palette.text).font(type_label_medium())
                        }),
                )
                .child_when(
                    move || notif_count.get() > 0,
                    move |_cx| {
                        let n = notif_count.get();
                        Stack::new()
                            .style(move || {
                                let t = theme.get();
                                Style::new()
                                    .width(14.0)
                                    .height(14.0)
                                    .radius(RADIUS_PILL)
                                    .background(t.palette.accent)
                            })
                            .child(Text::new(move || format!("{n}")).style(move || {
                                let t = theme.get();
                                Style::new()
                                    .width(14.0)
                                    .height(14.0)
                                    .color(t.palette.accent_text)
                                    .font(type_label_small())
                                    .text_align(TextAlign::Center)
                            }))
                    },
                )
                .child(Spacer::new())
                .child(
                    Text::new(move || format!("{}%", volume.get().round() as u32)).style(
                        move || {
                            let t = theme.get();
                            Style::new()
                                .color(t.palette.text_muted)
                                .font(type_label_small())
                        },
                    ),
                )
                .child(
                    Button::new(m3_icon_fn(
                        move || Icon::Bluetooth,
                        move || bluetooth.get(),
                        move || {
                            let t = theme.get();
                            if bluetooth.get() {
                                t.palette.accent
                            } else {
                                t.palette.text_muted
                            }
                        },
                        14.0,
                    ))
                    .style(Style::new().padding(4, 4))
                    .cursor(CursorShape::Pointer)
                    .on_click(open_bluetooth),
                )
                .child(
                    Button::new(m3_icon_fn(
                        move || Icon::Network,
                        move || {
                            let status = network.get();
                            !status.is_empty() && status != "Wi-Fi Off" && status != "No Wi-Fi"
                        },
                        move || {
                            let connected = {
                                let status = network.get();
                                !status.is_empty() && status != "Wi-Fi Off" && status != "No Wi-Fi"
                            };
                            let t = theme.get();
                            if connected {
                                t.palette.accent
                            } else {
                                t.palette.text_muted
                            }
                        },
                        14.0,
                    ))
                    .style(Style::new().padding(4, 4))
                    .cursor(CursorShape::Pointer)
                    .on_click(open_network),
                ),
        );

    // Right cluster: date, clock, notification bell.
    let h_bell = cx.signal(false);
    let right = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(move || {
            Style::new()
                .right(SPACE_MD as f32)
                .top(0.0)
                .height(bar_h.get())
        })
        .child(Text::new(date_text).style(move || {
            let t = theme.get();
            Style::new()
                .color(t.palette.text_muted)
                .font(type_body_small())
        }))
        .child(Text::new(time_text).style(move || {
            let t = theme.get();
            Style::new().color(t.palette.text).font(type_clock())
        }))
        .child(
            Button::new(m3_icon_fn(
                move || Icon::Notifications,
                move || false,
                move || theme.get().palette.text_muted,
                16.0,
            ))
            .style(Style::new().padding(4, 4))
            .hovered(h_bell)
            .cursor(CursorShape::Pointer)
            .on_click(open_notifs),
        );

    let content = Stack::new()
        .style(move || Style::new().width(bar_w.get()).height(bar_h.get()))
        .child(crate::shape::bar_shape(
            bar_w,
            bar_h.clone(),
            12.0,
            theme,
            bar_expanded.clone(),
        ))
        .child(left)
        .child(pill)
        .child(right);

    let window_layer = placement.window_layer;
    let hide_on_fullscreen = placement.hide_on_fullscreen;
    let fullscreen = placement.fullscreen;
    let mask_region = cx.memo(move || {
        Region::rect(
            0,
            0,
            bar_w.get().round().max(1.0) as u32,
            bar_h.get().round() as u32,
        )
        .radii(12.0, 12.0, 12.0, 12.0)
    });
    PanelWindow::new(o)
        .anchors(Edge::Top | Edge::Left)
        .width(move || bar_w.get().round().max(1.0) as u32)
        .margins(move || {
            Margins::new(
                0,
                0,
                0,
                ((output_w.get() - bar_w.get()) / 2.0).round().max(0.0) as i32,
            )
        })
        .height(move || bar_h.get().round().max(1.0) as u32)
        .layer(move || {
            let base = match window_layer.get() {
                crate::tabs::settings::WindowLayer::Overlay => Layer::Overlay,
                crate::tabs::settings::WindowLayer::Top => Layer::Top,
                crate::tabs::settings::WindowLayer::Bottom => Layer::Bottom,
            };
            if hide_on_fullscreen.get() && fullscreen.get() && base == Layer::Overlay {
                Layer::Top
            } else {
                base
            }
        })
        .exclusive_zone(move || {
            if bar_enabled.get() {
                bar_h.get() as i32
            } else {
                0
            }
        })
        .namespace("nalcove-bar")
        .keyboard_focus(move || KeyboardFocus::None)
        .mask(move || Some(mask_region.get()))
        .visible(move || bar_enabled.get())
        .style(TRANSPARENT)
        .child(content)
}
pub mod hub;
