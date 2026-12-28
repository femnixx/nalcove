//! Shared shell primitives for the floating Bar and Taskbar windows.
//!
//! The notch keeps its own geometry and header; this module owns the hub
//! card, workspace pills, telemetry pills and the small geometry helpers the
//! Bar and Taskbar windows share.

use std::rc::Rc;

use crate::globals::{AppearanceGlobals, ShellMode};
use crate::tabs::{
    audio_tab, bluetooth_tab, calendar_tab, home_tab, media_tab, monitor_tab, network_tab,
    notes_tab, power_tab, settings_tab, shelf_tab, timer_tab,
};
use crate::theme::*;
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;

/// Height of the collapsed Bar strip.
pub const SHELL_BAR_H: f32 = 40.0;
/// Height of the Taskbar dock including its bottom margin.
pub const SHELL_TASKBAR_H: f32 = 56.0;
/// Maximum width of the compact floating hub card.
pub const SHELL_POPOVER_W: f32 = 880.0;
/// Height of the compact floating hub card.
pub const SHELL_POPOVER_H: f32 = 540.0;

/// Exact layout budget available to a single tab inside a shell window.
///
/// `mode` is the active [`ShellMode`] (fetched from the appearance signals).
/// `content_width`/`content_height` are the exact inner dimensions available
/// to the active tab after subtracting the left navigation rail, outer
/// padding and gaps. All 17 tabs consume this so they reflow cleanly across
/// Notch, Bar and Taskbar without right-edge horizontal clipping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabLayout {
    pub mode: ShellMode,
    pub content_width: f32,
    pub content_height: f32,
}

impl TabLayout {
    /// `true` for the compact Bar/Taskbar popovers (or narrow Notch).
    pub fn is_compact(&self) -> bool {
        matches!(self.mode, ShellMode::Bar | ShellMode::Taskbar) || self.content_width < 820.0
    }

    /// Responsive column count for multi-column card rows.
    pub fn columns(&self) -> usize {
        if self.content_width < 560.0 {
            1
        } else if self.content_width < 880.0 {
            2
        } else {
            3
        }
    }

    /// Exact per-card width for a `cols`-column `surface_card` row so cards
    /// never overflow `content_width` given `gap` between columns.
    pub fn card_width(&self, cols: usize, gap: f32) -> f32 {
        if cols == 0 {
            return 0.0;
        }
        ((self.content_width - (cols - 1) as f32 * gap) / cols as f32).max(0.0)
    }
}

/// Outer padding inside every tab card body.
pub const HUB_PAD: f32 = 10.0;
/// Width of the left navigation rail inside the compact hub card.
pub const HUB_RAIL_W: f32 = 160.0;
/// Gap between the rail and the content pane.
pub const HUB_GAP: f32 = 10.0;

/// Placement data shared by every per-output shell window.
#[derive(Clone, Copy)]
pub struct WindowPlacement {
    pub window_layer: Signal<crate::tabs::settings::WindowLayer>,
    pub hide_on_fullscreen: Signal<bool>,
    pub exclusive_zone: Signal<bool>,
    pub top_margin_px: Signal<i32>,
    pub fullscreen: Signal<bool>,
}

/// Window kind selected for a shell mode. Used by `main.rs` so dispatch and
/// tests share one mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellWindowKind {
    Notch,
    Bar,
    Taskbar,
}

pub fn shell_window_kind(mode: ShellMode) -> ShellWindowKind {
    match mode {
        ShellMode::Notch => ShellWindowKind::Notch,
        ShellMode::Bar => ShellWindowKind::Bar,
        ShellMode::Taskbar => ShellWindowKind::Taskbar,
    }
}

/// Hub tabs reachable from the floating bar/taskbar popover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HubTab {
    Home,
    Media,
    Shelf,
    Notes,
    Calendar,
    Audio,
    Timer,
    Monitor,
    Network,
    Bluetooth,
    Power,
    Settings,
}

fn shell_rail_button(
    theme: Memo<Theme>,
    label: &'static str,
    active: impl Fn() -> bool + 'static + Clone,
    on_click: impl Fn() + 'static + Clone,
) -> Button {
    Button::new(Text::new(label))
        .style(move || {
            let t = theme.get();
            Style::new()
                .height(32.0)
                .padding(0, 10)
                .radius(RADIUS_PILL)
                .background(if active() {
                    t.secondary_container()
                } else {
                    Color::rgba(0, 0, 0, 0)
                })
                .color(if active() {
                    t.on_secondary_container()
                } else {
                    t.palette.text_muted
                })
                .font(type_body_small())
        })
        .cursor(CursorShape::Pointer)
        .on_click(move |_| on_click())
}

fn shell_workspace_pill(
    theme: Memo<Theme>,
    index: u32,
    active: impl Fn() -> bool + 'static + Clone,
    on_click: impl Fn() + 'static + Clone,
) -> Button {
    Button::new(Text::new(index.to_string()))
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(26.0)
                .height(26.0)
                .radius(RADIUS_PILL)
                .background(if active() {
                    t.primary()
                } else {
                    t.surface_container_high()
                })
                .color(if active() {
                    t.on_primary()
                } else {
                    t.palette.text_muted
                })
                .font(if active() {
                    text_bold(12.0)
                } else {
                    type_label_small()
                })
        })
        .cursor(CursorShape::Pointer)
        .on_click(move |_| on_click())
}

#[derive(Clone, PartialEq)]
struct ShellWorkspaceItem {
    idx: u32,
    id: u64,
    is_focused: bool,
}

/// A live row of Niri workspace pills for the focused output. The list is
/// rebuilt when the focused workspace/output changes, so newly created
/// workspaces appear without a shell rebuild.
pub fn shell_workspace_row(theme: Memo<Theme>, niri: Niri, max: usize) -> Row {
    let niri_items = niri.clone();
    let niri_view = niri.clone();
    Row::new().gap(4).align(Align::Center).children_keyed(
        move || {
            let all = niri_items.workspaces().get();
            let focused = all.iter().find(|w| w.is_focused);
            let output = focused.and_then(|w| w.output.clone());
            let mut items: Vec<ShellWorkspaceItem> = all
                .into_iter()
                .filter(|w| {
                    output
                        .as_ref()
                        .map_or(true, |o| w.output.as_ref() == Some(o))
                })
                .map(|w| ShellWorkspaceItem {
                    idx: w.idx,
                    id: w.id,
                    is_focused: w.is_focused,
                })
                .collect();
            items.truncate(max);
            items
        },
        |item| item.idx,
        move |_cx, item| {
            let item = item.get();
            let niri = niri_view.clone();
            let active = item.is_focused;
            let id = item.id;
            let idx = item.idx;
            shell_workspace_pill(theme, idx, move || active, move || niri.focus_workspace(id))
        },
    )
}

/// Compact floating hub card shared by Bar and Taskbar. `layout` supplies
/// the exact `content_width`/`content_height` available to the active tab
/// (rail, padding and gaps already subtracted) plus the active `ShellMode`.
/// `width`/`height` are the outer card size.
pub fn shell_hub_card(
    theme: Memo<Theme>,
    globals: AppearanceGlobals,
    layout: TabLayout,
    width: f32,
    height: f32,
    selected: Signal<HubTab>,
    on_select: impl Fn(HubTab) + 'static + Clone,
) -> Column {
    let on_select = Rc::new(on_select);
    let globals_home = globals.clone();
    let globals_settings = globals.clone();
    let home_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Home)
    };
    let media_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Media)
    };
    let shelf_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Shelf)
    };
    let notes_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Notes)
    };
    let calendar_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Calendar)
    };
    let audio_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Audio)
    };
    let timer_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Timer)
    };
    let monitor_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Monitor)
    };
    let network_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Network)
    };
    let bluetooth_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Bluetooth)
    };
    let power_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Power)
    };
    let settings_cb = {
        let osc = on_select.clone();
        move || osc(HubTab::Settings)
    };

    let pad = HUB_PAD;
    let rail_w = HUB_RAIL_W;
    let content_w = layout.content_width;
    let content_h = layout.content_height;
    let rail_h = height - pad * 2.0;

    let rail = Column::new()
        .gap(4)
        .padding(4, 6)
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(rail_w)
                .height(rail_h)
                .background(t.surface_container_lowest())
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(RADIUS_LG)
        })
        .child(shell_rail_button(
            theme,
            "Home",
            move || selected.get() == HubTab::Home,
            home_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Media",
            move || selected.get() == HubTab::Media,
            media_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Shelf",
            move || selected.get() == HubTab::Shelf,
            shelf_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Notes",
            move || selected.get() == HubTab::Notes,
            notes_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Calendar",
            move || selected.get() == HubTab::Calendar,
            calendar_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Audio",
            move || selected.get() == HubTab::Audio,
            audio_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Timer",
            move || selected.get() == HubTab::Timer,
            timer_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Monitor",
            move || selected.get() == HubTab::Monitor,
            monitor_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Network",
            move || selected.get() == HubTab::Network,
            network_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Bluetooth",
            move || selected.get() == HubTab::Bluetooth,
            bluetooth_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Power",
            move || selected.get() == HubTab::Power,
            power_cb,
        ))
        .child(shell_rail_button(
            theme,
            "Settings",
            move || selected.get() == HubTab::Settings,
            settings_cb,
        ));

    let content = Column::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(content_w)
                .height(content_h)
                .background(t.surface_container_high())
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(RADIUS_LG)
                .clip(true)
        })
        .child_when(
            move || selected.get() == HubTab::Home,
            move |cx| home_tab(cx, globals_home.clone(), theme, layout, |_| {}),
        )
        .child_when(
            move || selected.get() == HubTab::Media,
            move |cx| media_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Shelf,
            move |cx| shelf_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Notes,
            move |cx| notes_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Calendar,
            move |cx| calendar_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Audio,
            move |cx| audio_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Timer,
            move |cx| timer_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Monitor,
            move |cx| monitor_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Network,
            move |cx| network_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Bluetooth,
            move |cx| bluetooth_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Power,
            move |cx| power_tab(cx, theme, layout),
        )
        .child_when(
            move || selected.get() == HubTab::Settings,
            move |cx| settings_tab(cx, globals_settings.clone(), layout),
        );

    Column::new()
        .gap(10)
        .padding(pad as u32, pad as u32)
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(width)
                .height(height)
                .background(t.notch_fill())
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(24.0)
                .clip(true)
        })
        .child(
            Row::new()
                .gap(10)
                .align(Align::Start)
                .child(rail)
                .child(content),
        )
}

fn shell_status_icon_button(
    theme: Memo<Theme>,
    icon: crate::icons::Icon,
    on_click: impl Fn() + 'static + Clone,
) -> Button {
    Button::new(m3_icon_fn(
        move || icon,
        move || false,
        move || theme.get().palette.text_muted,
        12.0,
    ))
    .style(move || {
        let t = theme.get();
        Style::new()
            .width(22.0)
            .height(22.0)
            .radius(RADIUS_PILL)
            .background(Color::rgba(0, 0, 0, 0))
            .color(t.palette.text_muted)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_click())
}

/// Unified telemetry pill: live Wi-Fi, Bluetooth, volume, battery, plus
/// notification/settings/power triggers. Reads `AppearanceSignals` so the
/// Bar and Taskbar stay in sync with the notch header.
pub fn shell_status_pill(
    theme: Memo<Theme>,
    status: &AppearanceGlobals,
    on_open: impl Fn() + 'static + Clone,
    on_settings: impl Fn() + 'static + Clone,
    on_power: impl Fn() + 'static + Clone,
) -> Row {
    let status = &status.signals;
    let on_open = on_open.clone();
    let on_settings = on_settings.clone();
    let on_power = on_power.clone();
    let network = status.network.clone();
    let bluetooth = status.bluetooth.clone();
    let volume = status.volume.clone();
    let battery = status.battery.clone();

    Row::new()
        .gap(6)
        .align(Align::Center)
        .style(move || {
            let t = theme.get();
            Style::new()
                .height(28.0)
                .padding(0, 10)
                .radius(RADIUS_PILL)
                .background(t.card_fill())
                .border(0.0, Color::rgba(0, 0, 0, 0))
        })
        .child(m3_icon_fn(
            move || crate::icons::Icon::Network,
            move || false,
            move || {
                let wifi = network.get();
                if wifi.contains("Wi-Fi Off") || wifi.contains("No Wi-Fi") {
                    theme.get().palette.text_muted
                } else {
                    theme.get().palette.accent
                }
            },
            14.0,
        ))
        .child(m3_icon_fn(
            move || crate::icons::Icon::Bluetooth,
            move || false,
            move || {
                if bluetooth.get() {
                    theme.get().palette.accent
                } else {
                    theme.get().palette.text_muted
                }
            },
            14.0,
        ))
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .child(m3_icon_fn(
                    move || crate::icons::Icon::VolumeHigh,
                    move || false,
                    move || theme.get().palette.text_muted,
                    14.0,
                ))
                .child(
                    Text::new(move || format!("{}%", volume.get().round() as u32)).style(
                        move || {
                            let t = theme.get();
                            Style::new().color(t.palette.text).font(type_body_small())
                        },
                    ),
                ),
        )
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .style(move || {
                    let t = theme.get();
                    Style::new()
                        .height(20.0)
                        .padding(0, 6)
                        .radius(RADIUS_PILL)
                        .background(t.surface_container_highest())
                })
                .child(m3_icon_fn(
                    move || {
                        let (pct, charging) = battery.get();
                        if charging {
                            crate::icons::Icon::BatteryChargingFull
                        } else if pct >= 85 {
                            crate::icons::Icon::BatteryFull
                        } else if pct >= 50 {
                            crate::icons::Icon::BatteryThreeQuarter
                        } else if pct >= 25 {
                            crate::icons::Icon::BatteryHalf
                        } else {
                            crate::icons::Icon::BatteryQuarter
                        }
                    },
                    move || false,
                    move || theme.get().palette.text,
                    12.0,
                ))
                .child(
                    Text::new(move || {
                        let (pct, _) = battery.get();
                        format!("{}%", pct)
                    })
                    .style(move || {
                        let t = theme.get();
                        Style::new().color(t.palette.text).font(type_body_small())
                    }),
                ),
        )
        .child(shell_status_icon_button(
            theme.clone(),
            crate::icons::Icon::Notifications,
            on_open,
        ))
        .child(shell_status_icon_button(
            theme.clone(),
            crate::icons::Icon::Settings,
            on_settings,
        ))
        .child(shell_status_icon_button(
            theme.clone(),
            crate::icons::Icon::Power,
            on_power,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_mode_defaults_to_notch() {
        assert_eq!(ShellMode::default(), ShellMode::Notch);
    }

    #[test]
    fn shell_window_kind_maps_all_modes() {
        assert_eq!(shell_window_kind(ShellMode::Notch), ShellWindowKind::Notch);
        assert_eq!(shell_window_kind(ShellMode::Bar), ShellWindowKind::Bar);
        assert_eq!(
            shell_window_kind(ShellMode::Taskbar),
            ShellWindowKind::Taskbar
        );
    }
}
