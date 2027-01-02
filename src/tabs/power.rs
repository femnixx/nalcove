//! Tab 15 — Power. Battery telemetry (UPower), performance profile
//! (power-profiles-daemon), charge limit, system power actions
//! (systemctl poweroff / reboot / suspend, niri msg action quit), and a
//! one-tap Lock screen entry point that drives the global lock signal.

use crate::icons::{Icon, icon_font};
use crate::shell::TabLayout;
use crate::tabs::run;
use crate::theme::*;
use crate::ui::{icon_text_fn, m3_card};
use crabshell::prelude::*;
use std::rc::Rc;

fn fmt_duration(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    format!("{h}h {m}m")
}

/// One-tap lock entry point for the notch. The lock surface itself is owned
/// by `lockscreen::mount`; this only flips the shared `locked` signal.
fn lock_tile(theme: Memo<Theme>, locked: Signal<bool>) -> Button {
    let color_theme = theme.clone();
    let style_theme = theme.clone();
    let hover_theme = theme.clone();
    Button::new(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .child(icon_text_fn(
                move || Icon::Lock,
                move || false,
                move || color_theme.get().on_primary_container(),
                18.0,
            ))
            .child(Text::new("Lock screen").style(move || {
                let t = style_theme.get();
                Style::new()
                    .color(t.on_primary_container())
                    .font(type_label_large())
            })),
    )
    .style(move || {
        let t = style_theme.get();
        Style::new()
            .height(40.0)
            .padding(0, 12)
            .radius(RADIUS_MD)
            .background(t.primary_container())
            .color(t.on_primary_container())
    })
    .hover_style(move || {
        let t = hover_theme.get();
        Style::new().background(t.primary()).color(t.on_primary())
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| locked.set(true))
}

/// Bottom section of the performance profile card: the MAX CHARGE LIMIT
/// label plus either the conservation/full-charge segmented toggle (when the
/// sysfs charge-threshold file exists) or a compact info pill (when it does
/// not).
fn profile_bottom(
    theme: Memo<Theme>,
    charge_limit_80: Signal<bool>,
    has_threshold: Signal<bool>,
    on_set: Rc<dyn Fn(bool)>,
) -> Column {
    Column::new()
        .gap(8)
        .align(Align::Center)
        .child_when(
            move || has_threshold.get(),
            move |_cx| {
                Column::new()
                    .gap(6)
                    .child(
                        Text::new("Max charge limit").style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(type_label_small()),
                        ),
                    )
                    .child(
                        Text::new(move || {
                            if charge_limit_80.get() {
                                "80% Conservation active".to_string()
                            } else {
                                "100% Full Charge active".to_string()
                            }
                        })
                        .style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(type_body_small()),
                        ),
                    )
                    .child(
                        Row::new()
                            .gap(8)
                            .align(Align::Center)
                            .style(Style::new().height(28.0))
                            .child(charge_btn(
                                "80% Conservation",
                                true,
                                theme,
                                charge_limit_80,
                                on_set.clone(),
                            ))
                            .child(charge_btn(
                                "100% Full Charge",
                                false,
                                theme,
                                charge_limit_80,
                                on_set.clone(),
                            )),
                    )
            },
        )
        .child_when(
            move || !has_threshold.get(),
            move |_cx| {
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .style(move || {
                        let t = theme.get();
                        Style::new()
                            .height(34.0)
                            .background(t.surface_container_highest())
                            .border(0.0, Color::rgba(0, 0, 0, 0))
                            .radius(RADIUS_MD)
                            .padding(0, 12)
                    })
                    .child(
                        Text::new("info").style(
                            Style::new()
                                .font(icon(16.0))
                                .color(theme.get().palette.text_muted),
                        ),
                    )
                    .child(
                        Text::new("Sysfs charge threshold not exposed by kernel").style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(type_body_small()),
                        ),
                    )
            },
        )
}

/// One half of the MAX CHARGE LIMIT segmented toggle.
fn charge_btn(
    label: &'static str,
    select_80: bool,
    theme: Memo<Theme>,
    charge_limit_80: Signal<bool>,
    on_set: Rc<dyn Fn(bool)>,
) -> Button {
    Button::new(Text::new(label).style(move || {
        let active = charge_limit_80.get() == select_80;
        let t = theme.get();
        Style::new()
            .color(if active {
                t.on_accent()
            } else {
                t.palette.text
            })
            .font(type_label_small())
    }))
    .style(move || {
        let active = charge_limit_80.get() == select_80;
        let t = theme.get();
        Style::new()
            .grow(1.0)
            .height(28.0)
            .radius(RADIUS_SM)
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .background(if active {
                t.palette.accent
            } else {
                t.surface_container_highest()
            })
            .color(if active {
                t.on_accent()
            } else {
                t.palette.text
            })
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_set(select_80))
}

/// Height of the compact (bar-hub) Session card. Battery and profile share
/// the rest of the hub body so the Power tab renders without scrolling.
const BAR_SESSION_H: f32 = 128.0;
const BAR_GAP: f32 = 10.0;

pub fn power_tab(cx: &Cx, locked: Signal<bool>, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let upower = cx.upower();
    let display = upower.display_device();
    let profiles = cx.power_profiles();
    let _niri = cx.niri();

    let has_battery = cx.memo(move || {
        display.with(|d| {
            d.as_ref()
                .map_or(false, |d| d.kind == DeviceKind::Battery && d.present)
        })
    });

    let bat_pct = cx.memo(move || display.with(|d| d.as_ref().map_or(0.0, |d| d.percent)) as u32);

    let bat_health = cx.memo(move || {
        display.with(|d| {
            let Some(d) = d.as_ref() else {
                return (0u32, None);
            };
            let _ = d;
            let health_ratio =
                std::fs::read_dir("/sys/class/power_supply")
                    .ok()
                    .and_then(|entries| {
                        entries.flatten().find_map(|entry| {
                            let p = entry.path();
                            let name = p.file_name()?.to_str()?;
                            if !name.starts_with("BAT") {
                                return None;
                            }
                            let read_pair = |full_name: &str, design_name: &str| -> Option<f64> {
                                let full: f64 = std::fs::read_to_string(p.join(full_name))
                                    .ok()?
                                    .trim()
                                    .parse()
                                    .ok()?;
                                let design: f64 = std::fs::read_to_string(p.join(design_name))
                                    .ok()?
                                    .trim()
                                    .parse()
                                    .ok()?;
                                if design > 0.0 {
                                    Some(full / design)
                                } else {
                                    None
                                }
                            };
                            read_pair("energy_full", "energy_full_design")
                                .or_else(|| read_pair("charge_full", "charge_full_design"))
                        })
                    });
            let Some(ratio) = health_ratio else {
                return (0u32, None);
            };
            let pct = (ratio * 100.0).round() as u32;
            let label = if pct >= 80 {
                "Good"
            } else if pct >= 50 {
                "Fair"
            } else {
                "Poor"
            };
            (pct.clamp(0, 100), Some(label.to_string()))
        })
    });

    let is_charging = cx.memo(move || {
        display.with(|d| {
            d.as_ref()
                .map_or(false, |d| d.state == BatteryState::Charging)
        })
    });

    let is_discharging = cx.memo(move || {
        display.with(|d| {
            d.as_ref()
                .map_or(false, |d| d.state == BatteryState::Discharging)
        })
    });

    let state_text = cx.memo(move || {
        if is_charging.get() {
            "Charging".to_string()
        } else if is_discharging.get() {
            "Discharging".to_string()
        } else {
            "Normal · AC".to_string()
        }
    });

    let time_remaining = cx.memo(move || {
        display.with(|d| {
            d.as_ref().and_then(|d| {
                if is_discharging.get() {
                    d.time_to_empty
                } else {
                    d.time_to_full
                }
            })
        })
    });

    let energy_rate = cx.memo(move || display.with(|d| d.as_ref().map_or(0.0, |d| d.energy_rate)));

    let profiles_for_memo = profiles.clone();
    let profile = cx.memo(move || {
        profiles_for_memo.active().with(|p| {
            p.as_ref().map_or("Balanced".to_string(), |p| match p {
                PowerProfile::PowerSaver => "Saver".to_string(),
                PowerProfile::Balanced => "Balanced".to_string(),
                PowerProfile::Performance => "Turbo".to_string(),
                _ => "Balanced".to_string(),
            })
        })
    });

    let set_profile: Rc<dyn Fn(&str)> = Rc::new({
        let p = profiles.clone();
        move |label: &str| {
            let p = p.clone();
            let prof = match label {
                "Saver" => PowerProfile::PowerSaver,
                "Turbo" => PowerProfile::Performance,
                _ => PowerProfile::Balanced,
            };
            p.set(prof);
        }
    });

    let charge_limit_80 = cx.signal(false);
    // Detect the sysfs charge-threshold file at startup so the UI only
    // offers the conservation/full-charge toggle when the kernel exposes it.
    let has_threshold = cx.signal({
        std::fs::read_dir("/sys/class/power_supply")
            .ok()
            .and_then(|entries| {
                entries
                    .filter_map(Result::ok)
                    .any(|entry| entry.path().join("charge_control_end_threshold").exists())
                    .then_some(())
            })
            .is_some()
    });

    let set_charge_limit: Rc<dyn Fn(bool)> = Rc::new(move |limit80: bool| {
        charge_limit_80.set(limit80);
        has_threshold.set(true);
        let pct = if limit80 { "80" } else { "100" };
        let cons = if limit80 { "1" } else { "0" };
        run(
            "sh",
            &[
                "-c",
                &format!(
                    "for f in /sys/class/power_supply/BAT*/charge_control_end_threshold; do [ -e \"$f\" ] && echo {pct} > \"$f\" 2>/dev/null; done; for c in /sys/bus/platform/drivers/ideapad_acpi/VPC2004:00/conservation_mode; do [ -e \"$c\" ] && echo {cons} > \"$c\" 2>/dev/null; done"
                ),
            ],
        );
    });

    // -----------------------------------------------------------------------
    // BATTERY CARD — hero gauge + bottom RATE / REMAINING / HEALTH strip
    // -----------------------------------------------------------------------

    let shell_w = 226.0;
    let shell_h = 58.0;
    // Narrow hubs (bar/notch content width) use the compact layout: Session
    // stays a short card while battery/profile fill the remaining height, so
    // the whole tab fits inside the hub body without scrolling.
    let compact = layout.content_width < crate::global_bar::NARROW_BREAKPOINT;
    // In the compact bar layout the Session card gets a fixed short height and
    // the battery/profile cards share whatever vertical space is left, so the
    // whole tab fits inside the hub body instead of scrolling.
    let card_h = if compact {
        (layout.content_height - BAR_GAP - BAR_SESSION_H).max(0.0)
    } else {
        (layout.content_height - 2.0 * PANE_GAP).max(0.0)
    };
    // The profile card takes whatever width remains next to the fixed-size
    // battery card, so the compact bar row fills the hub exactly.
    let profile_w = if compact {
        (layout.content_width - 290.0 - BAR_GAP).max(0.0)
    } else {
        356.0
    };
    let fill_w = move || (shell_w - 20.0) * bat_pct.get() as f32 / 100.0;
    let pct_color = move || {
        let t = theme.get();
        if bat_pct.get() >= 50 {
            t.on_primary()
        } else {
            t.palette.text
        }
    };

    let battery_card = m3_card(theme)
        .style(Style::new().width(290.0).height(card_h))
        .gap(PANE_GAP as u32)
        .justify(Justify::SpaceBetween)
        .child(
            Row::new()
                .align(Align::Center)
                .justify(Justify::SpaceBetween)
                .style(Style::new().height(20.0))
                .child(
                    Text::new("Battery").style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_label_small()),
                    ),
                )
                .child(
                    Column::new()
                        .align(Align::Center)
                        .justify(Justify::Center)
                        .padding(0, 10)
                        .style(
                            Style::new()
                                .height(22.0)
                                .radius(RADIUS_PILL)
                                .background(theme.get().surface_container_highest())
                                .border(0.0, Color::rgba(0, 0, 0, 0)),
                        )
                        .child(
                            Text::new(move || state_text.get()).style(
                                Style::new()
                                    .color(ensure_contrast(
                                        if is_charging.get() {
                                            theme.get().palette.accent
                                        } else {
                                            theme.get().palette.success
                                        },
                                        theme.get().surface_container_highest(),
                                        4.5,
                                    ))
                                    .font(type_label_small()),
                            ),
                        ),
                ),
        )
        .child_when(
            move || has_battery.get(),
            move |_cx| {
                Column::new()
                    .align(Align::Center)
                    .justify(Justify::Center)
                    .style(Style::new().grow(1.0))
                    .child(
                        Stack::new()
                            .style(Style::new().width(shell_w).height(shell_h))
                            // Battery shell: rounded surface_container_highest vessel.
                            .child(
                                Column::new().style(
                                    Style::new()
                                        .width(shell_w)
                                        .height(shell_h)
                                        .radius(16.0)
                                        .background(theme.get().surface_container_highest())
                                        .border(0.0, Color::rgba(0, 0, 0, 0)),
                                ),
                            )
                            // Active charge fill inside the shell.
                            .child(Column::new().style(move || {
                                Style::new()
                                    .left(10.0)
                                    .top(10.0)
                                    .width(fill_w())
                                    .height(shell_h - 20.0)
                                    .radius(13.0)
                                    .background(theme.get().primary())
                            }))
                            // Percentage text + charging bolt overlaid in the pill.
                            .child(
                                Column::new()
                                    .style(
                                        Style::new()
                                            .left(0.0)
                                            .top(0.0)
                                            .width(shell_w)
                                            .height(shell_h),
                                    )
                                    .align(Align::Center)
                                    .justify(Justify::Center)
                                    .child(
                                        Row::new()
                                            .gap(6)
                                            .align(Align::Center)
                                            .child(
                                                Text::new(move || format!("{}%", bat_pct.get()))
                                                    .style(move || {
                                                        Style::new()
                                                            .font(text_bold(23.0))
                                                            .color(pct_color())
                                                    }),
                                            )
                                            .child_when(
                                                move || is_charging.get(),
                                                move |_cx| {
                                                    Text::new("bolt").style(move || {
                                                        Style::new()
                                                            .width(20.0)
                                                            .height(20.0)
                                                            .font(icon_font(20.0, true))
                                                            .color(pct_color())
                                                    })
                                                },
                                            ),
                                    ),
                            )
                            // Positive terminal cap on the right edge.
                            .child(
                                Column::new().style(
                                    Style::new()
                                        .left(shell_w - 7.0)
                                        .top((shell_h - 22.0) / 2.0)
                                        .width(5.0)
                                        .height(22.0)
                                        .radius(3.0)
                                        .background(theme.get().surface_container_highest()),
                                ),
                            ),
                    )
            },
        )
        .child_when(
            move || !has_battery.get(),
            move |_cx| {
                Column::new()
                    .align(Align::Center)
                    .justify(Justify::Center)
                    .style(Style::new().grow(1.0))
                    .child(
                        Text::new("No battery").style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(type_body_medium()),
                        ),
                    )
            },
        )
        .child(
            Row::new()
                .gap(SPACE_LG as u32)
                .align(Align::Center)
                .justify(Justify::SpaceBetween)
                .style(move || {
                    let t = theme.get();
                    Style::new()
                        .background(t.surface_container_highest())
                        .border(0.0, Color::rgba(0, 0, 0, 0))
                        .radius(RADIUS_MD)
                })
                .padding(SPACE_LG as u32, 14)
                .child(
                    Column::new()
                        .gap(0)
                        .child(
                            Text::new("Rate").style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_label_small()),
                            ),
                        )
                        .child(
                            Text::new(move || format!("{} W", energy_rate.get() as u32)).style(
                                Style::new()
                                    .color(theme.get().palette.text)
                                    .font(type_title_small()),
                            ),
                        ),
                )
                .child(
                    Column::new()
                        .gap(0)
                        .child(
                            Text::new(if is_charging.get() {
                                "To full"
                            } else {
                                "Remaining"
                            })
                            .style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_label_small()),
                            ),
                        )
                        .child(
                            Text::new(move || {
                                time_remaining.with(|t| match t.as_ref() {
                                    Some(d) => fmt_duration(d.as_secs()),
                                    None => {
                                        if is_discharging.get() {
                                            "--".to_string()
                                        } else {
                                            "Plugged".to_string()
                                        }
                                    }
                                })
                            })
                            .style(
                                Style::new()
                                    .color(theme.get().palette.text)
                                    .font(type_title_small()),
                            ),
                        ),
                )
                .child(
                    Column::new()
                        .gap(0)
                        .child(
                            Text::new("Health").style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_label_small()),
                            ),
                        )
                        .child(
                            Text::new(move || {
                                let (pct, label) = bat_health.get();
                                match label {
                                    Some(l) => format!("{}% · {}", pct, l),
                                    None => "Unknown".to_string(),
                                }
                            })
                            .style(move || {
                                let (pct, _) = bat_health.get();
                                let color = if pct >= 80 {
                                    theme.get().palette.success
                                } else if pct >= 50 {
                                    theme.get().palette.warning
                                } else {
                                    theme.get().palette.danger
                                };
                                Style::new()
                                    .color(ensure_contrast(
                                        color,
                                        theme.get().surface_container_highest(),
                                        4.5,
                                    ))
                                    .font(type_title_small())
                            }),
                        ),
                ),
        );

    // -----------------------------------------------------------------------
    // PERFORMANCE PROFILE CARD — tall profile tiles + charge limit
    // -----------------------------------------------------------------------

    let profile_card = m3_card(theme)
        .style(Style::new().width(profile_w).height(card_h))
        .gap(PANE_GAP as u32)
        .justify(Justify::SpaceBetween)
        .child(
            Text::new("Performance profile").style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_label_small()),
            ),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().height(120.0))
                .children_keyed(
                    move || vec!["Saver", "Balanced", "Turbo"],
                    |s| s.to_string(),
                    move |_cx, label| {
                        let label = label.get();
                        let set_profile = set_profile.clone();
                        let glyph = match label {
                            "Saver" => "energy_savings_leaf",
                            "Turbo" => "bolt",
                            _ => "speed",
                        };
                        Button::new(
                            Column::new()
                                .align(Align::Center)
                                .justify(Justify::Center)
                                .gap(8)
                                .child(Text::new(glyph).style(move || {
                                    let t = theme.get();
                                    Style::new()
                                        .width(20.0)
                                        .height(20.0)
                                        .font(icon_font(20.0, profile.get() == label))
                                        .color(if profile.get() == label {
                                            t.on_secondary_container()
                                        } else {
                                            t.muted_on(t.surface_container_highest())
                                        })
                                }))
                                .child(Text::new(label).style(move || {
                                    let t = theme.get();
                                    Style::new()
                                        .color(if profile.get() == label {
                                            t.on_secondary_container()
                                        } else {
                                            t.palette.text
                                        })
                                        .font(text_bold(13.0))
                                })),
                        )
                        .style(move || {
                            let active = profile.get() == label;
                            let t = theme.get();
                            Style::new()
                                .grow(1.0)
                                .height(120.0)
                                .radius(RADIUS_MD)
                                .border(0.0, Color::rgba(0, 0, 0, 0))
                                .background(if active {
                                    t.secondary_container()
                                } else {
                                    t.surface_container_highest()
                                })
                        })
                        .cursor(CursorShape::Pointer)
                        .on_click(move |_| set_profile(label))
                    },
                ),
        )
        .child(profile_bottom(
            theme,
            charge_limit_80,
            has_threshold,
            set_charge_limit,
        ));

    let power_actions = [
        (
            "Suspend",
            "bedtime",
            "systemctl",
            vec!["suspend"],
            theme.get().primary(),
        ),
        (
            "Reboot",
            "restart_alt",
            "systemctl",
            vec!["reboot"],
            theme.get().palette.warning,
        ),
        (
            "Shutdown",
            "power_settings_new",
            "systemctl",
            vec!["poweroff"],
            theme.get().palette.danger,
        ),
        (
            "Quit Niri",
            "logout",
            "niri",
            vec!["msg", "action", "quit"],
            theme.get().primary(),
        ),
    ];

    let actions_w = (layout.content_width - 2.0 * PANE_GAP as f32) / 3.0;
    let stack_actions = !compact && (layout.is_compact() || actions_w < 240.0);

    // Renderers + divider bars for the session action list, so each of the
    // four options is visually separated (compact stack: horizontal rules
    // between rows; 2x2 grid: a rule between rows and between columns).
    let row = |height: f32,
               grow: bool,
               t: (
        &'static str,
        &'static str,
        &'static str,
        Vec<&'static str>,
        Color,
    )| {
        let (label, glyph, cmd, args, color) = t;
        let cmd = cmd.to_string();
        Button::new(
            Row::new()
                .gap(12)
                .align(Align::Center)
                .child(Text::new(glyph).style(Style::new().font(icon(20.0)).color(
                    ensure_contrast(color, theme.get().surface_container_high(), 4.5),
                )))
                .child(
                    Text::new(label).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_small()),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0))),
        )
        .style(
            Style::new()
                .height(height)
                .grow(if grow { 1.0 } else { 0.0 })
                .radius(RADIUS_MD)
                .background(theme.get().surface_container_high())
                .color(theme.get().palette.text),
        )
        .cursor(CursorShape::Pointer)
        .on_click(move |_| run(&cmd, &args))
    };
    const GRID_GAP: f32 = 12.0;
    const CARD_PAD: f32 = 16.0;
    const TITLE_H: f32 = 20.0;
    const LOCK_H: f32 = 40.0;
    const HDIV_H: f32 = 1.0;
    let content_h = (layout.content_height - 2.0 * CARD_PAD).max(0.0);
    let chrome = TITLE_H + LOCK_H + HDIV_H + 3.0 * PANE_GAP;
    let grid_h = (content_h - chrome).max(0.0);
    let tile_h = ((grid_h - GRID_GAP) / 2.0).max(0.0);
    let abox = |t: (
        &'static str,
        &'static str,
        &'static str,
        Vec<&'static str>,
        Color,
    )| {
        let (label, glyph, cmd, args, color) = t;
        let cmd = cmd.to_string();
        Button::new(
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .gap(8)
                .child(Text::new(glyph).style(Style::new().font(icon(24.0)).color(
                    ensure_contrast(color, theme.get().surface_container_highest(), 4.5),
                )))
                .child(
                    Text::new(label).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_medium()),
                    ),
                ),
        )
        .style(move || {
            let t = theme.get();
            Style::new()
                .grow(1.0)
                .height(tile_h)
                .radius(RADIUS_LG)
                .background(t.surface_container_highest())
                .border(1.0, t.palette.border.with_alpha(0.35))
                .color(t.palette.text)
        })
        .cursor(CursorShape::Pointer)
        .on_click(move |_| run(&cmd, &args))
    };
    let hdiv = || {
        Row::new().style(
            Style::new()
                .height(1.0)
                .background(theme.get().palette.border),
        )
    };

    let actions_card = if compact {
        m3_card(theme)
            .style(
                Style::new()
                    .width(layout.content_width)
                    .height(BAR_SESSION_H),
            )
            .padding(10, 14)
            .gap(8)
            .align(Align::Stretch)
            .justify(Justify::SpaceBetween)
            .child(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .justify(Justify::SpaceBetween)
                    .child(
                        Text::new("Session").style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(type_label_small()),
                        ),
                    )
                    .child(lock_tile(theme.clone(), locked)),
            )
            .child(hdiv())
            .child(
                Row::new()
                    .gap(12)
                    .align(Align::Center)
                    .child(row(
                        44.0,
                        true,
                        (
                            power_actions[0].0,
                            power_actions[0].1,
                            power_actions[0].2,
                            power_actions[0].3.clone(),
                            power_actions[0].4,
                        ),
                    ))
                    .child(row(
                        44.0,
                        true,
                        (
                            power_actions[1].0,
                            power_actions[1].1,
                            power_actions[1].2,
                            power_actions[1].3.clone(),
                            power_actions[1].4,
                        ),
                    ))
                    .child(row(
                        44.0,
                        true,
                        (
                            power_actions[2].0,
                            power_actions[2].1,
                            power_actions[2].2,
                            power_actions[2].3.clone(),
                            power_actions[2].4,
                        ),
                    ))
                    .child(row(
                        44.0,
                        true,
                        (
                            power_actions[3].0,
                            power_actions[3].1,
                            power_actions[3].2,
                            power_actions[3].3.clone(),
                            power_actions[3].4,
                        ),
                    )),
            )
    } else {
        m3_card(theme)
            .style(Style::new().grow(1.0).height(card_h))
            .padding(16, 16)
            .gap(PANE_GAP as u32)
            .align(Align::Stretch)
            .justify(Justify::SpaceBetween)
            .child(
                Text::new("Session").style(
                    Style::new()
                        .color(theme.get().palette.text_muted)
                        .font(type_label_small()),
                ),
            )
            .child(lock_tile(theme.clone(), locked))
            .child(hdiv())
            .child(if stack_actions {
                Column::new()
                    .gap(PANE_GAP as u32)
                    .align(Align::Stretch)
                    .child(row(
                        74.0,
                        false,
                        (
                            power_actions[0].0,
                            power_actions[0].1,
                            power_actions[0].2,
                            power_actions[0].3.clone(),
                            power_actions[0].4,
                        ),
                    ))
                    .child(hdiv())
                    .child(row(
                        74.0,
                        false,
                        (
                            power_actions[1].0,
                            power_actions[1].1,
                            power_actions[1].2,
                            power_actions[1].3.clone(),
                            power_actions[1].4,
                        ),
                    ))
                    .child(hdiv())
                    .child(row(
                        74.0,
                        false,
                        (
                            power_actions[2].0,
                            power_actions[2].1,
                            power_actions[2].2,
                            power_actions[2].3.clone(),
                            power_actions[2].4,
                        ),
                    ))
                    .child(hdiv())
                    .child(row(
                        74.0,
                        false,
                        (
                            power_actions[3].0,
                            power_actions[3].1,
                            power_actions[3].2,
                            power_actions[3].3.clone(),
                            power_actions[3].4,
                        ),
                    ))
            } else {
                let grid_gap = 12.0;
                Column::new()
                    .gap(grid_gap as u32)
                    .align(Align::Stretch)
                    .justify(Justify::Center)
                    .child(
                        Row::new()
                            .gap(grid_gap as u32)
                            .align(Align::Center)
                            .child(abox((
                                power_actions[0].0,
                                power_actions[0].1,
                                power_actions[0].2,
                                power_actions[0].3.clone(),
                                power_actions[0].4,
                            )))
                            .child(abox((
                                power_actions[1].0,
                                power_actions[1].1,
                                power_actions[1].2,
                                power_actions[1].3.clone(),
                                power_actions[1].4,
                            ))),
                    )
                    .child(
                        Row::new()
                            .gap(grid_gap as u32)
                            .align(Align::Center)
                            .child(abox((
                                power_actions[2].0,
                                power_actions[2].1,
                                power_actions[2].2,
                                power_actions[2].3.clone(),
                                power_actions[2].4,
                            )))
                            .child(abox((
                                power_actions[3].0,
                                power_actions[3].1,
                                power_actions[3].2,
                                power_actions[3].3.clone(),
                                power_actions[3].4,
                            ))),
                    )
            })
    };
    if compact {
        Column::new()
            .gap(BAR_GAP as u32)
            .style(
                Style::new()
                    .width(layout.content_width)
                    .height(layout.content_height)
                    .color(theme.get().palette.text),
            )
            .child(actions_card)
            .child(
                Row::new()
                    .gap(BAR_GAP as u32)
                    .align(Align::Stretch)
                    .style(Style::new().width(layout.content_width).height(card_h))
                    .child(battery_card)
                    .child(profile_card),
            )
    } else {
        Column::new()
            .gap(PANE_GAP as u32)
            .style(
                Style::new()
                    .width(layout.content_width)
                    .height(card_h)
                    .color(theme.get().palette.text),
            )
            .child(
                Row::new()
                    .gap(PANE_GAP as u32)
                    .align(Align::Stretch)
                    .style(Style::new().width(layout.content_width).height(card_h))
                    .child(battery_card)
                    .child(profile_card)
                    .child(actions_card),
            )
    }
}
