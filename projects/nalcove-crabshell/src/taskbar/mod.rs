//! Dedicated Material 3 bottom taskbar (`ShellMode::Taskbar`).
//!
//! Three floating telemetry/launcher islands with a compact upward hub card.
//! Niri workspace focus and the shared `AppearanceSignals` telemetry remain
//! live, and `Theme::notch_opacity` supplies the island fill.

use crate::globals::AppearanceGlobals;
use crate::shell::{
    self, HUB_GAP, HUB_PAD, HUB_RAIL_W, HubTab, SHELL_POPOVER_H, SHELL_POPOVER_W, SHELL_TASKBAR_H,
    TabLayout, WindowPlacement,
};
use crate::theme::*;
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;

fn island(
    theme: Memo<Theme>,
    width: f32,
    height: f32,
    radius: f32,
    child: impl Widget,
    on_open: impl Fn() + 'static + Clone,
) -> Button {
    let card = Column::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(width)
                .height(height)
                .background(t.notch_fill())
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(radius)
        })
        .child(child);
    Button::new(card)
        .style(move || {
            Style::new()
                .background(Color::rgba(0, 0, 0, 0))
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .padding(0, 0)
                .radius(0.0)
        })
        .cursor(CursorShape::Pointer)
        .on_click(move |_| on_open())
}

/// Build the floating bottom dock for one output.
pub fn window(
    cx: &Cx,
    o: &Output,
    placement: WindowPlacement,
    globals: AppearanceGlobals,
) -> PanelWindow {
    let outputs = cx.outputs();
    let output_name = o.name();
    let output_w = cx.memo(move || {
        outputs.with(|all| {
            all.iter()
                .find(|info| info.name == output_name)
                .map(|info| info.width as f32)
                .unwrap_or(WIN_W as f32)
        })
    });
    let theme = globals.current_theme;
    let selected = cx.signal(HubTab::Home);
    let expanded = cx.signal(false);
    let on_select = {
        let selected = selected.clone();
        move |tab| selected.set(tab)
    };
    let niri = cx.niri();
    let popover_w = cx.memo(move || (output_w.get() - 16.0).min(SHELL_POPOVER_W).max(320.0));

    let launcher = Button::new(m3_icon_fn(
        move || crate::icons::Icon::Apps,
        move || false,
        move || theme.get().palette.text_muted,
        14.0,
    ))
    .style(move || {
        let t = theme.get();
        Style::new()
            .width(28.0)
            .height(28.0)
            .radius(RADIUS_PILL)
            .background(t.surface_container_high())
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(t.palette.text_muted)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| {
        expanded.set(true);
        selected.set(HubTab::Home);
    });

    let media_badge = Button::new(m3_icon_fn(
        move || crate::icons::Icon::Audio,
        move || false,
        move || theme.get().palette.text_muted,
        14.0,
    ))
    .style(move || {
        let t = theme.get();
        Style::new()
            .width(24.0)
            .height(24.0)
            .radius(RADIUS_PILL)
            .background(Color::rgba(0, 0, 0, 0))
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(t.palette.text_muted)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| {
        expanded.set(true);
        selected.set(HubTab::Media);
    });

    let workspace_row = shell::shell_workspace_row(theme.clone(), niri.clone(), 6);
    let left = Column::new().gap(4).align(Align::Center).child(
        Row::new()
            .gap(4)
            .align(Align::Center)
            .child(workspace_row)
            .child(media_badge),
    );

    let pinned = Text::new("Pinned").style(move || {
        let t = theme.get();
        Style::new()
            .color(t.palette.text_muted)
            .font(type_label_small())
    });
    let file_button = Button::new(m3_icon_fn(
        move || crate::icons::Icon::File,
        move || false,
        move || theme.get().palette.text,
        14.0,
    ))
    .style(move || {
        let t = theme.get();
        Style::new()
            .width(24.0)
            .height(24.0)
            .radius(RADIUS_PILL)
            .background(t.surface_container_high())
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(t.palette.text)
    });
    let center = Column::new().gap(2).align(Align::Center).child(
        Row::new()
            .gap(4)
            .align(Align::Center)
            .child(launcher)
            .child(pinned)
            .child(file_button),
    );

    let status = shell::shell_status_pill(
        theme.clone(),
        &globals,
        {
            let expanded = expanded.clone();
            move || expanded.set(true)
        },
        {
            let expanded = expanded.clone();
            let selected = selected.clone();
            move || {
                expanded.set(true);
                selected.set(HubTab::Settings);
            }
        },
        {
            let expanded = expanded.clone();
            let selected = selected.clone();
            move || {
                expanded.set(true);
                selected.set(HubTab::Power);
            }
        },
    );
    let right = Column::new().align(Align::Center).child(status);

    let dock = Row::new()
        .gap(8)
        .align(Align::Center)
        .justify(Justify::SpaceBetween)
        .style(
            Style::new()
                .width((output_w.get() - 16.0).max(320.0))
                .height(48.0),
        )
        .child(island(theme.clone(), 280.0, 40.0, RADIUS_XL, left, {
            let expanded = expanded.clone();
            move || expanded.set(true)
        }))
        .child(island(theme.clone(), 240.0, 40.0, RADIUS_XL, center, {
            let expanded = expanded.clone();
            move || expanded.set(true)
        }))
        .child(island(theme.clone(), 320.0, 40.0, RADIUS_XL, right, {
            let expanded = expanded.clone();
            move || expanded.set(true)
        }));

    let popover = Column::new()
        .justify(Justify::End)
        .gap(8)
        .style(move || {
            Style::new()
                .width(output_w.get())
                .height(if expanded.get() {
                    SHELL_TASKBAR_H + 8.0 + SHELL_POPOVER_H
                } else {
                    SHELL_TASKBAR_H
                })
        })
        .child_when(
            move || expanded.get(),
            move |_cx| {
                let globals = globals.clone();
                let selected = selected.clone();
                let on_select = on_select.clone();
                let width = popover_w.get();
                let content_w = (width - HUB_PAD * 2.0 - HUB_RAIL_W - HUB_GAP).max(240.0);
                let content_h = (SHELL_POPOVER_H - HUB_PAD * 2.0).max(120.0);
                let layout = TabLayout {
                    mode: globals.signals.shell_mode.get(),
                    content_width: content_w,
                    content_height: content_h,
                };
                Row::new()
                    .gap(0)
                    .align(Align::Start)
                    .style(Style::new().width(output_w.get()).height(SHELL_POPOVER_H))
                    .child(Spacer::new().style(Style::new().grow(1.0)))
                    .child(shell::shell_hub_card(
                        theme.clone(),
                        globals,
                        layout,
                        width,
                        SHELL_POPOVER_H,
                        selected.clone(),
                        on_select.clone(),
                    ))
                    .child(Spacer::new().style(Style::new().grow(1.0)))
            },
        )
        .child(dock);

    PanelWindow::new(o)
        .anchors(Edge::Bottom | Edge::Left | Edge::Right)
        .height(move || {
            if expanded.get() {
                (SHELL_TASKBAR_H + 8.0 + SHELL_POPOVER_H) as u32
            } else {
                SHELL_TASKBAR_H as u32
            }
        })
        .layer(move || match placement.window_layer.get() {
            crate::tabs::settings::WindowLayer::Overlay => Layer::Overlay,
            crate::tabs::settings::WindowLayer::Top => Layer::Top,
            crate::tabs::settings::WindowLayer::Bottom => Layer::Bottom,
        })
        .exclusive_zone(move || {
            if placement.exclusive_zone.get() {
                SHELL_TASKBAR_H as i32
            } else {
                0
            }
        })
        .margins(Margins::new(0, 0, 8, 0))
        .namespace("nalcove-shell-taskbar")
        .keyboard_focus(move || {
            if expanded.get() {
                KeyboardFocus::OnDemand
            } else {
                KeyboardFocus::None
            }
        })
        .style(TRANSPARENT)
        .child(popover)
}
