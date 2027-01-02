//! Tab 1 — Home: the compact bento grid described for Noctalia v5.8.0.
//!
//! A full-width system banner, a bottom row split 58/42 between a stacked
//! media + clock/weather column and a 2x3 quick-toggle grid. Everything is
//! sized from `TabLayout` so the hub stays inside its width/height budget.

use std::time::{Duration, Instant};

use crate::globals::AppearanceGlobals;
use crate::icons::Icon;
use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;

const GAP: u32 = 10;
const BANNER_H: f32 = 125.0;
const WORKSPACE_H: f32 = 38.0;
const MEDIA_H: f32 = 104.0;
const CLOCK_H: f32 = 96.0;
const TILE_H: f32 = 58.0;
const TILE_GAP: f32 = 8.0;
const COL_GAP: f32 = 10.0;
const BOTTOM_LEFT_RATIO: f32 = 0.58;

/// Proportional 58/42 split of the available width. Both columns shrink to
/// the hub budget (658px rail content / 716px notch root) with a 10px gutter.
fn home_split(content_width: f32) -> (f32, f32) {
    let available = (content_width - COL_GAP).max(0.0);
    let left = (available * BOTTOM_LEFT_RATIO).max(0.0);
    let right = (available - left).max(0.0);
    (left, right)
}

fn read_uptime_secs() -> f64 {
    std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| text.split_whitespace().next()?.parse().ok())
        .unwrap_or(0.0)
}

fn fetch_wifi_on() -> bool {
    if let Ok(out) = std::process::Command::new("nmcli")
        .args(["radio", "wifi"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        return text.trim().eq_ignore_ascii_case("enabled");
    }
    if let Ok(out) = std::process::Command::new("rfkill")
        .args(["list", "wifi"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        let soft_blocked = text
            .lines()
            .any(|l| l.trim().eq_ignore_ascii_case("Soft blocked: yes"));
        let hard_blocked = text
            .lines()
            .any(|l| l.trim().eq_ignore_ascii_case("Hard blocked: yes"));
        !soft_blocked && !hard_blocked
    } else {
        true
    }
}

fn format_uptime(secs: f64) -> String {
    let secs = secs.max(0.0) as u64;
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    if h > 0 {
        format!("{}h {:02}m", h, m)
    } else {
        format!("{:02}m", m)
    }
}

fn fmt_duration(d: Option<Duration>) -> String {
    match d {
        Some(d) => {
            let secs = d.as_secs();
            format!("{}:{:02}", secs / 60, secs % 60)
        }
        None => "--:--".to_string(),
    }
}

fn weather_icon(cond: Option<Condition>) -> Icon {
    match cond {
        Some(Condition::Clear) => Icon::WeatherSunny,
        Some(Condition::PartlyCloudy) | Some(Condition::Overcast) => Icon::WeatherCloudy,
        Some(Condition::Rain) | Some(Condition::Drizzle) | Some(Condition::Thunderstorm) => {
            Icon::WeatherRain
        }
        Some(Condition::Snow) => Icon::WeatherSnow,
        _ => Icon::WeatherCloudy,
    }
}

fn condition_label(cond: Condition) -> &'static str {
    match cond {
        Condition::Clear => "Clear",
        Condition::PartlyCloudy => "Partly Cloudy",
        Condition::Overcast => "Overcast",
        Condition::Fog => "Fog",
        Condition::Drizzle => "Drizzle",
        Condition::Rain => "Rain",
        Condition::Snow => "Snow",
        Condition::Thunderstorm => "Thunderstorm",
        Condition::Unknown => "Unknown",
        _ => "Unknown",
    }
}

fn transport_button(
    theme: Memo<Theme>,
    icon: impl Fn() -> Icon + 'static + Clone,
    filled: bool,
    color: impl Fn() -> Color + 'static + Clone,
    size: f32,
    on_click: impl Fn() + 'static + Clone,
) -> Button {
    let icon = icon.clone();
    let color_icon = color.clone();
    let color_style = color.clone();
    let on_click = on_click.clone();
    Button::new(m3_icon_fn(
        move || icon(),
        move || filled,
        move || color_icon(),
        size,
    ))
    .style(move || {
        Style::new()
            .width(size)
            .height(size)
            .radius(size / 2.0)
            .background(theme.get().surface_container_highest())
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .color(color_style())
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_cx| on_click())
}

pub fn home_tab(
    cx: &Cx,
    globals: AppearanceGlobals,
    theme: Memo<Theme>,
    layout: TabLayout,
    _on_select: impl Fn(&str) + 'static + Clone,
) -> Column {
    let mpris = cx.mpris();
    let players = mpris.players();

    let blue_light = globals.signals.blue_light.clone();
    let bluetooth_on = globals.signals.bluetooth.clone();
    let bluetooth_powered = cx.signal(bluetooth_on.get());

    let wifi_on = cx.signal(fetch_wifi_on());
    {
        let wifi_on = wifi_on.clone();
        let poll = cx.interval(Duration::from_secs(3), move || {
            wifi_on.set(fetch_wifi_on());
        });
        let _ = poll;
    }

    let caffeine = cx.signal(false);
    let notifs_dnd = cx.signal(false);
    let performance = cx.signal(false);

    let clock = cx.clock(Precision::Second);

    let uptime_secs = cx.signal(0.0f64);
    let _uptime_tick = cx.interval(Duration::from_secs(60), move || {
        uptime_secs.set(read_uptime_secs());
    });

    let weather_location = std::fs::read_to_string(format!(
        "{}/.config/notch-niri/weather.json",
        std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
    ))
    .ok()
    .and_then(|text| {
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        let lat = value.get("lat")?.as_f64()?;
        let lon = value.get("lon")?.as_f64()?;
        Some((lat, lon))
    });
    let weather_http = {
        let (lat, lon) = weather_location.unwrap_or((52.52, 13.40));
        let url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
             &current=temperature_2m,weather_code&timezone=auto"
        );
        cx.http_get(url).stopped()
    };
    let weather_now = cx.memo(move || {
        let body = weather_http.body().get()?;
        let value: serde_json::Value = serde_json::from_str(&body).ok()?;
        let current = value.get("current")?;
        let temperature = current.get("temperature_2m")?.as_f64()?;
        let code = current.get("weather_code")?.as_u64()? as u16;
        Some((temperature, Condition::from_wmo(code)))
    });
    weather_http.refresh();
    let _weather_interval = cx.interval(Duration::from_secs(60), move || {
        weather_http.refresh();
    });

    let niri = cx.niri();
    let niri_ws = cx.memo({
        let niri = niri.clone();
        move || niri.workspaces().get().len()
    });

    let active_player =
        cx.memo(move || players.with(|list| crate::tabs::media::select_display_player(list)));
    let mpris_length = cx.memo(move || active_player.with(|p| p.as_ref().and_then(|p| p.length)));
    let mpris_clock = cx.clock(Precision::Second);
    let mpris_position = cx.memo(move || {
        let _ = mpris_clock.get();
        active_player.with(|p| p.as_ref().map(|p| p.position_at(Instant::now())))
    });
    let has_player = cx.memo(move || active_player.with(|p| p.is_some()));
    let playing = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .map_or(false, |p| p.status == PlaybackStatus::Playing)
        })
    });
    let mpris_title = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .map_or_else(|| "Nothing playing".to_string(), |p| p.title.clone())
        })
    });
    let mpris_artist = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref().map_or_else(String::new, |p| {
                if p.artists.is_empty() {
                    "Unknown Artist".to_string()
                } else {
                    p.artists.join(", ")
                }
            })
        })
    });

    let art_url = cx.memo(move || {
        active_player.with(|p| p.as_ref().map_or_else(String::new, |p| p.art_url.clone()))
    });
    let art_identity = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref().map_or_else(String::new, |p| {
                format!("{}\u{1f}{}", p.title, p.artists.join(", "))
            })
        })
    });
    let art_signal = crate::art::track(cx, art_url, art_identity);
    let mpris_art = cx.memo(move || art_signal.get());
    let art_last_path = cx.signal(Option::<std::path::PathBuf>::None);
    let art_last_present = cx.signal(false);
    let art_reload = cx.signal(0u32);
    let _art_retry = cx.interval(Duration::from_millis(100), move || {
        let url = art_url.get();
        if (url.starts_with("http://") || url.starts_with("https://")) && mpris_art.get().is_none()
        {
            crate::art::refresh(&art_signal, &url, &art_identity.get());
        }
    });
    let _art_poll = cx.interval(Duration::from_secs(2), move || {
        let path = mpris_art.get();
        let present = path.as_ref().map(|p| p.exists()).unwrap_or(false);
        let changed = path.as_ref() != art_last_path.get().as_ref();
        let appeared = !art_last_present.get() && present;
        let disappeared = art_last_present.get() && !present;
        if changed || appeared || disappeared {
            art_last_path.set(path.clone());
            art_last_present.set(present);
            art_reload.set(art_reload.get() + 1);
        }
    });

    let w = layout.content_width;
    let h = layout.content_height;
    let banner_h = BANNER_H.min(h * 0.42).max(96.0);
    let workspace_h = WORKSPACE_H.min(h - banner_h - 2.0 * GAP as f32).max(0.0);
    let bottom_h = (h - banner_h - workspace_h - 2.0 * GAP as f32).max(0.0);
    let tile_h = TILE_H.min((bottom_h - 2.0 * TILE_GAP) / 3.0).max(0.0);
    let grid_h = 3.0 * tile_h + 2.0 * TILE_GAP;
    let (left_w, right_w) = home_split(w);
    let tile_w = ((right_w - TILE_GAP) / 2.0).max(0.0);
    let media_content_w = (left_w - 28.0).max(1.0);
    let transport_w = 108.0;
    let text_w = (media_content_w - 64.0 - 12.0 - transport_w - 12.0).max(1.0);

    let ap_prev = active_player.clone();
    let ap_play = active_player.clone();
    let ap_next = active_player.clone();
    let mpris_prev = mpris.clone();
    let mpris_play = mpris.clone();
    let mpris_next = mpris.clone();
    let on_prev = move || {
        ap_prev.with(|p| {
            if let Some(p) = p.as_ref() {
                mpris_prev.previous(&p.id);
            }
        });
    };
    let on_play = move || {
        ap_play.with(|p| {
            if let Some(p) = p.as_ref() {
                mpris_play.play_pause(&p.id);
            }
        });
    };
    let on_next = move || {
        ap_next.with(|p| {
            if let Some(p) = p.as_ref() {
                mpris_next.next(&p.id);
            }
        });
    };
    let play_icon = move || {
        if playing.get() {
            Icon::Pause
        } else {
            Icon::Play
        }
    };
    let status_word = move || {
        if !has_player.get() {
            "Nothing playing"
        } else if playing.get() {
            "Playing"
        } else {
            "Paused"
        }
    };

    let art_tile = {
        let theme = theme.clone();
        let mpris_art = mpris_art.clone();
        let art_reload = art_reload.clone();
        move || {
            let theme_memo = theme.clone();
            Column::new()
                .style(
                    Style::new()
                        .width(64.0)
                        .height(64.0)
                        .radius(10.0)
                        .clip(true),
                )
                .children_keyed(
                    move || {
                        let path = mpris_art.get();
                        let reload = art_reload.get();
                        match path.as_ref().filter(|p| p.exists()) {
                            Some(p) => vec![(p.clone(), reload)],
                            None => vec![(std::path::PathBuf::new(), u32::MAX)],
                        }
                    },
                    |(path, reload)| (path.clone(), *reload),
                    move |_cx, item| {
                        let (path, _reload) = item.get();
                        let t = theme_memo.get();
                        if path.as_os_str().is_empty() {
                            Column::new()
                                .style(
                                    Style::new()
                                        .width(64.0)
                                        .height(64.0)
                                        .radius(10.0)
                                        .background(t.surface_container_highest()),
                                )
                                .align(Align::Center)
                                .justify(Justify::Center)
                                .child(m3_icon_fn(
                                    move || Icon::Album,
                                    move || true,
                                    move || t.palette.accent,
                                    24.0,
                                ))
                        } else {
                            Column::new()
                                .style(
                                    Style::new()
                                        .width(64.0)
                                        .height(64.0)
                                        .radius(10.0)
                                        .clip(true),
                                )
                                .child(
                                    Image::new(path.clone())
                                        .decode_size((64, 64))
                                        .fit(Fit::Cover)
                                        .width(64)
                                        .height(64),
                                )
                        }
                    },
                )
        }
    };

    let media_card = m3_card(theme)
        .style(
            Style::new()
                .background(theme.get().card_fill())
                .border(1.0, theme.get().card_border())
                .radius(CARD_RADIUS)
                .clip(true)
                .width(left_w)
                .height(MEDIA_H),
        )
        .padding(14, 14)
        .child(
            Row::new()
                .gap(12)
                .align(Align::Center)
                .style(Style::new().width(media_content_w).height(MEDIA_H - 28.0))
                .child(art_tile())
                .child(
                    Column::new()
                        .align(Align::Start)
                        .gap(2)
                        .style(Style::new().width(text_w).clip(true))
                        .child(
                            Text::new(move || mpris_title.get())
                                .elide(Elide::End)
                                .style(
                                    Style::new()
                                        .color(theme.get().palette.text)
                                        .font(text_bold(15.0)),
                                ),
                        )
                        .child(
                            Text::new(move || mpris_artist.get())
                                .elide(Elide::End)
                                .style(
                                    Style::new()
                                        .color(theme.get().palette.text_muted)
                                        .font(text(11.0)),
                                ),
                        )
                        .child(
                            Row::new()
                                .gap(6)
                                .align(Align::Center)
                                .child(Column::new().style(move || {
                                    Style::new().width(6.0).height(6.0).radius(3.0).background(
                                        if playing.get() {
                                            theme.get().palette.accent
                                        } else {
                                            theme.get().palette.text_muted
                                        },
                                    )
                                }))
                                .child(
                                    Text::new(move || {
                                        format!(
                                            "{} • {}/{}",
                                            status_word(),
                                            fmt_duration(mpris_position.get()),
                                            fmt_duration(mpris_length.get())
                                        )
                                    })
                                    .style(
                                        Style::new()
                                            .color(theme.get().palette.text_muted)
                                            .font(text(11.0)),
                                    ),
                                ),
                        )
                        .child(
                            Stack::new()
                                .style(Style::new().width(text_w).height(3.0))
                                .child(Column::new().style(move || {
                                    Style::new()
                                        .width(text_w)
                                        .height(3.0)
                                        .radius(RADIUS_PILL)
                                        .background(theme.get().surface_container())
                                }))
                                .child(Column::new().style(move || {
                                    let len = mpris_length.get().map_or(0.0, |d| d.as_secs_f32());
                                    let pos = mpris_position.get().map_or(0.0, |d| d.as_secs_f32());
                                    let frac = if len > 0.0 {
                                        (pos / len).clamp(0.0, 1.0)
                                    } else {
                                        0.0
                                    };
                                    Style::new()
                                        .width((text_w * frac).max(0.0))
                                        .height(3.0)
                                        .radius(RADIUS_PILL)
                                        .background(theme.get().palette.accent)
                                })),
                        ),
                )
                .child(
                    Row::new()
                        .gap(6)
                        .align(Align::Center)
                        .style(Style::new().width(transport_w).height(MEDIA_H - 28.0))
                        .child(transport_button(
                            theme,
                            move || Icon::SkipPrevious,
                            false,
                            move || theme.get().palette.text_muted,
                            28.0,
                            on_prev,
                        ))
                        .child(transport_button(
                            theme,
                            play_icon,
                            true,
                            move || theme.get().palette.text,
                            34.0,
                            on_play,
                        ))
                        .child(transport_button(
                            theme,
                            move || Icon::SkipNext,
                            false,
                            move || theme.get().palette.text_muted,
                            28.0,
                            on_next,
                        )),
                ),
        );

    let weather_text = move || {
        weather_now.with(|now| match now {
            Some((temp, cond)) => format!("{:.0}° {}", temp, condition_label(*cond)),
            None => "--° --".to_string(),
        })
    };

    let clock_card = m3_card(theme)
        .style(
            Style::new()
                .background(theme.get().card_fill())
                .border(1.0, theme.get().card_border())
                .radius(CARD_RADIUS)
                .clip(true)
                .width(left_w)
                .height(CLOCK_H),
        )
        .padding(14, 14)
        .child(
            Row::new()
                .gap(14)
                .align(Align::Center)
                .style(Style::new().width(media_content_w).height(CLOCK_H - 28.0))
                .child(
                    Column::new()
                        .align(Align::Center)
                        .style(Style::new().width(140.0))
                        .child(
                            Text::new(move || clock.with(|c| c.strftime("%H:%M").to_string()))
                                .style(
                                    Style::new()
                                        .color(theme.get().palette.text)
                                        .font(text_bold(28.0)),
                                ),
                        ),
                )
                .child(
                    Column::new()
                        .align(Align::Start)
                        .gap(4)
                        .style(
                            Style::new()
                                .width(media_content_w - 140.0 - 14.0)
                                .clip(true),
                        )
                        .child(
                            Text::new(move || {
                                clock.with(|c| c.strftime("%A, %m/%d/%Y").to_string())
                            })
                            .style(
                                Style::new()
                                    .color(theme.get().palette.text)
                                    .font(text(12.0)),
                            ),
                        )
                        .child(
                            Row::new()
                                .gap(6)
                                .align(Align::Center)
                                .child(m3_icon_fn(
                                    move || {
                                        weather_icon(
                                            weather_now.with(|now| now.as_ref().map(|(_, c)| *c)),
                                        )
                                    },
                                    move || false,
                                    move || theme.get().palette.accent,
                                    14.0,
                                ))
                                .child(
                                    Text::new(weather_text).elide(Elide::End).style(
                                        Style::new()
                                            .color(theme.get().palette.text)
                                            .font(text(12.0)),
                                    ),
                                ),
                        ),
                ),
        );

    let make_tile = {
        let theme = theme.clone();
        let wifi_on = wifi_on.clone();
        let bluetooth_powered = bluetooth_powered.clone();
        let caffeine = caffeine.clone();
        let blue_light = blue_light.clone();
        let notifs_dnd = notifs_dnd.clone();
        let performance = performance.clone();
        move |idx: u32| -> Button {
            let (label, glyph) = match idx {
                0 => ("Wi-Fi", "wifi"),
                1 => ("Bluetooth", "bluetooth"),
                2 => ("Caffeine", "bolt"),
                3 => ("Night Light", "brightness_low"),
                4 => ("DND", "do_not_disturb"),
                _ => ("Performance", "memory"),
            };
            let wifi_active = wifi_on.clone();
            let bt_active = bluetooth_powered.clone();
            let caffeine_active = caffeine.clone();
            let light_active = blue_light.clone();
            let dnd_active = notifs_dnd.clone();
            let perf_active = performance.clone();
            let active = move || match idx {
                0 => wifi_active.get(),
                1 => bt_active.get(),
                2 => caffeine_active.get(),
                3 => light_active.get(),
                4 => dnd_active.get(),
                _ => perf_active.get(),
            };
            let wifi_click = wifi_on.clone();
            let bt_click = bluetooth_powered.clone();
            let caffeine_click = caffeine.clone();
            let light_click = blue_light.clone();
            let dnd_click = notifs_dnd.clone();
            let perf_click = performance.clone();
            let on_click = move || match idx {
                0 => {
                    let next = !wifi_click.get();
                    wifi_click.set(next);
                    let cmd = if next {
                        "nmcli radio wifi on"
                    } else {
                        "nmcli radio wifi off"
                    };
                    let _ = std::process::Command::new("sh").args(["-c", cmd]).status();
                }
                1 => {
                    let next = !bt_click.get();
                    bt_click.set(next);
                    let _ = std::process::Command::new("bluetoothctl")
                        .args(["power", "toggle"])
                        .status();
                }
                2 => caffeine_click.update(|v| *v = !*v),
                3 => light_click.update(|v| *v = !*v),
                4 => dnd_click.update(|v| *v = !*v),
                _ => perf_click.update(|v| *v = !*v),
            };
            m3_quick_tile(theme, label, glyph, active, on_click, tile_w, tile_h)
        }
    };

    let quick_grid = Grid::new()
        .columns(2)
        .column_gap(TILE_GAP as u32)
        .row_gap(TILE_GAP as u32)
        .style(Style::new().width(right_w).height(grid_h))
        .children_keyed(
            move || (0..6u32).collect::<Vec<_>>(),
            |idx| *idx,
            move |_cx, idx| make_tile(idx.get()),
        );

    let banner = Column::new()
        .padding(12, 12)
        .style(move || {
            Style::new()
                .gradient(
                    Gradient::linear(
                        90.0,
                        theme.get().surface_container_high(),
                        theme.get().surface_container_lowest(),
                    )
                    .stop(0.35, theme.get().surface_container()),
                )
                .border(1.0, theme.get().card_border())
                .radius(CARD_RADIUS)
                .clip(true)
                .width(w)
                .height(banner_h)
        })
        .child(
            Row::new()
                .gap(12)
                .align(Align::Center)
                .style(Style::new().width(w - 24.0).height(banner_h - 24.0))
                .child(
                    Column::new()
                        .style(
                            Style::new()
                                .width(40.0)
                                .height(40.0)
                                .radius(20.0)
                                .background(
                                    theme.get().surface_container_highest().with_alpha(0.5),
                                ),
                        )
                        .align(Align::Center)
                        .justify(Justify::Center)
                        .child(
                            Text::new("a").style(
                                Style::new()
                                    .font(text_bold(18.0))
                                    .color(theme.get().palette.text),
                            ),
                        ),
                )
                .child(
                    Column::new()
                        .align(Align::Start)
                        .gap(1)
                        .style(Style::new().width(190.0).clip(true))
                        .child(
                            Text::new("arch5").style(
                                Style::new()
                                    .font(text_bold(16.0))
                                    .color(theme.get().palette.text),
                            ),
                        )
                        .child(
                            Text::new("arch5@cachyos-x8664").elide(Elide::End).style(
                                Style::new()
                                    .font(text(11.0))
                                    .color(theme.get().palette.text_muted),
                            ),
                        ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Column::new()
                        .align(Align::End)
                        .gap(3)
                        .child(
                            Row::new()
                                .gap(6)
                                .align(Align::Center)
                                .child(m3_icon_fn(
                                    move || Icon::Schedule,
                                    move || false,
                                    move || theme.get().palette.text_muted,
                                    12.0,
                                ))
                                .child(
                                    Text::new(move || {
                                        format!("Uptime {}", format_uptime(uptime_secs.get()))
                                    })
                                    .style(
                                        Style::new()
                                            .font(text(11.0))
                                            .color(theme.get().palette.text),
                                    ),
                                ),
                        )
                        .child(
                            Row::new()
                                .gap(6)
                                .align(Align::Center)
                                .child(m3_icon_fn(
                                    move || Icon::Monitor,
                                    move || false,
                                    move || theme.get().palette.text_muted,
                                    12.0,
                                ))
                                .child(
                                    Text::new(move || {
                                        format!("Niri · {} workspaces", niri_ws.get())
                                    })
                                    .style(
                                        Style::new()
                                            .font(text(11.0))
                                            .color(theme.get().palette.text_muted),
                                    ),
                                ),
                        ),
                ),
        );

    let workspace_strip = {
        let niri = niri.clone();
        let workspaces = niri.workspaces();
        let theme = theme.clone();
        Column::new()
            .style(move || {
                let t = theme.get();
                Style::new()
                    .width(w)
                    .height(WORKSPACE_H)
                    .background(t.surface_container())
                    .border(1.0, t.card_border())
                    .radius(CARD_RADIUS)
                    .clip(true)
            })
            .padding(0, 8)
            .align(Align::Center)
            .justify(Justify::Center)
            .child(
                Row::new()
                    .gap(6)
                    .align(Align::Center)
                    .style(Style::new().width((w - 16.0).max(1.0)).height(24.0))
                    .children_keyed(
                        move || (1u32..=9).collect::<Vec<_>>(),
                        |idx| *idx,
                        move |_cx, idx| {
                            let idx = idx.get();
                            let workspaces = workspaces.clone();
                            let theme = theme.clone();
                            let niri = niri.clone();
                            Button::new(
                                Column::new()
                                    .align(Align::Center)
                                    .justify(Justify::Center)
                                    .child(Text::new(idx.to_string()).style(move || {
                                        let ws = workspaces.with(|list| {
                                            list.iter().find(|w| w.idx == idx).cloned()
                                        });
                                        let focused =
                                            ws.as_ref().map(|w| w.is_focused).unwrap_or(false);
                                        let occupied = ws
                                            .map(|w| w.active_window_id.is_some())
                                            .unwrap_or(false);
                                        let t = theme.get();
                                        let fg = if focused {
                                            t.on_primary()
                                        } else if occupied {
                                            t.palette.text
                                        } else {
                                            t.palette.text_muted
                                        };
                                        Style::new().font(type_label_small()).color(fg)
                                    })),
                            )
                            .style(move || {
                                let ws = workspaces
                                    .with(|list| list.iter().find(|w| w.idx == idx).cloned());
                                let focused = ws.as_ref().map(|w| w.is_focused).unwrap_or(false);
                                let occupied =
                                    ws.map(|w| w.active_window_id.is_some()).unwrap_or(false);
                                let t = theme.get();
                                let (bg, fg, border) = if focused {
                                    (t.primary(), t.on_primary(), t.primary())
                                } else if occupied {
                                    (t.surface_container_high(), t.palette.text, t.card_border())
                                } else {
                                    (
                                        t.surface_container_lowest(),
                                        t.palette.text_muted,
                                        t.card_border(),
                                    )
                                };
                                Style::new()
                                    .width(64.0)
                                    .height(24.0)
                                    .radius(8.0)
                                    .background(bg)
                                    .border(1.0, border)
                                    .color(fg)
                            })
                            .cursor(CursorShape::Pointer)
                            .on_click(move |_| {
                                if let Some(w) = workspaces
                                    .with(|list| list.iter().find(|w| w.idx == idx).cloned())
                                {
                                    niri.focus_workspace(w.id);
                                }
                            })
                        },
                    ),
            )
    };

    let left_col = Column::new()
        .style(Style::new().width(left_w).height(bottom_h))
        .gap(GAP as u32)
        .child(media_card)
        .child(clock_card);

    let right_col = Column::new()
        .style(Style::new().width(right_w).height(bottom_h))
        .child(Spacer::new().style(Style::new().grow(1.0)))
        .child(quick_grid)
        .child(Spacer::new().style(Style::new().grow(1.0)));

    let body = Column::new()
        .gap(GAP as u32)
        .style(Style::new().width(w).height(h))
        .child(banner)
        .child(workspace_strip)
        .child(
            Row::new()
                .gap(GAP as u32)
                .style(Style::new().width(w).height(bottom_h))
                .child(left_col)
                .child(right_col),
        );

    m3_tab_shell(body, w, h)
}
