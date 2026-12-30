//! The collapsed pill (state 0): audio thumbnail, title, and visualizer
//! while playing; date/time when idle.

use crate::icons::Icon;
use crate::theme::*;
use crabshell::prelude::*;

/// The album-art thumbnail is a square; one size for the frame and the image
/// so the artwork can't be laid out at a different aspect.
const THUMB: f32 = 32.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PillMode {
    Media,
    Weather,
    ClockDate,
}

impl PillMode {
    pub fn next(self) -> Self {
        match self {
            PillMode::Media => PillMode::Weather,
            PillMode::Weather => PillMode::ClockDate,
            PillMode::ClockDate => PillMode::Media,
        }
    }
    pub fn prev(self) -> Self {
        match self {
            PillMode::Media => PillMode::ClockDate,
            PillMode::Weather => PillMode::Media,
            PillMode::ClockDate => PillMode::Weather,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PillMode;
    #[test]
    fn cycle_next() {
        assert_eq!(PillMode::Media.next(), PillMode::Weather);
        assert_eq!(PillMode::Weather.next(), PillMode::ClockDate);
        assert_eq!(PillMode::ClockDate.next(), PillMode::Media);
    }
    #[test]
    fn cycle_prev() {
        assert_eq!(PillMode::Media.prev(), PillMode::ClockDate);
        assert_eq!(PillMode::ClockDate.prev(), PillMode::Weather);
        assert_eq!(PillMode::Weather.prev(), PillMode::Media);
    }
}

static WEATHER_CACHE: std::sync::LazyLock<std::sync::Mutex<(String, String, String)>> =
    std::sync::LazyLock::new(|| {
        std::sync::Mutex::new((
            "...".to_string(),
            "Loading weather...".to_string(),
            "Loading...".to_string(),
        ))
    });

pub fn prime_weather() {
    std::thread::spawn(|| {
        let (t, c, city) = crate::tabs::weather::fetch_current_now();
        if let Ok(mut g) = WEATHER_CACHE.lock() {
            *g = (t, c, city);
        }
    });
}

pub fn pill(cx: &Cx, theme: Memo<Theme>, mode: Signal<PillMode>) -> Stack {
    let mpris = cx.mpris();
    let players = mpris.players();
    let active_player =
        cx.memo(move || players.with(|list| crate::tabs::media::select_display_player(list)));
    let title = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .map_or_else(|| "Nothing playing".to_string(), |p| p.title.clone())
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
    let art_path = cx.memo(move || art_signal.get());
    let playing = cx.memo(move || {
        active_player.with(|p| {
            p.as_ref()
                .is_some_and(|p| p.status == PlaybackStatus::Playing)
        })
    });
    // Show the track (playing or paused) so the pill agrees with the peek Nook
    // and home mini player; only a fully idle state falls back to the clock.
    // Ticks a signal every frame while playing, so the bars below re-run
    // their styles. A plain clock read here is not reactive and would freeze.
    let time = cx.frames(move || playing.get());
    let bar = move |phase: f32, amp: f32, freq: f32| {
        let time = time;
        let playing = playing;
        let theme = theme;
        Stack::new().style(move || {
            let t = theme.get();
            let time = time.get().as_secs_f32();
            let h = if playing.get() {
                4.0 + amp * (time * freq + phase).sin().abs()
            } else {
                4.0
            };
            Style::new()
                .width(4.0)
                .height(h)
                .radius(RADIUS_XS)
                .background(t.palette.accent)
        })
    };

    // Idle behavior: show the track (playing or paused) so the pill agrees with
    // the peek Nook and home mini player; only a fully idle state falls back
    // to the date/time view.

    // Clock (date/time) view for the idle state.
    let clock = cx.clock(Precision::Minute);
    let clock_time = move || clock.with(|c| c.strftime("%H:%M").to_string());
    let clock_date = move || clock.with(|c| c.strftime("%a %-d").to_string());

    let prev_mode = cx.signal(mode.get());
    let cx_anim = cx.clone();
    let target_offset = cx.signal(0.0f32);
    let target_opacity = cx.signal(1.0f32);
    let anim_offset = cx
        .animation(
            move || target_offset.get(),
            move || Transition::new(160).easing(Easing::OutCubic),
        )
        .value();
    let anim_opacity = cx
        .animation(
            move || target_opacity.get(),
            move || Transition::new(160).easing(Easing::OutCubic),
        )
        .value();
    cx.effect(move || {
        let m = mode.get();
        let prev = prev_mode.get();
        if m != prev {
            let forward = matches!(
                (prev, m),
                (PillMode::Media, PillMode::Weather)
                    | (PillMode::Weather, PillMode::ClockDate)
                    | (PillMode::ClockDate, PillMode::Media)
            );
            let off = if forward { 12.0 } else { -12.0 };
            target_offset.set(off);
            target_opacity.set(0.0);
            prev_mode.set(m);
            let to = target_offset;
            let tp = target_opacity;
            cx_anim.after(std::time::Duration::from_millis(16), move || {
                to.set(0.0);
                tp.set(1.0);
            });
        }
    });

    let weather_temp = cx.signal(
        WEATHER_CACHE
            .lock()
            .map(|g| g.0.clone())
            .unwrap_or_else(|_| "--°".to_string()),
    );
    let weather_cond = cx.signal(
        WEATHER_CACHE
            .lock()
            .map(|g| g.1.clone())
            .unwrap_or_else(|_| "Weather unavailable".to_string()),
    );
    std::thread::spawn(|| {
        let (t, c, _) = crate::tabs::weather::fetch_current_now();
        if let Ok(mut g) = WEATHER_CACHE.lock() {
            *g = (t, c, "Unknown".to_string());
        }
    });
    let frame = cx.frames(move || true);
    let wt = weather_temp;
    let wc = weather_cond;
    cx.effect(move || {
        let _ = frame.get();
        if let Ok(g) = WEATHER_CACHE.lock() {
            wt.set(g.0.clone());
            wc.set(g.1.clone());
        }
    });

    let media = Row::new()
        .gap(8)
        .padding(SPACE_XS as u32, CARD_PADDING_COMPACT as u32)
        .align(Align::Center)
        .style(Style::new().width(PILL_W).height(PILL_H))
        .child(
            // Thumbnail
            Stack::new()
                .style(move || {
                    let t = theme.get();
                    Style::new()
                        .width(THUMB)
                        .height(THUMB)
                        .background(t.palette.surface_alt)
                        .border(1.0, t.palette.border)
                        .radius(RADIUS_SM)
                        .clip(true)
                })
                .child_when(
                    move || art_path.get().is_some(),
                    move |_cx| {
                        let path = art_path.get().unwrap();
                        Image::new(path)
                            .fit(Fit::Cover)
                            .width(THUMB as u32)
                            .height(THUMB as u32)
                    },
                )
                .child_when(
                    move || art_path.get().is_none(),
                    move |_cx| {
                        Column::new()
                            .align(Align::Center)
                            .justify(Justify::Center)
                            .style(Style::new().width(THUMB).height(THUMB))
                            .child(Text::new(Icon::Media.as_str()).style(move || {
                                let t = theme.get();
                                Style::new()
                                    .font(icon(18.0))
                                    .line_height(0.85)
                                    .color(t.palette.accent)
                            }))
                    },
                ),
        )
        .child(
            Text::new(move || {
                let t = title.get();
                let a = active_player.with(|p| {
                    p.as_ref()
                        .map(|p| {
                            if p.artists.is_empty() {
                                "Unknown Artist".to_string()
                            } else {
                                p.artists.join(", ")
                            }
                        })
                        .unwrap_or_default()
                });
                format!("{}  •  {}", t, a)
            })
            .elide(Elide::End)
            .style(move || {
                let t = theme.get();
                Style::new()
                    .color(t.palette.text)
                    .font(type_title_small())
                    .grow(1.0)
            }),
        )
        .child(
            // Visualizer
            Row::new()
                .gap(2)
                .align(Align::Center)
                .style(Style::new().width(40.0).height(22.0))
                .child(bar(0.0, 14.0, 2.0))
                .child(bar(1.3, 9.0, 2.3))
                .child(bar(2.6, 16.0, 1.9))
                .child(bar(3.9, 7.0, 2.1))
                .child(bar(5.2, 12.0, 2.4))
                .child(bar(6.5, 10.0, 2.0)),
        )
        .visible(move || mode.get() == PillMode::Media);

    let weather_view = Row::new()
        .gap(10)
        .padding(SPACE_SM as u32, CARD_PADDING as u32)
        .align(Align::Center)
        .style(Style::new().width(PILL_W - 32.0).height(PILL_H - 8.0))
        .child(
            Text::new(move || {
                let (t, c, city) = WEATHER_CACHE
                    .lock()
                    .map(|g| (g.0.clone(), g.1.clone(), g.2.clone()))
                    .unwrap_or_else(|_| {
                        (
                            "...".to_string(),
                            "Loading weather...".to_string(),
                            String::new(),
                        )
                    });
                if city.is_empty() {
                    format!("{}  {}", t, c)
                } else {
                    format!("{}  {} · {}", t, c, city)
                }
            })
            .style(move || {
                let t = theme.get();
                Style::new().color(t.palette.text).font(type_title_medium())
            }),
        )
        .visible(move || mode.get() == PillMode::Weather);

    let clock_view = Row::new()
        .gap(10)
        .padding(SPACE_SM as u32, CARD_PADDING as u32)
        .align(Align::Center)
        .style(Style::new().width(PILL_W - 32.0).height(PILL_H - 8.0))
        .child(Text::new(clock_time).style(move || {
            let t = theme.get();
            Style::new().color(t.palette.text).font(type_title_medium())
        }))
        .child(Spacer::new())
        .child(Text::new(clock_date).style(move || {
            let t = theme.get();
            Style::new()
                .color(t.palette.text_muted)
                .font(type_body_small())
        }))
        .visible(move || mode.get() == PillMode::ClockDate);

    Stack::new()
        .style(Style::new().width(PILL_W).height(PILL_H))
        .child(
            Stack::new()
                .style(move || {
                    Style::new()
                        .width(PILL_W)
                        .height(PILL_H)
                        .top(anim_offset.get())
                        .opacity(anim_opacity.get())
                })
                .child(media)
                .child(weather_view)
                .child(clock_view),
        )
}
