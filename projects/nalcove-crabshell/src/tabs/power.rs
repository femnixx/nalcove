//! Tab 15 — Power. Battery telemetry (UPower), performance profile
//! (power-profiles-daemon), charge limit, and system power actions
//! (systemctl poweroff / reboot / suspend, niri msg action quit).
//! NO ext-session-lock or screen-lock APIs anywhere.

use crabshell::prelude::*;
use std::rc::Rc;
use crate::tabs::run;
use crate::theme::*;
use crate::ui::m3_card;

fn fmt_duration(secs: u64) -> String {
	let h = secs / 3600;
	let m = (secs % 3600) / 60;
	format!("{h}h {m}m")
}

pub fn power_tab(cx: &Cx, theme: Signal<Theme>) -> Column {
	let upower = cx.upower();
	let display = upower.display_device();
	let profiles = cx.power_profiles();
	let _niri = cx.niri();

	let has_battery = cx.memo(move || {
		display.with(|d| d.as_ref().map_or(false, |d| d.kind == DeviceKind::Battery && d.present))
	});

	let bat_pct = cx.memo(move || {
		display.with(|d| d.as_ref().map_or(0.0, |d| d.percent)) as u32
	});

	let is_charging = cx.memo(move || {
		display.with(|d| d.as_ref().map_or(false, |d| d.state == BatteryState::Charging))
	});

	let is_discharging = cx.memo(move || {
		display.with(|d| d.as_ref().map_or(false, |d| d.state == BatteryState::Discharging))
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

	let energy_rate = cx.memo(move || {
		display.with(|d| d.as_ref().map_or(0.0, |d| d.energy_rate))
	});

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
	let has_threshold = cx.signal(false);

	let set_charge_limit = move |limit80: bool| {
		charge_limit_80.set(limit80);
		has_threshold.set(true);
		let pct = if limit80 { "80" } else { "100" };
		let cons = if limit80 { "1" } else { "0" };
		run("sh", &["-c", &format!(
			"for f in /sys/class/power_supply/BAT*/charge_control_end_threshold; do [ -e \"$f\" ] && echo {pct} > \"$f\" 2>/dev/null; done; for c in /sys/bus/platform/drivers/ideapad_acpi/VPC2004:00/conservation_mode; do [ -e \"$c\" ] && echo {cons} > \"$c\" 2>/dev/null; done"
		)]);
	};

	let battery_card = m3_card(theme)
		.style(Style::new().width(290.0).height(TAB_CONTENT_H))
		.gap(PANE_GAP as u32)
		.justify(Justify::SpaceBetween)
		.child(
			Row::new()
				.align(Align::Center)
				.justify(Justify::SpaceBetween)
				.style(Style::new().height(20.0))
				.child(Text::new("BATTERY").style(Style::new().color(theme.get().palette.text_muted).font(type_label_small())))
				.child(
					Column::new()
						.align(Align::Center)
						.justify(Justify::Center)
						.padding(0, 10)
						.style(Style::new()
							.height(22.0)
							.radius(RADIUS_MD)
							.background(if is_charging.get() { theme.get().palette.surface_alt } else { Color::rgba(theme.get().palette.success.r, theme.get().palette.success.g, theme.get().palette.success.b, 0x3C) })
							.border(1.0, if is_charging.get() { theme.get().palette.accent } else { theme.get().palette.success }))
						.child(Text::new(move || state_text.get()).style(Style::new()
							.color(if is_charging.get() { theme.get().palette.accent } else { theme.get().palette.success })
							.font(type_label_small()))),
				),
		)
		.child_when(
			move || has_battery.get(),
			move |_cx| {
				Column::new()
					.gap(8)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(40.0))
							.child(
								Text::new(move || format!("{}%", bat_pct.get()))
									.style(Style::new().color(if bat_pct.get() <= 20 && is_discharging.get() { theme.get().palette.danger } else { theme.get().palette.text }).font(type_display_small())),
							)
							.child_when(
								move || is_charging.get(),
								move |_cx| {
									crate::ui::icon_text_fn(move || crate::icons::Icon::Settings, move || false, move || theme.get().palette.accent, 18.0)
								},
							),
					)
					.child(
						Row::new()
							.gap(4)
							.align(Align::Center)
							.style(Style::new().height(8.0))
							.child(
								Column::new()
									.style(Style::new().grow(1.0).height(8.0).background(muted_track(&theme.get().palette)).radius(RADIUS_PILL))
									.child_when(
										move || bat_pct.get() > 0,
										move |_cx| {
											Column::new()
												.style(move || {
													Style::new()
														.width((290.0 - 2.0 * CARD_PADDING) * bat_pct.get() as f32 / 100.0)
														.height(8.0)
														.background(if bat_pct.get() <= 20 && is_discharging.get() { theme.get().palette.danger } else { theme.get().palette.accent })
														.radius(RADIUS_PILL)
												})
										},
					)
							)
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
					.child(Text::new("No battery").style(Style::new().color(theme.get().palette.text_muted).font(type_body_medium())))
			},
		)
		.child(
			Row::new()
				.gap(SPACE_LG as u32)
				.align(Align::Center)
				.justify(Justify::SpaceBetween)
				.style(Style::new()
					.background(theme.get().palette.surface_alt)
					.border(1.0, theme.get().palette.border)
					.radius(RADIUS_MD))
				.padding(10, 14)
				.child(
					Column::new()
						.gap(0)
						.child(Text::new("RATE").style(Style::new().color(theme.get().palette.text_muted).font(type_label_small())))
						.child(Text::new(move || format!("{} W", energy_rate.get() as u32)).style(Style::new().color(theme.get().palette.text).font(type_title_small()))),
				)
				.child(
					Column::new()
						.gap(0)
						.child(Text::new(if is_charging.get() { "TO FULL" } else { "REMAINING" }).style(Style::new().color(theme.get().palette.text_muted).font(type_label_small())))
						.child(Text::new(move || {
							time_remaining.with(|t| {
								match t.as_ref() {
									Some(d) => fmt_duration(d.as_secs()),
									None => {
										if is_discharging.get() {
											"--".to_string()
										} else {
											"Plugged".to_string()
										}
									}
								}
							})
						}).style(Style::new().color(theme.get().palette.text).font(type_title_small())))
				)
				.child(
					Column::new()
						.gap(0)
						.child(Text::new("HEALTH").style(Style::new().color(theme.get().palette.text_muted).font(type_label_small())))
						.child(Text::new("Good").style(Style::new().color(theme.get().palette.accent).font(type_title_small()))),
				),
		);

	let profile_card = m3_card(theme)
		.style(Style::new().width(356.0).height(TAB_CONTENT_H))
		.gap(PANE_GAP as u32)
		.justify(Justify::SpaceBetween)
		.child(
			Text::new("PERFORMANCE PROFILE").style(Style::new().color(theme.get().palette.text_muted).font(type_label_small())),
		)
		.child(
			Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(64.0))
				.children_keyed(
					move || vec!["Saver", "Balanced", "Turbo"],
					|s| s.to_string(),
				move |_cx, label| {
					let label = label.get();
					let set_profile = set_profile.clone();
					let glyph = match label {
						"Saver" => "energy_savings_leaf",
						"Turbo" => "flash_on",
						_ => "speed",
					};
						Button::new(
							Column::new()
								.align(Align::Center)
								.justify(Justify::Center)
								.gap(5)
								.child(Text::new(glyph).style(move || {
									let active = profile.get() == label;
									Style::new().font(icon(16.0)).color(if active { theme.get().palette.accent } else { theme.get().palette.text_muted })
								}))
								.child(Text::new(label).style(move || {
									let active = profile.get() == label;
									Style::new().color(if active { theme.get().palette.text } else { theme.get().palette.text_muted }).font(type_body_medium())
								})),
						)
						.style(move || {
							let active = profile.get() == label;
							Style::new()
								.grow(1.0)
								.height(64.0)
								.radius(RADIUS_MD)
								.background(if active { theme.get().palette.surface_alt } else { theme.get().palette.surface_alt })
								.border(1.0, if active { theme.get().palette.accent } else { theme.get().palette.border })
								.color(if active { theme.get().palette.text } else { theme.get().palette.text_muted })
						})
						.cursor(CursorShape::Pointer)
						.on_click(move |_| set_profile(&label))
					},
				)
		)
		.child(
			Column::new()
				.style(
					Style::new()
						.grow(1.0)
						.background(theme.get().palette.surface_alt)
						.border(1.0, theme.get().palette.border)
						.radius(RADIUS_MD),
				)
				.padding(12, 14)
				.gap(8)
				.child(
					Column::new()
						.gap(2)
						.child(Text::new("MAX CHARGE LIMIT").style(Style::new().color(theme.get().palette.text).font(type_label_small())))
						.child(
							Text::new(move || {
								if has_threshold.get() {
									if charge_limit_80.get() { "80% Conservation active".to_string() } else { "100% Full Charge active".to_string() }
								} else {
									"Sysfs charge threshold not exposed by kernel".to_string()
								}
							})
							.style(Style::new().color(theme.get().palette.text_muted).font(type_body_small())),
						),
				)
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(Style::new().height(28.0).opacity(if has_threshold.get() { 1.0 } else { 0.45 }))
						.child(
							Button::new(Text::new("80% Conservation").style(Style::new().color(if charge_limit_80.get() { theme.get().on_accent() } else { theme.get().palette.text }).font(type_label_small())))
								.style(move || {
									Style::new()
										.grow(1.0)
										.height(28.0)
										.radius(RADIUS_SM)
										.background(if charge_limit_80.get() { theme.get().palette.accent } else { theme.get().palette.surface_alt })
										.border(1.0, if charge_limit_80.get() { theme.get().palette.accent } else { theme.get().palette.border }).color(theme.get().palette.text)
								})
								.cursor(CursorShape::Pointer)
								.on_click(move |_| set_charge_limit(true)),
						)
						.child(
							Button::new(Text::new("100% Full Charge").style(Style::new().color(if !charge_limit_80.get() { theme.get().on_accent() } else { theme.get().palette.text }).font(type_label_small())))
								.style(move || {
									Style::new()
										.grow(1.0)
										.height(28.0)
										.radius(RADIUS_SM)
										.background(if !charge_limit_80.get() { theme.get().palette.accent } else { theme.get().palette.surface_alt })
										.border(1.0, if !charge_limit_80.get() { theme.get().palette.accent } else { theme.get().palette.border }).color(theme.get().palette.text)
								})
								.cursor(CursorShape::Pointer)
								.on_click(move |_| set_charge_limit(false)),
						),
				),
		);

	let power_actions = [
		("Suspend", "bedtime", "systemctl", vec!["suspend"], theme.get().palette.text),
		("Reboot", "restart_alt", "systemctl", vec!["reboot"], theme.get().palette.warning),
		("Shutdown", "power_settings_new", "systemctl", vec!["poweroff"], theme.get().palette.danger),
		("Quit Niri", "logout", "niri", vec!["msg", "action", "quit"], theme.get().palette.text),
	];

	let actions_card = m3_card(theme)
		.style(Style::new().grow(1.0).height(TAB_CONTENT_H))
		.gap(PANE_GAP as u32)
		.justify(Justify::SpaceBetween)
		.child(Text::new("SESSION").style(Style::new().color(theme.get().palette.text_muted).font(type_label_small())))
		.child(
			Grid::new()
				.columns(2)
				.gap(8)
				.style(Style::new().grow(1.0))
				.children_keyed(
					move || power_actions.to_vec(),
					|a| a.0.to_string(),
					move |_cx, action| {
						let (label, glyph, cmd, args, color) = action.get();
						let cmd = cmd.to_string();
						let args: Vec<&str> = args.iter().map(|s| *s).collect();
						Button::new(
							Column::new()
								.align(Align::Center)
								.justify(Justify::Center)
								.gap(8)
								.child(Text::new(glyph).style(Style::new().font(icon(16.0)).color(color)))
								.child(Text::new(label).style(Style::new().color(theme.get().palette.text).font(type_title_small()))),
						)
						.style(Style::new().height(92.0).radius(RADIUS_MD).background(theme.get().palette.surface_alt).border(1.0, theme.get().palette.border).color(theme.get().palette.text))
						.cursor(CursorShape::Pointer)
						.on_click(move |_| run(&cmd, &args))
					},
				)
		);

	Column::new()
		.gap(PANE_GAP as u32)
		.style(
			Style::new()
				.width(EXPANDED_W)
				.height(EXPANDED_H)
				.padding(TAB_MARGIN_TOP as u32, TAB_MARGIN_X as u32)
				.padding_bottom(TAB_MARGIN_BOTTOM as u32)
				.color(theme.get().palette.text),
		)
		.child(
			Row::new()
				.gap(PANE_GAP as u32)
				.align(Align::Stretch)
				.style(Style::new().width(TAB_CONTENT_W).height(TAB_CONTENT_H))
				.child(battery_card)
				.child(profile_card)
				.child(actions_card),
		)
}
