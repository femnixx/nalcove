//! Material Design 3 component library and layout system for the nalcove
//! notch. Every tab consumes these primitives so layout bounds, typography,
//! cards, sliders, dropdowns and switches are defined once and reused
//! everywhere — no per-tab overflow patching.

use std::rc::Rc;

use crate::icons::Icon;
use crate::theme::*;
use crabshell::prelude::*;
use crabshell_ui::TextAlign;

// ---------------------------------------------------------------------------
// M3 Expressive motion
// ---------------------------------------------------------------------------

/// Material 3 Expressive spring (380 stiffness, 0.8 damping): quick with a
/// gentle overshoot. Reduced motion collapses it to an instant snap.
pub fn expressive_spring(reduced_motion: bool) -> Spring {
    if reduced_motion {
        Spring::new(5000.0, 1.0)
    } else {
        Spring::new(380.0, 0.8)
    }
}

/// State-layer and press feedback fade (120ms), instant under reduced motion.
pub fn state_layer_transition(reduced_motion: bool) -> Transition {
    Transition::new(if reduced_motion { 0 } else { 120 }).easing(Easing::OutCubic)
}

/// Dropdown entrance/exit timing (180ms), instant under reduced motion.
pub fn dropdown_transition(reduced_motion: bool) -> Transition {
    Transition::new(if reduced_motion { 0 } else { 180 }).easing(Easing::OutCubic)
}

// ---------------------------------------------------------------------------
// Icons
// ---------------------------------------------------------------------------

/// A single Material Symbols Rounded icon with the `filled`/`outlined`
/// (`FILL`) axis, an integer-snapped size and normal hinting. `color` is a
/// snapshot; prefer [`m3_icon_fn`] when the icon or color must react to
/// selection/theme state. Filled is used for active tabs, active toggles and
/// primary media play; outlined for every inactive/default state.
pub fn m3_icon(icon: Icon, size: f32, filled: bool, color: Color) -> Text {
    Text::new(icon.as_str()).selectable(false).style(move || {
        // Fixed square bounding box so the glyph sits in a predictable
        // `size × size` slot; the parent row/column aligns it on the
        // midline and the font centers the glyph optically within it.
        Style::new()
            .width(size)
            .height(size)
            .font(crate::icons::icon_font(size, filled))
            .color(color)
    })
}

/// Reactive form: `icon`, `filled` and `color` are re-read when their signals
/// change, so active-state fills and palette-following colors stay live.
pub fn m3_icon_fn(
    icon: impl Fn() -> Icon + 'static + Clone,
    filled: impl Fn() -> bool + 'static + Clone,
    color: impl Fn() -> Color + 'static + Clone,
    size: f32,
) -> Text {
    let text_icon = icon.clone();
    Text::new(move || text_icon().as_str().to_string())
        .selectable(false)
        .style(move || {
            Style::new()
                .width(size)
                .height(size)
                .font(crate::icons::icon_font(size, filled()))
                .color(color())
        })
}

/// Snapshot convenience wrapper over [`m3_icon`] (typed [`Icon`]).
pub fn icon_text(icon: Icon, size: f32, filled: bool, color: Color) -> Text {
    m3_icon(icon, size, filled, color)
}

/// Reactive convenience wrapper over [`m3_icon_fn`] (typed [`Icon`]).
pub fn icon_text_fn(
    icon: impl Fn() -> Icon + 'static + Clone,
    filled: impl Fn() -> bool + 'static + Clone,
    color: impl Fn() -> Color + 'static + Clone,
    size: f32,
) -> Text {
    m3_icon_fn(icon, filled, color, size)
}

// ---------------------------------------------------------------------------
// Layout enforcers
// ---------------------------------------------------------------------------

/// Clip-wraps tab content to the exact `content_width × content_height` budget
/// handed down by the Notch layout, so no child can spill past the notch
/// edges. Horizontal/vertical margins come from the envelope (the notch body
/// padding + the 24px/12px content budget), not from this wrapper — the
/// content already arrives sized to `content_width × content_height`.
pub fn m3_tab_shell(
    content: impl Widget + 'static,
    content_width: f32,
    content_height: f32,
) -> Column {
    Column::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(
            Style::new()
                .width(content_width)
                .height(content_height)
                .clip(true),
        )
        .child(content)
}

/// Two-column split inside the tab content bounds. The left column takes
/// `left_w`; the right column fills the remaining width. Both columns are
/// constrained to `TAB_CONTENT_H`.
pub fn m3_split_two(
    content_width: f32,
    content_height: f32,
    left_w: f32,
    left: impl Widget + 'static,
    right: impl Widget + 'static,
) -> Row {
    let gap = PANE_GAP;
    let right_w = (content_width - left_w - gap).max(0.0);
    Row::new()
        .gap(gap as u32)
        .style(Style::new().width(content_width).height(content_height))
        .child(
            Column::new()
                .style(Style::new().width(left_w).height(content_height))
                .child(left),
        )
        .child(
            Column::new()
                .style(Style::new().width(right_w).height(content_height))
                .child(right),
        )
}

/// Three-column split inside the tab content bounds. Columns 1 and 2 take
/// `w1` and `w2`; column 3 fills the remaining width. All columns are
/// constrained to `TAB_CONTENT_H`.
pub fn m3_split_three(
    content_width: f32,
    content_height: f32,
    w1: f32,
    w2: f32,
    c1: impl Widget + 'static,
    c2: impl Widget + 'static,
    c3: impl Widget + 'static,
) -> Row {
    let gap = PANE_GAP * 2.0;
    let w3 = (content_width - w1 - w2 - gap).max(0.0);
    Row::new()
        .gap(gap as u32)
        .style(Style::new().width(content_width).height(content_height))
        .child(
            Column::new()
                .style(Style::new().width(w1).height(content_height))
                .child(c1),
        )
        .child(
            Column::new()
                .style(Style::new().width(w2).height(content_height))
                .child(c2),
        )
        .child(
            Column::new()
                .style(Style::new().width(w3).height(content_height))
                .child(c3),
        )
}

// ---------------------------------------------------------------------------
// Cards
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------
// Parameterized tonal surfaces
// ---------------------------------------------------------------------------

/// M3 tonal elevation level used by `surface_card`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TonalElevation {
    Lowest,
    Low,
    Default,
    High,
}

impl TonalElevation {
    fn color(self, t: &Theme) -> Color {
        match self {
            TonalElevation::Lowest => t.surface_container_lowest(),
            TonalElevation::Low => t.surface_container_low(),
            TonalElevation::Default => t.surface_container(),
            TonalElevation::High => t.surface_container_high(),
        }
    }
}

/// Borderless M3 surface card with explicit tonal elevation, padding, radius
/// `width`/`height` of `None` let the card fill its parent bounds (no
/// hard-coded size), so cards inside narrow columns or short rows cannot
/// spill past their container or clip at the tab envelope.
pub fn surface_card(
    theme: Memo<Theme>,
    level: TonalElevation,
    padding: u32,
    radius: f32,
    width: Option<f32>,
    height: Option<f32>,
) -> Column {
    Column::new().padding(padding, padding).style(move || {
        let t = theme.get();
        let mut style = Style::new()
            .background(level.color(&t))
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .radius(radius)
            .clip(true);
        if let Some(w) = width {
            style = style.width(w);
        }
        if let Some(h) = height {
            style = style.height(h);
        }
        style
    })
}

/// Opaque M3 surface card with a full `outline_variant` rim and explicit
/// corner radius/size. Unlike `m3_card` (translucent `card_fill` + 18% alpha
/// rim), this is the container used by expanded-hub panels so long rows and
/// dropdowns stay fully inside the rim. `width`/`height` of `None` let the
/// card fill its parent bounds.
pub fn m3_surface_card(
    theme: Memo<Theme>,
    level: TonalElevation,
    padding: u32,
    radius: f32,
    width: Option<f32>,
    height: Option<f32>,
) -> Column {
    Column::new().padding(padding, padding).style(move || {
        let t = theme.get();
        let mut style = Style::new()
            .background(level.color(&t))
            .border(1.0, t.outline_variant())
            .radius(radius)
            .clip(true);
        if let Some(w) = width {
            style = style.width(w);
        }
        if let Some(h) = height {
            style = style.height(h);
        }
        style
    })
}

/// Default card: elevated surface fill with a 1px outline rim, 14dp radius
/// and 14dp padding, filling its parent bounds.
pub fn m3_card(theme: Memo<Theme>) -> Column {
    Column::new()
        .padding(CARD_PADDING as u32, CARD_PADDING as u32)
        .style(move || {
            let t = theme.get();
            Style::new()
                .background(t.card_fill())
                .border(1.0, t.card_border())
                .radius(CARD_RADIUS)
                .clip(true)
        })
}

/// Compact default card: same card surface and rim, 14dp padding.
pub fn m3_card_compact(theme: Memo<Theme>) -> Column {
    Column::new()
        .padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
        .style(move || {
            let t = theme.get();
            Style::new()
                .background(t.card_fill())
                .border(1.0, t.card_border())
                .radius(CARD_RADIUS)
                .clip(true)
        })
}

/// Reusable quick-toggle tile: icon over a label, solid primary/accent when
/// active and the card surface with an outline rim when inactive.
pub fn m3_quick_tile(
    theme: Memo<Theme>,
    label: &'static str,
    glyph: &'static str,
    active: impl Fn() -> bool + 'static + Clone,
    on_click: impl Fn() + 'static + Clone,
    width: f32,
    height: f32,
) -> Button {
    let active_icon = active.clone();
    let active_label = active.clone();
    let active_style = active.clone();
    let on_click = on_click.clone();
    Button::new(
        Column::new()
            .gap(3)
            .align(Align::Center)
            .justify(Justify::Center)
            .child(
                Text::new(move || glyph.to_string())
                    .selectable(false)
                    .style(move || {
                        let on = active_icon();
                        Style::new()
                            .width(18.0)
                            .height(18.0)
                            .font(crate::icons::icon_font(18.0, on))
                            .color(if on {
                                theme.get().on_primary()
                            } else {
                                theme.get().palette.text_muted
                            })
                    }),
            )
            .child(Text::new(label).style(move || {
                let on = active_label();
                Style::new().font(type_label_medium()).color(if on {
                    theme.get().on_primary()
                } else {
                    theme.get().palette.text_muted
                })
            })),
    )
    .style(move || {
        let on = active_style();
        Style::new()
            .width(width)
            .height(height)
            .radius(RADIUS_MD)
            .background(if on {
                theme.get().primary()
            } else {
                theme.get().card_fill()
            })
            .border(
                1.0,
                if on {
                    theme.get().primary()
                } else {
                    theme.get().card_border()
                },
            )
            .color(if on {
                theme.get().on_primary()
            } else {
                theme.get().palette.text_muted
            })
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_click())
}

/// Section header: title on the left and a row of actions on the right.
#[allow(dead_code)]
pub fn m3_section_header(
    theme: Memo<Theme>,
    title: impl Into<String>,
    actions: impl Fn() -> Row + 'static + Clone,
) -> Row {
    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().width(TAB_CONTENT_W).height(28.0))
        .child(Text::new(title.into()).style(move || {
            Style::new()
                .font(type_tab_title())
                .color(theme.get().palette.text)
        }))
        .child(Spacer::new().style(Style::new().grow(1.0)))
        .child(actions())
}

/// M3 NavigationDrawer-style pill row. Active items use
/// `secondary_container` + `on_secondary_container` with `Shape::Full`;
/// inactive items are transparent with `on_surface_variant` text.
pub fn m3_drawer_pill(theme: Memo<Theme>, label: impl Into<String>, active: bool) -> Column {
    let label = label.into();
    Column::new()
        .gap(0)
        .padding(0, 10)
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(TAB_CONTENT_W)
                .height(36.0)
                .radius(RADIUS_PILL)
                .background(if active {
                    t.secondary_container()
                } else {
                    Color::rgba(0, 0, 0, 0)
                })
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .color(if active {
                    t.on_secondary_container()
                } else {
                    t.palette.text_muted
                })
                .font(type_body_small())
                .padding(0, 12)
        })
        .child(Text::new(label))
}

/// M3 Filled Text Field: `surface_container_highest` fill, no border,
/// 12dp rounded container, label-safe padding. The child input itself has
/// no border so the field never shows a double outline.
pub fn m3_filled_input(
    theme: Memo<Theme>,
    value: Signal<String>,
    placeholder: &'static str,
    password: impl Fn() -> bool + 'static + Clone,
) -> TextInput {
    TextInput::new(value)
        .placeholder(placeholder)
        .password(password)
        .style(move || {
            let t = theme.get();
            Style::new()
                .height(36.0)
                .padding(0, 10)
                .background(t.surface_container_highest())
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(RADIUS_MD)
                .color(t.palette.text)
                .font(type_body_small())
        })
}

/// Labeled filled text input row used by Network/Clipboard/Settings.
pub fn m3_input_row(
    theme: Memo<Theme>,
    label: &'static str,
    value: Signal<String>,
    placeholder: &'static str,
    password: impl Fn() -> bool + 'static + Clone,
) -> Row {
    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().height(36.0))
        .child(
            Text::new(label).style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_label_small())
                    .width(86.0),
            ),
        )
        .child(m3_filled_input(theme, value, placeholder, password))
}

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------

/// M3 overline: 10px bold uppercase `text_muted`.
pub fn m3_overline(theme: Memo<Theme>, label: impl Into<String>) -> Text {
    Text::new(label.into()).style(move || {
        let t = theme.get();
        Style::new()
            .color(t.palette.text_muted)
            .font(type_label_small())
    })
}

/// M3 title: 14px bold `text`.
pub fn m3_title(theme: Memo<Theme>, label: impl Into<String>) -> Text {
    Text::new(label.into()).style(move || {
        let t = theme.get();
        Style::new().color(t.palette.text).font(type_title_medium())
    })
}

/// M3 row title: 12px bold `text`.
pub fn m3_row_title(theme: Memo<Theme>, label: impl Into<String>) -> Text {
    Text::new(label.into()).style(move || {
        let t = theme.get();
        Style::new().color(t.palette.text).font(type_label_large())
    })
}

/// M3 subtitle: 11px regular `text_muted`.
pub fn m3_subtitle(theme: Memo<Theme>, label: impl Into<String>) -> Text {
    Text::new(label.into()).style(move || {
        let t = theme.get();
        Style::new()
            .color(t.palette.text_muted)
            .font(type_body_small())
    })
}

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

/// Clamp a slider to the parent inner width minus a 12dp safety gutter so a
/// thumb/handle can never cross the card rim.
pub fn slider_width(parent_inner: f32, desired: f32) -> f32 {
    desired.min((parent_inner - 12.0).max(0.0)).max(0.0)
}

/// M3 Expressive (`illogical-impulse`) slider: a thick `14px` pill track with
/// the inactive portion in `surface_container_highest` and the active filled
/// portion in the accent color, separated from a vertical `4x20` expressive
/// handle by a subtle `2px` gap. The handle uses the on-surface (text) color so
/// it stays legible against the track behind it.
///
/// Maps pointer X across `0.0..=width` to `min + ratio * (max - min)` —
/// tap to seek, drag to slide — updating `value` and invoking
/// `on_change(new_val)` on every change. The theme is read reactively so
/// repaints follow palette changes.
pub fn m3_slider_colored(
    cx: &Cx,
    theme: Memo<Theme>,
    value: Signal<f32>,
    min: f32,
    max: f32,
    width: f32,
    accent: impl Fn() -> Color + 'static + Clone,
    on_change: impl Fn(f32) + 'static + Clone,
) -> Stack {
    let cx = cx.child();
    let track_inset = 6.0;
    let track_w = (width - 2.0 * track_inset).max(1.0);
    let track_h = 14.0; // thick M3 Expressive pill track
    let thumb_w_base = 4.0; // vertical expressive pill handle
    let thumb_h_base = 20.0; // taller than the track (expressive look)
    let gap = 2.0; // separation between handle and track segments
    let stack_h = thumb_h_base + 8.0; // room for the pressed handle
    let span = (max - min).max(0.001);

    let ratio = move || ((value.get().clamp(min, max) - min) / span).clamp(0.0, 1.0);
    // Expressive spring smoothing: taps, drags and system-driven value changes
    // glide to the new ratio with a slight bounce, then settle (clock stops).
    let smooth_ratio = cx
        .animation(ratio, move || {
            Transition::spring(expressive_spring(theme.get().reduced_motion))
        })
        .value();

    // Press feedback: the handle grows with a bouncy spring while held.
    let pressed = cx.signal(false);
    let press = cx
        .animation(
            move || if pressed.get() { 1.0 } else { 0.0 },
            move || Transition::spring(expressive_spring(theme.get().reduced_motion)),
        )
        .value();
    let press_v = move || press.get().clamp(0.0, 1.35);
    let thumb_w = move || thumb_w_base + 2.0 * press_v();
    let thumb_h = move || thumb_h_base + 6.0 * press_v();

    // Handle centre, clamped so the handle stays fully inside the track.
    let thumb_x = move || {
        let p = smooth_ratio.get().clamp(0.0, 1.0) * track_w;
        let half = thumb_w() / 2.0;
        p.clamp(half, track_w - half)
    };
    // Active fill stops `gap` before the handle's left edge; inactive resumes
    // `gap` after its right edge, leaving a subtle separation.
    let fill_width = move || (thumb_x() - gap - thumb_w() / 2.0).max(0.0);
    let inactive_start = move || (thumb_x() + gap + thumb_w() / 2.0).min(track_w);
    let inactive_w = move || (track_w - inactive_start()).max(0.0);

    let on_change = Rc::new(on_change);
    let fill_accent = accent.clone();

    let track_y = (stack_h - track_h) / 2.0;

    // Inactive background track — full-width pill; active fill paints over its left.
    let track = Column::new().style(move || {
        let t = theme.get();
        Style::new()
            .left(track_inset)
            .top(track_y)
            .width(track_w)
            .height(track_h)
            .radius(RADIUS_PILL)
            .background(t.surface_container_highest())
    });

    // Active filled portion — pill on the left end, ending before the handle gap.
    let fill = Column::new().style(move || {
        Style::new()
            .left(track_inset)
            .top(track_y)
            .width(fill_width())
            .height(track_h)
            .radius(RADIUS_PILL)
            .background(fill_accent())
    });

    // Inactive tail — pill on the right end, resuming after the handle gap.
    let tail = Column::new().style(move || {
        let t = theme.get();
        Style::new()
            .left(track_inset + inactive_start())
            .top(track_y)
            .width(inactive_w())
            .height(track_h)
            .radius(RADIUS_PILL)
            .background(t.surface_container_highest())
    });

    // M3 Expressive handle: a vertical pill with `2px` radius, on-surface
    // colour, floating in the gap between the active and inactive segments.
    let thumb = Column::new().style(move || {
        let t = theme.get();
        Style::new()
            .left(track_inset + thumb_x() - thumb_w() / 2.0)
            .top((stack_h - thumb_h()) / 2.0)
            .width(thumb_w())
            .height(thumb_h())
            .radius(2.0)
            .background(t.palette.text)
    });

    let on_change_drag = on_change.clone();
    let hit = Button::new(Spacer::new().style(Style::new().width(1.0).height(1.0)))
        .style(
            Style::new()
                .width(track_w)
                .height(stack_h)
                .background(Color::rgba(0, 0, 0, 0))
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .color(theme.get().palette.text),
        )
        .pressed(pressed)
        .cursor(CursorShape::Pointer)
        .on_drag(move |_cx, drag: Drag| {
            let x = (drag.position.x - 6.0).clamp(0.0, track_w);
            let ratio = (x / track_w).clamp(0.0, 1.0);
            let new_val = min + ratio * (max - min);
            value.set(new_val);
            on_change_drag(new_val);
        });

    Stack::new()
        .style(Style::new().width(width).min_width(0.0).height(stack_h))
        .child(track)
        .child(fill)
        .child(tail)
        .child(thumb)
        .child(hit)
}

/// Standard M3 slider using the theme accent for the active fill/handle.
pub fn m3_slider(
    cx: &Cx,
    theme: Memo<Theme>,
    value: Signal<f32>,
    min: f32,
    max: f32,
    width: f32,
    on_change: impl Fn(f32) + 'static + Clone,
) -> Stack {
    m3_slider_colored(
        cx,
        theme,
        value,
        min,
        max,
        width,
        move || theme.get().palette.accent,
        on_change,
    )
}

// ---------------------------------------------------------------------------
// Dropdown (floating on-top overlay menu)
// ---------------------------------------------------------------------------

fn dropdown_divider(theme: &Theme) -> Color {
    let border = theme.palette.border;
    let alpha = ((border.a as f32 / 255.0) * 0.45 * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    Color::rgba(border.r, border.g, border.b, alpha)
}

/// True toggleable M3 dropdown whose menu floats on top of the UI via
/// `cx.open_popup` (a real Wayland popup surface, not clipped by parent cards).
/// Clicking the trigger toggles `is_open` and flips the chevron. Clicking an
/// option calls `on_select(id)` and closes the menu; clicking outside or
/// re-clicking the trigger also closes it. The menu uses an elevated M3 surface.
pub fn m3_dropdown(
    cx: &Cx,
    theme: Memo<Theme>,
    is_open: Signal<bool>,
    current_label: impl Fn() -> String + 'static,
    items: impl Fn() -> Vec<(String, String)> + 'static,
    width: f32,
    height: f32,
    font: impl Fn() -> Font + 'static,
    on_select: impl Fn(String) + 'static + Clone,
) -> Column {
    let on_select = Rc::new(on_select);
    let items = Rc::new(items);
    let current_label = Rc::new(current_label);

    let cx = cx.child();
    let trigger_hovered = cx.signal(false);
    let trigger_hover_a = cx
        .animation(
            move || if trigger_hovered.get() { 1.0 } else { 0.0 },
            move || state_layer_transition(theme.get().reduced_motion),
        )
        .value();
    // Keeps a closing popup alive until its exit animation finishes, and
    // prevents a second popup from opening while that exit is still playing.
    let popup_alive = cx.signal(false);

    let trigger = {
        let trigger_label = current_label.clone();

        Button::new(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().height(height))
                .child(
                    Text::new(move || trigger_label())
                        .elide(Elide::End)
                        .style(move || {
                            let t = theme.get();
                            Style::new().color(t.palette.text).font(font())
                        }),
                )
                .child(Spacer::new().style(Style::new().grow(1.0)))
                .child(m3_icon_fn(
                    move || {
                        if is_open.get() {
                            Icon::ChevronUp
                        } else {
                            Icon::ChevronDown
                        }
                    },
                    move || is_open.get(),
                    move || theme.get().palette.text_muted,
                    10.0,
                )),
        )
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(width)
                .min_width(0.0)
                .grow(1.0)
                .height(height)
                .padding(0, 10)
                .radius(RADIUS_SM)
                .background(
                    t.surface_container_highest()
                        .mix(t.secondary_container(), 0.35 * trigger_hover_a.get()),
                )
                .border(1.0, t.palette.border)
                .color(t.palette.text)
        })
        .hovered(trigger_hovered.clone())
        .cursor(CursorShape::Pointer)
        .on_click(move |cx| {
            if is_open.get() {
                // The popup's exit animation closes it when it settles.
                is_open.set(false);
            } else if popup_alive.get_untracked() {
                // Still animating out: reverse in place instead of opening a
                // second popup.
                is_open.set(true);
            } else {
                is_open.set(true);
                popup_alive.set(true);
                let on_select = on_select.clone();
                let items = items.clone();
                let is_open_for_close = is_open;
                let popup_alive_for_close = popup_alive;
                let popup_label = current_label.clone();
                let popup_theme = theme;
                crate::notch::set_popups(true);
                cx.open_popup(move |popup_cx| {
                    // 0 -> 1 entrance over 180ms (instant under reduced motion):
                    // slides -6px -> 0, scales 0.96 -> 1.0 and fades alpha 0 -> 1.
                    // Toggling is_open back to false reverses the same value, so
                    // exit needs no timer and the animation clock stops at rest.
                    let open_p = popup_cx.animate_from(
                        0.0_f32,
                        move || if is_open_for_close.get() { 1.0 } else { 0.0 },
                        move || dropdown_transition(popup_theme.get().reduced_motion),
                    );
                    let close_cx = popup_cx.clone();
                    popup_cx.effect(move || {
                        if !is_open_for_close.get() && open_p.get() <= 0.002 {
                            close_cx.close_popup();
                        }
                    });

                    let menu_items = move || {
                        let all = items();
                        let count = all.len();
                        all.into_iter()
                            .enumerate()
                            .map(|(index, (name, desc))| (name, desc, index + 1 < count))
                            .collect::<Vec<(String, String, bool)>>()
                    };
                    let menu = Column::new()
                        .gap(0)
                        .style(move || {
                            let p = open_p.get().clamp(0.0, 1.0);
                            Style::new()
                                .width(width)
                                .translate(0.0, -6.0 * (1.0 - p))
                                .scale(0.96 + 0.04 * p)
                                .origin(0.5, 0.0)
                        })
                        .children_keyed(
                            menu_items,
                            |(name, _, _)| name.clone(),
                            move |_cx, item| {
                                let current_label = popup_label.clone();
                                let (name, desc, divider_after) = item.get();
                                let selected = current_label() == desc;
                                let on_select = on_select.clone();
                                let is_open_for_close = is_open_for_close;

                                let item_hovered = _cx.signal(false);
                                let item_hover_a = _cx
                                    .animation(
                                        move || if item_hovered.get() { 1.0 } else { 0.0 },
                                        move || state_layer_transition(theme.get().reduced_motion),
                                    )
                                    .value();

                                let button = Button::new(
                                    Text::new(desc.clone()).elide(Elide::End).style(
                                        Style::new()
                                            .text_align(TextAlign::Center)
                                            .width(width - 24.0)
                                            .font(type_body_small()),
                                    ),
                                )
                                .style(move || {
                                    let t = theme.get();
                                    let hover_a = item_hover_a.get();
                                    Style::new()
                                        .width(width - 16.0)
                                        .height(32.0)
                                        .radius(RADIUS_MD)
                                        .background(if selected {
                                            t.secondary_container()
                                        } else {
                                            t.secondary_container().with_alpha(0.55 * hover_a)
                                        })
                                        .color(if selected || hover_a > 0.5 {
                                            t.on_secondary_container()
                                        } else {
                                            t.palette.text
                                        })
                                        .border(0.0, Color::rgba(0, 0, 0, 0))
                                })
                                .hovered(item_hovered.clone())
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_| {
                                    on_select(name.clone());
                                    is_open_for_close.set(false);
                                });
                                let mut option = Column::new()
                                    .gap(0)
                                    .align(Align::Center)
                                    .style(Style::new().width(width))
                                    .child(button);
                                if divider_after {
                                    option = option.child(Column::new().style(move || {
                                        let t = theme.get();
                                        Style::new()
                                            .width(width - 16.0)
                                            .height(1.0)
                                            .background(dropdown_divider(&t))
                                    }));
                                }
                                option
                            },
                        );
                    PopupWindow::new()
                        .style(move || {
                            let t = theme.get();
                            Style::new()
                                .background(t.surface_container_highest())
                                .border(1.0, t.palette.border)
                                .radius(16.0)
                                .padding(6, 6)
                        })
                        .compositor_opacity(move || open_p.get().clamp(0.0, 1.0))
                        .adjustment(Adjust::FLIP | Adjust::SLIDE)
                        .on_close(move || {
                            is_open_for_close.set(false);
                            popup_alive_for_close.set(false);
                            crate::notch::set_popups(false);
                        })
                        .child(
                            ScrollView::new(menu)
                                .style(Style::new().width(width).max_height(220.0).clip(false)),
                        )
                });
            }
        })
    };

    Column::new()
        .gap(SPACE_XS as u32)
        .style(Style::new().width(width).grow(1.0))
        .child(trigger)
}

// ---------------------------------------------------------------------------
// Pill toggle switch
// ---------------------------------------------------------------------------

/// Standardized M3 pill toggle switch: `40x22` pill (`RADIUS_PILL`) with
/// reactive track fill (`accent` when `on`, a muted derived color when
/// `off`) and reactive thumb position (`left` when `off`, `right` when
/// `on`). The thumb uses the palette text.
pub fn m3_switch(
    cx: &Cx,
    theme: Memo<Theme>,
    value: Signal<bool>,
    on_change: impl Fn(bool) + 'static + Clone,
) -> Button {
    let on_change = Rc::new(on_change);

    let track_w = 40.0;
    let track_h = 22.0;
    let thumb_size = 18.0;
    let thumb_margin = 2.0;

    let thumb_x = cx.memo(move || {
        if value.get() {
            track_w - thumb_size - thumb_margin
        } else {
            thumb_margin
        }
    });

    let track_style = move || {
        let t = theme.get();
        Style::new()
            .width(track_w)
            .height(track_h)
            .radius(RADIUS_PILL)
            .background(if value.get() {
                t.palette.accent
            } else {
                muted_track(&t.palette)
            })
            .border(0.0, Color::rgba(0, 0, 0, 0))
    };

    let thumb_style = move || {
        let t = theme.get();
        let thumb_bg = ensure_contrast(t.palette.text, t.palette.bg, 4.5);
        Style::new()
            .width(thumb_size)
            .height(thumb_size)
            .radius(RADIUS_PILL)
            .background(thumb_bg)
            .border(0.0, Color::rgba(0, 0, 0, 0))
            .left(thumb_x.get())
            .top((track_h - thumb_size) / 2.0)
    };

    Button::new(
        Stack::new()
            .style(track_style)
            .child(Stack::new().style(thumb_style)),
    )
    .style(move || {
        let t = theme.get();
        Style::new().color(t.palette.text)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_: &Cx| {
        let new_val = !value.get();
        value.set(new_val);
        on_change(new_val);
    })
}

#[cfg(test)]
mod tests {
    use super::{dropdown_transition, expressive_spring, state_layer_transition};

    #[test]
    fn expressive_motion_respects_reduced_motion() {
        let spring = expressive_spring(false);
        assert!(spring.damping < 1.0, "expressive spring should bounce");
        let instant = expressive_spring(true);
        assert!(instant.damping >= 1.0);
        assert!(instant.stiffness >= 5000.0);

        assert!((160..=200).contains(&dropdown_transition(false).ms));
        assert_eq!(dropdown_transition(true).ms, 0);
        assert_eq!(state_layer_transition(false).ms, 120);
        assert_eq!(state_layer_transition(true).ms, 0);
    }
}
