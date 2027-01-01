#![allow(dead_code)]
//! The expanded hub (state 2) navigation header, ported from `NotchXHeader.qml`.
//!
//! Two rows: the primary tabs (Home … Monitor) plus a More toggle that shows
//! the secondary overflow row (Clipboard … Settings), and a top-right status
//! cluster with the date/time, a battery pill, and pin / collapse-to-peek /
//! close actions. All eighteen tabs are functional; the secondary row is
//! revealed by the More toggle.
//!
//! Icons come from the typed [`Icon`] enum rendered by [`crate::ui::m3_icon_fn`
//! with Material Symbols Rounded: active tabs use a `secondary_container` pill
//! with a filled icon and `on_secondary_container` label, inactive tabs use an
//! outlined icon.
//!
//! No lock or session APIs are used here: the pin button only pins the peek,
//! and collapse returns the hub to State 0.

use crate::icons::Icon;
use crate::theme::*;
use crate::ui::{expressive_spring, m3_icon, m3_icon_fn, state_layer_transition};
use crabshell::prelude::*;

/// Primary tab order, matching `NotchXHeader.qml`'s first row.
pub(crate) const PRIMARY_TABS: [(&str, Icon); 11] = [
    ("Home", Icon::Home),
    ("Media", Icon::Media),
    ("Shelf", Icon::Shelf),
    ("Notes", Icon::Notes),
    ("Calendar", Icon::Calendar),
    ("Audio", Icon::Audio),
    ("Timer", Icon::Timer),
    ("Apps", Icon::Apps),
    ("Wallpaper", Icon::Wallpaper),
    ("System", Icon::System),
    ("Monitor", Icon::Monitor),
];

/// Secondary tab order, matching the QML's More row.
pub(crate) const SECONDARY_TABS: [(&str, Icon); 7] = [
    ("Clipboard", Icon::Clipboard),
    ("Bluetooth", Icon::Bluetooth),
    ("Network", Icon::Network),
    ("Power", Icon::Power),
    ("Notifs", Icon::Notifications),
    ("Weather", Icon::Weather),
    ("Settings", Icon::Settings),
];

/// Functional tabs (all primary tabs plus the secondary overflow tabs).
pub(crate) fn is_functional(label: &str) -> bool {
    matches!(
        label,
        "Home"
            | "Media"
            | "Shelf"
            | "Notes"
            | "Calendar"
            | "Audio"
            | "Timer"
            | "Apps"
            | "Wallpaper"
            | "System"
            | "Monitor"
            | "Clipboard"
            | "Bluetooth"
            | "Network"
            | "Power"
            | "Notifs"
            | "Weather"
            | "Settings"
    )
}

pub(crate) fn all_tabs(current_tab: Signal<String>) -> Vec<(&'static str, Icon)> {
    let visible = crate::tabs::visible_hub_tabs();
    let visible_label = |label: &str| visible.is_empty() || visible.iter().any(|tab| tab == label);
    let mut tabs: Vec<(&'static str, Icon)> = PRIMARY_TABS
        .iter()
        .copied()
        .chain(SECONDARY_TABS.iter().copied())
        .filter(|(label, _)| visible_label(label))
        .collect();
    let current = current_tab.get();
    if !visible.iter().any(|tab| tab == &current) && is_functional(&current) {
        if let Some((label, icon)) = PRIMARY_TABS
            .iter()
            .copied()
            .find(|(label, _)| *label == current)
        {
            tabs.push((label, icon));
        } else if let Some((label, icon)) = SECONDARY_TABS
            .iter()
            .copied()
            .find(|(label, _)| *label == current)
        {
            tabs.push((label, icon));
        }
    }
    tabs
}

fn has_active_secondary(current_tab: Signal<String>) -> impl Fn() -> bool + Copy + 'static {
    move || {
        matches!(
            current_tab.get().as_str(),
            "Clipboard" | "Bluetooth" | "Network" | "Power" | "Notifs" | "Weather" | "Settings"
        )
    }
}

pub fn header(
    cx: &Cx,
    current_tab: Signal<String>,
    on_select: impl Fn(&str) + 'static + Clone,
    pinned: Signal<bool>,
    toggle_pin: impl Fn() + 'static + Clone,
    collapse_to_peek: impl Fn(&Cx) + 'static + Clone,
    collapse: impl Fn(&Cx) + 'static + Clone,
    more_expanded: Signal<bool>,
    header_h: impl Fn() -> f32 + Copy + 'static,
    theme_signal: Memo<Theme>,
) -> Column {
    let clock = cx.clock(Precision::Minute);
    let date_time = move || clock.with(|c| c.strftime("%a %-d %b · %I:%M %p").to_string());

    // Battery: real UPower percentage when a battery is present, else the
    // design's 80% light-gray pill.
    let display = cx.upower().display_device();
    let battery = cx.memo(move || {
        display.with(|device| match device {
            Some(device) if device.present => (
                device.percent.round().clamp(0.0, 100.0) as u32,
                device.state == BatteryState::Charging,
            ),
            _ => (80, false),
        })
    });

    let secondary_active = has_active_secondary(current_tab);
    let toggle_more = move || more_expanded.update(|v| *v = !*v);
    let theme = cx.memo(move || theme_signal.get());

    let visible = crate::tabs::visible_hub_tabs();
    let visible_label = |label: &str| visible.is_empty() || visible.iter().any(|tab| tab == label);
    let primary: Vec<(&'static str, Icon)> = PRIMARY_TABS
        .iter()
        .copied()
        .filter(|(label, _)| visible_label(label))
        .collect();
    let mut primary = if primary.is_empty() {
        PRIMARY_TABS.to_vec()
    } else {
        primary
    };
    let mut secondary: Vec<(&'static str, Icon)> = SECONDARY_TABS
        .iter()
        .copied()
        .filter(|(label, _)| visible_label(label))
        .collect();
    let current = current_tab.get();
    if !visible.iter().any(|tab| tab == &current) && is_functional(&current) {
        if let Some((label, icon)) = PRIMARY_TABS
            .iter()
            .copied()
            .find(|(label, _)| *label == current)
        {
            primary.push((label, icon));
        } else if let Some((label, icon)) = SECONDARY_TABS
            .iter()
            .copied()
            .find(|(label, _)| *label == current)
        {
            secondary.push((label, icon));
        }
    }

    let mut left = chips_row(cx, &primary, current_tab, on_select.clone(), theme);
    left = left.child(more_chip(
        cx,
        more_expanded,
        secondary_active,
        toggle_more,
        theme,
    ));

    Column::new()
        .style(move || {
            Style::new()
                .width(EXPANDED_W)
                .height(header_h())
                .padding_top(HEADER_PAD_TOP)
                .padding_bottom(HEADER_PAD_BOTTOM)
                .padding_left(CARD_PADDING as u32)
                .padding_right(CARD_PADDING as u32)
        })
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(EXPANDED_W - 32.0).height(TAB_PILL_H))
                .child(left)
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(header_right(
                    date_time,
                    battery,
                    pinned,
                    toggle_pin,
                    collapse_to_peek,
                    collapse,
                    theme,
                )),
        )
        // Height follows the header's spring so the More row expands and
        // collapses smoothly instead of popping in/out. The gap is inside the
        // row so it vanishes cleanly at height 0.
        .child(
            Column::new()
                .style(move || {
                    let extra = (header_h() - HEADER_H_COLLAPSED).max(0.0);
                    Style::new()
                        .width(EXPANDED_W)
                        .height(extra)
                        .padding_top(HEADER_ROW_GAP)
                        .clip(true)
                        .opacity((extra / (HEADER_H - HEADER_H_COLLAPSED)).clamp(0.0, 1.0))
                })
                .visible(move || header_h() - HEADER_H_COLLAPSED > 0.5)
                .child(
                    chips_row(cx, &secondary, current_tab, on_select.clone(), theme)
                        .style(Style::new().height(TAB_PILL_H)),
                ),
        )
}

/// A row of icon+label tab chips.
fn chips_row(
    cx: &Cx,
    tabs: &[(&'static str, Icon)],
    current_tab: Signal<String>,
    select_tab: impl Fn(&str) + 'static + Clone,
    theme: Memo<Theme>,
) -> Row {
    let mut row = Row::new().gap(6).align(Align::Center);
    for &(label, icon) in tabs {
        let active = move || current_tab.get() == label;
        row = row.child(tab_chip(cx, label, icon, active, select_tab.clone(), theme));
    }
    row
}

/// One primary/secondary tab chip. Active: `secondary_container` pill, filled
/// icon and `on_secondary_container` label. Inactive: transparent, outlined
/// (unfilled) icon, `text`/`text_muted` label.
fn tab_chip(
    cx: &Cx,
    label: &'static str,
    icon: Icon,
    active: impl Fn() -> bool + Copy + 'static,
    select_tab: impl Fn(&str) + 'static + Clone,
    theme: Memo<Theme>,
) -> Button {
    let cx = cx.child();
    let functional = is_functional(label);
    let hovered = cx.signal(false);
    let hover_a = cx
        .animation(
            move || if hovered.get() { 1.0 } else { 0.0 },
            move || state_layer_transition(theme.get().reduced_motion),
        )
        .value();
    let pressed = cx.signal(false);
    let press_scale = cx
        .animation(
            move || if pressed.get() { 0.96 } else { 1.0 },
            move || Transition::spring(expressive_spring(theme.get().reduced_motion)),
        )
        .value();
    Button::new(
        Column::new()
            .align(Align::Center)
            .justify(Justify::Center)
            .gap(TAB_PILL_ICON_LABEL_GAP)
            .child(m3_icon_fn(
                move || icon,
                move || active(),
                move || {
                    let t = theme.get();
                    if active() {
                        t.on_secondary_container()
                    } else if functional {
                        t.palette.text
                    } else {
                        t.palette.text_muted
                    }
                },
                TAB_PILL_ICON_SIZE,
            ))
            .child(Text::new(label).selectable(false).style(move || {
                let t = theme.get();
                Style::new()
                    .color(if active() {
                        t.on_secondary_container()
                    } else if functional {
                        t.palette.text
                    } else {
                        t.palette.text_muted
                    })
                    .font(type_label_small())
            })),
    )
    .style(move || {
        let t = theme.get();
        let on = active();
        Style::new()
            .width(50.0)
            .min_width(50.0)
            .shrink(0.0)
            .height(TAB_PILL_H)
            .padding(TAB_PILL_PAD_Y, TAB_PILL_PAD_X)
            .radius(RADIUS_SM)
            .scale(press_scale.get())
            .background(if on {
                t.secondary_container()
                    .mix(t.palette.surface_alt, 0.25 * hover_a.get())
            } else {
                t.palette.surface_alt.with_alpha(hover_a.get())
            })
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(if on {
                t.on_secondary_container()
            } else if functional {
                t.palette.text
            } else {
                t.palette.text_muted
            })
    })
    .hovered(hovered)
    .pressed(pressed)
    .cursor(if functional {
        CursorShape::Pointer
    } else {
        CursorShape::Default
    })
    .on_click(move |_| {
        if functional {
            select_tab(label);
        }
    })
}

/// The More toggle that reveals/hides the secondary overflow row.
fn more_chip(
    cx: &Cx,
    more_expanded: Signal<bool>,
    has_active: impl Fn() -> bool + Copy + 'static,
    toggle: impl Fn() + 'static + Clone,
    theme: Memo<Theme>,
) -> Button {
    let cx = cx.child();
    let hovered = cx.signal(false);
    let hover_a = cx
        .animation(
            move || if hovered.get() { 1.0 } else { 0.0 },
            move || state_layer_transition(theme.get().reduced_motion),
        )
        .value();
    let pressed = cx.signal(false);
    let press_scale = cx
        .animation(
            move || if pressed.get() { 0.96 } else { 1.0 },
            move || Transition::spring(expressive_spring(theme.get().reduced_motion)),
        )
        .value();
    Button::new(
        Row::new()
            .gap(TAB_PILL_ICON_LABEL_GAP)
            .align(Align::Center)
            .justify(Justify::Center)
            .child(m3_icon_fn(
                move || {
                    if more_expanded.get() {
                        Icon::ChevronUp
                    } else {
                        Icon::ChevronDown
                    }
                },
                move || more_expanded.get(),
                move || {
                    let t = theme.get();
                    if more_expanded.get() || has_active() {
                        t.palette.accent
                    } else {
                        t.palette.text_muted
                    }
                },
                10.0,
            ))
            .child(Text::new("More").selectable(false).style(move || {
                let t = theme.get();
                Style::new()
                    .color(if more_expanded.get() || has_active() {
                        t.palette.accent
                    } else {
                        t.palette.text_muted
                    })
                    .font(type_label_small())
            })),
    )
    .style(move || {
        let t = theme.get();
        let on = more_expanded.get() || has_active();
        Style::new()
            .width(50.0)
            .min_width(50.0)
            .shrink(0.0)
            .height(TAB_PILL_H)
            .padding(TAB_PILL_PAD_Y, TAB_PILL_PAD_X)
            .radius(RADIUS_SM)
            .scale(press_scale.get())
            .background(if on {
                t.secondary_container()
                    .mix(t.palette.surface_alt, 0.25 * hover_a.get())
            } else {
                t.palette.surface_alt.with_alpha(hover_a.get())
            })
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(if on {
                t.on_secondary_container()
            } else {
                t.palette.text_muted
            })
    })
    .hovered(hovered)
    .pressed(pressed)
    .cursor(CursorShape::Pointer)
    .on_click(move |_| toggle())
}

/// Top-right status cluster: date/time, light-gray battery pill, and the
/// pin / collapse-to-peek / close actions.
fn header_right(
    date_time: impl Fn() -> String + 'static,
    battery: Memo<(u32, bool)>,
    pinned: Signal<bool>,
    toggle_pin: impl Fn() + 'static + Clone,
    collapse_to_peek: impl Fn(&Cx) + 'static + Clone,
    close: impl Fn(&Cx) + 'static + Clone,
    theme: Memo<Theme>,
) -> Row {
    Row::new()
        .gap(PANE_GAP as u32)
        .align(Align::Center)
        .style(Style::new().height(26.0))
        .child(
            Text::new(move || date_time()).style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(text(11.0)),
            ),
        )
        .child(battery_pill(battery, theme))
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .height(28.0)
                        .padding(0, 4)
                        .radius(14.0)
                        .background(theme.get().palette.surface_alt)
                        .border(0.0, Color::rgba(0, 0, 0, 0)),
                )
                .child(action_button(
                    Icon::Pin,
                    move || pinned.get(),
                    move |_| toggle_pin(),
                    theme,
                ))
                .child(action_button(
                    Icon::Collapse,
                    move || false,
                    collapse_to_peek,
                    theme,
                ))
                .child(action_button(Icon::Close, move || false, close, theme)),
        )
}

/// Light-gray battery percentage pill. Shows a charging bolt icon while
/// charging and a level-specific filled battery otherwise.
fn battery_pill(battery: Memo<(u32, bool)>, theme: Memo<Theme>) -> Row {
    let (pct, charging) = battery.get();
    Row::new()
        .gap(6)
        .align(Align::Center)
        .justify(Justify::Center)
        .style(
            Style::new()
                .height(26.0)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .radius(RADIUS_PILL)
                .background(theme.get().palette.text_muted)
                .color(theme.get().palette.bg),
        )
        .child(m3_icon(
            battery_glyph(pct, charging),
            18.0,
            true,
            theme.get().palette.bg,
        ))
        .child(
            Text::new(move || format!("{}%", battery.get().0)).style(
                Style::new()
                    .font(type_label_small())
                    .color(theme.get().palette.bg),
            ),
        )
}

/// One circular utility button in the header action pill.
fn action_button(
    icon: Icon,
    active: impl Fn() -> bool + Copy + 'static,
    on_click: impl Fn(&Cx) + 'static + Clone,
    theme: Memo<Theme>,
) -> Button {
    Button::new(m3_icon_fn(
        move || icon,
        move || active(),
        move || {
            let t = theme.get();
            if active() {
                t.on_accent()
            } else {
                t.palette.text_muted
            }
        },
        10.0,
    ))
    .style(move || {
        let t = theme.get();
        let on = active();
        Style::new()
            .width(24.0)
            .height(24.0)
            .radius(RADIUS_PILL)
            .background(if on {
                t.palette.accent
            } else {
                t.palette.surface_alt
            })
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(if on {
                t.on_accent()
            } else {
                t.palette.text_muted
            })
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |cx| on_click(cx))
}

fn battery_glyph(pct: u32, charging: bool) -> Icon {
    if charging {
        Icon::BatteryChargingFull
    } else if pct >= 85 {
        Icon::BatteryFull
    } else if pct >= 60 {
        Icon::BatteryThreeQuarter
    } else if pct >= 35 {
        Icon::BatteryHalf
    } else if pct >= 15 {
        Icon::BatteryQuarter
    } else {
        Icon::BatteryEmpty
    }
}

#[cfg(test)]
mod tests {
    use super::{
        HEADER_H, HEADER_H_COLLAPSED, HEADER_PAD_BOTTOM, HEADER_PAD_TOP, HEADER_ROW_GAP,
        PRIMARY_TABS, SECONDARY_TABS, TAB_PILL_H, TAB_PILL_ICON_LABEL_GAP, TAB_PILL_PAD_X,
        TAB_PILL_PAD_Y, is_functional,
    };

    #[test]
    fn monitor_tab_is_functional() {
        assert!(is_functional("Monitor"));
        assert!(is_functional("Home"));
        assert!(!is_functional("NotATab"));
    }

    #[test]
    fn all_tabs_are_listed_and_functional() {
        let mut tabs: Vec<&str> = PRIMARY_TABS.iter().map(|(label, _)| *label).collect();
        tabs.extend(SECONDARY_TABS.iter().map(|(label, _)| *label));
        assert_eq!(tabs.len(), 18);
        tabs.sort_unstable();
        tabs.dedup();
        assert_eq!(tabs.len(), 18, "tab lists should not duplicate labels");
        for label in &tabs {
            assert!(is_functional(label), "{label} should be functional");
        }
        for required in ["Audio", "Media", "Notes", "Calendar", "Clipboard"] {
            assert!(tabs.contains(&required), "{required} should be listed");
        }
    }

    #[test]
    fn header_spacing_fits_both_rows_without_clipping() {
        assert!((8..=10).contains(&HEADER_PAD_TOP));
        assert!((6..=8).contains(&HEADER_PAD_BOTTOM));
        assert!((6..=8).contains(&HEADER_ROW_GAP));
        assert_eq!(TAB_PILL_PAD_Y, 6);
        assert_eq!(TAB_PILL_PAD_X, 10);
        assert_eq!(TAB_PILL_ICON_LABEL_GAP, 4);
        // Two tab rows plus the row gap and asymmetric vertical padding.
        let collapsed = HEADER_PAD_TOP as f32 + TAB_PILL_H + HEADER_PAD_BOTTOM as f32;
        let expanded = collapsed + HEADER_ROW_GAP as f32 + TAB_PILL_H;
        assert_eq!(HEADER_H_COLLAPSED, collapsed);
        assert_eq!(HEADER_H, expanded);
        // A pill's content (icon + gap + label) fits inside its vertical padding.
        assert!(TAB_PILL_H >= (TAB_PILL_PAD_Y * 2) as f32 + 16.0 + 4.0 + 12.0);
    }
}
