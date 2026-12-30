//! Material Design 3 lock screen for Crabshell.
//!
//! The session lock is provided by `ext-session-lock-v1` through
//! [`SessionLock`], so every output gets a full-screen surface with exclusive
//! keyboard interactivity. The active theme (including a wallpaper-derived
//! palette), `notch_opacity` and the lock module toggles come from
//! [`AppearanceGlobals`] and react while the lock screen is visible.
//!
//! Authentication goes through PAM via `cx.pam`; the password lives only in
//! the entry signal and the PAM conversation, is never logged, and is zeroed
//! by the PAM service once it is handed off.

use std::path::PathBuf;
use std::rc::Rc;

use crate::globals::AppearanceGlobals;
use crate::icons::Icon;
use crate::theme::*;
use crate::ui::icon_text_fn;
use crabshell::prelude::*;

/// Width of the centered authentication card, in logical pixels.
const LOCK_CARD_W: f32 = 680.0;
/// Card padding, matching the 24dp M3 inline spacing.
const LOCK_CARD_PAD: f32 = 24.0;
/// Environment override for the PAM service; the default is the standard
/// Linux `login` service, which authenticates the current user.
const LOCK_PAM_ENV: &str = "CRABSHELL_PAM_SERVICE";
const DEFAULT_PAM_SERVICE: &str = "login";
/// Gaussian blur (logical px) applied to the lock screen's wallpaper
/// backdrop, so the wallpaper reads as a soft wash behind the card.
const LOCK_WALLPAPER_BLUR: f32 = 40.0;

/// Minimum WCAG contrast for every lock-screen label and icon.
const LOCK_MIN_CONTRAST: f32 = 4.5;

/// The single foreground color shared by every lock-screen text and icon.
/// Derived from the live palette (preset, accent override or wallpaper) and
/// guarded against the lock backdrop, so dark and light glyphs never clash.
fn lock_text(t: &Theme) -> Color {
    ensure_contrast(t.palette.text, t.scrim(0.66), LOCK_MIN_CONTRAST)
}

/// Secondary foreground from the same palette, also contrast-guarded against
/// the lock backdrop.
fn lock_text_muted(t: &Theme) -> Color {
    ensure_contrast(t.palette.text_muted, t.scrim(0.66), LOCK_MIN_CONTRAST)
}

/// Adjusts a tonal fill toward `palette.bg` only as much as needed for
/// [`lock_text`] to clear `LOCK_MIN_CONTRAST`. Highlight and container colors
/// adapt to the global foreground instead of flipping it to black/white.
fn lock_surface(t: &Theme, fill: Color) -> Color {
    let fg = lock_text(t);
    if contrast_ratio(fg, fill) >= LOCK_MIN_CONTRAST {
        return fill;
    }
    let bg = t.palette.bg;
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if contrast_ratio(fg, mix(bg, fill, mid)) >= LOCK_MIN_CONTRAST {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    mix(bg, fill, lo)
}

/// Copy and error state for the status banner above the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockStatus {
    Idle,
    Verifying,
    Failed(String),
}

impl Default for LockStatus {
    fn default() -> Self {
        Self::Idle
    }
}

impl LockStatus {
    /// The banner text: the default instruction, "Verifying..." while PAM
    /// runs, or the failure message.
    pub fn message(&self) -> String {
        match self {
            Self::Idle => "Type your password and press Enter.".to_owned(),
            Self::Verifying => "Verifying...".to_owned(),
            Self::Failed(message) if message.trim().is_empty() => {
                "Authentication failed".to_owned()
            }
            Self::Failed(message) => message.clone(),
        }
    }

    /// Whether the banner should use the error container pair.
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Failed(_))
    }
}

fn lock_pam_service() -> String {
    std::env::var(LOCK_PAM_ENV).unwrap_or_else(|_| DEFAULT_PAM_SERVICE.to_owned())
}

/// Builds the lock surface and wires PAM, the status banner and the IPC
/// handlers. The returned signal is the compositor's lock state; the
/// `locked` signal is the shell's wanted state and is what the power tab and
/// IPC read.
pub fn mount(cx: &Cx, globals: &AppearanceGlobals, locked: Signal<bool>) -> ReadSignal<bool> {
    let pam = cx.pam(&lock_pam_service());
    let entry = cx.signal(String::new());
    let status = cx.signal(LockStatus::Idle);
    let show_password = cx.signal(false);

    // PAM asks asynchronously. When it asks, answer with the current entry;
    // when it finishes, unlock on success or show the failure in the banner.
    let pam_effect = pam.clone();
    let entry_effect = entry.clone();
    let status_effect = status.clone();
    let locked_effect = locked.clone();
    cx.effect(move || match pam_effect.state().get() {
        PamState::Asking { .. } => {
            let text = entry_effect.get_untracked();
            if !text.is_empty() {
                pam_effect.respond(text);
            }
        }
        PamState::Done(result) => {
            entry_effect.set(String::new());
            match result {
                PamResult::Success => {
                    status_effect.set(LockStatus::Idle);
                    locked_effect.set(false);
                }
                PamResult::Failure => {
                    status_effect.set(LockStatus::Failed("Authentication failed".to_owned()));
                }
                PamResult::Error { message, .. } => {
                    let message = message.trim();
                    if message.is_empty() {
                        status_effect.set(LockStatus::Failed("Authentication failed".to_owned()));
                    } else {
                        status_effect.set(LockStatus::Failed(message.to_owned()));
                    }
                }
                _ => {}
            }
        }
        PamState::Busy | PamState::Idle => {}
        _ => {}
    });

    // Shared by the field's Enter handler and the submit button.
    let begin: Rc<dyn Fn(String)> = {
        let pam = pam.clone();
        let entry = entry.clone();
        let status = status.clone();
        Rc::new(move |text: String| {
            if text.is_empty() {
                status.set(LockStatus::Failed("Enter your password".to_owned()));
                return;
            }
            entry.set(text.clone());
            status.set(LockStatus::Verifying);
            pam.start(None);
        })
    };

    // Another program holding the session lock (or a compositor without
    // ext-session-lock-v1) means our lock is refused; clear the wanted state
    // so we don't retry against a lock we don't own.
    let refused = cx.signal(false);
    let refused_effect = refused.clone();
    let locked_effect = locked.clone();
    cx.effect(move || {
        if refused_effect.get() {
            locked_effect.set(false);
        }
    });

    let screen_globals = globals.clone();
    let lock = SessionLock::new()
        .locked(move || locked.get())
        .refused(refused)
        // No flat scrim backdrop: each surface draws the blurred wallpaper
        // itself in `build_lock_screen`.
        .surface(move |cx, output| {
            build_lock_screen(
                cx,
                &screen_globals,
                entry.clone(),
                status.clone(),
                show_password.clone(),
                Rc::clone(&begin),
                output.name(),
            )
        });

    cx.session_lock(lock)
}

/// Registers `crabshell ipc lock on|off|toggle` so the lock can be driven
/// from an idle daemon or a CLI wrapper.
pub fn register_lock_ipc(cx: &Cx, locked: Signal<bool>) {
    cx.ipc("lock", "on", move |_| {
        locked.set(true);
        Ok("locked".into())
    });
    cx.ipc("lock", "off", move |_| {
        locked.set(false);
        Ok("unlocked".into())
    });
    cx.ipc("lock", "toggle", move |_| {
        locked.update(|value| *value = !*value);
        Ok("toggled".into())
    });
}

#[allow(clippy::too_many_arguments)]
fn build_lock_screen(
    cx: &Cx,
    globals: &AppearanceGlobals,
    entry: Signal<String>,
    status: Signal<LockStatus>,
    show_password: Signal<bool>,
    begin: Rc<dyn Fn(String)>,
    output_name: String,
) -> Stack {
    let theme = globals.current_theme;
    let show_clock = globals.signals.lock_show_clock;
    let show_power = globals.signals.lock_show_power_actions;
    let show_media = globals.signals.lock_show_media;

    // Live MPRIS source. `select_display_player` prefers a playing track and
    // falls back to the longest paused one, matching the notch/peek player.
    let players = cx.mpris().players();
    let active = cx.memo(move || crate::tabs::media::select_display_player(&players.get()));
    let title = cx.memo(move || active.get().map(|p| p.title.clone()).unwrap_or_default());
    let artist = cx.memo(move || {
        active
            .get()
            .and_then(|p| p.artists.first().cloned())
            .unwrap_or_default()
    });
    let art_path = cx.memo(move || {
        active.get().and_then(|p| {
            let url = p.art_url.trim();
            if url.is_empty() {
                return None;
            }
            url.strip_prefix("file://").map(PathBuf::from)
        })
    });
    let playing = cx.memo(move || {
        active
            .get()
            .map_or(false, |p| p.status == PlaybackStatus::Playing)
    });
    let player_id = cx.memo(move || active.get().map(|p| p.id.clone()).unwrap_or_default());
    let media_key = cx.memo(move || player_id.get());
    let has_media = cx.memo(move || show_media.get() && !media_key.get().is_empty());

    let mpris = cx.mpris();
    let clock = cx.clock(Precision::Second);
    let time = cx.memo(move || clock.with(|c| c.strftime("%-I:%M %p").to_string()));
    let date = cx.memo(move || clock.with(|c| c.strftime("%a, %-d %b %Y").to_string()));
    let greeting = cx.memo(move || {
        let hour = clock.with(|c| c.strftime("%H").to_string().parse::<u32>().unwrap_or(12));
        match hour {
            4..=11 => "Good morning".to_owned(),
            12..=17 => "Good afternoon".to_owned(),
            _ => "Good evening".to_owned(),
        }
    });
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "user".to_owned());

    let clock_block = Column::new().align(Align::Center).child_when(
        move || show_clock.get(),
        move |_cx| {
            Column::new()
                .align(Align::Center)
                .gap(0)
                .child(Text::new(move || time.get()).style(move || {
                    let t = theme.get();
                    Style::new().color(lock_text(&t)).font(type_display_large())
                }))
                .child(
                    Text::new(move || format!("{} \u{00b7} {}", greeting.get(), date.get())).style(
                        move || {
                            let t = theme.get();
                            Style::new()
                                .color(lock_text_muted(&t))
                                .font(type_body_medium())
                        },
                    ),
                )
        },
    );

    let banner = Column::new().align(Align::Center).child(
        Row::new()
            .gap(8)
            .align(Align::Center)
            .style(move || {
                let t = theme.get();
                let error = status.get().is_error();
                Style::new()
                    .padding(8, 16)
                    .radius(RADIUS_LG)
                    .background(if error {
                        lock_surface(&t, t.error_container())
                    } else {
                        lock_surface(&t, t.surface_container())
                    })
                    .border(
                        1.0,
                        if error {
                            t.palette.danger.with_alpha(0.6)
                        } else {
                            t.palette.border.with_alpha(0.35)
                        },
                    )
            })
            .child(Text::new(move || status.get().message()).style(move || {
                let t = theme.get();
                Style::new().color(lock_text(&t)).font(type_label_medium())
            })),
    );

    let media = {
        let theme = theme.clone();
        let title = title.clone();
        let artist = artist.clone();
        let art_path = art_path.clone();
        let playing = playing.clone();
        let player_id = player_id.clone();
        let mpris = mpris.clone();
        move |_cx: &Cx| {
            media_row(
                theme.clone(),
                title.clone(),
                artist.clone(),
                art_path.clone(),
                playing.clone(),
                player_id.clone(),
                mpris.clone(),
            )
        }
    };
    let fallback = {
        let theme = theme.clone();
        let time = time.clone();
        let greeting = greeting.clone();
        let date = date.clone();
        let user = user.clone();
        move |_cx: &Cx| {
            compact_clock(
                theme.clone(),
                time.clone(),
                greeting.clone(),
                date.clone(),
                user.clone(),
            )
        }
    };

    let card = Column::new()
        .gap(16)
        .align(Align::Stretch)
        .padding(LOCK_CARD_PAD as u32, LOCK_CARD_PAD as u32)
        .style(move || {
            let t = theme.get();
            let alpha = (t.notch_opacity * 255.0).round().clamp(0.0, 255.0) as u8;
            Style::new()
                .width(LOCK_CARD_W)
                .background(with_alpha(lock_surface(&t, t.surface_container()), alpha))
                .border(1.0, t.palette.border.with_alpha(0.35))
                .radius(20.0)
                .clip(true)
        })
        .child(
            Row::new()
                .gap(12)
                .align(Align::Center)
                .style(
                    Style::new()
                        .width(LOCK_CARD_W - 2.0 * LOCK_CARD_PAD)
                        .height(72.0),
                )
                .children_keyed(
                    move || {
                        if has_media.get() {
                            vec![media_key.get()]
                        } else {
                            Vec::new()
                        }
                    },
                    |key| key.clone(),
                    move |_cx, _key| media(_cx),
                )
                .child_when(move || !has_media.get(), fallback),
        )
        .child(password_row(
            theme.clone(),
            entry.clone(),
            show_password.clone(),
            begin.clone(),
        ))
        .child_when(
            move || show_power.get(),
            move |_cx| power_row(theme.clone()),
        );

    let content = Column::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .gap(14)
        .padding(24, 24)
        .child(clock_block)
        .child(banner)
        .child(card);

    // The backdrop is the current wallpaper, blurred and sized to match the
    // output, in place of the flat theme scrim. The wallpaper path follows
    // the live wallpaper state, and the size follows the output's mode.
    let info = cx.output_info(output_name);
    let wall_path = globals.signals.wallpaper_path.clone();
    let wallpaper = Image::new(move || PathBuf::from(wall_path.get()))
        .blur(LOCK_WALLPAPER_BLUR)
        .fit(Fit::Cover)
        .width(move || info.get().map_or(1920u32, |i| i.width))
        .height(move || info.get().map_or(1080u32, |i| i.height));

    Stack::new().child(wallpaper).child(content)
}

fn media_row(
    theme: Memo<Theme>,
    title: Memo<String>,
    artist: Memo<String>,
    art_path: Memo<Option<PathBuf>>,
    playing: Memo<bool>,
    player_id: Memo<String>,
    mpris: Mpris,
) -> Row {
    let inner = LOCK_CARD_W - 2.0 * LOCK_CARD_PAD;
    let prev = {
        let mpris = mpris.clone();
        let player_id = player_id.clone();
        move || {
            let id = player_id.get_untracked();
            if !id.is_empty() {
                mpris.previous(&id);
            }
        }
    };
    let next = {
        let mpris = mpris.clone();
        let player_id = player_id.clone();
        move || {
            let id = player_id.get_untracked();
            if !id.is_empty() {
                mpris.next(&id);
            }
        }
    };
    let play = {
        let mpris = mpris.clone();
        let player_id = player_id.clone();
        let playing = playing.clone();
        let theme = theme.clone();
        Button::new(icon_text_fn(
            move || {
                if playing.get() {
                    Icon::Pause
                } else {
                    Icon::Play
                }
            },
            move || false,
            move || lock_text(&theme.get()),
            20.0,
        ))
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(44.0)
                .height(44.0)
                .radius(RADIUS_MD)
                .background(lock_surface(&t, t.primary_container()))
                .border(1.0, t.palette.accent.with_alpha(0.5))
                .color(lock_text(&t))
        })
        .hover_style(move || {
            let t = theme.get();
            Style::new()
                .background(lock_surface(&t, t.secondary_container()))
                .border(1.0, t.palette.accent)
                .color(lock_text(&t))
        })
        .cursor(CursorShape::Pointer)
        .on_click(move |_| {
            let id = player_id.get_untracked();
            if !id.is_empty() {
                mpris.play_pause(&id);
            }
        })
    };

    Row::new()
        .gap(12)
        .align(Align::Center)
        .style(Style::new().width(inner).height(72.0))
        .child(
            Row::new()
                .gap(12)
                .align(Align::Center)
                .style(Style::new().grow(1.0).min_width(0.0))
                .child(album_art(theme.clone(), art_path.clone()))
                .child(
                    Column::new()
                        .gap(2)
                        .style(Style::new().grow(1.0).min_width(0.0))
                        .child({
                            let title = title.clone();
                            Text::new(move || title.get())
                                .elide(Elide::End)
                                .style(move || {
                                    let theme = theme.clone();
                                    let t = theme.get();
                                    Style::new().color(lock_text(&t)).font(type_title_medium())
                                })
                        })
                        .child({
                            let artist = artist.clone();
                            Text::new(move || artist.get())
                                .elide(Elide::End)
                                .style(move || {
                                    let theme = theme.clone();
                                    let t = theme.get();
                                    Style::new()
                                        .color(lock_text_muted(&t))
                                        .font(type_body_small())
                                })
                        }),
                ),
        )
        .child(
            Row::new()
                .gap(6)
                .align(Align::Center)
                .child(transport_button(theme.clone(), Icon::SkipPrevious, prev))
                .child(play)
                .child(transport_button(theme.clone(), Icon::SkipNext, next)),
        )
}

fn album_art(theme: Memo<Theme>, art_path: Memo<Option<PathBuf>>) -> Column {
    let style_theme = theme.clone();
    let placeholder_theme = theme.clone();
    let art = art_path.clone();
    Column::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(move || {
            let t = style_theme.get();
            Style::new()
                .width(56.0)
                .height(56.0)
                .radius(14.0)
                .background(lock_surface(&t, t.surface_container_highest()))
                .border(1.0, t.palette.border.with_alpha(0.35))
                .clip(true)
        })
        .child_when(
            move || art.get().is_some(),
            move |_cx| {
                let path = art.get().unwrap_or_else(|| PathBuf::new());
                Image::new(path)
                    .decode_size((56, 56))
                    .fit(Fit::Cover)
                    .width(56)
                    .height(56)
            },
        )
        .child_when(
            move || art.get().is_none(),
            move |_cx| {
                icon_text_fn(
                    move || Icon::Album,
                    move || false,
                    move || lock_text_muted(&placeholder_theme.get()),
                    24.0,
                )
            },
        )
}

fn transport_button(
    theme: Memo<Theme>,
    icon: Icon,
    on_click: impl Fn() + 'static + Clone,
) -> Button {
    let color_theme = theme.clone();
    let style_theme = theme.clone();
    let hover_theme = theme.clone();
    Button::new(icon_text_fn(
        move || icon,
        move || false,
        move || lock_text(&color_theme.get()),
        20.0,
    ))
    .style(move || {
        let t = style_theme.get();
        Style::new()
            .width(40.0)
            .height(40.0)
            .radius(RADIUS_MD)
            .background(lock_surface(&t, t.surface_container_highest()))
            .color(lock_text(&t))
    })
    .hover_style(move || {
        let t = hover_theme.get();
        Style::new()
            .background(lock_surface(&t, t.secondary_container()))
            .border(1.0, t.palette.accent)
            .color(lock_text(&t))
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_click())
}

fn compact_clock(
    theme: Memo<Theme>,
    time: Memo<String>,
    greeting: Memo<String>,
    date: Memo<String>,
    user: String,
) -> Column {
    let icon_theme = theme.clone();
    let time_theme = theme.clone();
    let sub_theme = theme.clone();
    let user_theme = theme.clone();
    Column::new()
        .gap(2)
        .style(Style::new().grow(1.0).min_width(0.0))
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(icon_text_fn(
                    move || Icon::Clock,
                    move || false,
                    move || lock_text(&icon_theme.get()),
                    20.0,
                ))
                .child(
                    Text::new({
                        let time = time.clone();
                        move || time.get()
                    })
                    .style(move || {
                        let t = time_theme.get();
                        Style::new()
                            .color(lock_text(&t))
                            .font(type_headline_small())
                    }),
                ),
        )
        .child(
            Text::new({
                let greeting = greeting.clone();
                let date = date.clone();
                move || format!("{} \u{00b7} {}", greeting.get(), date.get())
            })
            .style(move || {
                let t = sub_theme.get();
                Style::new()
                    .color(lock_text_muted(&t))
                    .font(type_body_small())
            }),
        )
        .child(Text::new(user).style(move || {
            let t = user_theme.get();
            Style::new()
                .color(lock_text_muted(&t))
                .font(type_label_small())
        }))
}

fn password_row(
    theme: Memo<Theme>,
    entry: Signal<String>,
    show_password: Signal<bool>,
    begin: Rc<dyn Fn(String)>,
) -> Row {
    let input_theme = theme.clone();
    let input_entry = entry.clone();
    let input_show = show_password.clone();
    let input_begin = begin.clone();
    let input = TextInput::new(input_entry)
        .placeholder("Password")
        .password(move || !input_show.get())
        .focus(true)
        .on_accept(move |_cx: &Cx, text: &str| input_begin(text.to_owned()))
        .style(move || {
            let t = input_theme.get();
            Style::new()
                .height(44.0)
                .width(LOCK_CARD_W - 2.0 * LOCK_CARD_PAD - 40.0 - 44.0 - 16.0)
                .padding(0, 14)
                .background(lock_surface(&t, t.surface_container_highest()))
                .border(1.0, t.palette.border.with_alpha(0.5))
                .radius(RADIUS_MD)
                .color(lock_text(&t))
                .font(type_body_small())
        });

    let eye_theme = theme.clone();
    let eye_show = show_password.clone();
    let eye = Button::new(icon_text_fn(
        move || {
            if eye_show.get() {
                Icon::VisibilityOff
            } else {
                Icon::Visibility
            }
        },
        move || false,
        move || lock_text_muted(&eye_theme.get()),
        18.0,
    ))
    .style(move || {
        let t = eye_theme.get();
        Style::new()
            .width(40.0)
            .height(44.0)
            .radius(RADIUS_MD)
            .background(lock_surface(&t, t.surface_container_highest()))
            .border(1.0, t.palette.border.with_alpha(0.35))
            .color(lock_text_muted(&t))
    })
    .hover_style(move || {
        let t = eye_theme.get();
        Style::new()
            .background(lock_surface(&t, t.secondary_container()))
            .border(1.0, t.palette.accent)
            .color(lock_text(&t))
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| eye_show.update(|visible| *visible = !*visible));

    let submit_theme = theme.clone();
    let submit_begin = begin.clone();
    let submit_entry = entry.clone();
    let submit = Button::new(icon_text_fn(
        move || Icon::Check,
        move || false,
        move || lock_text(&submit_theme.get()),
        20.0,
    ))
    .style(move || {
        let t = submit_theme.get();
        Style::new()
            .width(44.0)
            .height(44.0)
            .radius(RADIUS_MD)
            .background(lock_surface(&t, t.secondary_container()))
            .border(1.0, t.palette.accent)
            .color(lock_text(&t))
    })
    .hover_style(move || {
        let t = submit_theme.get();
        Style::new()
            .background(lock_surface(&t, t.primary_container()))
            .border(1.0, t.palette.accent)
            .color(lock_text(&t))
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| submit_begin(submit_entry.get_untracked()));

    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(
            Style::new()
                .width(LOCK_CARD_W - 2.0 * LOCK_CARD_PAD)
                .height(44.0),
        )
        .child(input)
        .child(eye)
        .child(submit)
}

/// The four equal-width session tiles. Log Out uses the same niri action as
/// the Power tab; the rest use systemctl, matching `tabs/power.rs`.
#[derive(Clone, Copy)]
enum PowerAction {
    Logout,
    Suspend,
    Reboot,
    Shutdown,
}

impl PowerAction {
    fn label(self) -> &'static str {
        match self {
            Self::Logout => "Log Out",
            Self::Suspend => "Suspend",
            Self::Reboot => "Reboot",
            Self::Shutdown => "Shut Down",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Logout => Icon::Logout,
            Self::Suspend => Icon::Suspend,
            Self::Reboot => Icon::Reboot,
            Self::Shutdown => Icon::Power,
        }
    }

    fn program(self) -> &'static str {
        match self {
            Self::Logout => "niri",
            Self::Suspend | Self::Reboot | Self::Shutdown => "systemctl",
        }
    }

    fn args(self) -> &'static [&'static str] {
        match self {
            Self::Logout => &["msg", "action", "quit"],
            Self::Suspend => &["suspend"],
            Self::Reboot => &["reboot"],
            Self::Shutdown => &["poweroff"],
        }
    }

    fn danger(self) -> bool {
        matches!(self, Self::Shutdown)
    }
}

fn run_power(action: PowerAction) {
    let _ = std::process::Command::new(action.program())
        .args(action.args())
        .spawn();
}

fn power_row(theme: Memo<Theme>) -> Row {
    Row::new()
        .gap(8)
        .align(Align::Stretch)
        .style(
            Style::new()
                .width(LOCK_CARD_W - 2.0 * LOCK_CARD_PAD)
                .height(88.0),
        )
        .child(action_tile(theme.clone(), PowerAction::Logout))
        .child(action_tile(theme.clone(), PowerAction::Suspend))
        .child(action_tile(theme.clone(), PowerAction::Reboot))
        .child(action_tile(theme, PowerAction::Shutdown))
}

fn action_tile(theme: Memo<Theme>, action: PowerAction) -> Button {
    let icon_theme = theme.clone();
    let label_theme = theme.clone();
    let style_theme = theme.clone();
    let hover_theme = theme.clone();
    let pressed_theme = theme.clone();
    Button::new(
        Column::new()
            .align(Align::Center)
            .gap(6)
            .child(icon_text_fn(
                move || action.icon(),
                move || false,
                move || lock_text(&icon_theme.get()),
                22.0,
            ))
            .child(Text::new(action.label()).style(move || {
                let t = label_theme.get();
                Style::new().color(lock_text(&t)).font(type_label_large())
            })),
    )
    .style(move || {
        let t = style_theme.get();
        Style::new()
            .grow(1.0)
            .height(88.0)
            .radius(RADIUS_MD)
            .background(lock_surface(&t, t.surface_container_high()))
            .border(1.0, t.palette.border.with_alpha(0.35))
            .color(lock_text(&t))
    })
    .hover_style(move || {
        let t = hover_theme.get();
        let (fill, border) = if action.danger() {
            (t.error_container(), t.palette.danger)
        } else {
            (t.secondary_container(), t.palette.accent)
        };
        Style::new()
            .background(lock_surface(&t, fill))
            .border(1.0, border)
            .color(lock_text(&t))
    })
    .pressed_style(move || {
        let t = pressed_theme.get();
        let (fill, border) = if action.danger() {
            (t.error_container(), t.palette.danger)
        } else {
            (t.secondary_container(), t.palette.accent)
        };
        Style::new()
            .background(lock_surface(&t, fill))
            .border(1.0, border)
            .color(lock_text(&t))
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| run_power(action))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::globals::LockPrefs;

    #[test]
    fn lock_status_default_and_messages() {
        let idle = LockStatus::default();
        assert_eq!(idle.message(), "Type your password and press Enter.");
        assert!(!idle.is_error());

        assert_eq!(LockStatus::Verifying.message(), "Verifying...");

        let failed = LockStatus::Failed("Authentication failed".to_owned());
        assert!(failed.is_error());
        assert_eq!(failed.message(), "Authentication failed");

        let empty = LockStatus::Failed(String::new());
        assert_eq!(empty.message(), "Authentication failed");
    }

    #[test]
    fn lock_prefs_default_and_roundtrip() {
        let prefs = LockPrefs::default();
        assert!(prefs.show_media);
        assert!(prefs.show_power_actions);
        assert!(prefs.show_clock);

        let json = serde_json::to_string(&prefs).unwrap();
        let back: LockPrefs = serde_json::from_str(&json).unwrap();
        assert_eq!(prefs, back);

        let missing: LockPrefs = serde_json::from_str("{}").unwrap();
        assert!(missing.show_media);
        assert!(missing.show_power_actions);
        assert!(missing.show_clock);
    }

    #[test]
    fn shutdown_action_uses_a_valid_material_symbols_ligature() {
        assert_eq!(Icon::Power.glyph(), "power_settings_new");
        assert_eq!(Icon::Shutdown.glyph(), "power_settings_new");
        assert_eq!(PowerAction::Shutdown.icon().glyph(), "power_settings_new");
    }

    #[test]
    fn global_lock_text_contrasts_with_backdrop_and_every_surface() {
        for spec in PALETTES {
            for polarity in [Polarity::Normal, Polarity::Inverted] {
                let theme = Theme::from_palette(spec.id).with_tone(Tone::Auto, polarity);
                let fg = lock_text(&theme);
                let muted = lock_text_muted(&theme);
                let backdrop = theme.scrim(0.66);
                assert!(
                    contrast_ratio(fg, backdrop) >= LOCK_MIN_CONTRAST,
                    "{} ({polarity:?}) foreground vs backdrop",
                    spec.id
                );
                assert!(
                    contrast_ratio(muted, backdrop) >= LOCK_MIN_CONTRAST,
                    "{} ({polarity:?}) muted vs backdrop",
                    spec.id
                );
                for fill in [
                    theme.surface_container(),
                    theme.surface_container_high(),
                    theme.surface_container_highest(),
                    theme.primary_container(),
                    theme.secondary_container(),
                    theme.error_container(),
                ] {
                    let surface = lock_surface(&theme, fill);
                    assert!(
                        contrast_ratio(fg, surface) >= LOCK_MIN_CONTRAST,
                        "{} ({polarity:?}) foreground vs lock surface",
                        spec.id
                    );
                }
            }
        }
    }
}
