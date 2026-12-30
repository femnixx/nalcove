//! Tab 1 — Home: the five-column bento grid from `HomeTab.qml`.
//!
//! Clock/status, output+input sliders with device dropdowns and brightness,
//! a recent-notes card, Bluetooth devices, and a right column with the
//! 2x5 workspace grid plus the 2x3 quick-toggle grid. Uses [`crate::ui`]
//! primitives throughout so nothing can overflow `layout.content_width × layout.content_height`.

use std::time::{Duration, Instant};

use crate::globals::AppearanceGlobals;
use crate::icons::Icon;
use crate::shell::TabLayout;
use crate::tabs::{notes_path, run, small_icon_button, watch_change};
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;

const GAP: u32 = 10;
#[allow(dead_code)]
const CARD_RADIUS: f32 = RADIUS_LG;

fn read_uptime_secs() -> f64 {
    std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| text.split_whitespace().next()?.parse().ok())
        .unwrap_or(0.0)
}

fn fetch_wifi_on() -> bool {
    // Preferred: NetworkManager reports the radio state.
    if let Ok(out) = std::process::Command::new("nmcli")
        .args(["radio", "wifi"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        return text.trim().eq_ignore_ascii_case("enabled");
    }
    // Fallback: rfkill lists blocked state.
    if let Ok(out) = std::process::Command::new("rfkill")
        .args(["list", "wifi"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        // "Soft blocked: no" / "Hard blocked: no" => radio is on.
        let soft_blocked = text
            .lines()
            .any(|l| l.trim().eq_ignore_ascii_case("Soft blocked: yes"));
        let hard_blocked = text
            .lines()
            .any(|l| l.trim().eq_ignore_ascii_case("Hard blocked: yes"));
        !soft_blocked && !hard_blocked
    } else {
        // No way to query; assume on so the UI isn't misleadingly off.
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

pub fn home_tab(
    cx: &Cx,
    globals: AppearanceGlobals,
    theme: Memo<Theme>,
    layout: TabLayout,
    _on_select: impl Fn(&str) + 'static + Clone,
) -> Column {
    let audio = cx.audio();
    let niri = cx.niri();
    let bluetooth = cx.bluetooth();

    let blue_light = globals.signals.blue_light;

    let out_vol = cx.signal(50.0);
    let in_vol = cx.signal(100.0);
    let brightness_service = cx.brightness();
    let brightness_service_for_effect = brightness_service.clone();
    let brightness_devices = brightness_service.devices();
    let initial_brightness = brightness_devices
        .get()
        .first()
        .map(|device| device.brightness as f32 * 100.0 / device.max_brightness.max(1) as f32)
        .unwrap_or(50.0);
    let bright = cx.signal(initial_brightness);
    let mut brightness_seeded = false;
    let cols = layout.columns() as usize;
    let card_w = layout.card_width(cols, GAP as f32);
    let two_w = layout.card_width(2, GAP as f32);
    let compact = layout.is_compact();
    cx.effect(move || {
        if !brightness_seeded {
            if let Some(device) = brightness_devices.get().first() {
                bright.set(device.brightness as f32 * 100.0 / device.max_brightness.max(1) as f32);
                brightness_seeded = true;
            }
        }
    });
    let last_brightness_apply = std::cell::Cell::new(None::<u32>);
    cx.effect(move || {
        let percent = bright.get().round().clamp(0.0, 100.0) as u32;
        let previous = last_brightness_apply.get();
        last_brightness_apply.set(Some(percent));
        if previous.is_none() {
            return;
        }
        if previous != Some(percent) {
            if let Some(device) = brightness_devices.get_untracked().first() {
                brightness_service_for_effect.set(
                    &device.name,
                    (percent as f32 / 100.0 * device.max_brightness as f32).round() as u32,
                );
            }
        }
    });
    let caffeine = cx.signal(false);
    let mic_muted = cx.signal(false);
    let out_muted = cx.signal(false);
    let active_ws = cx.signal(1u32);
    let notifs_dnd = cx.signal(false);
    // Real-time Wi-Fi state: fetched via `nmcli radio wifi` (falls back to
    // `rfkill list wifi` when nmcli is absent), polled every 3s and refreshed
    // on toggle so the button reflects the live status.
    let wifi_on = cx.signal(fetch_wifi_on());
    // Poll the live Wi-Fi state so the button tracks real hardware status.
    {
        let wifi_on = wifi_on;
        let poll = cx.interval(Duration::from_secs(3), move || {
            wifi_on.set(fetch_wifi_on());
        });
        let _ = poll;
    }
    // Pomodoro: 25-minute focus session. The tick drops the remaining
    // seconds; when it reaches zero the session stops and a notification fires.
    // "Taken from timer.rs" (`cx.interval(Duration::from_secs(1), ...)` pattern).
    let pomodoro = cx.signal(false);
    let pomodoro_left = cx.signal(25u32 * 60);
    {
        let pomodoro = pomodoro;
        let pomodoro_left = pomodoro_left;
        let tick = cx.interval(Duration::from_secs(1), move || {
            if !pomodoro.get() {
                return;
            }
            if pomodoro_left.get() > 1 {
                pomodoro_left.set(pomodoro_left.get() - 1);
            } else {
                pomodoro.set(false);
                pomodoro_left.set(25u32 * 60);
                let _ = std::process::Command::new("notify-send")
                    .args([
                        "-a",
                        "Notch",
                        "Pomodoro complete",
                        "Your focus session is finished.",
                    ])
                    .spawn();
            }
        });
        let _ = tick;
    }
    let niri_for_ws = niri.clone();
    cx.effect(move || {
        let all = niri_for_ws.workspaces().get();
        if let Some(fw) = all.iter().find(|w| w.is_focused) {
            active_ws.set(fw.idx);
        }
    });

    let out_default = audio.default_sink();
    let in_default = audio.default_source();
    let sinks = audio.sinks();
    let sources = audio.sources();

    let out_percent =
        cx.memo(move || out_default.with(|s| s.as_ref().map_or(50.0, |s| s.volume_percent as f32)));
    let in_percent =
        cx.memo(move || in_default.with(|s| s.as_ref().map_or(100.0, |s| s.volume_percent as f32)));

    cx.effect(move || {
        out_vol.set(out_percent.get());
    });
    cx.effect(move || {
        in_vol.set(in_percent.get());
    });
    cx.effect(move || {
        mic_muted.set(in_default.with(|s| s.as_ref().map_or(false, |s| s.muted)));
    });
    cx.effect(move || {
        out_muted.set(out_default.with(|s| s.as_ref().map_or(false, |s| s.muted)));
    });

    let audio_out = audio.clone();
    watch_change(cx, out_vol, move |v| {
        if let Some(sink) = out_default.with(|s| s.clone()) {
            audio_out.set_sink_volume(&sink.name, v as u32);
        }
    });
    let audio_in = audio.clone();
    watch_change(cx, in_vol, move |v| {
        if let Some(source) = in_default.with(|s| s.clone()) {
            audio_in.set_source_volume(&source.name, v as u32);
        }
    });
    let audio_out_m = audio.clone();
    let out_name_m = audio.default_sink();
    cx.effect(move || {
        let muted = out_muted.get();
        if let Some(sink) = out_name_m.with(|s| s.clone()) {
            audio_out_m.set_sink_mute(&sink.name, muted);
        }
    });
    let audio_in_m = audio.clone();
    let in_name_m = audio.default_source();
    cx.effect(move || {
        let muted = mic_muted.get();
        if let Some(source) = in_name_m.with(|s| s.clone()) {
            audio_in_m.set_source_mute(&source.name, muted);
        }
    });

    let sink_label = move || {
        let name = out_default.with(|s| s.as_ref().map(|s| s.name.clone()));
        let desc = sinks.with(|list| {
            name.as_ref().and_then(|n| {
                list.iter()
                    .find(|s| &s.name == n)
                    .map(|s| s.description.clone())
            })
        });
        desc.unwrap_or_else(|| name.unwrap_or_else(|| "Default Output".to_string()))
    };
    let source_label = move || {
        in_default.with(|s| {
            s.as_ref()
                .map(|s| s.description.clone())
                .unwrap_or_else(|| "Default Input".to_string())
        })
    };

    // Clock + status.
    let clock = cx.clock(Precision::Second);

    // Uptime signal.
    let uptime_secs = cx.signal(0.0f64);
    let _uptime_tick = cx.interval(Duration::from_secs(60), move || {
        uptime_secs.set(read_uptime_secs());
    });

    // Weather signal (read location from ~/.config/notch-niri/weather.json, fall back to Berlin).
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
    let refresh_weather = move || weather_http.refresh();
    let _weather_interval = cx.interval(Duration::from_secs(60), move || {
        weather_http.refresh();
    });

    // MPRIS media signals for mini player.
    let mpris = cx.mpris();
    let players = mpris.players();
    // Pick the track to surface: the longest playing source, or the longest
    // paused one if nothing is playing (so the user can hit play to resume).
    // `None` only when there is no playing/paused player at all, in which case
    // the widget shows an idle placeholder instead of a stale track/duration.
    let active_player =
        cx.memo(move || players.with(|list| crate::tabs::media::select_display_player(list)));
    let mpris_length = cx.memo(move || active_player.with(|p| p.as_ref().and_then(|p| p.length)));
    // Position is recomputed from the player's timestamp on every clock tick,
    // so it never retains a stale position/duration from an old source.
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

    let clock_card = m3_card(theme)
        .style(
            Style::new()
                .width(if compact { two_w } else { card_w.min(140.0) })
                .height(if compact { 70.0 } else { layout.content_height }),
        )
        .padding(10, 8)
        .gap(10)
        .child(
            // Section 1: Clock + date + status pill + uptime.
            Column::new()
                .align(Align::Center)
                .gap(4)
                .child(
                    Row::new()
                        .gap(2)
                        .align(Align::Center)
                        .style(Style::new().height(30.0))
                        .child(
                            Text::new(move || clock.with(|c| c.strftime("%I:%M").to_string()))
                                .style(
                                    Style::new()
                                        .color(theme.get().palette.text)
                                        .font(text_bold(22.0)),
                                ),
                        )
                        .child(
                            Text::new(move || clock.with(|c| c.strftime("%p").to_string())).style(
                                Style::new()
                                    .color(theme.get().palette.accent)
                                    .font(text_bold(14.0)),
                            ),
                        ),
                )
                .child(
                    Text::new(move || clock.with(|c| c.strftime("%A, %-d %b").to_string()))
                        .elide(Elide::End)
                        .style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(text(14.0)),
                        ),
                )
                .child(
                    Row::new()
                        .gap(8)
                        .align(Align::Center)
                        .style(Style::new().height(20.0))
                        .child(
                            Row::new()
                                .gap(4)
                                .align(Align::Center)
                                .justify(Justify::Center)
                                .style(
                                    Style::new()
                                        .height(20.0)
                                        .padding(0, 8)
                                        .radius(RADIUS_SM)
                                        .background(theme.get().palette.surface_alt)
                                        .border(0.0, Color::rgba(0, 0, 0, 0)),
                                )
                                .child(
                                    Column::new().style(
                                        Style::new()
                                            .width(6.0)
                                            .height(6.0)
                                            .radius(3.0)
                                            .background(theme.get().palette.accent),
                                    ),
                                )
                                .child(
                                    Text::new("Niri · Wayland").style(
                                        Style::new()
                                            .color(theme.get().palette.text_muted)
                                            .font(text(9.0)),
                                    ),
                                ),
                        )
                        .child(m3_icon_fn(
                            move || Icon::Schedule,
                            move || false,
                            move || theme.get().palette.text_muted,
                            12.0,
                        ))
                        .child(
                            Text::new(move || format_uptime(uptime_secs.get())).style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(text(9.0)),
                            ),
                        ),
                ),
        )
        .child(
            // Section 2: Weather Glance sub-card.
            Column::new()
                .align(Align::Center)
                .gap(6)
                .style(
                    Style::new()
                        .width(124.0)
                        .background(theme.get().surface_container_highest())
                        .border(0.0, Color::rgba(0, 0, 0, 0))
                        .radius(RADIUS_MD),
                )
                .padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
                .child(
                    Row::new()
                        .gap(4)
                        .align(Align::Center)
                        .style(Style::new().height(20.0))
                        .child(m3_icon_fn(
                            move || {
                                weather_icon(
                                    weather_now.with(|now| now.as_ref().map(|(_, cond)| *cond)),
                                )
                            },
                            move || true,
                            move || theme.get().palette.accent,
                            18.0,
                        ))
                        .child(
                            Text::new(move || {
                                weather_now.with(|now| {
                                    now.as_ref().map_or_else(
                                        || "--°".to_string(),
                                        |(temp, _)| format!("{:.0}°", temp),
                                    )
                                })
                            })
                            .style(
                                Style::new()
                                    .color(theme.get().palette.text)
                                    .font(text_bold(14.0)),
                            ),
                        )
                        .child(
                            Text::new(move || {
                                weather_now.with(|now| {
                                    now.as_ref().map_or_else(
                                        || "--".to_string(),
                                        |(_, cond)| condition_label(*cond).to_string(),
                                    )
                                })
                            })
                            .elide(Elide::End)
                            .style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(text(10.0)),
                            ),
                        )
                        .child(small_icon_button(Icon::Refresh, refresh_weather, theme)),
                ),
        )
        .child(
            // Section 3: Mini media player sub-card.
            Column::new()
                .align(Align::Center)
                .gap(8)
                .style(
                    Style::new()
                        .width(124.0)
                        .background(theme.get().surface_container_highest())
                        .border(0.0, Color::rgba(0, 0, 0, 0))
                        .radius(RADIUS_MD),
                )
                .padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
                .child(
                    // Row 1: Track info (always visible; shows a "Nothing playing"
                    // placeholder when idle, matching the peek Nook).
                    Row::new()
                        .gap(8)
                        .align(Align::Center)
                        .child(
                            Column::new()
                                .align(Align::Center)
                                .justify(Justify::Center)
                                .style(
                                    Style::new()
                                        .width(28.0)
                                        .height(28.0)
                                        .radius(6.0)
                                        .background(theme.get().secondary_container()),
                                )
                                .children_keyed(
                                    move || {
                                        let path = mpris_art.get();
                                        let reload = art_reload.get();
                                        match path.as_ref().filter(|p| p.exists()) {
                                            Some(p) => vec![(Some(p.clone()), reload)],
                                            None => vec![(None, u32::MAX)],
                                        }
                                    },
                                    |(path, reload)| (path.clone(), *reload),
                                    move |_cx, item| {
                                        let (path, _reload) = item.get();
                                        Column::new().child(match path {
                                            Some(p) => Column::new()
                                                .align(Align::Center)
                                                .justify(Justify::Center)
                                                .child(
                                                    Image::new(p.clone())
                                                        .decode_size((28, 28))
                                                        .fit(Fit::Cover)
                                                        .width(28)
                                                        .height(28),
                                                ),
                                            None => Column::new()
                                                .align(Align::Center)
                                                .justify(Justify::Center)
                                                .child(m3_icon_fn(
                                                    move || Icon::Media,
                                                    move || true,
                                                    move || theme.get().on_secondary_container(),
                                                    14.0,
                                                )),
                                        })
                                    },
                                ),
                        )
                        .child(
                            Column::new()
                                .align(Align::Start)
                                .gap(1)
                                .style(Style::new().width(64.0).clip(true))
                                .child(
                                    Text::new(move || mpris_title.get())
                                        .elide(Elide::End)
                                        .style(
                                            Style::new()
                                                .color(theme.get().palette.text)
                                                .font(text_bold(12.0)),
                                        ),
                                )
                                .child(
                                    Text::new(move || mpris_artist.get())
                                        .elide(Elide::End)
                                        .style(
                                            Style::new()
                                                .color(theme.get().palette.text_muted)
                                                .font(text(10.0)),
                                        ),
                                ),
                        ),
                )
                .child(
                    // Thin progress bar, driven by the live position so it
                    // never retains a stale value from a previous track.
                    Row::new()
                        .style(
                            Style::new()
                                .width(100.0)
                                .height(3.0)
                                .radius(RADIUS_PILL)
                                .background(theme.get().surface_container()),
                        )
                        .child(Column::new().style(move || {
                            let len = mpris_length.get().map_or(0.0, |d| d.as_secs_f32());
                            let pos = mpris_position.get().map_or(0.0, |d| d.as_secs_f32());
                            let frac = if len > 0.0 {
                                (pos / len).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            Style::new()
                                .width((100.0_f32 * frac).max(0.0))
                                .height(3.0)
                                .radius(RADIUS_PILL)
                                .background(theme.get().palette.accent)
                        }))
                        .visible(move || has_player.get()),
                )
                .child(
                    // Row 2: Transport controls.
                    Row::new()
                        .gap(12)
                        .justify(Justify::Center)
                        .align(Align::Center)
                        .visible(move || has_player.get())
                        .child(
                            Button::new(m3_icon_fn(
                                move || Icon::SkipPrevious,
                                move || false,
                                move || theme.get().palette.text_muted,
                                14.0,
                            ))
                            .style(
                                Style::new()
                                    .width(28.0)
                                    .height(28.0)
                                    .radius(14.0)
                                    .background(Color::rgba(0, 0, 0, 0))
                                    .border(0.0, Color::rgba(0, 0, 0, 0)),
                            )
                            .cursor(CursorShape::Pointer)
                            .on_click({
                                let m_prev = mpris.clone();
                                move |_| {
                                    active_player.with(|p| {
                                        if let Some(p) = p.as_ref() {
                                            m_prev.previous(&p.id);
                                        }
                                    });
                                }
                            }),
                        )
                        .child(
                            Button::new(m3_icon_fn(
                                move || {
                                    if playing.get() {
                                        Icon::Pause
                                    } else {
                                        Icon::Play
                                    }
                                },
                                move || true,
                                move || theme.get().palette.text,
                                16.0,
                            ))
                            .style(
                                Style::new()
                                    .width(32.0)
                                    .height(32.0)
                                    .radius(16.0)
                                    .background(theme.get().surface_container_highest())
                                    .border(0.0, Color::rgba(0, 0, 0, 0)),
                            )
                            .cursor(CursorShape::Pointer)
                            .on_click({
                                let m_play = mpris.clone();
                                move |_| {
                                    active_player.with(|p| {
                                        if let Some(p) = p.as_ref() {
                                            m_play.play_pause(&p.id);
                                        }
                                    });
                                }
                            }),
                        )
                        .child(
                            Button::new(m3_icon_fn(
                                move || Icon::SkipNext,
                                move || false,
                                move || theme.get().palette.text_muted,
                                14.0,
                            ))
                            .style(
                                Style::new()
                                    .width(28.0)
                                    .height(28.0)
                                    .radius(14.0)
                                    .background(Color::rgba(0, 0, 0, 0))
                                    .border(0.0, Color::rgba(0, 0, 0, 0)),
                            )
                            .cursor(CursorShape::Pointer)
                            .on_click({
                                let m_next = mpris.clone();
                                move |_| {
                                    active_player.with(|p| {
                                        if let Some(p) = p.as_ref() {
                                            m_next.next(&p.id);
                                        }
                                    });
                                }
                            }),
                        ),
                ),
        )
        .child(Spacer::new().style(Style::new().grow(1.0)));

    let audio_out = audio.clone();
    let audio_in = audio.clone();
    let brightness_service_for_bright = brightness_service.clone();

    // Audio card: output/input sliders + device dropdowns + brightness.
    let output_row = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().width(200.0).height(20.0))
        .child(
            Button::new(
                Text::new(move || {
                    if out_muted.get() {
                        ICON_SPEAKER_MUTED.to_string()
                    } else {
                        ICON_SPEAKER.to_string()
                    }
                })
                .style(move || {
                    Style::new().font(icon(13.0)).color(if out_muted.get() {
                        theme.get().palette.danger
                    } else {
                        theme.get().palette.text_muted
                    })
                }),
            )
            .style(Style::new().width(18.0).height(24.0).radius(4.0))
            .cursor(CursorShape::Pointer)
            .on_click(move |_| out_muted.update(|v| *v = !*v)),
        )
        .child(m3_slider(cx, theme, out_vol, 0.0, 100.0, 128.0, move |v| {
            if let Some(sink) = out_default.with(|s| s.clone()) {
                audio_out.set_sink_volume(&sink.name, v as u32);
            }
        }))
        .child(
            Text::new(move || format!("{}%", out_vol.get().round() as u32)).style(move || {
                let t = theme.get();
                Style::new()
                    .color(t.palette.text_muted)
                    .font(text(13.0))
                    .width(36.0)
            }),
        );

    let mic_row = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().width(200.0).height(20.0))
        .child(
            Button::new(
                Text::new(move || {
                    if mic_muted.get() {
                        ICON_MICROPHONE_MUTED.to_string()
                    } else {
                        ICON_MICROPHONE.to_string()
                    }
                })
                .style(move || {
                    Style::new().font(icon(13.0)).color(if mic_muted.get() {
                        theme.get().palette.danger
                    } else {
                        theme.get().palette.text_muted
                    })
                }),
            )
            .style(Style::new().width(18.0).height(24.0).radius(4.0))
            .cursor(CursorShape::Pointer)
            .on_click(move |_| mic_muted.update(|v| *v = !*v)),
        )
        .child(m3_slider(cx, theme, in_vol, 0.0, 100.0, 128.0, move |v| {
            if let Some(source) = in_default.with(|s| s.clone()) {
                audio_in.set_source_volume(&source.name, v as u32);
            }
        }))
        .child(
            Text::new(move || format!("{}%", in_vol.get().round() as u32)).style(move || {
                let t = theme.get();
                Style::new()
                    .color(t.palette.text_muted)
                    .font(text(13.0))
                    .width(36.0)
            }),
        );

    let brightness_row = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().width(200.0).height(20.0))
        .child(crate::ui::icon_text_fn(
            move || crate::icons::Icon::Brightness,
            move || false,
            move || theme.get().palette.text_muted,
            13.0,
        ))
        .child(m3_slider(cx, theme, bright, 0.0, 100.0, 128.0, move |v| {
            if let Some(device) = brightness_devices.get_untracked().first() {
                brightness_service_for_bright.set(
                    &device.name,
                    (v as f32 / 100.0 * device.max_brightness as f32).round() as u32,
                );
            }
        }))
        .child(
            Text::new(move || format!("{}%", bright.get().round() as u32)).style(move || {
                let t = theme.get();
                Style::new()
                    .color(t.palette.text_muted)
                    .font(text(13.0))
                    .width(36.0)
            }),
        );

    // Device pickers: true toggleable M3 dropdowns.
    let sink_audio = audio.clone();
    let source_audio = audio.clone();
    let out_open = cx.signal(false);
    let in_open = cx.signal(false);
    let sink_items = {
        let sinks = sinks.clone();
        move || {
            sinks.with(|list| {
                list.iter()
                    .map(|s| (s.name.clone(), s.description.clone()))
                    .collect::<Vec<_>>()
            })
        }
    };
    let source_items = {
        let sources = sources.clone();
        move || {
            sources.with(|list| {
                list.iter()
                    .map(|s| (s.name.clone(), s.description.clone()))
                    .collect::<Vec<_>>()
            })
        }
    };
    let sink_pick = {
        let audio = sink_audio.clone();
        let streams = audio.streams();
        move |n: String| {
            audio.set_default_sink(&n);
            for stream in streams.with(|s| s.clone()) {
                audio.move_stream(stream.index, &n);
            }
        }
    };
    let source_pick = {
        let audio = source_audio.clone();
        move |n: String| audio.set_default_source(&n)
    };

    let sink_dropdown = m3_dropdown(
        cx,
        theme,
        out_open,
        sink_label,
        sink_items,
        200.0,
        PILL_BTN_H,
        type_label_small,
        move |n| {
            sink_pick(n);
            out_open.set(false);
        },
    );

    let source_dropdown = m3_dropdown(
        cx,
        theme,
        in_open,
        source_label,
        source_items,
        200.0,
        PILL_BTN_H,
        type_label_small,
        move |n| {
            source_pick(n);
            in_open.set(false);
        },
    );

    let audio_card = m3_card(theme)
        .style(
            Style::new()
                .width(if compact { two_w } else { card_w.min(215.0) })
                .height(if compact {
                    100.0
                } else {
                    layout.content_height
                }),
        )
        .padding(CARD_PADDING_COMPACT as u32, 8)
        .gap(PANE_GAP as u32)
        .justify(Justify::Center)
        .child(output_row)
        .child(sink_dropdown)
        .child(mic_row)
        .child(source_dropdown)
        .child(brightness_row);

    // NOTES card with recent lines + quick-open.
    let notes_file = cx.file_view(notes_path());
    let note_text = notes_file.text();
    let recent = cx.memo(move || {
        note_text.with(|t| {
            t.as_deref()
                .map(|t| {
                    t.lines()
                        .filter(|l| !l.trim().is_empty())
                        .take(3)
                        .map(|l| l.trim().to_string())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });
    let notes_card = m3_card(theme)
        .style(
            Style::new()
                .width(if compact { two_w } else { card_w.min(200.0) })
                .height(if compact {
                    100.0
                } else {
                    layout.content_height
                }),
        )
        .padding(CARD_PADDING as u32, 8)
        .gap(PANE_GAP as u32)
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().height(24.0))
                .child(
                    Text::new("Notes").style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_label_small()),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(small_icon_button(
                    Icon::Notes,
                    move || _on_select("Notes"),
                    theme,
                )),
        )
        .child(
            Column::new()
                .gap(4)
                .padding(CARD_PADDING_COMPACT as u32, 8)
                .style(
                    Style::new()
                        .width(181.0)
                        .background(theme.get().surface_container_high())
                        .radius(RADIUS_MD),
                )
                .children_keyed(
                    move || recent.get(),
                    |note| note.clone(),
                    move |_cx, note| {
                        let note = note.get();
                        Column::new().align(Align::Start).gap(1).child(
                            Text::new(note).elide(Elide::End).style(
                                Style::new()
                                    .color(theme.get().palette.text)
                                    .font(text(13.0)),
                            ),
                        )
                    },
                )
                .child(
                    Text::new("No notes yet")
                        .style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(text(11.0)),
                        )
                        .visible(move || recent.get().is_empty()),
                ),
        );

    // Bluetooth card.
    let bt_devices = bluetooth.devices();
    // Keep the default adapter scanning so the list shows real devices and
    // tracks their state, and let the refresh button force a fresh scan.
    let _ = bluetooth.discovery();
    let bluetooth_scan = bluetooth.clone();
    let adapter_path = cx.memo(move || {
        bluetooth_scan
            .adapters()
            .get()
            .first()
            .map(|adapter| adapter.path.clone())
            .unwrap_or_default()
    });
    let refresh_bluetooth = {
        let bluetooth = bluetooth.clone();
        move || {
            let path = adapter_path.get();
            if path.is_empty() {
                let _ = bluetooth.discovery();
            } else {
                bluetooth.start_discovery(&path);
            }
        }
    };
    let bt_card = m3_card(theme)
        .style(
            Style::new()
                .width(if compact { two_w } else { card_w.min(140.0) })
                .height(if compact { 90.0 } else { layout.content_height }),
        )
        .padding(CARD_PADDING_COMPACT as u32, 8)
        .gap(PANE_GAP as u32)
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .style(Style::new().height(24.0))
                .child(
                    Text::new("Bluetooth").elide(Elide::End).style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_title_small()),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(small_icon_button(Icon::Refresh, refresh_bluetooth, theme))
                .child(small_icon_button(
                    Icon::Bluetooth,
                    || run("blueman-manager", &[]),
                    theme,
                )),
        )
        .child(
            Column::new()
                .gap(4)
                .children_keyed(
                    move || bt_devices.with(|d| d.clone()),
                    |d| d.path.clone(),
                    move |_cx, device| {
                        let device = device.get();
                        let bluetooth = bluetooth.clone();
                        Button::new(
                            Row::new()
                                .gap(8)
                                .align(Align::Center)
                                .style(Style::new().height(40.0).padding(
                                    CARD_PADDING_COMPACT as u32,
                                    CARD_PADDING_COMPACT as u32,
                                ))
                                .child(crate::ui::icon_text_fn(
                                    move || crate::icons::Icon::Bluetooth,
                                    move || false,
                                    move || {
                                        if device.connected {
                                            theme.get().palette.accent
                                        } else {
                                            theme.get().palette.text_muted
                                        }
                                    },
                                    13.0,
                                ))
                                .child(
                                    Column::new()
                                        .align(Align::Start)
                                        .gap(0)
                                        .style(Style::new().grow(1.0))
                                        .child(
                                            Text::new(device.name.clone()).elide(Elide::End).style(
                                                Style::new()
                                                    .color(theme.get().palette.text)
                                                    .font(text(13.0)),
                                            ),
                                        )
                                        .child(
                                            Text::new(if device.connected {
                                                match device.battery {
                                                    Some(b) => format!("Connected · {b}%"),
                                                    None => "Connected".to_string(),
                                                }
                                            } else {
                                                "Paired".to_string()
                                            })
                                            .style(
                                                Style::new()
                                                    .color(if device.connected {
                                                        theme.get().palette.accent
                                                    } else {
                                                        theme.get().palette.text_muted
                                                    })
                                                    .font(text(10.0)),
                                            ),
                                        ),
                                ),
                        )
                        .style(move || {
                            Style::new()
                                .height(34.0)
                                .background(if device.connected {
                                    theme.get().palette.surface_alt
                                } else {
                                    theme.get().palette.surface_alt
                                })
                                .border(
                                    1.0,
                                    if device.connected {
                                        theme.get().palette.accent
                                    } else {
                                        theme.get().palette.border
                                    },
                                )
                                .radius(RADIUS_SM)
                                .color(theme.get().palette.text)
                        })
                        .cursor(CursorShape::Pointer)
                        .on_click(move |_| {
                            if device.connected {
                                bluetooth.disconnect(&device.address);
                            } else {
                                bluetooth.connect(&device.address);
                            }
                        })
                    },
                )
                .child(
                    Text::new(if bt_devices.get().is_empty() {
                        "No Bluetooth devices"
                    } else {
                        ""
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(text(11.0)),
                    )
                    .visible(move || bt_devices.get().is_empty()),
                ),
        );

    // Right column: workspace card + quick-toggle card.
    let niri_grid = niri.clone();
    let workspace_grid = Grid::new()
        .columns(5)
        .column_gap(2)
        .row_gap(4)
        .style(Style::new().width(184.0).height(56.0))
        .children_keyed(
            move || (1..=10u32).collect::<Vec<_>>(),
            |id| *id,
            move |_cx, id| {
                let idx = id.get();
                let niri = niri_grid.clone();
                let active_ws = active_ws;
                let all = niri.workspaces().get_untracked();
                let focused_output = all
                    .iter()
                    .find(|w| w.is_focused)
                    .and_then(|w| w.output.clone());
                let ws_opt = all
                    .iter()
                    .find(|w| w.output == focused_output && w.idx == idx)
                    .cloned();
                let exists = ws_opt.is_some();
                let ws_id = ws_opt.map(|w| w.id);
                Button::new(
                    Text::new(idx.to_string()).style(move || {
                        Style::new()
                            .color(if active_ws.get() == idx {
                                theme.get().on_accent()
                            } else {
                                theme.get().palette.text_muted
                            })
                            .font(text_bold(15.0))
                    }),
                )
                .style(move || {
                    let active = active_ws.get() == idx;
                    Style::new()
                        .width(35.0)
                        .height(32.0)
                        .radius(RADIUS_SM)
                        .background(if active {
                            theme.get().palette.accent
                        } else {
                            theme.get().palette.surface_alt
                        })
                        .border(
                            1.0,
                            if active {
                                theme.get().palette.accent
                            } else {
                                theme.get().palette.border
                            },
                        )
                        .color(if active {
                            theme.get().on_accent()
                        } else {
                            theme.get().palette.text_muted
                        })
                })
                .cursor(if exists {
                    CursorShape::Pointer
                } else {
                    CursorShape::Default
                })
                .on_click(move |_| {
                    if let Some(id) = ws_id {
                        niri.focus_workspace(id);
                    }
                })
            },
        );

    let niri_prev = niri.clone();
    let niri_next = niri.clone();
    let workspace_card = m3_card(theme)
        .style(
            Style::new()
                .width(if compact { two_w } else { card_w.min(200.0) })
                .grow(1.0),
        )
        .padding(CARD_PADDING as u32, 8)
        .gap(8)
        .justify(Justify::SpaceBetween)
        .child(workspace_grid)
        .child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .style(Style::new().height(24.0))
                .child(
                    Text::new(move || format!("Workspace {}", active_ws.get())).style(
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(text_bold(11.0)),
                    ),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(small_icon_button(
                    Icon::ChevronLeft,
                    move || {
                        let all = niri_prev.workspaces().get_untracked();
                        let focused_output = all
                            .iter()
                            .find(|w| w.is_focused)
                            .and_then(|w| w.output.clone());
                        let mut ws: Vec<_> = all
                            .into_iter()
                            .filter(|w| w.output == focused_output)
                            .collect();
                        ws.sort_by_key(|w| w.idx);
                        if let Some(pos) = ws.iter().position(|w| w.is_focused) {
                            if pos > 0 {
                                niri_prev.focus_workspace(ws[pos - 1].id);
                            }
                        }
                    },
                    theme,
                ))
                .child(small_icon_button(
                    Icon::ChevronRight,
                    move || {
                        let all = niri_next.workspaces().get_untracked();
                        let focused_output = all
                            .iter()
                            .find(|w| w.is_focused)
                            .and_then(|w| w.output.clone());
                        let mut ws: Vec<_> = all
                            .into_iter()
                            .filter(|w| w.output == focused_output)
                            .collect();
                        ws.sort_by_key(|w| w.idx);
                        if let Some(pos) = ws.iter().position(|w| w.is_focused) {
                            if pos + 1 < ws.len() {
                                niri_next.focus_workspace(ws[pos + 1].id);
                            }
                        }
                    },
                    theme,
                )),
        );

    let quick_button = {
        let caffeine = caffeine;
        let notifs_dnd = notifs_dnd;
        let pomodoro = pomodoro;
        let pomodoro_left = pomodoro_left;
        let wifi_on = wifi_on;
        let blue_light = blue_light;
        move |i: u32| -> Button {
            let glyph = move |i: u32| -> &'static str {
                match i {
                    0 => "flash_on",
                    1 => "do_not_disturb",
                    2 => "timer",
                    3 => "wifi",
                    4 => "bluetooth",
                    _ => "thermostat",
                }
            };
            Button::new(Text::new(move || glyph(i).to_string()).style(move || {
                Style::new()
                    .font(icon(18.0))
                    .line_height(0.85)
                    .color(if i == 0 && caffeine.get() {
                        theme.get().palette.accent
                    } else if i == 1 && notifs_dnd.get() {
                        theme.get().palette.danger
                    } else if i == 2 && pomodoro.get() {
                        theme.get().palette.accent
                    } else if i == 3 && wifi_on.get() {
                        theme.get().palette.accent
                    } else if i == 5 && blue_light.get() {
                        theme.get().palette.accent
                    } else {
                        theme.get().palette.text
                    })
            }))
            .style(move || {
                let bg = if i == 0 && caffeine.get() {
                    theme.get().palette.surface_alt
                } else if i == 1 && notifs_dnd.get() {
                    Color::rgba(
                        theme.get().palette.danger.r,
                        theme.get().palette.danger.g,
                        theme.get().palette.danger.b,
                        0x3B,
                    )
                } else if i == 2 && pomodoro.get() {
                    theme.get().palette.surface_alt
                } else if i == 3 && wifi_on.get() {
                    theme.get().palette.surface_alt
                } else if i == 5 && blue_light.get() {
                    theme.get().palette.surface_alt
                } else {
                    theme.get().palette.surface_alt
                };
                let border = if i == 0 && caffeine.get() {
                    theme.get().palette.accent
                } else if i == 1 && notifs_dnd.get() {
                    theme.get().palette.danger
                } else if i == 2 && pomodoro.get() {
                    theme.get().palette.accent
                } else if i == 3 && wifi_on.get() {
                    theme.get().palette.accent
                } else if i == 5 && blue_light.get() {
                    theme.get().palette.accent
                } else {
                    theme.get().palette.border
                };
                let color = if i == 0 && caffeine.get() {
                    theme.get().palette.accent
                } else if i == 1 && notifs_dnd.get() {
                    theme.get().palette.danger
                } else if i == 2 && pomodoro.get() {
                    theme.get().palette.accent
                } else if i == 3 && wifi_on.get() {
                    theme.get().palette.accent
                } else if i == 5 && blue_light.get() {
                    theme.get().palette.accent
                } else {
                    theme.get().palette.text
                };
                Style::new()
                    .grow(1.0)
                    .radius(RADIUS_MD)
                    .background(bg)
                    .border(1.0, border)
                    .color(color)
            })
            .cursor(CursorShape::Pointer)
            .on_click(move |_| match i {
                0 => caffeine.update(|v| *v = !*v),
                1 => notifs_dnd.update(|v| *v = !*v),
                2 => {
                    let now = pomodoro.get();
                    if now {
                        pomodoro.set(false);
                        pomodoro_left.set(25u32 * 60);
                    } else {
                        pomodoro.set(true);
                    }
                }
                3 => {
                    let cmd = if wifi_on.get() {
                        "nmcli radio wifi off"
                    } else {
                        "nmcli radio wifi on"
                    };
                    if std::process::Command::new("sh")
                        .args(["-c", cmd])
                        .status()
                        .is_ok()
                    {
                        wifi_on.set(!wifi_on.get());
                    } else {
                        let _ = std::process::Command::new("rfkill")
                            .args(["unblock", "wifi"])
                            .status();
                        wifi_on.set(true);
                    }
                }
                4 => {
                    let _ = std::process::Command::new("bluetoothctl")
                        .args(["power", "toggle"])
                        .status();
                }
                5 => blue_light.update(|v| *v = !*v),
                _ => {}
            })
        }
    };

    let quick_grid = Column::new()
        .gap(6)
        .style(Style::new().grow(1.0).min_height(0.0))
        .child(
            Row::new()
                .gap(8)
                .style(Style::new().grow(1.0).min_height(0.0))
                .child(quick_button(0))
                .child(quick_button(1))
                .child(quick_button(2)),
        )
        .child(
            Row::new()
                .gap(8)
                .style(Style::new().grow(1.0).min_height(0.0))
                .child(quick_button(3))
                .child(quick_button(4))
                .child(quick_button(5)),
        );

    let quick_card = m3_card(theme)
        .style(
            Style::new()
                .width(if compact { two_w } else { card_w.min(200.0) })
                .grow(1.0),
        )
        .padding(CARD_PADDING as u32, 8)
        .gap(8)
        .justify(Justify::Center)
        .child(quick_grid);

    if compact {
        let left_col = Column::new()
            .gap(GAP)
            .style(Style::new().width(two_w).height(layout.content_height))
            .child(clock_card)
            .child(audio_card)
            .child(notes_card);
        let right_col = Column::new()
            .gap(GAP)
            .style(Style::new().width(two_w).height(layout.content_height))
            .child(bt_card)
            .child(workspace_card)
            .child(quick_card);
        m3_tab_shell(
            Row::new()
                .gap(GAP)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .height(layout.content_height),
                )
                .child(left_col)
                .child(right_col),
            layout.content_width,
            layout.content_height,
        )
    } else {
        let right_column = Column::new()
            .gap(4)
            .justify(Justify::SpaceBetween)
            .style(
                Style::new()
                    .width(card_w.min(200.0))
                    .height(layout.content_height),
            )
            .child(workspace_card)
            .child(quick_card);
        m3_tab_shell(
            Row::new()
                .gap(GAP)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .height(layout.content_height)
                        .color(theme.get().palette.text),
                )
                .child(clock_card)
                .child(audio_card)
                .child(notes_card)
                .child(bt_card)
                .child(right_column),
            layout.content_width,
            layout.content_height,
        )
    }
}
