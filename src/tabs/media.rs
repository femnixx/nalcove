//! Tab 2 — Media. Live MPRIS player: cover art, title/artist, app badge,
//! scrub bar with elapsed/remaining timestamps, shuffle/prev/play/next/repeat
//! transport, and a system output volume slider (ported from `MediaTab.qml`).

use crate::shell::TabLayout;
use crate::tabs::watch_change;
use crate::theme::*;
use crate::ui::{m3_card, m3_slider};
use crabshell::prelude::*;
use serde_json::Value;
use std::time::{Duration, Instant};

const MEDIA_GAP: f32 = 10.0;

/// Proportional 3:2 split of the available width. Both columns shrink to the
/// hub budget (including the 658px rail content / 716px notch root) with a
/// 10px gutter, so no fixed pixel column can spill past the hub edge.
fn media_split(content_width: f32) -> (f32, f32) {
    let gap = MEDIA_GAP;
    let left = ((content_width - gap) * 3.0 / 5.0).max(0.0);
    let right = (content_width - gap - left).max(0.0);
    (left, right)
}

fn fmt_sec(secs: f32) -> String {
    let secs = secs.max(0.0) as u64;
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// Pick the audio source to surface: among players that are currently playing,
/// the one with the longest track (the dominant source), so a short notification
/// click or browser tab doesn't shadow the music. Returns `None` when nothing is
/// playing, letting callers show an idle placeholder instead of a stale source.
/// Ties keep the first player encountered.
pub fn select_player(players: &[Player]) -> Option<Player> {
    select_where(players, |p| p.status == PlaybackStatus::Playing)
}

/// As [`select_player`] but for paused players, so a paused track still shows
/// (with a play button to resume) instead of being mistaken for idle. Returns
/// `None` when nothing is paused either.
pub fn select_paused_player(players: &[Player]) -> Option<Player> {
    select_where(players, |p| p.status == PlaybackStatus::Paused)
}

/// The track compact media widgets should surface: the longest playing track,
/// or the longest paused one if nothing is playing (so the user can hit play to
/// resume). Returns `None` only when there is no playing/paused player at all,
/// in which case callers show an idle placeholder. This keeps the pill, peek
/// Nook, and home mini player in agreement about what "the" track is.
pub fn select_display_player(players: &[Player]) -> Option<Player> {
    select_player(players).or_else(|| select_paused_player(players))
}

fn select_where(players: &[Player], is_active: impl Fn(&Player) -> bool) -> Option<Player> {
    let mut best: Option<&Player> = None;
    for p in players.iter().filter(|p| is_active(p)) {
        match best {
            None => best = Some(p),
            Some(b) => {
                // `None` length (live stream) ranks as zero, so a concrete
                // track wins; ties keep the earlier player.
                if p.length.unwrap_or_default() > b.length.unwrap_or_default() {
                    best = Some(p);
                }
            }
        }
    }
    best.map(|p| (*p).clone())
}

/// Fetch lyrics for a track from the lrclib API (a free, open lyrics backend).
fn fetch_lyrics(title: &str, artist: &str) -> String {
    let output = std::process::Command::new("curl")
        .args([
            "-sG",
            "--max-time",
            "6",
            "https://lrclib.net",
            "--data-urlencode",
            &format!("track_name={}", title),
            "--data-urlencode",
            &format!("artist_name={}", artist),
        ])
        .output();
    let text = output
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    text
}

/// Extract a lyrics body from the lrclib JSON response and strip sync
/// timestamps so it renders as plain lines.
fn parse_lyrics(text: &str) -> String {
    let v: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(_) => return String::new(),
    };
    let raw = v
        .get("syncedLyrics")
        .and_then(|s| s.as_str())
        .or_else(|| v.get("plainLyrics").and_then(|s| s.as_str()))
        .unwrap_or("");
    if raw.is_empty() {
        return String::new();
    }
    raw.lines()
        .map(|l| {
            if let Some(idx) = l.find(']') {
                l[idx + 1..].trim()
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

pub fn media_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let mpris = cx.mpris();
    let players = mpris.players();
    let active_player =
        cx.memo(move || players.with(|list| crate::tabs::media::select_display_player(list)));
    let has_player = cx.memo(move || active_player.with(|p| p.is_some()));
    let playing = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .map_or(false, |p| p.status == PlaybackStatus::Playing)
        })
    });
    let title = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .map_or_else(|| "Nothing Playing".to_string(), |p| p.title.clone())
        })
    });
    let artist = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref().map_or_else(
                || "Start playing music or video".to_string(),
                |p| {
                    if p.artists.is_empty() {
                        "Unknown Artist".to_string()
                    } else {
                        p.artists.join(", ")
                    }
                },
            )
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
    let art_path = crate::art::track(cx, art_url, art_identity);
    let art_retry_url = art_url.clone();
    let art_retry_identity = art_identity.clone();
    let art_retry_path = art_path.clone();
    let _art_retry = cx.interval(Duration::from_millis(100), move || {
        let url = art_retry_url.get();
        if (url.starts_with("http://") || url.starts_with("https://"))
            && art_retry_path.get().is_none()
        {
            crate::art::refresh(&art_retry_path, &url, &art_retry_identity.get());
        }
    });
    let length = cx.memo(move || active_player.with(|p| p.as_ref().and_then(|p| p.length)));
    let shuffle = cx.memo(move || {
        active_player
            .with(|p| p.as_ref().and_then(|p| p.shuffle))
            .unwrap_or(false)
    });
    let loop_active = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .and_then(|p| p.loop_status)
                .map_or(false, |s| s != LoopStatus::None)
        })
    });

    let clock = cx.clock(Precision::Second);
    let position = cx.memo(move || {
        let _ = clock.get();
        active_player.with(|p| p.as_ref().map(|p| p.position_at(Instant::now())))
    });
    // Keep the scrubber in sync with the live position without seeking: the
    // slider's own drag callback performs the actual MPRIS seek. Seeking here
    // would issue a set_position every clock tick and stutter playback.
    let scrub = cx.signal(0.0);
    cx.effect(move || {
        let len = length.get().map_or(0.0, |d| d.as_secs_f32());
        let pos = position.get().map_or(0.0, |d| d.as_secs_f32());
        if len > 0.0 {
            scrub.set(pos.min(len));
        }
    });
    let mpris_seek = mpris.clone();

    // System output volume (the QML drives the default sink).
    let audio = cx.audio();
    let out_default = audio.default_sink();
    let vol = cx.signal(50.0);
    cx.effect(move || {
        let v = out_default.with(|s| s.as_ref().map_or(50.0, |s| s.volume_percent as f32));
        vol.set(v);
    });
    let audio_vol = audio.clone();
    watch_change(cx, vol, move |v| {
        let sink = audio.default_sink().with(|s| s.clone());
        if let Some(sink) = sink {
            audio_vol.set_sink_volume(&sink.name, v);
        }
    });

    // ---- Lyrics backend (lrclib): fetch on track change ----
    let lyrics = cx.signal(String::new());
    let lyrics_status = cx.signal("No lyrics".to_string());
    let fetch_title = title.clone();
    let fetch_artist = artist.clone();
    let fetch_has = has_player.clone();
    cx.effect(move || {
        if !fetch_has.get() {
            lyrics_status.set("No lyrics".to_string());
            lyrics.set(String::new());
            return;
        }
        let t = fetch_title.get();
        let a = fetch_artist.get();
        if t.is_empty() || t == "Nothing Playing" {
            lyrics_status.set("No lyrics".to_string());
            lyrics.set(String::new());
            return;
        }
        let text = fetch_lyrics(&t, &a);
        let body = parse_lyrics(&text);
        if body.is_empty() {
            lyrics_status.set("No lyrics found".to_string());
            lyrics.set(String::new());
        } else {
            lyrics_status.set("Lyrics".to_string());
            lyrics.set(body);
        }
    });

    let play_pause = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    mpris.play_pause(&p.id);
                }
            });
        }
    };
    let previous = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    mpris.previous(&p.id);
                }
            });
        }
    };
    let next = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    mpris.next(&p.id);
                }
            });
        }
    };
    let toggle_shuffle = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    mpris.set_shuffle(&p.id, !p.shuffle.unwrap_or(false));
                }
            });
        }
    };
    let toggle_loop = {
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            active_player.with(|p| {
                if let Some(p) = p.as_ref() {
                    let next = if p.loop_status == Some(LoopStatus::None) {
                        LoopStatus::Playlist
                    } else {
                        LoopStatus::None
                    };
                    mpris.set_loop(&p.id, next);
                }
            });
        }
    };
    let len_secs = length.get().map_or(0.0, |d| d.as_secs_f32());
    let _pos_secs = position.get().map_or(0.0, |d| d.as_secs_f32());
    let card_gap = MEDIA_GAP;
    let (left_w, right_w) = media_split(layout.content_width);
    let inner_w = left_w - 2.0 * 12.0;
    let lyrics_w = right_w - 2.0 * 12.0;

    let now_playing = m3_card(theme)
        .padding(12, 12)
        .style(Style::new().width(left_w).height(layout.content_height))
        .gap(10 as u32)
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(inner_w).height(40.0))
                .child(
                    Text::new(move || title.get())
                        .max_lines(2)
                        .elide(Elide::End)
                        .style(move || {
                            Style::new()
                                .color(theme.get().palette.text)
                                .font(text_bold(16.0))
                                .width(inner_w - 28.0)
                                .line_height(1.1)
                        }),
                )
                .child(
                    crate::ui::icon_text_fn(
                        move || crate::icons::Icon::VolumeHigh,
                        move || false,
                        move || theme.get().palette.text_muted,
                        14.0,
                    )
                    .style(Style::new().width(20.0).height(20.0)),
                ),
        )
        .child(
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(
                    Style::new()
                        .width(inner_w)
                        .height(128.0)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.border)
                        .radius(RADIUS_MD)
                        .clip(true),
                )
                .child_when(
                    move || art_path.get().is_some(),
                    move |_cx| {
                        let path = art_path.get().unwrap();
                        Image::new(path)
                            .decode_size((128, 128))
                            .fit(Fit::Cover)
                            .width(128)
                            .height(128)
                    },
                )
                .child_when(
                    move || art_path.get().is_none(),
                    move |_cx| {
                        crate::ui::icon_text_fn(
                            move || crate::icons::Icon::Album,
                            move || false,
                            move || theme.get().palette.accent,
                            48.0,
                        )
                    },
                ),
        )
        .child(
            Text::new(move || artist.get())
                .elide(Elide::End)
                .style(move || {
                    Style::new()
                        .color(theme.get().palette.text_muted)
                        .font(text(12.0))
                        .width(inner_w)
                        .height(18.0)
                }),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(inner_w).height(28.0))
                .child(
                    Text::new(move || fmt_sec(position.get().map_or(0.0, |d| d.as_secs_f32())))
                        .style(
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(type_label_small())
                                .width(28.0),
                        ),
                )
                .child(m3_slider(
                    cx,
                    theme,
                    scrub,
                    0.0,
                    len_secs.max(1.0),
                    inner_w - 2.0 * 28.0 - 2.0 * 8.0,
                    move |v| {
                        active_player.with(|p| {
                            if let Some(p) = p.as_ref() {
                                mpris_seek.set_position(&p.id, Duration::from_secs(v as u64));
                            }
                        });
                    },
                ))
                .child(
                    Text::new(move || {
                        let len = length.get().map_or(0.0, |d| d.as_secs_f32());
                        let pos = position.get().map_or(0.0, |d| d.as_secs_f32());
                        if len > 0.0 {
                            format!("-{}", fmt_sec(len - pos))
                        } else {
                            "--:--".to_string()
                        }
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_label_small())
                            .width(28.0),
                    ),
                ),
        )
        .child(
            Row::new()
                .gap(6)
                .align(Align::Center)
                .justify(Justify::Center)
                .style(Style::new().width(inner_w).height(40.0))
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Shuffle,
                        move || false,
                        move || {
                            if shuffle.get() {
                                theme.get().palette.accent
                            } else {
                                theme.get().palette.text_muted
                            }
                        },
                        11.0,
                    ))
                    .style(move || {
                        let on = shuffle.get();
                        Style::new()
                            .width(28.0)
                            .height(28.0)
                            .radius(RADIUS_LG)
                            .background(if on {
                                theme.get().palette.accent
                            } else {
                                Color::rgba(0, 0, 0, 0)
                            })
                            .border(
                                1.0,
                                if on {
                                    theme.get().palette.accent
                                } else {
                                    Color::rgba(0, 0, 0, 0)
                                },
                            )
                            .color(if on {
                                theme.get().on_accent()
                            } else {
                                theme.get().palette.text_muted
                            })
                    })
                    .cursor(CursorShape::Pointer)
                    .on_click(toggle_shuffle),
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::SkipPrevious,
                        move || false,
                        move || {
                            if has_player.get() {
                                theme.get().palette.text
                            } else {
                                theme.get().palette.text_muted
                            }
                        },
                        16.0,
                    ))
                    .style(
                        Style::new()
                            .width(32.0)
                            .height(32.0)
                            .radius(16.0)
                            .background(Color::rgba(0, 0, 0, 0)),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(previous),
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || {
                            if playing.get() {
                                crate::icons::Icon::Pause
                            } else {
                                crate::icons::Icon::Play
                            }
                        },
                        move || true,
                        move || theme.get().on_accent(),
                        18.0,
                    ))
                    .style(move || {
                        Style::new()
                            .width(38.0)
                            .height(38.0)
                            .radius(10.0)
                            .background(theme.get().palette.accent)
                            .border(1.0, theme.get().palette.accent)
                            .color(theme.get().on_accent())
                    })
                    .cursor(CursorShape::Pointer)
                    .on_click(play_pause),
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::SkipNext,
                        move || false,
                        move || {
                            if has_player.get() {
                                theme.get().palette.text
                            } else {
                                theme.get().palette.text_muted
                            }
                        },
                        16.0,
                    ))
                    .style(
                        Style::new()
                            .width(32.0)
                            .height(32.0)
                            .radius(16.0)
                            .background(Color::rgba(0, 0, 0, 0)),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(next),
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Repeat,
                        move || false,
                        move || {
                            if loop_active.get() {
                                theme.get().palette.accent
                            } else {
                                theme.get().palette.text_muted
                            }
                        },
                        11.0,
                    ))
                    .style(move || {
                        let on = loop_active.get();
                        Style::new()
                            .width(28.0)
                            .height(28.0)
                            .radius(RADIUS_LG)
                            .background(if on {
                                theme.get().palette.accent
                            } else {
                                Color::rgba(0, 0, 0, 0)
                            })
                            .border(
                                1.0,
                                if on {
                                    theme.get().palette.accent
                                } else {
                                    Color::rgba(0, 0, 0, 0)
                                },
                            )
                            .color(if on {
                                theme.get().on_accent()
                            } else {
                                theme.get().palette.text_muted
                            })
                    })
                    .cursor(CursorShape::Pointer)
                    .on_click(toggle_loop),
                ),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(inner_w).height(28.0))
                .child(crate::ui::icon_text_fn(
                    move || crate::icons::Icon::VolumeHigh,
                    move || false,
                    move || theme.get().palette.text_muted,
                    14.0,
                ))
                .child(m3_slider(
                    cx,
                    theme,
                    vol,
                    0.0,
                    100.0,
                    inner_w - 22.0,
                    move |_v| {},
                )),
        );

    let lyrics_lines = cx.memo(move || {
        lyrics
            .get()
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
    });

    let lyrics = m3_card(theme)
        .padding(12, 12)
        .style(Style::new().width(right_w).height(layout.content_height))
        .gap(10 as u32)
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().width(lyrics_w).height(24.0))
                .child(Text::new("Lyrics").style(move || {
                    Style::new()
                        .color(theme.get().palette.text)
                        .font(text_bold(12.0))
                }))
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(
                    Text::new(move || lyrics_status.get())
                        .elide(Elide::End)
                        .style(move || {
                            Style::new()
                                .color(theme.get().palette.text_muted)
                                .font(type_label_small())
                        }),
                ),
        )
        .child_when(
            move || !lyrics.get().trim().is_empty(),
            move |_cx| {
                ScrollView::new(
                    Column::new()
                        .gap(0)
                        .style(Style::new().width(lyrics_w))
                        .children_keyed(
                            move || (0..lyrics_lines.get().len()).collect::<Vec<_>>(),
                            |idx| idx.to_string(),
                            move |_cx, idx| {
                                let line = lyrics_lines
                                    .get()
                                    .get(idx.get())
                                    .cloned()
                                    .unwrap_or_default();
                                Text::new(line).elide(Elide::End).style(move || {
                                    Style::new()
                                        .color(theme.get().palette.text)
                                        .font(type_body_medium())
                                        .width(lyrics_w)
                                        .line_height(1.35)
                                })
                            },
                        ),
                )
                .style(
                    Style::new()
                        .width(lyrics_w)
                        .grow(1.0)
                        .min_height(0.0)
                        .clip(true),
                )
            },
        )
        .child_when(
            move || lyrics.get().trim().is_empty(),
            move |_cx| {
                Column::new()
                    .align(Align::Center)
                    .justify(Justify::Center)
                    .style(Style::new().width(lyrics_w).grow(1.0).min_height(0.0))
                    .child(
                        Text::new("No lyrics found")
                            .elide(Elide::End)
                            .style(move || {
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_body_small())
                                    .text_align(TextAlign::Center)
                            }),
                    )
            },
        );

    Column::new()
        .gap(0)
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height)
                .color(theme.get().palette.text),
        )
        .child(
            Row::new()
                .gap(card_gap as u32)
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .height(layout.content_height),
                )
                .child(now_playing)
                .child(lyrics),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_cards_use_proportional_split() {
        let (left, right) = media_split(658.0);
        assert!((left + MEDIA_GAP + right - 658.0).abs() < 0.001);
        assert!((left / right - 1.5).abs() < 0.001);
        // The same split must remain inside the notch root (716px) and the
        // bar-hub rail content (658px) without a fixed pixel overhang.
        let (left2, right2) = media_split(716.0);
        assert!((left2 + MEDIA_GAP + right2 - 716.0).abs() < 0.001);
    }
}
