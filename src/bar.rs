//! Simple top bar: quick-action icons on the left, a status pill in the
//! center (weather, notification badge, volume, Bluetooth, network), and
//! date/clock/notification bell on the right. Dark MD3 surface with rounded
//! "vampire" corners and a hairline rim.

use crate::globals::AppearanceGlobals;
use crate::icons::Icon;
use crate::pill::WEATHER_CACHE;
use crate::shell::WindowPlacement;
use crate::theme::*;
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;
use crabshell_ui::TextAlign;

const BAR_H: f32 = 36.0;
const BAR_PILL_W: f32 = 250.0;
const BAR_PILL_H: f32 = 26.0;

/// A raw Material Symbols ligature glyph (no typed `Icon` variant needed),
/// with the color reactive to the theme.
fn raw_icon(glyph: &'static str, size: f32, color: impl Fn() -> Color + 'static + Clone) -> Text {
    Text::new(glyph).selectable(false).style(move || {
        Style::new()
            .width(size)
            .height(size)
            .font(crate::icons::icon_font(size, false))
            .color(color())
    })
}

pub fn window(
    cx: &Cx,
    o: &Output,
    placement: WindowPlacement,
    globals: AppearanceGlobals,
) -> PanelWindow {
    let theme = globals.current_theme;
    let output_name = o.name().to_owned();
    let outputs = cx.outputs();
    let output_w = cx.memo(move || {
        outputs.with(|all| {
            all.iter()
                .find(|info| info.name == output_name)
                .map(|info| info.width as f32)
                .unwrap_or(1280.0)
        })
    });

    // Clock: "Sun, Jul 19" date and "11·53" time (middle dot like the
    // reference).
    let clock = cx.clock(Precision::Minute);
    let date_text = move || clock.with(|c| c.strftime("%a, %b %-d").to_string());
    let time_text =
        move || clock.with(|c| c.strftime("%H:%M").to_string().replace(':', "·"));

    // Weather: seed from the shared cache, refresh in the background, then
    // mirror the cache into signals (same pattern as the notch pill).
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
            .unwrap_or_else(|_| "--".to_string()),
    );
    std::thread::spawn(|| {
        let (t, c, city) = crate::tabs::weather::fetch_current_now();
        if let Ok(mut g) = WEATHER_CACHE.lock() {
            *g = (t, c, city);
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

    // Status memos live on AppearanceSignals.
    let volume = globals.signals.volume;
    let bluetooth = globals.signals.bluetooth;
    let notifications = cx.notifications();
    let notif_list = notifications.list();
    let notif_count = cx.memo(move || notif_list.get().len());

    // Left cluster: pencil / clipboard / camera quick actions.
    let h_edit = cx.signal(false);
    let h_paste = cx.signal(false);
    let h_camera = cx.signal(false);
    let left = Row::new()
        .gap(SPACE_SM as u32)
        .align(Align::Center)
        .style(Style::new().left(SPACE_MD as f32).top(0.0).height(BAR_H))
        .child(
            Button::new(raw_icon("edit", 17.0, move || theme.get().palette.text_muted))
                .hovered(h_edit)
                .cursor(CursorShape::Pointer),
        )
        .child(
            Button::new(raw_icon("content_paste", 17.0, move || theme.get().palette.text_muted))
                .hovered(h_paste)
                .cursor(CursorShape::Pointer),
        )
        .child(
            Button::new(raw_icon("photo_camera", 17.0, move || theme.get().palette.text_muted))
                .hovered(h_camera)
                .cursor(CursorShape::Pointer),
        );

    // Center status pill.
    let pill = Stack::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(BAR_PILL_W)
                .height(BAR_PILL_H)
                .left((output_w.get() - BAR_PILL_W) / 2.0)
                .top((BAR_H - BAR_PILL_H) / 2.0)
                .background(t.palette.surface_alt)
                .border(1.0, t.palette.border)
                .radius(RADIUS_PILL)
        })
        .child(
            Row::new()
                .gap(SPACE_SM as u32)
                .padding(0, CARD_PADDING_COMPACT as u32)
                .align(Align::Center)
                .style(Style::new().width(BAR_PILL_W).height(BAR_PILL_H))
                .child(
                    Text::new(move || format!("{}  {}", wt.get(), wc.get()))
                        .style(move || {
                            let t = theme.get();
                            Style::new().color(t.palette.text).font(type_label_medium())
                        }),
                )
                .child_when(move || notif_count.get() > 0, move |_cx| {
                    let n = notif_count.get();
                    Stack::new()
                        .style(move || {
                            let t = theme.get();
                            Style::new()
                                .width(14.0)
                                .height(14.0)
                                .radius(RADIUS_PILL)
                                .background(t.palette.accent)
                        })
                        .child(
                            Text::new(move || format!("{n}")).style(move || {
                                let t = theme.get();
                                Style::new()
                                    .width(14.0)
                                    .height(14.0)
                                    .color(t.palette.accent_text)
                                    .font(type_label_small())
                                    .text_align(TextAlign::Center)
                            }),
                        )
                })
                .child(Spacer::new())
                .child(
                    Text::new(move || format!("{}%", volume.get().round() as u32))
                        .style(move || {
                            let t = theme.get();
                            Style::new().color(t.palette.text_muted).font(type_label_small())
                        }),
                )
                .child(m3_icon_fn(
                    move || Icon::Bluetooth,
                    move || bluetooth.get(),
                    move || {
                        let t = theme.get();
                        if bluetooth.get() {
                            t.palette.accent
                        } else {
                            t.palette.text_muted
                        }
                    },
                    15.0,
                ))
                .child(m3_icon_fn(
                    move || Icon::Network,
                    move || false,
                    move || theme.get().palette.text_muted,
                    15.0,
                )),
        );

    // Right cluster: date, clock, notification bell.
    let h_bell = cx.signal(false);
    let right = Row::new()
        .gap(SPACE_MD as u32)
        .align(Align::Center)
        .style(Style::new().right(SPACE_MD as f32).top(0.0).height(BAR_H))
        .child(
            Text::new(date_text).style(move || {
                let t = theme.get();
                Style::new().color(t.palette.text_muted).font(type_body_small())
            }),
        )
        .child(
            Text::new(time_text).style(move || {
                let t = theme.get();
                Style::new().color(t.palette.text).font(type_title_small())
            }),
        )
        .child(
            Button::new(m3_icon_fn(
                move || Icon::Notifications,
                move || false,
                move || theme.get().palette.text_muted,
                17.0,
            ))
            .hovered(h_bell)
            .cursor(CursorShape::Pointer),
        );

    let content = Stack::new()
        .style(move || Style::new().width(output_w.get()).height(BAR_H))
        .child(
            // Bar strip: translucent surface fill, rounded bottom "vampire"
            // corners and a hairline rim.
            Stack::new().style(move || {
                let t = theme.get();
                Style::new()
                    .width(output_w.get())
                    .height(BAR_H)
                    .background(t.notch_fill())
                    .radii(0.0, 0.0, RADIUS_LG, RADIUS_LG)
                    .border_sides([
                        BorderSide::new(0.0, t.palette.border),
                        BorderSide::new(0.0, t.palette.border),
                        BorderSide::new(1.0, t.palette.border),
                        BorderSide::new(0.0, t.palette.border),
                    ])
            }),
        )
        .child(left)
        .child(pill)
        .child(right);

    let window_layer = placement.window_layer;
    let hide_on_fullscreen = placement.hide_on_fullscreen;
    let exclusive_zone = placement.exclusive_zone;
    let top_margin_px = placement.top_margin_px;
    let fullscreen = placement.fullscreen;
    let mask_region = cx.memo(move || {
        Region::rect(0, 0, output_w.get().round().max(1.0) as u32, BAR_H as u32)
            .radii(0.0, 0.0, RADIUS_LG, RADIUS_LG)
    });
    PanelWindow::new(o)
        .anchors(Edge::Top | Edge::Left | Edge::Right)
        .height(move || BAR_H as u32)
        .layer(move || {
            let base = match window_layer.get() {
                crate::tabs::settings::WindowLayer::Overlay => Layer::Overlay,
                crate::tabs::settings::WindowLayer::Top => Layer::Top,
                crate::tabs::settings::WindowLayer::Bottom => Layer::Bottom,
            };
            if hide_on_fullscreen.get() && fullscreen.get() && base == Layer::Overlay {
                Layer::Top
            } else {
                base
            }
        })
        .exclusive_zone(move || {
            if exclusive_zone.get() {
                BAR_H as i32
            } else {
                0
            }
        })
        .margins(move || Margins {
            top: top_margin_px.get(),
            ..Default::default()
        })
        .namespace("nalcove-bar")
        .keyboard_focus(move || KeyboardFocus::None)
        .mask(move || Some(mask_region.get()))
        .visible(move || true)
        .style(TRANSPARENT)
        .child(content)
}