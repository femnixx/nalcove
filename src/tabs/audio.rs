//! Tab 6 — Audio. Output/input device pickers, global and per-app output
//! volume controls. Ported from `AudioTab.qml` (input streams come from the
//! global source controls; the audio service exposes sink inputs per app).
//! Multiple instances of the same app are grouped together; expanding a
//! group shows per-stream volume sliders and output/input-device selectors.

use crate::icons::Icon;
use crate::shell::TabLayout;
use crate::tabs::watch_change;
use crate::theme::*;
use crate::ui::*;
use crabshell::prelude::*;
use std::collections::HashMap;

/// Resolve a context-aware Material Symbols icon for an audio application.
/// Real icon files are not loaded here (no icon-theme resolver is wired in);
/// instead the PipeWire `application.icon_name` and `application.name` are
/// mapped to the closest Material Symbols Rounded ligature so every app card
/// shows a meaningful glyph instead of a generic gear.
fn app_icon_for(app_name: &str, _icon_name: &str) -> Icon {
    let name = app_name.to_lowercase();
    // Browsers / web apps.
    if name.contains("waterfox")
        || name.contains("firefox")
        || name.contains("chromium")
        || name.contains("chrome")
        || name.contains("edge")
        || name.contains("opera")
    {
        return Icon::Web;
    }
    // Media players.
    if name.contains("spotify")
        || name.contains("mpv")
        || name.contains("vlc")
        || name.contains("audacious")
        || name.contains("amarok")
        || name.contains("rhythmbox")
        || name.contains("music")
        || name.contains("player")
    {
        return Icon::Media;
    }
    // Generic audio / mixer / system streams.
    if name.contains("audio")
        || name.contains("sound")
        || name.contains("pulse")
        || name.contains("pipewire")
        || name.contains("pavucontrol")
    {
        return Icon::GraphicEq;
    }
    Icon::Web
}

/// Render an application icon inside a tonal M3 squircle container.
fn app_icon_column(icon: Icon, theme: Memo<Theme>, size: f32) -> Column {
    let t_bg = theme;
    let t_fg = theme;
    Column::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(move || {
            let t = t_bg.get();
            Style::new()
                .width(size)
                .height(size)
                .radius(RADIUS_SM)
                .background(t.secondary_container())
                .border(0.0, Color::rgba(0, 0, 0, 0))
        })
        .child(m3_icon_fn(
            move || icon,
            move || true,
            move || t_fg.get().on_secondary_container(),
            size * 0.55,
        ))
}

#[derive(Clone, PartialEq)]
struct StreamInfo {
    index: u32,
    title: String,
    volume: u32,
    muted: bool,
    sink: String,
}

static EXPANDED_GROUPS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::OnceLock::new();

fn expanded_store() -> &'static std::sync::Mutex<std::collections::HashSet<String>> {
    EXPANDED_GROUPS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
}

#[derive(Clone, PartialEq)]
struct AppGroup {
    name: String,
    icon: String,
    streams: Vec<StreamInfo>,
    out_vol: u32,
    has_out: bool,
    expanded: bool,
}

fn mute_btn(
    muted: impl Fn() -> bool + Clone + 'static,
    on_toggle: impl Fn(bool) + Clone + 'static,
    unmuted_glyph: &'static str,
    muted_glyph: &'static str,
    unmuted_color: Color,
    muted_color: Color,
    size: f32,
) -> Button {
    let muted = muted.clone();
    let on_toggle = on_toggle.clone();
    let muted_text = muted.clone();
    let muted_click = muted.clone();
    let is_muted = muted_text();
    Button::new(
        Text::new(move || {
            if muted_text() {
                muted_glyph.to_string()
            } else {
                unmuted_glyph.to_string()
            }
        })
        .style(Style::new().font(icon(16.0)).color(if is_muted {
            muted_color
        } else {
            unmuted_color
        })),
    )
    .style(
        Style::new()
            .width(size)
            .height(size)
            .radius(RADIUS_XS)
            .background(Color::rgba(0, 0, 0, 0))
            .border(0.0, Color::rgba(0, 0, 0, 0)),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |_| {
        let m = muted_click();
        on_toggle(!m);
    })
}

/// Find the first source-output (the app's microphone stream) whose
/// `application.name` matches `app`, returning its id, volume percent and
/// mute state. The audio service only tracks sink inputs (playback), so per-app
/// capture streams are resolved from `pactl` the same way the input dropdown
/// resolves them.
fn pactl_source_output(app: &str) -> Option<(String, u32, bool)> {
    let output = std::process::Command::new("pactl")
        .arg("list")
        .arg("source-outputs")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    for block in text.split("Source Output #").skip(1) {
        let mut lines = block.lines();
        let Some(id_line) = lines.next() else {
            continue;
        };
        let id = id_line.trim();
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let mut volume = None;
        let mut muted = false;
        let mut matches = false;
        for line in lines {
            let line = line.trim();
            if let Some((_, value)) = line.split_once('=') {
                if line.contains("application.name") && value.trim().trim_matches('"') == app {
                    matches = true;
                }
                if line.contains("Volume:")
                    && let Some(rest) = line.split_once("Volume:").map(|(_, r)| r)
                {
                    volume = rest
                        .split('%')
                        .next()
                        .and_then(|p| p.trim().parse::<u32>().ok());
                }
            }
            if line.contains("Mute:") {
                muted = line.contains("yes");
            }
        }
        if matches {
            return Some((id.to_string(), volume.unwrap_or(100), muted));
        }
    }
    None
}

/// Current volume percent of `app`'s source-output, if it is capturing.
fn app_source_volume(app: &str) -> Option<u32> {
    pactl_source_output(app).map(|(_, volume, _)| volume)
}

/// Current mute state of `app`'s source-output, if it is capturing.
fn app_source_muted(app: &str) -> bool {
    pactl_source_output(app)
        .map(|(_, _, muted)| muted)
        .unwrap_or(false)
}

/// Set the volume of `app`'s source-output. No-op when the app is not
/// capturing (there is no per-app capture stream to change).
fn set_app_source_volume(app: &str, percent: u32) -> bool {
    let Some((id, _, _)) = pactl_source_output(app) else {
        return false;
    };
    std::process::Command::new("pactl")
        .args(["set-source-output-volume", &id, &format!("{percent}%")])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Set the mute state of `app`'s source-output. No-op when the app is not
/// capturing.
fn set_app_source_mute(app: &str, muted: bool) -> bool {
    let Some((id, _, _)) = pactl_source_output(app) else {
        return false;
    };
    std::process::Command::new("pactl")
        .args(["set-source-output-mute", &id, if muted { "1" } else { "0" }])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn audio_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let audio = cx.audio();
    let sinks = audio.sinks();
    let sources = audio.sources();
    let streams = audio.streams();
    let default_sink = audio.default_sink();
    let default_source = audio.default_source();

    let initial_expanded: std::collections::HashMap<String, bool> = match expanded_store().lock() {
        Ok(s) => s.iter().map(|n| (n.clone(), true)).collect(),
        Err(_) => std::collections::HashMap::new(),
    };
    let expanded_groups = cx.signal(initial_expanded);

    let out_vol = cx.signal(50.0);
    let in_vol = cx.signal(100.0);

    cx.effect(move || {
        let v = default_sink.with(|s| s.as_ref().map_or(50.0, |s| s.volume_percent as f32));
        out_vol.set(v);
    });
    cx.effect(move || {
        let v = default_source.with(|s| s.as_ref().map_or(100.0, |s| s.volume_percent as f32));
        in_vol.set(v);
    });

    let audio_out = audio.clone();
    let out_name = audio.default_sink();
    watch_change(cx, out_vol, move |v| {
        if let Some(sink) = out_name.with(|s| s.clone()) {
            audio_out.set_sink_volume(&sink.name, v as u32);
        }
    });
    let audio_in = audio.clone();
    let in_name = audio.default_source();
    watch_change(cx, in_vol, move |v| {
        if let Some(source) = in_name.with(|s| s.clone()) {
            audio_in.set_source_volume(&source.name, v as u32);
        }
    });

    let out_muted = cx.signal(false);
    let in_muted = cx.signal(false);

    cx.effect(move || {
        out_muted.set(default_sink.with(|s| s.as_ref().map_or(false, |s| s.muted)));
    });
    cx.effect(move || {
        in_muted.set(default_source.with(|s| s.as_ref().map_or(false, |s| s.muted)));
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
        let muted = in_muted.get();
        if let Some(source) = in_name_m.with(|s| s.clone()) {
            audio_in_m.set_source_mute(&source.name, muted);
        }
    });

    let sink_items_fn = move || {
        sinks.with(|list| {
            list.iter()
                .map(|s| (s.name.clone(), s.description.clone()))
                .collect::<Vec<_>>()
        })
    };
    let source_items_fn = move || {
        sources.with(|list| {
            list.iter()
                .map(|s| (s.name.clone(), s.description.clone()))
                .collect::<Vec<_>>()
        })
    };
    let sink_label = move || {
        let name = default_sink.with(|s| s.as_ref().map(|s| s.name.clone()));
        sinks
            .with(|list| {
                name.as_ref().and_then(|n| {
                    list.iter()
                        .find(|s| &s.name == n)
                        .map(|s| s.description.clone())
                })
            })
            .unwrap_or_else(|| name.unwrap_or_else(|| "Default Output".to_string()))
    };
    let source_label = move || {
        default_source
            .with(|s| s.as_ref().map(|s| s.description.clone()))
            .unwrap_or_else(|| "Default Input".to_string())
    };

    /// Moves an app's capture stream (PulseAudio source output) to `source`
    /// without touching the default input. The audio service only tracks sink
    /// inputs, so the source-output id is resolved from `pactl` by app name.
    fn move_app_source(app: &str, source: &str) -> bool {
        let Ok(output) = std::process::Command::new("pactl")
            .arg("list")
            .arg("source-outputs")
            .output()
        else {
            return false;
        };
        let text = String::from_utf8_lossy(&output.stdout);
        for block in text.split("Source Output #").skip(1) {
            let mut lines = block.lines();
            let Some(id_line) = lines.next() else {
                continue;
            };
            let id = id_line.trim();
            if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let mut matches = false;
            for line in lines {
                let line = line.trim();
                if line.contains("application.name")
                    && let Some((_, value)) = line.split_once('=')
                {
                    if value.trim().trim_matches('"') == app {
                        matches = true;
                        break;
                    }
                }
            }
            if matches {
                return std::process::Command::new("pactl")
                    .args(["move-source-output", id, source])
                    .output()
                    .map(|output| output.status.success())
                    .unwrap_or(false);
            }
        }
        false
    }

    let groups = cx.memo(move || {
        let exp = expanded_groups.get();
        let mut map: HashMap<String, AppGroup> = HashMap::new();
        for stream in streams.with(|s| s.clone()) {
            let entry = map
                .entry(stream.app_name.clone())
                .or_insert_with(|| AppGroup {
                    name: stream.app_name.clone(),
                    icon: stream.icon_name.clone(),
                    streams: Vec::new(),
                    out_vol: stream.volume_percent,
                    has_out: true,
                    expanded: exp.get(&stream.app_name).copied().unwrap_or(false),
                });
            if entry.icon.is_empty() {
                entry.icon = stream.icon_name.clone();
            }
            entry.streams.push(StreamInfo {
                index: stream.index,
                title: if stream.title.is_empty() {
                    stream.app_name.clone()
                } else {
                    stream.title.clone()
                },
                volume: stream.volume_percent,
                muted: stream.muted,
                sink: stream.sink.clone(),
            });
            entry.out_vol = stream.volume_percent;
        }
        let mut out: Vec<AppGroup> = map.into_values().collect();
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        out
    });

    let card_gap = 12.0;
    let card_w = ((layout.content_width - card_gap) / 2.0).max(1.0);
    let card_pad = 12.0;
    let card_inner_w = (card_w - 2.0 * card_pad).max(1.0);
    let control_dropdown_w = (card_inner_w * 0.42).clamp(120.0, 180.0);
    let card_slider_w = (card_inner_w - control_dropdown_w - 24.0 - 24.0 - 30.0).max(80.0);

    let output_dropdown = {
        let audio = audio.clone();
        let sinks = sinks.clone();
        let open = cx.signal(false);
        m3_dropdown(
            cx,
            theme,
            open,
            sink_label,
            move || {
                sinks.with(|list| {
                    list.iter()
                        .map(|s| (s.name.clone(), s.description.clone()))
                        .collect::<Vec<_>>()
                })
            },
            control_dropdown_w,
            PILL_BTN_H,
            type_label_small,
            move |n| {
                let audio = audio.clone();
                audio.set_default_sink(&n);
                for stream in audio.streams().with(|s| s.clone()) {
                    audio.move_stream(stream.index, &n);
                }
            },
        )
    };

    let input_dropdown = {
        let audio = audio.clone();
        let sources = sources.clone();
        let open = cx.signal(false);
        m3_dropdown(
            cx,
            theme,
            open,
            source_label,
            move || {
                sources.with(|list| {
                    list.iter()
                        .map(|s| (s.name.clone(), s.description.clone()))
                        .collect::<Vec<_>>()
                })
            },
            control_dropdown_w,
            PILL_BTN_H,
            type_label_small,
            move |n| {
                let audio = audio.clone();
                audio.set_default_source(&n);
            },
        )
    };

    let out_card = m3_surface_card(
        theme,
        TonalElevation::Default,
        12,
        14.0,
        Some(card_w),
        Some(96.0),
    )
    .gap(8)
    .child(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .style(Style::new().height(24.0))
            .child(Text::new("Output").style(move || {
                Style::new()
                    .color(theme.get().palette.text)
                    .font(type_label_large())
            }))
            .child(Spacer::new().style(Style::new().grow(1.0))),
    )
    .child(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .style(Style::new().height(32.0))
            .child(mute_btn(
                move || out_muted.get(),
                move |m| {
                    out_muted.set(m);
                },
                ICON_SPEAKER,
                ICON_SPEAKER_MUTED,
                theme.get().palette.accent,
                muted_track(&theme.get().palette),
                24.0,
            ))
            .child(m3_slider(
                cx,
                theme,
                out_vol,
                0.0,
                100.0,
                slider_width(card_inner_w, card_slider_w),
                move |v| {
                    out_vol.set(v);
                },
            ))
            .child(
                Text::new(move || format!("{}%", out_vol.get().round() as u32)).style(move || {
                    let t = theme.get();
                    Style::new()
                        .color(t.palette.text_muted)
                        .font(type_label_small())
                        .width(30.0)
                }),
            )
            .child(output_dropdown),
    );

    let in_card = m3_surface_card(
        theme,
        TonalElevation::Default,
        12,
        14.0,
        Some(card_w),
        Some(96.0),
    )
    .gap(8)
    .child(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .style(Style::new().height(24.0))
            .child(Text::new("Input").style(move || {
                Style::new()
                    .color(theme.get().palette.text)
                    .font(type_label_large())
            }))
            .child(Spacer::new().style(Style::new().grow(1.0))),
    )
    .child(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .style(Style::new().height(32.0))
            .child(mute_btn(
                move || in_muted.get(),
                move |m| {
                    in_muted.set(m);
                },
                ICON_MICROPHONE,
                ICON_MICROPHONE_MUTED,
                theme.get().palette.success,
                muted_track(&theme.get().palette),
                24.0,
            ))
            .child(m3_slider_colored(
                cx,
                theme,
                in_vol,
                0.0,
                100.0,
                slider_width(card_inner_w, card_slider_w),
                move || theme.get().palette.success,
                move |v| {
                    in_vol.set(v);
                },
            ))
            .child(
                Text::new(move || format!("{}%", in_vol.get().round() as u32)).style(move || {
                    let t = theme.get();
                    Style::new()
                        .color(t.palette.text_muted)
                        .font(type_label_small())
                        .width(30.0)
                }),
            )
            .child(input_dropdown),
    );

    let empty_col = Column::new().child(
        Column::new()
            .align(Align::Center)
            .justify(Justify::Center)
            .gap(6)
            .style(
                Style::new()
                    .grow(1.0)
                    .padding(18, 0)
                    .background(theme.get().palette.surface_alt)
                    .border(1.0, theme.get().palette.border)
                    .radius(RADIUS_LG),
            )
            .child(m3_icon(
                Icon::VolumeHigh,
                20.0,
                true,
                theme.get().palette.accent,
            ))
            .child(
                Text::new("No applications currently using audio").style(
                    Style::new()
                        .color(theme.get().palette.text_muted)
                        .font(type_body_medium()),
                ),
            ),
    );

    let app_card_inner_w = (layout.content_width - 2.0 * crate::theme::APP_CARD_PADDING).max(1.0);
    // App-volume card padding 16 + group card padding 14; row content is
    // budgeted from this so dropdowns and sliders never exceed the card rim.
    let group_inner_w = (app_card_inner_w - 2.0 * crate::theme::CARD_PADDING_COMPACT).max(1.0);

    let list_col = Column::new()
        .gap(8)
        .style(Style::new().width(app_card_inner_w))
        .children_keyed(
            move || groups.get(),
            |g| g.name.clone(),
            move |row_cx, group| {
                let group = group.get();
                let name = group.name.clone();
                let app_name = name.clone();
                let streams = group.streams.clone();
                let streams_collapsed_src = streams.clone();
                let out_vol = row_cx.signal(group.out_vol as f32);
                let group_in_vol =
                    row_cx.signal(app_source_volume(&name).map(|v| v as f32).unwrap_or(100.0));
                let sink = group
                    .streams
                    .first()
                    .map(|s| s.sink.clone())
                    .unwrap_or_default();
                let count = streams.len();
                let group_icon = app_icon_for(&name, &group.icon);

                let audio_for_streams = audio.clone();
                let audio_group = audio.clone();
                let streams_group = streams.clone();
                let streams_vol = streams.clone();
                let streams_vol_button = streams_vol.clone();

                let sink_items_vec = sink_items_fn();
                let _sink_items = sink_items_vec.clone();
                let source_items_vec = source_items_fn();

                // Clone for single-instance branch (moved into stream_list closure below).
                let streams_single = streams.clone();
                let audio_single = audio_for_streams.clone();
                let sink_items_single = sink_items_vec.clone();
                let source_items_single = source_items_vec.clone();

                let is_expanded_btn = {
                    let groups = expanded_groups.clone();
                    let name = name.clone();
                    move || groups.get().get(&name).copied().unwrap_or(false)
                };
                let is_expanded_visible = {
                    let groups = expanded_groups.clone();
                    let name = name.clone();
                    move || groups.get().get(&name).copied().unwrap_or(false)
                };

                let toggle_btn = {
                    let name = name.clone();
                    let groups = expanded_groups.clone();
                    Button::new(
                        Text::new(move || {
                            if is_expanded_btn() {
                                "expand_more".to_string()
                            } else {
                                "chevron_right".to_string()
                            }
                        })
                        .style(
                            Style::new()
                                .font(icon(16.0))
                                .color(theme.get().palette.text_muted),
                        ),
                    )
                    .style(
                        Style::new()
                            .width(22.0)
                            .height(22.0)
                            .radius(RADIUS_XS)
                            .background(Color::rgba(0, 0, 0, 0))
                            .border(0.0, Color::rgba(0, 0, 0, 0)),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| {
                        groups.update(|m| {
                            if m.remove(&name).is_some() {
                                // was expanded, now collapsed
                            } else {
                                m.insert(name.clone(), true);
                            }
                        });
                        if let Ok(mut store) = expanded_store().lock() {
                            if store.contains(&name) {
                                store.remove(&name);
                            } else {
                                store.insert(name.clone());
                            }
                        }
                    })
                };

                // Per-stream rows, shown when the group is expanded (or directly for single-instance apps).
                // Captured once so the per-stream mic control targets this app's
                // source-output rather than the sink input it would otherwise share.
                let mic_app = app_name.clone();
                let source_items_list = source_items_vec.clone();
                let stream_list = Column::new()
                    .gap(8)
                    .visible(move || count > 1 && is_expanded_visible())
                    .children_keyed(
                        move || streams.clone(),
                        |s| s.index.to_string(),
                        move |_row_cx, stream| {
                            let s = stream.get();
                            let index = s.index;
                            let title = s.title.clone();
                            let _stream_sink = s.sink.clone();
                            let stream_vol = _row_cx.signal(s.volume as f32);
                            let stream_vol_in = _row_cx.signal(
                                app_source_volume(&mic_app)
                                    .map(|v| v as f32)
                                    .unwrap_or(100.0),
                            );
                            let stream_muted = _row_cx.signal(s.muted as u32 as f32);
                            let audio_m = audio_for_streams.clone();
                            let sink_items_inner = sink_items_vec.clone();
                            let source_items_inner = source_items_list.clone();

                            let audio_s_vol = audio_for_streams.clone();
                            let audio_s_slider = audio_for_streams.clone();
                            watch_change(_row_cx, stream_vol, move |v| {
                                audio_s_vol.set_stream_volume(index, v as u32);
                            });

                            let mic_app_si = mic_app.clone();
                            watch_change(_row_cx, stream_vol_in, move |v| {
                                set_app_source_volume(&mic_app_si, v as u32);
                            });

                            _row_cx.effect(move || {
                                let muted = stream_muted.get() > 0.5;
                                audio_m.set_stream_mute(index, muted);
                            });

                            let stream_in_muted = _row_cx.signal(app_source_muted(&mic_app));
                            let mic_app_im = mic_app.clone();
                            _row_cx.effect(move || {
                                set_app_source_mute(&mic_app_im, stream_in_muted.get());
                            });

                            let sink_open = _row_cx.signal(false);
                            let source_open = _row_cx.signal(false);

                            let current_sink = _row_cx.signal(s.sink.clone());
                            let current_source = _row_cx.signal(
                                default_source
                                    .with(|d| d.as_ref().map(|d| d.name.clone()))
                                    .unwrap_or_default(),
                            );
                            let sink_desc = move || {
                                let name = current_sink.get();
                                sinks
                                    .with(|list| {
                                        list.iter()
                                            .find(|d| &d.name == &name)
                                            .map(|d| d.description.clone())
                                    })
                                    .unwrap_or_else(|| name)
                            };
                            let source_items_for_desc = source_items_inner.clone();
                            let source_desc = move || {
                                let name = current_source.get();
                                if name.is_empty() {
                                    "Default Input".to_string()
                                } else {
                                    source_items_for_desc
                                        .iter()
                                        .find(|(n, _)| n.as_str() == name.as_str())
                                        .map(|(_, d)| d.clone())
                                        .unwrap_or(name)
                                }
                            };

                            let inner_width = group_inner_w;
                            let app_info_w = 155.0;
                            let dropdown_w = 90.0;
                            let mute_w = 18.0;
                            let pct_w = 36.0;
                            let gap = SPACE_SM;
                            // App column + 2 mutes + 2 pct labels + 2 dropdowns + 8 gaps of 8px.
                            let fixed_w = app_info_w
                                + mute_w
                                + pct_w
                                + dropdown_w
                                + mute_w
                                + pct_w
                                + dropdown_w
                                + gap * 8.0;
                            let slider_w = ((inner_width - fixed_w) / 2.0).max(60.0);

                            Row::new()
                                .gap(gap as u32)
                                .align(Align::Center)
                                .style(
                                    Style::new()
                                        .grow(1.0)
                                        .basis(0.0)
                                        .height(34.0)
                                        .background(theme.get().palette.surface_alt)
                                        .border(1.0, theme.get().palette.border)
                                        .radius(RADIUS_SM),
                                )
                                // App icon + name column: 28px icon + 8px gap + 119px ellipsis text = 155px.
                                .child(
                                    Row::new()
                                        .gap(gap as u32)
                                        .align(Align::Center)
                                        .style(Style::new().width(app_info_w))
                                        .child(app_icon_column(group_icon, theme, 28.0))
                                        .child(
                                            Column::new()
                                                .align(Align::Start)
                                                .gap(1)
                                                .style(Style::new().width(app_info_w - 28.0 - gap))
                                                .child(
                                                    Text::new(title).elide(Elide::End).style(
                                                        Style::new()
                                                            .color(theme.get().palette.text)
                                                            .font(text_bold(10.0)),
                                                    ),
                                                ),
                                        ),
                                )
                                // Output: mute icon + slider + percentage label.
                                .child(mute_btn(
                                    move || stream_muted.get() > 0.5,
                                    move |m| {
                                        stream_muted.set(if m { 1.0 } else { 0.0 });
                                    },
                                    ICON_SPEAKER,
                                    ICON_SPEAKER_MUTED,
                                    theme.get().palette.accent,
                                    muted_track(&theme.get().palette),
                                    18.0,
                                ))
                                .child(m3_slider(
                                    _row_cx,
                                    theme,
                                    stream_vol,
                                    0.0,
                                    100.0,
                                    slider_w,
                                    move |v| {
                                        audio_s_slider.set_stream_volume(index, v as u32);
                                    },
                                ))
                                .child(
                                    Text::new(move || {
                                        format!("{}%", stream_vol.get().round() as u32)
                                    })
                                    .style(move || {
                                        let t = theme.get();
                                        Style::new()
                                            .color(t.palette.text_muted)
                                            .font(type_label_small())
                                            .width(pct_w)
                                    }),
                                )
                                // Output route dropdown: real sink device name.
                                .child(m3_dropdown(
                                    _row_cx,
                                    theme,
                                    sink_open,
                                    sink_desc,
                                    move || sink_items_inner.clone(),
                                    dropdown_w,
                                    28.0,
                                    move || text_bold(11.0),
                                    {
                                        let audio_for_sink = audio_for_streams.clone();
                                        let current_sink = current_sink.clone();
                                        move |n| {
                                            let audio = audio_for_sink.clone();
                                            audio.move_stream(index, &n);
                                            current_sink.set(n);
                                        }
                                    },
                                ))
                                // Input: mute icon + slider + percentage label.
                                .child(mute_btn(
                                    move || stream_in_muted.get(),
                                    move |m| {
                                        stream_in_muted.set(m);
                                    },
                                    ICON_MICROPHONE,
                                    ICON_MICROPHONE_MUTED,
                                    theme.get().palette.accent,
                                    muted_track(&theme.get().palette),
                                    18.0,
                                ))
                                .child({
                                    let mic_app_slider = mic_app.clone();
                                    m3_slider_colored(
                                        _row_cx,
                                        theme,
                                        stream_vol_in,
                                        0.0,
                                        100.0,
                                        slider_w,
                                        move || theme.get().palette.success,
                                        move |v| {
                                            set_app_source_volume(&mic_app_slider, v as u32);
                                        },
                                    )
                                })
                                .child(
                                    Text::new(move || {
                                        format!("{}%", stream_vol_in.get().round() as u32)
                                    })
                                    .style(move || {
                                        let t = theme.get();
                                        Style::new()
                                            .color(t.palette.text_muted)
                                            .font(type_label_small())
                                            .width(pct_w)
                                    }),
                                )
                                // Input route dropdown: real source device name.
                                .child(m3_dropdown(
                                    _row_cx,
                                    theme,
                                    source_open,
                                    source_desc,
                                    move || source_items_inner.clone(),
                                    dropdown_w,
                                    28.0,
                                    move || text_bold(11.0),
                                    {
                                        let app = app_name.clone();
                                        let current_source = current_source.clone();
                                        move |n| {
                                            move_app_source(&app, &n);
                                            current_source.set(n);
                                        }
                                    },
                                ))
                        },
                    );

                // Single-instance app: stream controls shown directly (no chevron, no separate group header).
                if count == 1 {
                    let s = streams_single.first().cloned().unwrap();
                    let index = s.index;
                    let title = s.title.clone();
                    let _stream_sink = s.sink.clone();
                    let stream_vol = row_cx.signal(s.volume as f32);
                    let stream_vol_in =
                        row_cx.signal(app_source_volume(&name).map(|v| v as f32).unwrap_or(100.0));
                    let stream_muted = row_cx.signal(s.muted as u32 as f32);
                    let audio_m = audio_single.clone();
                    let sink_items_inner = sink_items_single.clone();
                    let source_items_inner = source_items_single.clone();

                    let audio_s_watch = audio_single.clone();
                    watch_change(row_cx, stream_vol, move |v| {
                        audio_s_watch.set_stream_volume(index, v as u32);
                    });

                    let audio_s_slider = audio_single.clone();

                    let mic_app = name.clone();

                    row_cx.effect(move || {
                        let muted = stream_muted.get() > 0.5;
                        audio_m.set_stream_mute(index, muted);
                    });

                    let stream_in_muted = row_cx.signal(app_source_muted(&name));
                    let mic_app_im = name.clone();
                    row_cx.effect(move || {
                        set_app_source_mute(&mic_app_im, stream_in_muted.get());
                    });

                    let current_sink = row_cx.signal(s.sink.clone());
                    let current_source = row_cx.signal(
                        default_source
                            .with(|d| d.as_ref().map(|d| d.name.clone()))
                            .unwrap_or_default(),
                    );
                    let sink_desc = move || {
                        let name = current_sink.get();
                        sinks
                            .with(|list| {
                                list.iter()
                                    .find(|d| &d.name == &name)
                                    .map(|d| d.description.clone())
                            })
                            .unwrap_or_else(|| name)
                    };
                    let source_items_single_for_desc = source_items_single.clone();
                    let source_desc = move || {
                        let name = current_source.get();
                        if name.is_empty() {
                            "Default Input".to_string()
                        } else {
                            source_items_single_for_desc
                                .iter()
                                .find(|(n, _)| n.as_str() == name.as_str())
                                .map(|(_, d)| d.clone())
                                .unwrap_or(name)
                        }
                    };

                    let sink_open = row_cx.signal(false);
                    let stream_sink_btn = m3_dropdown(
                        row_cx,
                        theme,
                        sink_open,
                        sink_desc,
                        move || sink_items_inner.clone(),
                        122.0,
                        28.0,
                        move || text_bold(11.0),
                        {
                            let audio_for_sink = audio_single.clone();
                            let current_sink = current_sink.clone();
                            move |n| {
                                let audio = audio_for_sink.clone();
                                audio.move_stream(index, &n);
                                current_sink.set(n);
                            }
                        },
                    );

                    let source_open = row_cx.signal(false);
                    let stream_source_btn = m3_dropdown(
                        row_cx,
                        theme,
                        source_open,
                        source_desc,
                        move || source_items_inner.clone(),
                        122.0,
                        28.0,
                        move || text_bold(11.0),
                        {
                            let app = name.clone();
                            let current_source = current_source.clone();
                            move |n| {
                                move_app_source(&app, &n);
                                current_source.set(n);
                            }
                        },
                    );

                    let inner_width = group_inner_w;
                    let app_info_w = 150.0;
                    let mute_w = 18.0;
                    let pct_w = 36.0;
                    let gap = 8.0;
                    let main_fixed_w = app_info_w + mute_w + pct_w + gap * 4.0;
                    let slider_w = (inner_width - main_fixed_w).max(80.0);
                    let secondary_fixed_w = 122.0 * 2.0 + mute_w + pct_w + gap * 5.0;
                    let input_slider_w = (inner_width - secondary_fixed_w).max(80.0);

                    Column::new()
                        .style(
                            Style::new()
                                .grow(1.0)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border)
                                .radius(RADIUS_MD),
                        )
                        .padding(0, CARD_PADDING_COMPACT as u32)
                        .gap(6)
                        .child(
                            Row::new()
                                .gap(8)
                                .align(Align::Center)
                                .style(Style::new().height(LIST_ROW_H))
                                // App icon + name column: 28px icon + 8px gap + 114px ellipsis text = 150px.
                                .child(
                                    Row::new()
                                        .gap(gap as u32)
                                        .align(Align::Center)
                                        .style(Style::new().width(app_info_w))
                                        .child(app_icon_column(
                                            app_icon_for(&name, ""),
                                            theme,
                                            28.0,
                                        ))
                                        .child(
                                            Column::new()
                                                .align(Align::Start)
                                                .gap(1)
                                                .style(
                                                    Style::new()
                                                        .width(app_info_w - 28.0 - gap)
                                                        .min_width(0.0),
                                                )
                                                .child(
                                                    Text::new(name.clone())
                                                        .elide(Elide::End)
                                                        .style(
                                                            Style::new()
                                                                .color(theme.get().palette.text)
                                                                .font(type_label_small()),
                                                        ),
                                                )
                                                .child(
                                                    Text::new(title).elide(Elide::End).style(
                                                        Style::new()
                                                            .color(theme.get().palette.text_muted)
                                                            .font(type_label_small()),
                                                    ),
                                                ),
                                        ),
                                )
                                // Output: mute icon + slider + percentage label.
                                .child(mute_btn(
                                    move || stream_muted.get() > 0.5,
                                    move |m| {
                                        stream_muted.set(if m { 1.0 } else { 0.0 });
                                    },
                                    ICON_SPEAKER,
                                    ICON_SPEAKER_MUTED,
                                    theme.get().palette.accent,
                                    muted_track(&theme.get().palette),
                                    18.0,
                                ))
                                .child(m3_slider(
                                    row_cx,
                                    theme,
                                    stream_vol,
                                    0.0,
                                    100.0,
                                    slider_w,
                                    move |v| {
                                        audio_s_slider.set_stream_volume(index, v as u32);
                                    },
                                ))
                                .child(
                                    Text::new(move || {
                                        format!("{}%", stream_vol.get().round() as u32)
                                    })
                                    .style(move || {
                                        let t = theme.get();
                                        Style::new()
                                            .color(t.palette.text_muted)
                                            .font(type_label_small())
                                            .width(pct_w)
                                    }),
                                ),
                        )
                        .child(
                            Row::new()
                                .gap(8)
                                .align(Align::Center)
                                .style(Style::new().height(32.0))
                                .child(stream_sink_btn)
                                .child(stream_source_btn)
                                .child(mute_btn(
                                    move || stream_in_muted.get(),
                                    move |m| {
                                        stream_in_muted.set(m);
                                    },
                                    ICON_MICROPHONE,
                                    ICON_MICROPHONE_MUTED,
                                    theme.get().palette.accent,
                                    muted_track(&theme.get().palette),
                                    18.0,
                                ))
                                .child({
                                    let mic_app_slider = mic_app.clone();
                                    m3_slider_colored(
                                        row_cx,
                                        theme,
                                        stream_vol_in,
                                        0.0,
                                        100.0,
                                        input_slider_w,
                                        move || theme.get().palette.success,
                                        move |v| {
                                            set_app_source_volume(&mic_app_slider, v as u32);
                                        },
                                    )
                                })
                                .child(
                                    Text::new(move || {
                                        format!("{}%", stream_vol_in.get().round() as u32)
                                    })
                                    .style(move || {
                                        let t = theme.get();
                                        Style::new()
                                            .color(t.palette.text_muted)
                                            .font(type_label_small())
                                            .width(pct_w)
                                    }),
                                ),
                        )
                } else {
                    let streams_signal = audio_group.streams();
                    let group_name = name.clone();
                    row_cx.effect(move || {
                        let list = streams_signal.with(|l| l.clone());
                        let vals: Vec<f32> = list
                            .iter()
                            .filter(|s| s.app_name == group_name)
                            .map(|s| s.volume_percent as f32)
                            .collect();
                        if vals.is_empty() {
                            return;
                        }
                        let avg = vals.iter().sum::<f32>() / vals.len() as f32;
                        if (out_vol.get() - avg).abs() > 0.5 {
                            out_vol.set(avg);
                        }
                    });
                    let group_out_muted = row_cx.signal(false);
                    let audio_go = audio_group.clone();
                    let streams_go = streams_group.clone();
                    row_cx.effect(move || {
                        let muted = group_out_muted.get();
                        for stream in &streams_go {
                            audio_go.set_stream_mute(stream.index, muted);
                        }
                    });

                    let group_in_muted = row_cx.signal(app_source_muted(&name));
                    let mic_app_gi = name.clone();
                    row_cx.effect(move || {
                        set_app_source_mute(&mic_app_gi, group_in_muted.get());
                    });

                    // Multi-instance app: group header + expandable per-stream rows.
                    let sink_open = row_cx.signal(false);
                    let source_open = row_cx.signal(false);
                    let header_sink = row_cx.signal(sink.clone());
                    let header_source = row_cx.signal(
                        default_source
                            .with(|d| d.as_ref().map(|d| d.name.clone()))
                            .unwrap_or_default(),
                    );
                    let source_items_vec_items = source_items_vec.clone();
                    let header_inner_w = group_inner_w;
                    let header_app_info_w = 150.0;
                    let header_mute_w = 24.0;
                    let header_pct_w = 26.0;
                    let header_gap = 8.0;
                    let route_dropdown_w = 140.0;
                    let main_fixed_w = 28.0
                        + 22.0
                        + header_app_info_w
                        + header_mute_w
                        + header_pct_w
                        + 22.0
                        + header_gap * 6.0;
                    let header_slider_w = (header_inner_w - main_fixed_w).max(80.0);
                    let secondary_fixed_w =
                        route_dropdown_w * 2.0 + header_mute_w + header_pct_w + header_gap * 5.0;
                    let header_in_slider_w = (header_inner_w - secondary_fixed_w).max(80.0);

                    Column::new()
                        .style(
                            Style::new()
                                .grow(1.0)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border)
                                .radius(RADIUS_MD),
                        )
                        .padding(0, CARD_PADDING_COMPACT as u32)
                        .gap(6)
                        .child(
                            Row::new()
                                .gap(8)
                                .align(Align::Center)
                                .style(Style::new().height(LIST_ROW_H))
                                .child(app_icon_column(group_icon, theme, 28.0))
                                .child(
                                    Column::new()
                                        .style(
                                            Style::new()
                                                .width(22.0)
                                                .height(22.0)
                                                .radius(RADIUS_MD)
                                                .background(theme.get().palette.surface_alt),
                                        )
                                        .child(
                                            Text::new(move || count.to_string())
                                                .style(
                                                    Style::new()
                                                        .color(theme.get().on_accent())
                                                        .font(text_bold(10.0)),
                                                )
                                                .style(Style::new().text_align(TextAlign::Center)),
                                        ),
                                )
                                .child(
                                    Column::new()
                                        .align(Align::Start)
                                        .gap(1)
                                        .style(Style::new().width(header_app_info_w).min_width(0.0))
                                        .child(
                                            Text::new(name.clone()).elide(Elide::End).style(
                                                Style::new()
                                                    .color(theme.get().palette.text)
                                                    .font(type_label_small()),
                                            ),
                                        )
                                        .child(
                                            Text::new(move || {
                                                format!(
                                                    "{} stream{}",
                                                    count,
                                                    if count == 1 { "" } else { "s" }
                                                )
                                            })
                                            .style(
                                                Style::new()
                                                    .color(theme.get().palette.text_muted)
                                                    .font(type_label_small()),
                                            ),
                                        ),
                                )
                                .child(
                                    Row::new()
                                        .gap(8)
                                        .align(Align::Center)
                                        .style(Style::new().height(20.0))
                                        .child(mute_btn(
                                            move || group_out_muted.get(),
                                            move |m| {
                                                group_out_muted.set(m);
                                            },
                                            ICON_SPEAKER,
                                            ICON_SPEAKER_MUTED,
                                            theme.get().palette.accent,
                                            muted_track(&theme.get().palette),
                                            24.0,
                                        ))
                                        .child({
                                            let audio_out_collapsed = audio.clone();
                                            let streams_collapsed = streams_collapsed_src.clone();
                                            m3_slider(
                                                row_cx,
                                                theme,
                                                out_vol,
                                                0.0,
                                                100.0,
                                                header_slider_w,
                                                move |v| {
                                                    for stream in &streams_collapsed {
                                                        audio_out_collapsed.set_stream_volume(
                                                            stream.index,
                                                            v as u32,
                                                        );
                                                    }
                                                },
                                            )
                                        })
                                        .child(
                                            Text::new(move || {
                                                format!("{}%", out_vol.get().round() as u32)
                                            })
                                            .style(
                                                move || {
                                                    let t = theme.get();
                                                    Style::new()
                                                        .color(t.palette.text_muted)
                                                        .font(type_label_small())
                                                        .width(26.0)
                                                },
                                            ),
                                        ),
                                )
                                .child(toggle_btn),
                        )
                        .child(
                            Row::new()
                                .gap(8)
                                .align(Align::Center)
                                .style(Style::new().height(32.0))
                                .child(m3_dropdown(
                                    row_cx,
                                    theme,
                                    sink_open,
                                    move || {
                                        let name = header_sink.get();
                                        sinks
                                            .with(|list| {
                                                list.iter()
                                                    .find(|s| s.name == name)
                                                    .map(|s| s.description.clone())
                                            })
                                            .unwrap_or_else(|| name)
                                    },
                                    move || _sink_items.clone(),
                                    route_dropdown_w,
                                    PILL_BTN_H,
                                    type_label_small,
                                    {
                                        let audio_for_sink = audio.clone();
                                        let header_sink = header_sink.clone();
                                        move |n| {
                                            let streams_inner = streams_vol_button.clone();
                                            for stream in &streams_inner {
                                                audio_for_sink.move_stream(stream.index, &n);
                                            }
                                            header_sink.set(n);
                                        }
                                    },
                                ))
                                .child(m3_dropdown(
                                    row_cx,
                                    theme,
                                    source_open,
                                    move || {
                                        let name = header_source.get();
                                        if name.is_empty() {
                                            "Default Input".to_string()
                                        } else {
                                            source_items_vec
                                                .iter()
                                                .find(|(n, _)| n.as_str() == name.as_str())
                                                .map(|(_, d)| d.clone())
                                                .unwrap_or(name)
                                        }
                                    },
                                    move || source_items_vec_items.clone(),
                                    route_dropdown_w,
                                    PILL_BTN_H,
                                    type_label_small,
                                    {
                                        let app = name.clone();
                                        let header_source = header_source.clone();
                                        move |n| {
                                            move_app_source(&app, &n);
                                            header_source.set(n);
                                        }
                                    },
                                ))
                                .child(mute_btn(
                                    move || group_in_muted.get(),
                                    move |m| {
                                        group_in_muted.set(m);
                                    },
                                    ICON_MICROPHONE,
                                    ICON_MICROPHONE_MUTED,
                                    theme.get().palette.accent,
                                    muted_track(&theme.get().palette),
                                    24.0,
                                ))
                                .child({
                                    let name_mic = name.clone();
                                    m3_slider_colored(
                                        row_cx,
                                        theme,
                                        group_in_vol,
                                        0.0,
                                        100.0,
                                        header_in_slider_w,
                                        move || theme.get().palette.success,
                                        move |v| {
                                            set_app_source_volume(&name_mic, v as u32);
                                        },
                                    )
                                })
                                .child(
                                    Text::new(move || {
                                        format!("{}%", group_in_vol.get().round() as u32)
                                    })
                                    .style(move || {
                                        let t = theme.get();
                                        Style::new()
                                            .color(t.palette.text_muted)
                                            .font(type_label_small())
                                            .width(26.0)
                                    }),
                                ),
                        )
                        .child(stream_list)
                }
            },
        );

    let show_empty = groups.with(|g| g.is_empty());

    let tune_btn = Button::new(crate::ui::icon_text_fn(
        move || crate::icons::Icon::Tune,
        move || false,
        move || theme.get().palette.text_muted,
        13.0,
    ))
    .style(
        Style::new()
            .width(28.0)
            .height(28.0)
            .radius(RADIUS_SM)
            .background(Color::rgba(0, 0, 0, 0))
            .border(0.0, Color::rgba(0, 0, 0, 0)),
    )
    .cursor(CursorShape::Pointer);

    let equalizer_btn = Button::new(crate::ui::icon_text_fn(
        move || crate::icons::Icon::Equalizer,
        move || false,
        move || theme.get().palette.text_muted,
        13.0,
    ))
    .style(
        Style::new()
            .width(28.0)
            .height(28.0)
            .radius(RADIUS_SM)
            .background(Color::rgba(0, 0, 0, 0))
            .border(0.0, Color::rgba(0, 0, 0, 0)),
    )
    .cursor(CursorShape::Pointer)
    .on_click(move |_| {
        let _ = std::process::Command::new("pavucontrol").spawn();
    });

    let list_area = if show_empty {
        empty_col
    } else {
        Column::new()
            .style(
                Style::new()
                    .width(app_card_inner_w)
                    .grow(1.0)
                    .min_height(0.0),
            )
            .child(
                ScrollView::new(list_col).style(
                    Style::new()
                        .width(app_card_inner_w)
                        .grow(1.0)
                        .min_height(0.0)
                        .clip(true),
                ),
            )
    };

    let app_card = m3_surface_card(
        theme,
        TonalElevation::Default,
        12,
        14.0,
        Some(layout.content_width),
        None,
    )
    .style(Style::new().grow(1.0).min_height(0.0))
    .gap(8)
    .child(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .style(Style::new().height(28.0))
            .child(Text::new("Application Volumes").style(move || {
                Style::new()
                    .color(theme.get().palette.text)
                    .font(type_title_small())
            }))
            .child(Spacer::new().style(Style::new().grow(1.0)))
            .child(tune_btn)
            .child(equalizer_btn),
    )
    .child(list_area);

    m3_tab_shell(
        Column::new()
            .gap(12)
            .style(
                Style::new()
                    .width(layout.content_width)
                    .height(layout.content_height)
                    .color(theme.get().palette.text),
            )
            .child(
                Row::new()
                    .gap(12)
                    .align(Align::Start)
                    .style(Style::new().width(layout.content_width).height(96.0))
                    .child(out_card)
                    .child(in_card),
            )
            .child(app_card),
        layout.content_width,
        layout.content_height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_app_expansion_persists_by_app_name() {
        // Grouped instances share the app_name key, so expansion survives
        // tab recreation just like a single instance.
        let app = "Waterfox";
        {
            let mut store = expanded_store().lock().unwrap();
            store.insert(app.to_string());
        }
        let initial: HashMap<String, bool> = match expanded_store().lock() {
            Ok(s) => s.iter().map(|n| (n.clone(), true)).collect(),
            Err(_) => HashMap::new(),
        };
        assert!(initial.get(app).copied().unwrap_or(false));

        // Collapsing removes the key for that same app name.
        {
            let mut store = expanded_store().lock().unwrap();
            if store.contains(app) {
                store.remove(app);
            } else {
                store.insert(app.to_string());
            }
        }
        assert!(!expanded_store().lock().unwrap().contains(app));
    }
}
