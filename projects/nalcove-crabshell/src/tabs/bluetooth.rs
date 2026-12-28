//! Tab 13 — Bluetooth. Adapter power, scan, paired + available devices,
//! connect/disconnect/pair. Ported from `BluetoothTab.qml` using
//! `cx.bluetooth()` (BlueZ over D-Bus via crabshell-services). No
//! session-lock or screen-lock APIs.

use crate::icons::Icon;
use crate::shell::TabLayout;
use crate::tabs::run;
use crate::theme::*;
use crate::ui::{m3_card, m3_icon_fn};
use crabshell::prelude::*;

fn device_icon(name: &str) -> Icon {
    let n = name.to_lowercase();
    if n.contains("headphone")
        || n.contains("buds")
        || n.contains("pod")
        || n.contains("wh-")
        || n.contains("wf-")
    {
        Icon::Headphones
    } else if n.contains("controller")
        || n.contains("gamepad")
        || n.contains("xbox")
        || n.contains("dualsense")
    {
        Icon::Gamepad
    } else {
        Icon::Bluetooth
    }
}

fn device_subtitle(dev: &BluetoothDevice) -> String {
    if dev.connected {
        match dev.battery {
            Some(b) => format!("Connected · {b}%"),
            None => "Connected".to_string(),
        }
    } else if dev.paired {
        "Paired".to_string()
    } else {
        "Available".to_string()
    }
}

fn device_action(dev: &BluetoothDevice) -> &'static str {
    if dev.connected {
        "Disconnect"
    } else if dev.paired {
        "Connect"
    } else {
        "Pair"
    }
}

fn device_action_style(dev: &BluetoothDevice, theme: Memo<Theme>) -> Style {
    if dev.connected {
        Style::new()
            .height(26.0)
            .padding(0, 10)
            .radius(RADIUS_PILL)
            .background(theme.get().palette.surface_alt)
            .border(1.0, theme.get().palette.accent)
    } else {
        Style::new()
            .height(26.0)
            .padding(0, 10)
            .radius(RADIUS_PILL)
            .background(theme.get().palette.surface_alt)
            .border(1.0, theme.get().palette.border)
    }
}

fn device_row(
    dev: Memo<BluetoothDevice>,
    bluetooth: Bluetooth,
    theme: Memo<Theme>,
    card_content_w: f32,
) -> Row {
    let name = dev.get().name.clone();
    let dev_icon = device_icon(&name);

    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(move || {
            let connected = dev.get().connected;
            Style::new()
                .width(card_content_w)
                .height(46.0)
                .padding(0, 12)
                .radius(RADIUS_MD)
                .background(theme.get().palette.surface_alt)
                .border(
                    1.0,
                    if connected {
                        theme.get().palette.accent
                    } else {
                        theme.get().palette.border
                    },
                )
        })
        .child(
            Column::new()
                .style(Style::new().width(24.0).height(24.0))
                .align(Align::Center)
                .justify(Justify::Center)
                .child(m3_icon_fn(
                    move || dev_icon,
                    move || false,
                    move || {
                        let connected = dev.get().connected;
                        if connected {
                            theme.get().palette.accent
                        } else {
                            theme.get().palette.text_muted
                        }
                    },
                    13.0,
                )),
        )
        .child(
            Column::new()
                .align(Align::Start)
                .style(Style::new().grow(1.0))
                .gap(1)
                .child(
                    Text::new(name.clone()).elide(Elide::End).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_small()),
                    ),
                )
                .child(
                    Text::new(move || device_subtitle(&dev.get())).style(move || {
                        let connected = dev.get().connected;
                        Style::new()
                            .color(if connected {
                                theme.get().palette.accent
                            } else {
                                theme.get().palette.text_muted
                            })
                            .font(type_body_small())
                    }),
                ),
        )
        .child(
            Button::new(
                Text::new(move || device_action(&dev.get()).to_string()).style(move || {
                    let connected = dev.get().connected;
                    Style::new()
                        .color(if connected {
                            theme.get().palette.accent
                        } else {
                            theme.get().palette.text
                        })
                        .font(type_label_small())
                }),
            )
            .style(move || device_action_style(&dev.get(), theme))
            .cursor(CursorShape::Pointer)
            .on_click(move |_| {
                let dev = dev.get();
                if dev.connected {
                    bluetooth.disconnect(&dev.path);
                } else if dev.paired {
                    bluetooth.connect(&dev.path);
                } else {
                    bluetooth.pair(&dev.path);
                }
            }),
        )
}

fn device_card(
    devices: Memo<Vec<BluetoothDevice>>,
    title: &'static str,
    empty: &'static str,
    bluetooth: Bluetooth,
    theme: Memo<Theme>,
    card_w: f32,
    card_content_w: f32,
) -> Column {
    let bluetooth_rows = bluetooth.clone();
    m3_card(theme)
        .style(Style::new().width(card_w))
        .gap(SPACE_MD as u32)
        .child(
            Row::new()
                .align(Align::Center)
                .style(Style::new().width(card_content_w).height(20.0))
                .child(
                    Text::new(move || format!("{} ({})", title, devices.get().len())).style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_label_small()),
                    ),
                ),
        )
        .child(
            Column::new()
                .style(Style::new().width(card_content_w).grow(1.0))
                .child(
                    ScrollView::new(
                        Column::new()
                            .style(Style::new().width(card_content_w))
                            .gap(6)
                            .children_keyed(
                                move || devices.get(),
                                |d| d.path.clone(),
                                move |_cx, dev| {
                                    device_row(dev, bluetooth_rows.clone(), theme, card_content_w)
                                },
                            ),
                    )
                    .style(Style::new().width(card_content_w).grow(1.0))
                    .visible(move || !devices.get().is_empty()),
                )
                .child(
                    Column::new()
                        .style(Style::new().width(card_content_w).grow(1.0))
                        .align(Align::Center)
                        .justify(Justify::Center)
                        .child(
                            Text::new(empty).style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_body_small()),
                            ),
                        )
                        .visible(move || devices.get().is_empty()),
                ),
        )
}

pub fn bluetooth_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let card_w = (layout.content_width - PANE_GAP) / 2.0;
    let card_content_w = card_w - 2.0 * CARD_PADDING;
    let bluetooth = cx.bluetooth();
    let adapters = bluetooth.adapters();
    let adapter_path = cx.memo(move || {
        adapters
            .get()
            .first()
            .map(|a| a.path.clone())
            .unwrap_or_default()
    });
    let adapter_powered = cx.memo(move || adapters.get().first().is_some_and(|a| a.powered));
    let scanning = cx.memo(move || adapters.get().first().is_some_and(|a| a.discovering));
    let devices = bluetooth.devices();

    let paired = cx.memo(move || {
        devices.with(|list| {
            list.iter()
                .filter(|d| d.paired)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let available = cx.memo(move || {
        devices.with(|list| {
            list.iter()
                .filter(|d| !d.paired)
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    let power_click = {
        let bluetooth = bluetooth.clone();
        move |_: &Cx| {
            let path = adapter_path.get();
            if path.is_empty() {
                return;
            }
            let powered = adapter_powered.get();
            bluetooth.set_powered(&path, !powered);
        }
    };

    let scan_click = {
        let bluetooth = bluetooth.clone();
        move |_: &Cx| {
            let path = adapter_path.get();
            if path.is_empty() {
                return;
            }
            if scanning.get() {
                bluetooth.stop_discovery(&path);
            } else {
                bluetooth.start_discovery(&path);
            }
        }
    };

    let top_bar = Row::new()
        .gap(SPACE_SM as u32)
        .align(Align::Center)
        .style(Style::new().height(PILL_BTN_H).width(layout.content_width))
        .child(
            Button::new(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .child(m3_icon_fn(
                        move || Icon::Bluetooth,
                        move || false,
                        move || {
                            if adapter_powered.get() {
                                theme.get().palette.accent
                            } else {
                                theme.get().palette.text_muted
                            }
                        },
                        12.0,
                    ))
                    .child(
                        Text::new(move || {
                            if adapter_powered.get() {
                                "Bluetooth On".to_string()
                            } else {
                                "Bluetooth Off".to_string()
                            }
                        })
                        .style(move || {
                            Style::new()
                                .color(if adapter_powered.get() {
                                    theme.get().palette.text
                                } else {
                                    theme.get().palette.text_muted
                                })
                                .font(type_title_small())
                        }),
                    ),
            )
            .style(move || {
                Style::new()
                    .height(PILL_BTN_H)
                    .padding(0, 14)
                    .radius(RADIUS_SM)
                    .background(theme.get().palette.surface_alt)
                    .border(
                        1.0,
                        if adapter_powered.get() {
                            theme.get().palette.accent
                        } else {
                            theme.get().palette.border
                        },
                    )
                    .color(theme.get().palette.text)
            })
            .cursor(CursorShape::Pointer)
            .on_click(power_click),
        )
        .child(Spacer::new().style(Style::new().grow(1.0)))
        .child(
            Row::new()
                .gap(SPACE_SM as u32)
                .align(Align::Center)
                .child(
                    Button::new(
                        Row::new()
                            .gap(8)
                            .align(Align::Center)
                            .child(m3_icon_fn(
                                move || Icon::Refresh,
                                move || false,
                                move || {
                                    if scanning.get() {
                                        theme.get().palette.accent
                                    } else {
                                        theme.get().palette.text_muted
                                    }
                                },
                                11.0,
                            ))
                            .child(
                                Text::new(move || {
                                    if scanning.get() {
                                        "Scanning...".to_string()
                                    } else {
                                        "Scan".to_string()
                                    }
                                })
                                .style(move || {
                                    Style::new()
                                        .color(if scanning.get() {
                                            theme.get().palette.accent
                                        } else {
                                            theme.get().palette.text
                                        })
                                        .font(type_label_small())
                                }),
                            ),
                    )
                    .style(
                        Style::new()
                            .height(PILL_BTN_H)
                            .padding(0, 12)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(scan_click),
                )
                .child(
                    Button::new(m3_icon_fn(
                        move || Icon::Settings,
                        move || false,
                        move || theme.get().palette.text_muted,
                        12.0,
                    ))
                    .style(
                        Style::new()
                            .width(28.0)
                            .height(28.0)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text),
                    )
                    .hover_style(
                        Style::new()
                            .background(theme.get().palette.border)
                            .color(theme.get().palette.accent),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| run("blueman-manager", &[])),
                ),
        );

    let cards = Row::new()
        .gap(PANE_GAP as u32)
        .align(Align::Stretch)
        .style(Style::new().width(layout.content_width).grow(1.0))
        .child(device_card(
            paired,
            "Paired devices",
            "No paired Bluetooth devices",
            bluetooth.clone(),
            theme,
            card_w,
            card_content_w,
        ))
        .child(device_card(
            available,
            "Available nearby",
            "Click Scan to discover nearby devices",
            bluetooth.clone(),
            theme,
            card_w,
            card_content_w,
        ));

    Column::new()
        .gap(PANE_GAP as u32)
        .style(
            Style::new()
                .padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32)
                .padding_bottom(TAB_MARGIN_BOTTOM as u32)
                .width(layout.content_width)
                .height(layout.content_height)
                .color(theme.get().palette.text),
        )
        .child(top_bar)
        .child(cards)
}
