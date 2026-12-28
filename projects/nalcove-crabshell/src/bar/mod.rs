//! Dedicated Material 3 top bar (`ShellMode::Bar`).
//!
//! A continuous full-width strip with a compact floating hub card below it.
//! Niri workspace/focus state and the shared `AppearanceSignals` telemetry are
//! read through the same services the notch header uses.

use crate::globals::AppearanceGlobals;
use crate::shell::{
    self, HUB_GAP, HUB_PAD, HUB_RAIL_W, HubTab, SHELL_BAR_H, SHELL_POPOVER_H, SHELL_POPOVER_W,
    TabLayout, WindowPlacement,
};
use crate::theme::*;
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;

/// Build the floating top bar for one output.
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
    let popover_w = cx.memo(move || (output_w.get() - 32.0).min(SHELL_POPOVER_W).max(320.0));
    let windows = niri.windows();
    let focused_title = cx.memo(move || {
        windows
            .get()
            .iter()
            .find(|window| window.is_focused)
            .and_then(|window| window.title.clone())
            .unwrap_or_default()
    });
    let media_title = globals.signals.media_title.clone();
    let media_artist = globals.signals.media_artist.clone();
    let clock_date = globals.signals.clock_date.clone();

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
    .on_click(move |_| expanded.set(!expanded.get()));

    let workspace_row = shell::shell_workspace_row(theme.clone(), niri.clone(), 6);
    let window_title = Text::new(move || focused_title.get())
        .elide(Elide::End)
        .style(move || {
            let t = theme.get();
            Style::new()
                .width((output_w.get() * 0.20).max(80.0))
                .color(t.palette.text)
                .font(type_body_small())
        });
    let left = Column::new().gap(4).align(Align::Center).child(
        Row::new()
            .gap(6)
            .align(Align::Center)
            .child(launcher)
            .child(workspace_row)
            .child(window_title),
    );

    let media = Button::new(
        Row::new()
            .gap(6)
            .align(Align::Center)
            .child(m3_icon_fn(
                move || crate::icons::Icon::Audio,
                move || false,
                move || theme.get().palette.text,
                14.0,
            ))
            .child(
                Text::new(move || {
                    let artist = media_artist.get();
                    let title = media_title.get();
                    if artist.is_empty() {
                        title
                    } else {
                        format!("{} — {}", artist, title)
                    }
                })
                .elide(Elide::End)
                .style(move || {
                    let t = theme.get();
                    Style::new().color(t.palette.text).font(type_body_small())
                }),
            ),
    )
    .style(move || {
        let t = theme.get();
        Style::new()
            .height(28.0)
            .padding(0, 10)
            .radius(RADIUS_PILL)
            .background(t.surface_container_highest())
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(t.palette.text)
    })
    .on_click(move |_| {
        expanded.set(true);
        selected.set(HubTab::Media);
    });

    let clock = Text::new(move || clock_date.get()).style(move || {
        let t = theme.get();
        Style::new().color(t.palette.text).font(type_label_large())
    });
    let center = Row::new()
        .gap(8)
        .align(Align::Center)
        .child(media)
        .child(clock);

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

    let strip = Column::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(output_w.get())
                .height(SHELL_BAR_H)
                .background(t.notch_fill())
                .border_sides([
                    BorderSide::new(0.0, Color::rgba(0, 0, 0, 0)),
                    BorderSide::new(0.0, Color::rgba(0, 0, 0, 0)),
                    BorderSide::new(1.0, t.palette.border.with_alpha(0.25)),
                    BorderSide::new(0.0, Color::rgba(0, 0, 0, 0)),
                ])
        })
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .justify(Justify::SpaceBetween)
                .padding(0, 8)
                .style(Style::new().width(output_w.get()).height(SHELL_BAR_H))
                .child(left)
                .child(center)
                .child(status),
        );

    let popover = Column::new()
        .gap(8)
        .style(move || {
            Style::new()
                .width(output_w.get())
                .height(if expanded.get() {
                    SHELL_BAR_H + 8.0 + SHELL_POPOVER_H
                } else {
                    SHELL_BAR_H
                })
        })
        .child(strip)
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
        );

    PanelWindow::new(o)
        .anchors(Edge::Top | Edge::Left | Edge::Right)
        .height(move || {
            if expanded.get() {
                (SHELL_BAR_H + 8.0 + SHELL_POPOVER_H) as u32
            } else {
                SHELL_BAR_H as u32
            }
        })
        .layer(move || match placement.window_layer.get() {
            crate::tabs::settings::WindowLayer::Overlay => Layer::Overlay,
            crate::tabs::settings::WindowLayer::Top => Layer::Top,
            crate::tabs::settings::WindowLayer::Bottom => Layer::Bottom,
        })
        .exclusive_zone(move || {
            if placement.exclusive_zone.get() {
                SHELL_BAR_H as i32
            } else {
                0
            }
        })
        .margins(Margins::new(0, 0, 0, 0))
        .namespace("nalcove-shell-bar")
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
