//! The full-width concave top bar (end-4 style), drawn as one continuous
//! tiny-skia path on top of the Material 3 tonal ladder in `theme.rs`.
//!
//! Geometry: the bar reuses the concave "vampire-ear" silhouette from
//! `shape.rs` — the ear crescents that connect the notch's body walls to the
//! monitor corners — stretched to the full output width, plus a concave dip
//! cut into the centre of the top edge directly above the clock. The dip's
//! cubic control points reuse the same 0.65/0.35 ratios as the ears in
//! `shape.rs::outer_path`, so the three curves read as one family.
//!
//! Layout (left to right, all inside the bar's 36px strip):
//!   * left   — active MPRIS track + niri workspace dots,
//!   * centre — clickable clock/date (opens a tray summary dropdown),
//!   * right  — system tray: battery %, Wi-Fi status, Bluetooth state.
//!
//! The bar is one translucent surface: translucency is native per-pixel
//! alpha (`Theme::notch_fill`), never a separate blur pass, matching the
//! notch chrome in `shape.rs`.

use crate::globals::AppearanceGlobals;
use crate::icons::Icon;
use crate::shell::WindowPlacement;
use crate::theme::{
    type_label_large, type_label_medium, type_label_small, Theme, FLARE, RADIUS_MD, RADIUS_PILL,
};
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;
use crabshell_ui::Gradient;

/// Bar strip height in logical pixels.
pub const BAR_H: f32 = 36.0;
/// Width of the concave dip cut into the top edge, centred above the clock.
const BAR_DIP_W: f32 = 180.0;
/// Depth of the dip at its lowest point.
const BAR_DIP_D: f32 = 7.0;
/// Bottom corner radius of the bar body.
const BAR_CORNER_R: f32 = 9.0;
/// Extra window height reserved for the clock dropdown while it is open.
const DROP_H: f32 = 132.0;

/// The bar silhouette, inset by `d` on every side (the specular-rim pass uses
/// `d = 1.0`, exactly like `shape.rs::outer_path_inset`).
///
/// Trace (clockwise): left ear apex (0,0) -> left ear curve -> left wall ->
/// bottom-left corner -> bottom edge -> bottom-right corner -> right wall ->
/// right ear curve -> top edge right-to-left with the centre dip -> close.
/// The ear cubics are the exact control-point vocabulary of
/// `shape.rs::outer_path` (controls at 65% of the horizontal span from the
/// apex and 35% of the vertical drop at the wall), and the dip reuses the
/// same ratios scaled to its own span.
fn bar_path(w: f32, h: f32, d: f32) -> Path {
    let mid = w / 2.0;
    let half = BAR_DIP_W / 2.0;
    let x0 = FLARE + d;
    let x1 = w - FLARE - d;
    let r = (BAR_CORNER_R - d).max(0.5);
    Path::new()
        // Left ear: screen corner (d, d) -> body wall (x0, FLARE + d).
        .move_to(Point::new(d, d))
        .cubic_to(
            Point::new(d + FLARE * 0.65, d),
            Point::new(x0, d + FLARE * 0.35),
            Point::new(x0, FLARE + d),
        )
        // Down the left wall to the bottom-left corner's left point.
        .line_to(Point::new(x0, h - r - d))
        // Bottom-left corner: left point (180°) -> bottom point (90°).
        .arc(Point::new(x0 + r, h - r - d), r, 180.0, -90.0)
        // Bottom edge, rightwards, to the bottom-right corner's bottom point.
        .line_to(Point::new(x1 - r, h - d))
        // Bottom-right corner: bottom point (90°) -> right point (0°).
        .arc(Point::new(x1 - r, h - r - d), r, 90.0, -90.0)
        // Up the right wall to the right ear's body-wall point.
        .line_to(Point::new(x1, FLARE + d))
        // Right ear: body wall (x1, FLARE + d) -> screen corner (w - d, d).
        .cubic_to(
            Point::new(x1, d + FLARE * 0.35),
            Point::new(w - d - FLARE * 0.65, d),
            Point::new(w - d, d),
        )
        // Top edge, right to left, up to the dip's right shoulder.
        .line_to(Point::new(mid + half, d))
        // Concave dip, right half: shoulder -> lowest point (mid, d + DIP).
        .cubic_to(
            Point::new(mid + half * 0.35, d),
            Point::new(mid, d + BAR_DIP_D * 0.35),
            Point::new(mid, d + BAR_DIP_D),
        )
        // Concave dip, left half: lowest point -> left shoulder.
        .cubic_to(
            Point::new(mid, d + BAR_DIP_D * 0.35),
            Point::new(mid - half * 0.35, d),
            Point::new(mid - half, d),
        )
        // Top edge, left to the left ear apex, then close along it.
        .line_to(Point::new(d, d))
        .close()
}

/// The bar `Canvas`: full output width, translucent M3 fill, glass sheen and
/// a 1px border stroke plus an inset specular rim, mirroring `shape.rs`'s
/// paint passes.
fn bar_canvas(w: Memo<f32>, theme: Memo<Theme>) -> Canvas {
    Canvas::new(move |pen| {
        let w = w.get();
        let theme = theme.get();

        let outer = bar_path(w, BAR_H, 0.0);
        pen.fill(&outer, theme.notch_fill());
        let sheen = Gradient::linear(
            180.0,
            Color::rgba(255, 255, 255, 20),
            Color::rgba(255, 255, 255, 0),
        )
        .stop(0.35, Color::rgba(255, 255, 255, 0));
        pen.fill(&outer, sheen);

        pen.stroke(&outer, &Stroke::new(1.0, theme.palette.border));
        let inner = bar_path(w, BAR_H, 1.0);
        pen.stroke(&inner, &Stroke::new(1.0, theme.specular_rim()));
    })
    .style(move || Style::new().width(w.get()).height(BAR_H).clip(true))
}

/// Battery percentage glyph for the tray and the dropdown.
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

/// Builds the concave bar `PanelWindow` for one output. `enabled` is the
/// config-backed visibility signal (Settings > General > Concave bar);
/// `menu` is the shared clock-dropdown state, also exposed over IPC as
/// `crabshell ipc bar open|close|toggle` (registered by the caller).
pub fn window(
    cx: &Cx,
    o: &Output,
    placement: WindowPlacement,
    globals: AppearanceGlobals,
    enabled: Signal<bool>,
    menu: Signal<bool>,
) -> PanelWindow {
    // Output width, so the bar spans the full monitor and the canvas can be
    // sized exactly (same lookup the notch uses to centre itself).
    let output_name = o.name();
    let outputs = cx.outputs();
    let output_w_name = output_name.clone();
    let w = cx.memo(move || {
        outputs.with(|all| {
            all.iter()
                .find(|info| info.name == output_w_name)
                .map(|info| info.width as f32)
                .unwrap_or(1920.0)
        })
    });

    let theme = globals.current_theme.clone();
    let canvas = bar_canvas(w.clone(), theme.clone());

    // ---- Left segment: active media + workspace dots ---------------------
    let g = globals.clone();
    let media_text = cx.memo(move || {
        let title = g.signals.media_title.get();
        let artist = g.signals.media_artist.get();
        if artist.is_empty() {
            title
        } else {
            format!("{title} — {artist}")
        }
    });
    let media_active = cx.memo(move || !g.signals.media_title.get().is_empty());
    let media_icon = m3_icon_fn(
        move || Icon::Media,
        move || media_active.get(),
        move || theme.get().primary(),
        15.0,
    );
    let media_label = Text::new(move || media_text.get())
        .ellipsis(true)
        .style(move || {
            Style::new()
                .font(type_label_medium())
                .color(theme.get().palette.text)
        });

    // Workspace dots: one per niri workspace on this output, keyed by id.
    let niri = cx.niri();
    let workspaces = niri.workspaces();
    let dots = Row::new().gap(6).align(Align::Center).children_keyed(
        move || {
            workspaces.with(|list| {
                list.iter()
                    .filter(|ws| ws.output.as_deref() == Some(output_name.as_str()))
                    // (output_name kept alive for this closure only)
                    .cloned()
                    .collect::<Vec<_>>()
            })
        },
        |ws: &NiriWorkspace| ws.id,
        move |_cx: &Cx, ws: Memo<NiriWorkspace>| {
            let niri_click = niri.clone();
            let ws_style = ws.clone();
            let ws_click = ws.clone();
            let theme_dot = theme.clone();
            Button::new(
                Spacer::new().style(move || {
                    let ws = ws_style.get();
                    let t = theme_dot.get();
                    let focused = ws.is_focused;
                    Style::new()
                        .width(9.0)
                        .height(9.0)
                        .radius(4.5)
                        .background(if focused {
                            t.primary()
                        } else {
                            t.outline_variant()
                        })
                }),
            )
            .hover_style(Style::new().radius(999.0))
            .cursor(CursorShape::Pointer)
            .on_click(move |_cx| {
                let id = ws_click.get().id;
                niri_click.focus_workspace(id);
            })
        },
    );

    let left = Row::new()
        .gap(10)
        .align(Align::Center)
        .child(media_icon)
        .child(media_label)
        .child(dots);

    // ---- Centre segment: clickable clock/date -----------------------------
    let clock_date = globals.signals.clock_date.clone();
    let clock = Button::new(
        Row::new()
            .padding(4, 10)
            .child(
                Text::new(move || clock_date.get()).style(move || {
                    Style::new()
                        .font(type_label_large())
                        .color(theme.get().on_surface())
                }),
            ),
    )
    .hover_style(move || {
        Style::new()
            .background(theme.get().surface_container_high())
            .radius(RADIUS_PILL)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_cx| menu.set(!menu.get()));

    // ---- Right segment: system tray ---------------------------------------
    let battery = globals.signals.battery.clone();
    let battery_icon_widget = m3_icon_fn(
        move || {
            let (pct, charging) = battery.get();
            battery_icon(pct, charging)
        },
        move || battery.get().1,
        move || {
            let t = theme.get();
            let (pct, _) = battery.get();
            if pct <= 15 {
                t.palette.danger
            } else {
                t.on_surface_variant()
            }
        },
        15.0,
    );
    let battery_label = Text::new(move || format!("{}%", battery.get().0)).style(move || {
        Style::new()
            .font(type_label_medium())
            .color(theme.get().on_surface_variant())
    });

    let network = globals.signals.network.clone();
    let network_connected = cx.memo(move || {
        let status = network.get();
        !status.starts_with("No") && !status.starts_with("Wi-Fi Off")
    });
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
        15.0,
    );

    let bluetooth = globals.signals.bluetooth.clone();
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
        15.0,
    );

    let tray = Row::new()
        .gap(12)
        .align(Align::Center)
        .child(battery_icon_widget)
        .child(battery_label)
        .child(network_icon)
        .child(bluetooth_icon);

    // True-centred clock: an overlay row above the left/right row (the
    // equal-grow trick is only centred when both sides weigh the same).
    let content = Stack::new()
        .child(
            Row::new()
                .align(Align::Center)
                .padding(0, 14)
                .style(move || Style::new().width(w.get()).height(BAR_H))
                .child(left)
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(tray),
        )
        .child(
            Row::new()
                .justify(Justify::Center)
                .align(Align::Center)
                .style(move || Style::new().width(w.get()).height(BAR_H))
                .child(clock),
        );

    // ---- Clock dropdown: tray summary, opened by clicking the clock -------
    let drop_battery = globals.signals.battery.clone();
    let drop_network = globals.signals.network.clone();
    let drop_bluetooth = globals.signals.bluetooth.clone();
    let drop_w = w.clone();
    let drop_theme = theme.clone();
    let dropdown = move |_cx: &Cx| {
        let battery_row = {
            let theme_row = drop_theme.clone();
            let drop_battery = drop_battery.clone();
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(
                    m3_icon_fn(
                        move || {
                            let (pct, charging) = drop_battery.get();
                            battery_icon(pct, charging)
                        },
                        move || drop_battery.get().1,
                        move || theme_row.get().on_surface_variant(),
                        14.0,
                    ),
                )
                .child(Text::new(move || {
                    let (pct, charging) = drop_battery.get();
                    if charging {
                        format!("Battery {pct}% · charging")
                    } else {
                        format!("Battery {pct}%")
                    }
                })
                .style(move || {
                    Style::new()
                        .font(type_label_medium())
                        .color(theme_row.get().palette.text)
                }))
        };
        let network_row = {
            let theme_row = drop_theme.clone();
            let drop_network = drop_network.clone();
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(m3_icon_fn(
                    move || Icon::Network,
                    || true,
                    move || theme_row.get().on_surface_variant(),
                    14.0,
                ))
                .child(
                    Text::new(move || format!("Network · {}", drop_network.get()))
                        .style(move || {
                            Style::new()
                                .font(type_label_medium())
                                .color(theme_row.get().palette.text)
                        }),
                )
        };
        let bluetooth_row = {
            let theme_row = drop_theme.clone();
            let drop_bluetooth = drop_bluetooth.clone();
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(m3_icon_fn(
                    move || Icon::Bluetooth,
                    move || drop_bluetooth.get(),
                    move || theme_row.get().on_surface_variant(),
                    14.0,
                ))
                .child(Text::new(move || {
                    if drop_bluetooth.get() {
                        "Bluetooth · on".to_string()
                    } else {
                        "Bluetooth · off".to_string()
                    }
                })
                .style(move || {
                    Style::new()
                        .font(type_label_medium())
                        .color(theme_row.get().palette.text)
                }))
        };
        let hint = Text::new("Click the clock to close")
            .style(move || {
                Style::new()
                    .font(type_label_small())
                    .color(theme.get().on_surface_variant())
            });
        let theme_card = drop_theme.clone();
        Row::new()
            .justify(Justify::Center)
            .style(move || Style::new().width(drop_w.get()).top(BAR_H + 4.0))
            .child(
                Column::new()
                    .gap(6)
                    .padding(12, 14)
                    .style(move || {
                        let t = theme_card.get();
                        Style::new()
                            .background(t.card_fill())
                            .border(1.0, t.outline_variant())
                            .radius(RADIUS_MD)
                    })
                    .child(battery_row)
                    .child(network_row)
                    .child(bluetooth_row)
                    .child(hint),
            )
    };

    PanelWindow::new(o)
        .anchors(Edge::Top | Edge::Left | Edge::Right)
        .height(move || (BAR_H + if menu.get() { DROP_H + 8.0 } else { 0.0 }) as u32)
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
                .child(canvas)
                .child(content)
                .child_when(move || menu.get(), dropdown),
        )
}
