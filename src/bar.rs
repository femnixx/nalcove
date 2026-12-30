//! The concave top bar: floating Material Design 3 islands over the open
//! desktop, end-4 style.
//!
//! Geometry: a translucent concave "vampire-ear" backing silhouette (the same
//! ear cubics as `shape.rs::outer_path`, stretched to the full output width,
//! plus a concave dip centred above the clock island) is stroked as a faint
//! border with a very low-alpha glass fill. The visible chrome is three
//! detached pill "islands" floating in the transparent gaps:
//!
//!   * left   — fixed-slot workspace pills (the active workspace expands into
//!     a wider pill in place), an optional media badge, the active window
//!     label, and an opt-in taskbar-switcher pill;
//!   * centre — the clock/date anchor; clicking opens the M3 overview panel;
//!   * right  — the unified status cluster (battery, volume, network,
//!     Bluetooth); clicking opens the same overview panel.
//!
//! Every spacing, radius, colour and shadow derives from `theme.rs` (the M3
//! tonal ladder), `notch_opacity` and the live output width — nothing is
//! hardcoded per app, workspace or monitor.

use std::process::Command;

use crate::globals::AppearanceGlobals;
use crate::icons::Icon;
use crate::shell::WindowPlacement;
use crate::theme::{
    RADIUS_LG, RADIUS_MD, RADIUS_PILL, Theme, type_label_large, type_label_medium, type_label_small,
};
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;
use crabshell_ui::Gradient;

/// Bar strip height in logical pixels.
pub const BAR_H: f32 = 36.0;
/// Island height; the vertical breathing room around it is derived.
const ISLAND_H: f32 = 26.0;
/// Fixed slot width per workspace pill; the active pill expands past its slot
/// without reflowing siblings (absolute placement inside a Stack).
const WS_SLOT_W: f32 = 24.0;
/// Extra width the active workspace pill grows into (centred on its slot).
const WS_ACTIVE_EXTRA: f32 = 16.0;
/// Height reserved for the overview panel while it is open.
const OVERVIEW_DROP_H: f32 = 250.0;
/// Overview panel width bounds, derived from the output width in between.
const OVERVIEW_W_MIN: f32 = 320.0;
const OVERVIEW_W_MAX: f32 = 460.0;

/// The concave backing silhouette, inset by `d` on every side. The ear cubics
/// reuse the exact control-point vocabulary of `shape.rs::outer_path`
/// (controls at 65% of the horizontal span and 35% of the vertical drop), and
/// the centre dip reuses the same ratios scaled to its own span, so the ears
/// and the dip read as one curve family.
fn bar_path(w: f32, h: f32, d: f32) -> Path {
    let dip_w = (w * 0.16).min(220.0);
    let dip_d = 7.0;
    let mid = w / 2.0;
    let half = dip_w / 2.0;
    let x0 = 12.0 + d;
    let x1 = w - 12.0 - d;
    let r = (9.0 - d).max(0.5);
    Path::new()
        // Left ear: screen corner -> body wall.
        .move_to(Point::new(d, d))
        .cubic_to(
            Point::new(d + 12.0 * 0.65, d),
            Point::new(x0, d + 12.0 * 0.35),
            Point::new(x0, 12.0 + d),
        )
        .line_to(Point::new(x0, h - r - d))
        .arc(Point::new(x0 + r, h - r - d), r, 180.0, -90.0)
        .line_to(Point::new(x1 - r, h - d))
        .arc(Point::new(x1 - r, h - r - d), r, 90.0, -90.0)
        .line_to(Point::new(x1, 12.0 + d))
        .cubic_to(
            Point::new(x1, d + 12.0 * 0.35),
            Point::new(w - d - 12.0 * 0.65, d),
            Point::new(w - d, d),
        )
        // Top edge, right to left, into the centre dip.
        .line_to(Point::new(mid + half, d))
        .cubic_to(
            Point::new(mid + half * 0.35, d),
            Point::new(mid, d + dip_d * 0.35),
            Point::new(mid, d + dip_d),
        )
        .cubic_to(
            Point::new(mid, d + dip_d * 0.35),
            Point::new(mid - half * 0.35, d),
            Point::new(mid - half, d),
        )
        .line_to(Point::new(d, d))
        .close()
}

/// The concave backing `Canvas`: a whisper of the notch silhouette — faint
/// glass fill, 1px outline border and specular rim — so the islands float in
/// open space while the branch's concave identity stays visible.
fn backing_canvas(w: Memo<f32>, theme: Memo<Theme>) -> Canvas {
    Canvas::new(move |pen| {
        let w = w.get();
        let theme = theme.get();
        let outer = bar_path(w, BAR_H, 0.0);
        let glass = crate::theme::with_alpha(theme.surface_container(), (0.32 * 255.0) as u8);
        pen.fill(&outer, glass);
        let sheen = Gradient::linear(
            180.0,
            Color::rgba(255, 255, 255, 12),
            Color::rgba(255, 255, 255, 0),
        )
        .stop(0.35, Color::rgba(255, 255, 255, 0));
        pen.fill(&outer, sheen);
        pen.stroke(&outer, &Stroke::new(1.0, theme.outline_variant()));
        let inner = bar_path(w, BAR_H, 1.0);
        pen.stroke(&inner, &Stroke::new(1.0, theme.specular_rim()));
    })
    .style(move || Style::new().width(w.get()).height(BAR_H).clip(true))
}

/// The shared island pill style: tonal `surface_container_high` at the
/// configured opacity, a low-alpha `outline_variant` border, a full corner
/// radius and a soft elevation shadow — all derived from the theme, never
/// hardcoded.
fn island_style(t: &Theme) -> Style {
    Style::new()
        .background(t.card_fill())
        .border(1.0, crate::theme::with_alpha(t.outline_variant(), 70))
        .radius(RADIUS_PILL)
        .shadow(Shadow::new(0.0, 2.0, 10.0, t.shadow(0.31)))
}

fn island_hover(t: &Theme) -> Style {
    Style::new()
        .background(t.surface_container_highest())
        .border(1.0, crate::theme::with_alpha(t.outline(), 110))
        .radius(RADIUS_PILL)
        .shadow(Shadow::new(0.0, 3.0, 14.0, t.shadow(0.38)))
}

/// Battery percentage glyph.
fn battery_icon(pct: u32, charging: bool) -> Icon {
    if charging {
        Icon::BatteryChargingFull
    } else if pct >= 90 {
        Icon::BatteryFull
    } else if pct >= 65 {
        Icon::BatteryThreeQuarter
    } else if pct >= 40 {
        Icon::BatteryHalf
    } else if pct >= 15 {
        Icon::BatteryQuarter
    } else {
        Icon::BatteryEmpty
    }
}

fn volume_icon(percent: f32) -> Icon {
    if percent <= 1.0 {
        Icon::VolumeMute
    } else if percent < 40.0 {
        Icon::VolumeLow
    } else {
        Icon::VolumeHigh
    }
}

/// One quick tile in the overview panel: an M3 tonal button (icon over
/// label), themed from the tonal ladder.
fn overview_tile(
    icon: Icon,
    label: &'static str,
    theme: Memo<Theme>,
    on_click: impl Fn(&Cx) + 'static,
) -> Button {
    let tile_theme = theme.clone();
    Button::new(
        Column::new()
            .gap(4)
            .align(Align::Center)
            .justify(Justify::Center)
            .padding(8, 6)
            .child(m3_icon_fn(
                move || icon,
                || false,
                move || tile_theme.get().on_secondary_container(),
                18.0,
            ))
            .child(Text::new(label).style(move || {
                Style::new()
                    .font(type_label_small())
                    .color(tile_theme.get().on_secondary_container())
            })),
    )
    .hover_style(move || {
        let t = tile_theme.get();
        Style::new()
            .background(t.primary_container())
            .radius(RADIUS_MD)
    })
    .cursor(CursorShape::Pointer)
    .on_click(on_click)
}

/// Builds the concave floating-island bar `PanelWindow` for one output.
/// `enabled` is the config-backed visibility signal; `menu` is the shared
/// overview state (also exposed over IPC as `crabshell ipc bar open|close|toggle`,
/// registered by the caller); `hub` opens the notch hub; `clock_24h`,
/// `compact` and `switcher` are the opt-in config signals.
pub fn window(
    cx: &Cx,
    o: &Output,
    placement: WindowPlacement,
    globals: AppearanceGlobals,
    enabled: Signal<bool>,
    menu: Signal<bool>,
    hub: Signal<bool>,
    clock_24h: Signal<bool>,
    compact: Signal<bool>,
    switcher: Signal<bool>,
) -> PanelWindow {
    // Output width, so the bar spans the full monitor and every derived size
    // (island caps, overview width, dip width) scales with it.
    let output_name = o.name();
    let outputs = cx.outputs();
    let output_w_name = output_name.clone();
    // Each memo/closure needs its own owned copy of the output name.
    let output_ws_count = output_name.clone();
    let output_ws_filter = output_name.clone();
    let w = cx.memo(move || {
        outputs.with(|all| {
            all.iter()
                .find(|info| info.name == output_w_name)
                .map(|info| info.width as f32)
                .unwrap_or(1920.0)
        })
    });

    let theme = globals.current_theme.clone();
    let backing = backing_canvas(w.clone(), theme.clone());

    // ---- Left island cluster ----------------------------------------------
    // Workspace pills: fixed slots, active expands in place.
    let niri = cx.niri();
    // Niri is not Copy: every closure that uses it gets its own clone.
    let niri_ws_click = niri.clone();
    let niri_label = niri.clone();
    let niri_switch = niri.clone();
    let niri_focus_item = niri.clone();
    let workspaces = niri.workspaces();
    let ws_count = cx.memo(move || {
        workspaces.with(|list| {
            list.iter()
                .filter(|ws| ws.output.as_deref() == Some(output_ws_count.as_str()))
                .count()
        })
    });
    let ws_slots = Stack::new().style(move || {
        Style::new()
            .width(ws_count.get() as f32 * WS_SLOT_W)
            .height(BAR_H)
    });
    let ws_slots = ws_slots.children_keyed(
        move || {
            let mut list: Vec<_> = workspaces.with(|all| {
                all.iter()
                    .filter(|ws| ws.output.as_deref() == Some(output_ws_filter.as_str()))
                    .cloned()
                    .collect()
            });
            list.sort_by_key(|ws| ws.idx);
            list
        },
        |ws: &NiriWorkspace| ws.id,
        move |_cx: &Cx, ws: Memo<NiriWorkspace>| {
            let niri_click = niri_ws_click.clone();
            let ws_style = ws.clone();
            let ws_click = ws.clone();
            let theme_dot = theme.clone();
            // Fixed-slot placement: the inactive dot sits centred in its slot;
            // the active pill grows past the slot edges without moving any
            // sibling, so switching workspaces never reflows the cluster.
            let slot = (ws_style.get().idx.saturating_sub(1)) as f32 * WS_SLOT_W;
            Button::new(
                Row::new()
                    .justify(Justify::Center)
                    .align(Align::Center)
                    .child(
                        Text::new(move || ws_style.get().idx.to_string()).style(move || {
                            Style::new()
                                .font(type_label_small())
                                .color(theme_dot.get().on_primary_container())
                        }),
                    ),
            )
            .style(move || {
                let ws = ws_style.get();
                let t = theme_dot.get();
                let active = ws.is_focused;
                let width = if active {
                    WS_SLOT_W + WS_ACTIVE_EXTRA
                } else {
                    8.0
                };
                let left = slot + (WS_SLOT_W - width) / 2.0;
                Style::new()
                    .left(left)
                    .top((BAR_H - ISLAND_H) / 2.0)
                    .width(width)
                    .height(ISLAND_H)
                    .radius(RADIUS_PILL)
                    .background(if active {
                        t.primary_container()
                    } else {
                        Color::rgba(0, 0, 0, 0)
                    })
                    .border(
                        if active { 1.0 } else { 0.0 },
                        crate::theme::with_alpha(t.outline_variant(), 90),
                    )
            })
            .hover_style(move || {
                let t = theme_dot.get();
                Style::new()
                    .radius(RADIUS_PILL)
                    .background(crate::theme::with_alpha(t.outline_variant(), 120))
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_cx| {
                let id = ws_click.get().id;
                niri_click.focus_workspace(id);
            })
        },
    );

    // Media badge: its own optional pill, never fused to the window title.
    let media_title = globals.signals.media_title.clone();
    let media_artist = globals.signals.media_artist.clone();
    let media_active = cx.memo(move || !media_title.get().is_empty());
    let media_w = w.clone();
    let media_compact = compact.clone();
    let media_hub = hub.clone();
    let media_pill = Button::new(
        Row::new()
            .gap(6)
            .align(Align::Center)
            .padding(0, 10)
            .child(m3_icon_fn(
                move || Icon::Media,
                move || media_active.get(),
                move || {
                    let t = theme.get();
                    if media_active.get() {
                        t.primary()
                    } else {
                        t.on_surface_variant()
                    }
                },
                14.0,
            ))
            .child(
                Text::new(move || {
                    let title = media_title.get();
                    let artist = media_artist.get();
                    if artist.is_empty() {
                        title
                    } else {
                        format!("{title} — {artist}")
                    }
                })
                .ellipsis(true)
                .style(move || {
                    Style::new()
                        .font(type_label_medium())
                        .color(theme.get().palette.text)
                }),
            ),
    )
    .visible(move || media_active.get())
    .style(move || {
        let t = theme.get();
        let cap = if media_compact.get() {
            media_w.get() * 0.12
        } else {
            media_w.get() * 0.26
        };
        island_style(&t).width(cap).height(ISLAND_H)
    })
    .hover_style(move || island_hover(&theme.get()))
    .cursor(CursorShape::Pointer)
    .on_click(move |_cx| media_hub.set(true));

    // Active window label: ellipsised against the available width, with a
    // compact mode so noisy titles/badges never overflow the island.
    let window_title = cx.memo(move || {
        niri_label.windows().with(|list| {
            list.iter()
                .find(|wn| wn.is_focused)
                .and_then(|wn| wn.title.clone())
                .filter(|title| !title.is_empty())
        })
    });
    let title_w = w.clone();
    let title_compact = compact.clone();
    let title_pill = Button::new(
        Row::new().align(Align::Center).padding(0, 10).child(
            Text::new(move || window_title.get().unwrap_or_default())
                .ellipsis(true)
                .style(move || {
                    Style::new()
                        .font(type_label_medium())
                        .color(theme.get().on_surface())
                }),
        ),
    )
    .visible(move || window_title.get().is_some())
    .style(move || {
        let t = theme.get();
        let cap = if title_compact.get() {
            title_w.get() * 0.14
        } else {
            title_w.get() * 0.30
        };
        island_style(&t).width(cap).height(ISLAND_H)
    })
    .hover_style(move || island_hover(&theme.get()))
    .cursor(CursorShape::Pointer);

    // Opt-in taskbar switcher pill: open windows on the focused workspace,
    // click to focus.
    let switcher_windows = cx.memo(move || {
        niri_switch.windows().with(|list| {
            let focused_ws = niri_switch
                .workspaces()
                .with(|ws| ws.iter().find(|ws| ws.is_focused).map(|ws| ws.id));
            list.iter()
                .filter(|wn| {
                    focused_ws.is_some() && wn.workspace_id == focused_ws && !wn.is_focused
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let switcher_count = switcher_windows.clone();
    let switcher_pill = Row::new()
        .gap(4)
        .align(Align::Center)
        .padding(0, 8)
        .children_keyed(
            move || {
                let compact = compact.get();
                let list: Vec<_> = switcher_count
                    .with(|list| list.iter().cloned().collect::<Vec<NiriWindow>>())
                    .into_iter()
                    .filter(|_| switcher.get())
                    .take(if compact { 4 } else { 10 })
                    .collect();
                list
            },
            |wn: &NiriWindow| wn.id,
            move |_cx: &Cx, wn: Memo<NiriWindow>| {
                let niri_focus = niri_focus_item.clone();
                let wn_click = wn.clone();
                let theme_item = theme.clone();
                let compact_item = compact.clone();
                let title_item = wn.clone();
                Button::new(
                    Text::new(move || {
                        let title = title_item.get().title.unwrap_or_default();
                        if compact_item.get() && title.chars().count() > 18 {
                            format!("{}…", title.chars().take(18).collect::<String>())
                        } else {
                            title
                        }
                    })
                    .style(move || {
                        Style::new()
                            .font(type_label_small())
                            .color(theme_item.get().on_surface_variant())
                    }),
                )
                .style(move || {
                    let t = theme_item.get();
                    Style::new()
                        .radius(RADIUS_PILL)
                        .background(crate::theme::with_alpha(t.outline_variant(), 80))
                        .padding(2, 6)
                })
                .hover_style(move || {
                    let t = theme_item.get();
                    Style::new()
                        .radius(RADIUS_PILL)
                        .background(crate::theme::with_alpha(t.primary(), 90))
                })
                .cursor(CursorShape::Pointer)
                .on_click(move |_cx| {
                    let id = wn_click.get().id;
                    niri_focus.focus_window(id);
                })
            },
        )
        .visible(move || switcher.get());

    let left_cluster = Row::new()
        .gap(10)
        .align(Align::Center)
        .child(ws_slots)
        .child(media_pill)
        .child(title_pill)
        .child(switcher_pill);

    // ---- Centre island: the clock/date anchor -----------------------------
    let clock = cx.clock(Precision::Minute);
    let time_24h = clock_24h.clone();
    let time_text = cx.memo(move || {
        clock.with(|c| {
            c.strftime(if time_24h.get() { "%H:%M" } else { "%-I:%M %p" })
                .to_string()
        })
    });
    let date_text = cx.memo(move || clock.with(|c| c.strftime("%a, %-d %b").to_string()));

    let clock_menu = menu.clone();
    let center_island = Stack::new()
        .style(move || Style::new().width(w.get()).height(BAR_H))
        .child(
            Row::new()
                .justify(Justify::Center)
                .align(Align::Center)
                .child(
                    Button::new(
                        Row::new()
                            .gap(8)
                            .align(Align::Center)
                            .padding(0, 14)
                            .child(Text::new(move || time_text.get()).style(move || {
                                Style::new()
                                    .font(type_label_large())
                                    .color(theme.get().on_surface())
                            }))
                            .child(Text::new(move || date_text.get()).style(move || {
                                Style::new()
                                    .font(type_label_small())
                                    .color(theme.get().on_surface_variant())
                            })),
                    )
                    .style(move || {
                        let t = theme.get();
                        island_style(&t).height(ISLAND_H)
                    })
                    .hover_style(move || island_hover(&theme.get()))
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_cx| clock_menu.set(!clock_menu.get())),
                ),
        );

    // ---- Right island: the unified status cluster --------------------------
    let battery = globals.signals.battery.clone();
    let volume = globals.signals.volume.clone();
    let network = globals.signals.network.clone();
    let bluetooth = globals.signals.bluetooth.clone();
    let network_connected = cx.memo(move || {
        let status = network.get();
        !status.starts_with("No") && !status.starts_with("Wi-Fi Off")
    });
    let battery_pair = Row::new().gap(3).align(Align::Center).child(m3_icon_fn(
        move || {
            let (pct, charging) = battery.get();
            battery_icon(pct, charging)
        },
        move || battery.get().1,
        move || {
            let t = theme.get();
            let (pct, charging) = battery.get();
            if charging {
                t.palette.success
            } else if pct <= 15 {
                t.palette.danger
            } else {
                t.on_surface_variant()
            }
        },
        14.0,
    ));
    let battery_pair = battery_pair.child(
        Text::new(move || format!("{}%", battery.get().0)).style(move || {
            Style::new()
                .font(type_label_medium())
                .color(theme.get().on_surface_variant())
        }),
    );
    let volume_icon_widget = m3_icon_fn(
        move || volume_icon(volume.get()),
        || false,
        move || theme.get().on_surface_variant(),
        14.0,
    );
    let network_icon = m3_icon_fn(
        move || Icon::Network,
        move || network_connected.get(),
        move || {
            let t = theme.get();
            if network_connected.get() {
                t.primary()
            } else {
                t.on_surface_variant()
            }
        },
        14.0,
    );
    let bluetooth_icon = m3_icon_fn(
        move || Icon::Bluetooth,
        move || bluetooth.get(),
        move || {
            let t = theme.get();
            if bluetooth.get() {
                t.primary()
            } else {
                t.on_surface_variant()
            }
        },
        14.0,
    );
    let status_menu = menu.clone();
    let right_island = Stack::new()
        .style(move || Style::new().width(w.get()).height(BAR_H))
        .child(
            Row::new()
                .justify(Justify::End)
                .align(Align::Center)
                .padding(0, 14)
                .child(
                    Button::new(
                        Row::new()
                            .gap(12)
                            .align(Align::Center)
                            .padding(0, 12)
                            // Paired readouts share a tight internal gap;
                            // distinct indicators are separated by the wider
                            // token-driven row gap.
                            .child(battery_pair)
                            .child(volume_icon_widget)
                            .child(network_icon)
                            .child(bluetooth_icon),
                    )
                    .style(move || {
                        let t = theme.get();
                        island_style(&t).height(ISLAND_H)
                    })
                    .hover_style(move || island_hover(&theme.get()))
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_cx| status_menu.set(!status_menu.get())),
                ),
        );

    // ---- M3 overview panel (Noctalia-style), opened from centre/right ------
    let overview = {
        let ov_theme = theme.clone();
        let ov_w = w.clone();
        let ov_menu = menu.clone();
        let ov_hub = hub.clone();
        let ov_locked = globals.signals.locked.clone();
        let ov_battery = battery.clone();
        let ov_volume = volume.clone();
        let ov_network = network.clone();
        let ov_bluetooth = bluetooth.clone();
        let ov_clock = clock.clone();
        move |_cx: &Cx| {
            let date_full = ov_clock.with(|c| c.strftime("%A, %-d %B %Y").to_string());
            let tiles = Row::new()
                .gap(8)
                .align(Align::Center)
                .justify(Justify::Center)
                .child(overview_tile(
                    Icon::Apps,
                    "Hub",
                    ov_theme.clone(),
                    move |cx| {
                        ov_hub.set(true);
                        ov_menu.set(false);
                        let _ = cx;
                    },
                ))
                .child(overview_tile(
                    Icon::Lock,
                    "Lock",
                    ov_theme.clone(),
                    move |_| ov_locked.update(|value| *value = !*value),
                ))
                .child(overview_tile(
                    Icon::Suspend,
                    "Suspend",
                    ov_theme.clone(),
                    move |_| {
                        let _ = Command::new("systemctl").args(["suspend"]).spawn();
                    },
                ))
                .child(overview_tile(
                    Icon::Reboot,
                    "Reboot",
                    ov_theme.clone(),
                    move |_| {
                        let _ = Command::new("systemctl").args(["reboot"]).spawn();
                    },
                ))
                .child(overview_tile(
                    Icon::Shutdown,
                    "Shutdown",
                    ov_theme.clone(),
                    move |_| {
                        let _ = Command::new("systemctl").args(["poweroff"]).spawn();
                    },
                ))
                .child(overview_tile(
                    Icon::Logout,
                    "Quit",
                    ov_theme.clone(),
                    move |_| {
                        let _ = Command::new("niri").args(["msg", "action", "quit"]).spawn();
                    },
                ));
            let status_line = {
                let (pct, charging) = ov_battery.get();
                let charging_text = if charging { " · charging" } else { "" };
                format!(
                    "Battery {pct}%{charging_text} · Volume {:.0}% · {} · Bluetooth {}",
                    ov_volume.get(),
                    ov_network.get(),
                    if ov_bluetooth.get() { "on" } else { "off" },
                )
            };
            Stack::new()
                .style(move || {
                    // Derive the panel width from the output width, clamped
                    // to readable bounds.
                    Style::new()
                        .width((ov_w.get() * 0.24).clamp(OVERVIEW_W_MIN, OVERVIEW_W_MAX))
                        .top(BAR_H + 6.0)
                })
                .child(
                    Row::new().justify(Justify::Center).child(
                        Column::new()
                            .gap(10)
                            .padding(14, 16)
                            .style(move || {
                                let t = ov_theme.get();
                                Style::new()
                                    .background(t.surface_container())
                                    .border(1.0, crate::theme::with_alpha(t.outline_variant(), 110))
                                    .radius(RADIUS_LG)
                                    .shadow(Shadow::new(0.0, 6.0, 24.0, t.shadow(0.43)))
                            })
                            .child(
                                Column::new()
                                    .gap(2)
                                    .child(Text::new(date_full.clone()).style(move || {
                                        Style::new()
                                            .font(type_label_large())
                                            .color(ov_theme.get().on_surface())
                                    }))
                                    .child(Text::new(status_line.clone()).style(move || {
                                        Style::new()
                                            .font(type_label_small())
                                            .color(ov_theme.get().on_surface_variant())
                                    })),
                            )
                            .child(tiles),
                    ),
                )
        }
    };

    // "Blurry background" (theme.blur) is intentionally not a compositor blur
    // hint here either: Niri blurs only what is behind a layer surface, so the
    // bar would smear the wallpaper rather than the windows below it. The bar's
    // backing canvas is already translucent, so the real desktop shows through
    // via native alpha (see theme::shell_opacity).
    PanelWindow::new(o)
        .anchors(Edge::Top | Edge::Left | Edge::Right)
        .height(move || {
            (BAR_H
                + if menu.get() {
                    OVERVIEW_DROP_H + 8.0
                } else {
                    0.0
                }) as u32
        })
        .layer(Layer::Overlay)
        .exclusive_zone(BAR_H as i32)
        .margins(move || Margins {
            top: placement.top_margin_px.get(),
            ..Default::default()
        })
        .namespace("nalcove-bar")
        .keyboard_focus(KeyboardFocus::None)
        .visible(move || enabled.get())
        .child(
            Stack::new()
                .child(backing)
                .child(
                    Row::new()
                        .justify(Justify::SpaceBetween)
                        .align(Align::Center)
                        .padding(0, 14)
                        .style(move || Style::new().width(w.get()).height(BAR_H))
                        .child(left_cluster),
                )
                .child(center_island)
                .child(right_island)
                .child_when(move || menu.get(), overview),
        )
}
