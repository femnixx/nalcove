use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

use crabshell::prelude::*;
use serde::Deserialize;

use crate::theme::*;

const CARD_W: f32 = 284.0;
const CARD_H: f32 = 56.0;
const CARD_PAD_V: u32 = 10;
const CARD_PAD_H: u32 = 14;
const BADGE: f32 = 34.0;
const ROW_GAP: f32 = 10.0;
const CONTENT_W: f32 = CARD_W - 2.0 * CARD_PAD_H as f32 - BADGE - ROW_GAP;
const CONTENT_H: f32 = CARD_H - 2.0 * CARD_PAD_V as f32;
const TRACK_W: f32 = 210.0;

use crate::icons::Icon;
use crate::ui::m3_icon_fn;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OsdEvent {
    SpeakerVolume { percent: u32, muted: bool },
    SpeakerMute { muted: bool },
    MicMute { muted: bool },
    MicVolume { percent: u32 },
    Brightness { percent: u32 },
    RecordingStarted { filename: String },
    RecordingSaved { filename: String, dir: String },
    ScreenshotSaved { filename: String, dir: String },
}

impl OsdEvent {
    fn duration_ms(&self) -> u64 {
        match self {
            OsdEvent::RecordingSaved { .. } | OsdEvent::ScreenshotSaved { .. } => 3600,
            _ => 2200,
        }
    }

    fn title(&self) -> &'static str {
        match self {
            OsdEvent::SpeakerVolume { .. } => "Volume",
            OsdEvent::SpeakerMute { .. } => "Muted",
            OsdEvent::MicMute { .. } => "Microphone",
            OsdEvent::MicVolume { .. } => "Microphone",
            OsdEvent::Brightness { .. } => "Brightness",
            OsdEvent::RecordingStarted { .. } => "Recording",
            OsdEvent::RecordingSaved { .. } => "Recording Saved",
            OsdEvent::ScreenshotSaved { .. } => "Screenshot Saved",
        }
    }

    fn status(&self) -> String {
        match self {
            OsdEvent::SpeakerVolume { percent, muted } => {
                if *muted {
                    "Muted".to_string()
                } else {
                    format!("{percent}%")
                }
            }
            OsdEvent::SpeakerMute { muted } => {
                if *muted {
                    "Muted".to_string()
                } else {
                    "Unmuted".to_string()
                }
            }
            OsdEvent::MicMute { muted } => {
                if *muted {
                    "Muted".to_string()
                } else {
                    "Unmuted".to_string()
                }
            }
            OsdEvent::MicVolume { percent } => format!("{percent}%"),
            OsdEvent::Brightness { percent } => format!("{percent}%"),
            OsdEvent::RecordingStarted { .. } => "Recording".to_string(),
            OsdEvent::RecordingSaved { .. } | OsdEvent::ScreenshotSaved { .. } => {
                "Saved".to_string()
            }
        }
    }

    fn status_color(&self, t: &Theme) -> Color {
        match self {
            OsdEvent::SpeakerVolume { muted, .. } => {
                if *muted {
                    t.palette.danger
                } else {
                    t.palette.accent
                }
            }
            OsdEvent::SpeakerMute { muted } => {
                if *muted {
                    t.palette.danger
                } else {
                    t.palette.accent
                }
            }
            OsdEvent::MicVolume { .. } => t.palette.accent,
            OsdEvent::Brightness { .. } => t.palette.accent,
            OsdEvent::MicMute { muted } => {
                if *muted {
                    t.palette.danger
                } else {
                    t.palette.accent
                }
            }
            OsdEvent::RecordingStarted { .. } => t.palette.danger,
            OsdEvent::RecordingSaved { .. } | OsdEvent::ScreenshotSaved { .. } => t.palette.accent,
        }
    }

    fn icon(&self) -> Icon {
        match self {
            OsdEvent::SpeakerVolume { percent, muted } => {
                if *muted || *percent == 0 {
                    Icon::VolumeMute
                } else if *percent < 50 {
                    Icon::VolumeLow
                } else {
                    Icon::VolumeHigh
                }
            }
            OsdEvent::SpeakerMute { muted } => {
                if *muted {
                    Icon::VolumeMute
                } else {
                    Icon::VolumeHigh
                }
            }
            OsdEvent::MicMute { muted } => {
                if *muted {
                    Icon::MicOff
                } else {
                    Icon::Mic
                }
            }
            OsdEvent::MicVolume { .. } => Icon::Mic,
            OsdEvent::Brightness { .. } => Icon::Brightness,
            OsdEvent::RecordingStarted { .. } => Icon::Record,
            OsdEvent::RecordingSaved { .. } => Icon::Save,
            OsdEvent::ScreenshotSaved { .. } => Icon::Screenshot,
        }
    }

    fn filled(&self) -> bool {
        matches!(
            self,
            OsdEvent::RecordingStarted { .. }
                | OsdEvent::RecordingSaved { .. }
                | OsdEvent::ScreenshotSaved { .. }
        )
    }

    fn icon_color(&self, t: &Theme) -> Color {
        match self {
            OsdEvent::SpeakerVolume { muted, .. } | OsdEvent::SpeakerMute { muted } => {
                if *muted {
                    t.palette.danger
                } else {
                    t.palette.accent
                }
            }
            OsdEvent::MicVolume { .. } => t.palette.accent,
            OsdEvent::Brightness { .. } => t.palette.accent,
            OsdEvent::MicMute { muted } => {
                if *muted {
                    t.palette.danger
                } else {
                    t.palette.accent
                }
            }
            OsdEvent::RecordingStarted { .. } => t.palette.danger,
            OsdEvent::RecordingSaved { .. } | OsdEvent::ScreenshotSaved { .. } => t.palette.accent,
        }
    }

    fn percent(&self) -> Option<u32> {
        match self {
            OsdEvent::SpeakerVolume { percent, .. }
            | OsdEvent::MicVolume { percent }
            | OsdEvent::Brightness { percent } => Some(*percent),
            _ => None,
        }
    }

    fn subtitle(&self) -> Option<String> {
        match self {
            OsdEvent::SpeakerMute { .. } => Some("Output muted".to_string()),
            OsdEvent::MicMute { muted } => Some({
                if *muted {
                    "Microphone muted".to_string()
                } else {
                    "Microphone unmuted".to_string()
                }
            }),
            OsdEvent::RecordingStarted { filename } => Some(filename.clone()),
            OsdEvent::RecordingSaved { filename, dir }
            | OsdEvent::ScreenshotSaved { filename, dir } => Some(if dir.is_empty() {
                filename.clone()
            } else {
                format!("{filename} \u{b7} {dir}")
            }),
            OsdEvent::SpeakerVolume { .. }
            | OsdEvent::MicVolume { .. }
            | OsdEvent::Brightness { .. } => None,
        }
    }

    fn open_path(&self) -> Option<PathBuf> {
        match self {
            OsdEvent::RecordingSaved { filename, dir }
            | OsdEvent::ScreenshotSaved { filename, dir } => {
                let dir = expand_tilde(dir);
                let path = if dir.as_os_str().is_empty() {
                    expand_tilde(filename)
                } else {
                    dir.join(filename)
                };
                Some(path)
            }
            _ => None,
        }
    }
}

#[derive(Deserialize)]
struct OsdPayload {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    filename: Option<String>,
    #[serde(default)]
    dir: Option<String>,
}

pub fn osd_trigger_path() -> PathBuf {
    if let Some(data_home) = std::env::var_os("XDG_DATA_HOME") {
        let data_home = PathBuf::from(data_home);
        if data_home.is_absolute() {
            return data_home.join("nalcove-osd.json");
        }
    }
    home_dir().join(".local/share/nalcove-osd.json")
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn expand_tilde(path: &str) -> PathBuf {
    if path == "~" {
        return home_dir();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(path)
}

fn open_path(path: &Path) {
    let _ = Command::new("xdg-open")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn speaker_event(prev: (u32, bool), now: (u32, bool)) -> Option<OsdEvent> {
    if now.1 != prev.1 {
        if now.1 {
            Some(OsdEvent::SpeakerMute { muted: true })
        } else {
            Some(OsdEvent::SpeakerVolume {
                percent: now.0,
                muted: false,
            })
        }
    } else if now.0 != prev.0 {
        Some(OsdEvent::SpeakerVolume {
            percent: now.0,
            muted: false,
        })
    } else {
        None
    }
}

#[derive(Clone)]
pub struct Osd {
    active_osd: Signal<Option<OsdEvent>>,
    osd_gen: Signal<u64>,
    theme: Signal<Theme>,
}

impl Osd {
    pub fn new(cx: &Cx) -> Osd {
        let active_osd = cx.signal(None);
        let osd_gen = cx.signal(0u64);
        let theme = cx.signal(crate::tabs::settings::saved_theme());
        let osd = Osd {
            active_osd,
            osd_gen,
            theme,
        };
        let cx = cx.clone();

        let audio = cx.audio();
        let out_default = audio.default_sink();
        let in_default = audio.default_source();
        let mut last_out: Option<(u32, bool)> = None;
        let mut last_in: Option<(u32, bool)> = None;
        let output = osd.clone();
        let output_cx = cx.clone();
        cx.effect(move || {
            let Some(sink) = out_default.get() else {
                return;
            };
            let now = (sink.volume_percent, sink.muted);
            if let Some(prev) = last_out {
                if let Some(event) = speaker_event(prev, now) {
                    output.show(&output_cx, event);
                }
            }
            last_out = Some(now);
        });
        let input = osd.clone();
        let input_cx = cx.clone();
        cx.effect(move || {
            let Some(source) = in_default.get() else {
                return;
            };
            let now = (source.volume_percent, source.muted);
            if let Some(prev) = last_in {
                if now.1 != prev.1 {
                    input.show(&input_cx, OsdEvent::MicMute { muted: now.1 });
                } else if now.0 != prev.0 && !now.1 {
                    input.show(&input_cx, OsdEvent::MicVolume { percent: now.0 });
                }
            }
            last_in = Some(now);
        });

        // The default sink/source signals only re-emit on device change, not
        // on volume, so poll the reactive sink/source lists and show the flyout
        // when the default output/input volume or mute changes.
        let poll_out_last = std::rc::Rc::new(std::cell::RefCell::new(None::<(u32, bool)>));
        let poll_in_last = std::rc::Rc::new(std::cell::RefCell::new(None::<(u32, bool)>));
        let poll_osd = osd.clone();
        let poll_cx = cx.clone();
        let sinks = audio.sinks();
        let sources = audio.sources();
        let audio_for_poll = audio.clone();
        cx.interval(Duration::from_millis(250), move || {
            let out_name = audio_for_poll.default_sink().get().map(|s| s.name.clone());
            let out_now = sinks
                .get()
                .iter()
                .find(|n| out_name.as_ref().map_or(true, |target| &n.name == target))
                .map(|n| (n.volume_percent, n.muted));
            if let Some(now) = out_now {
                let mut slot = poll_out_last.borrow_mut();
                let prev = *slot;
                if prev != Some(now) {
                    if let Some(event) = speaker_event(prev.unwrap_or(now), now) {
                        poll_osd.show(&poll_cx, event);
                    }
                    *slot = Some(now);
                }
            }
            let in_name = audio_for_poll
                .default_source()
                .get()
                .map(|s| s.name.clone());
            let in_now = sources
                .get()
                .iter()
                .find(|n| in_name.as_ref().map_or(true, |target| &n.name == target))
                .map(|n| (n.volume_percent, n.muted));
            if let Some(now) = in_now {
                let mut slot = poll_in_last.borrow_mut();
                let prev = *slot;
                if prev != Some(now) {
                    if now.1 != prev.unwrap_or(now).1 {
                        poll_osd.show(&poll_cx, OsdEvent::MicMute { muted: now.1 });
                    } else if now.0 != prev.unwrap_or(now).0 && !now.1 {
                        poll_osd.show(&poll_cx, OsdEvent::MicVolume { percent: now.0 });
                    }
                    *slot = Some(now);
                }
            }
        });

        let osd_file = cx.file_view(osd_trigger_path());
        let last_seen_payload = Rc::new(RefCell::new(None::<String>));
        let mut initialized = false;
        let watcher = osd.clone();
        let file_cx = cx.clone();
        cx.effect(move || {
            let raw_json = osd_file.text().get();
            let Some(raw_json) = raw_json else {
                if !initialized {
                    initialized = true;
                    *last_seen_payload.borrow_mut() = None;
                }
                return;
            };
            let trimmed = raw_json.trim();
            if !initialized {
                initialized = true;
                *last_seen_payload.borrow_mut() = Some(trimmed.to_owned());
                return;
            }
            if last_seen_payload.borrow().as_deref() == Some(trimmed) {
                return;
            }
            *last_seen_payload.borrow_mut() = Some(trimmed.to_owned());
            let Ok(payload) = serde_json::from_str::<OsdPayload>(trimmed) else {
                return;
            };
            match payload.kind.as_str() {
                "recording_start" => {
                    if let Some(filename) = payload.filename {
                        watcher.show(&file_cx, OsdEvent::RecordingStarted { filename });
                    }
                }
                "recording_saved" | "screenshot_saved" => {
                    let Some(filename) = payload.filename else {
                        return;
                    };
                    let dir = payload.dir.unwrap_or_default();
                    if payload.kind == "recording_saved" {
                        watcher.show(&file_cx, OsdEvent::RecordingSaved { filename, dir });
                    } else {
                        watcher.show(&file_cx, OsdEvent::ScreenshotSaved { filename, dir });
                    }
                }
                _ => {}
            }
        });

        let brightness_devices = cx.brightness().devices();
        let mut brightness_last: Option<Option<u32>> = None;
        let brightness_osd = osd.clone();
        let brightness_cx = cx.clone();
        cx.effect(move || {
            let current = brightness_devices.get().first().map(|device| {
                (device.brightness as f32 * 100.0 / device.max_brightness.max(1) as f32).round()
                    as u32
            });
            match brightness_last {
                None => brightness_last = Some(current),
                Some(previous) => {
                    if previous != current {
                        if let Some(percent) = current {
                            brightness_osd.show(&brightness_cx, OsdEvent::Brightness { percent });
                        }
                        brightness_last = Some(current);
                    }
                }
            }
        });

        let theme_sync = theme;
        cx.interval(Duration::from_millis(250), move || {
            let current = crate::tabs::settings::saved_theme();
            if theme_sync.get_untracked() != current {
                theme_sync.set(current);
            }
        });

        osd
    }

    pub fn show(&self, cx: &Cx, event: OsdEvent) {
        let next_gen = self.osd_gen.get() + 1;
        self.osd_gen.set(next_gen);
        self.active_osd.set(Some(event.clone()));
        let duration = Duration::from_millis(event.duration_ms());
        let active_osd = self.active_osd;
        let osd_gen = self.osd_gen;
        cx.after(duration, move || {
            if osd_gen.get() == next_gen {
                active_osd.set(None);
            }
        });
    }

    pub fn window(&self, _cx: &Cx, o: &Output, enabled: Signal<bool>) -> PanelWindow {
        let active_osd = self.active_osd;
        let theme = self.theme;
        let osd = self.clone();
        PanelWindow::new(o)
            .layer(Layer::Overlay)
            .anchors(Edge::Top | Edge::Right)
            .exclusive_zone(-1)
            .keyboard_focus(KeyboardFocus::None)
            .width(284)
            .height(56)
            .margins(Margins::new(12, 0, 0, 0))
            .namespace("nalcove-osd")
            .visible(move || enabled.get())
            .mask_content(true)
            .style(TRANSPARENT)
            .child(
                Stack::new()
                    .visible(move || active_osd.get().is_some())
                    .style(move || card_style(&theme.get()))
                    .child(pill_content(osd.clone())),
            )
    }
}

fn card_style(t: &Theme) -> Style {
    Style::new()
        .width(CARD_W)
        .height(CARD_H)
        .padding(CARD_PAD_V, CARD_PAD_H)
        .background(t.palette.surface_alt)
        .border(1.0, t.palette.border)
        .radius(RADIUS_LG)
        .clip(true)
}

fn pill_content(osd: Osd) -> impl Widget {
    let active_osd = osd.active_osd;
    let theme = osd.theme;
    let click_osd = osd.clone();

    let badge = Stack::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(BADGE)
                .height(BADGE)
                .background(t.palette.surface)
                .border(1.0, t.palette.border)
                .radius(RADIUS_MD)
        })
        .child(
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(Style::new().width(BADGE).height(BADGE))
                .child(m3_icon_fn(
                    move || {
                        active_osd
                            .get()
                            .map(|e| e.icon())
                            .unwrap_or(Icon::VolumeHigh)
                    },
                    move || active_osd.get().map(|e| e.filled()).unwrap_or(false),
                    move || {
                        let t = theme.get();
                        active_osd
                            .get()
                            .map(|e| e.icon_color(&t))
                            .unwrap_or(t.palette.accent)
                    },
                    18.0,
                )),
        );

    let top = Row::new()
        .gap(6)
        .align(Align::Center)
        .justify(Justify::SpaceBetween)
        .style(Style::new().width(CONTENT_W))
        .child(
            Text::new(move || {
                active_osd
                    .get()
                    .map(|e| e.title().to_string())
                    .unwrap_or_default()
            })
            .elide(Elide::End)
            .style(move || {
                let t = theme.get();
                Style::new()
                    .font(type_title_small())
                    .color(t.palette.text)
                    .grow(1.0)
            }),
        )
        .child(
            Text::new(move || active_osd.get().map(|e| e.status()).unwrap_or_default()).style(
                move || {
                    let t = theme.get();
                    Style::new().font(type_label_small()).color(
                        active_osd
                            .get()
                            .map(|e| e.status_color(&t))
                            .unwrap_or(t.palette.accent),
                    )
                },
            ),
        );

    let progress = move |_cx: &Cx| {
        Stack::new()
            .style(Style::new().width(TRACK_W).height(5.0))
            .child(Stack::new().style(move || {
                let t = theme.get();
                Style::new()
                    .left(0.0)
                    .top(0.0)
                    .width(TRACK_W)
                    .height(5.0)
                    .radius(RADIUS_PILL)
                    .background(muted_track(&t.palette))
            }))
            .child(Stack::new().style(move || {
                let t = theme.get();
                let percent = active_osd
                    .get()
                    .and_then(|e| e.percent())
                    .unwrap_or(0)
                    .clamp(0, 100) as f32;
                let fill = percent / 100.0 * TRACK_W;
                Style::new()
                    .left(0.0)
                    .top(0.0)
                    .width(fill)
                    .height(5.0)
                    .radius(RADIUS_PILL)
                    .background(t.palette.accent)
            }))
    };

    let subtitle = move |_cx: &Cx| {
        Text::new(move || {
            active_osd
                .get()
                .and_then(|e| e.subtitle())
                .unwrap_or_default()
        })
        .elide(Elide::Middle)
        .style(move || {
            let t = theme.get();
            Style::new()
                .font(type_body_small())
                .color(t.palette.text_muted)
                .width(CONTENT_W)
        })
    };

    let row = Row::new()
        .gap(10)
        .align(Align::Center)
        .style(
            Style::new()
                .width(CONTENT_W + BADGE + ROW_GAP)
                .height(CONTENT_H),
        )
        .child(badge)
        .child(
            Column::new()
                .gap(5)
                .align(Align::Start)
                .style(Style::new().grow(1.0))
                .child(top)
                .child_when(
                    move || active_osd.get().and_then(|e| e.percent()).is_some(),
                    progress,
                )
                .child_when(
                    move || active_osd.get().and_then(|e| e.percent()).is_none(),
                    subtitle,
                ),
        );

    Button::new(row)
        .cursor(CursorShape::Pointer)
        .on_click(move |_cx| {
            let Some(event) = click_osd.active_osd.get() else {
                return;
            };
            let Some(path) = event.open_path() else {
                return;
            };
            open_path(&path);
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaker_ignores_unchanged_state() {
        assert_eq!(speaker_event((60, false), (60, false)), None);
    }

    #[test]
    fn speaker_emits_on_volume_change() {
        assert_eq!(
            speaker_event((60, false), (70, false)),
            Some(OsdEvent::SpeakerVolume {
                percent: 70,
                muted: false
            })
        );
    }

    #[test]
    fn speaker_emits_on_mute_and_unmute() {
        assert_eq!(
            speaker_event((60, false), (60, true)),
            Some(OsdEvent::SpeakerMute { muted: true })
        );
        assert_eq!(
            speaker_event((60, true), (60, false)),
            Some(OsdEvent::SpeakerVolume {
                percent: 60,
                muted: false
            })
        );
    }
}
