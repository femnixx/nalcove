use std::collections::HashMap;

use crate::globals::AppearanceGlobals;
use crate::header::all_tabs;
use crate::icons::Icon;
use crate::shell::{TabLayout, WindowPlacement};
use crate::theme::{TRANSPARENT, Theme, type_tab_title, with_alpha};
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;
use crabshell_reactive::Memo;
use crabshell_reactive::Signal;

const PANEL_W: f32 = crate::theme::HUB_W;
const PANEL_H: f32 = 470.0;
const PAD: f32 = 12.0;
const HEADER_H: f32 = 28.0;
const GAP: f32 = 10.0;
const BODY_H: f32 = PANEL_H - 2.0 * PAD;
// The rail capsule is inset 12px from the 740px hub body and separated from
// the content by a 10px gutter, leaving a 658px content column. The 772px
// window adds 16px concave ears on each side.
const CONTENT_W: f32 = crate::theme::HUB_CONTENT_W;
const CONTENT_H: f32 = BODY_H - HEADER_H - GAP;
const BOTTOM_MARGIN: f32 = 0.0;
const RADIUS: f32 = 20.0;
const EAR: f32 = crate::theme::FLARE;
const RAIL_W: f32 = crate::theme::RAIL_W;
const RAIL_PAD: f32 = crate::theme::RAIL_PAD;
// Rail panel content width: RAIL_W minus padding and the 1dp border on both
// sides. Keep the items inside it rather than letting them touch the edge.
const RAIL_CONTENT_W: f32 = RAIL_W - 2.0 * (RAIL_PAD + 1.0);
const RAIL_RADIUS: f32 = crate::theme::RAIL_RADIUS;
const RAIL_GAP: f32 = crate::theme::RAIL_GAP;
const ITEM_H: f32 = 36.0;
const ITEM_GAP: f32 = 4.0;
const ITEM_RADIUS: f32 = 10.0;
// Soft drop shadow under the hub. The panel is drawn without a border; the
// shadow separates it from the desktop and the bar. The window/mask carry the
// pad so the blur is not clipped.
const SHADOW_BLUR: f32 = crate::theme::HUB_SHADOW_PAD;
const SHADOW_OFFSET_Y: f32 = 4.0;
const SHADOW_ALPHA: f32 = 0.38;
const SHADOW_BOTTOM_PAD: f32 = SHADOW_OFFSET_Y + SHADOW_BLUR;
const WINDOW_W: f32 = crate::theme::HUB_WINDOW_W_SHADOW;

fn header_icon_button(
    icon: Icon,
    on_click: impl Fn() + 'static + Clone,
    theme: Memo<Theme>,
) -> Button {
    Button::new(m3_icon_fn(
        move || icon,
        move || false,
        move || theme.get().palette.text_muted,
        14.0,
    ))
    .style(move || {
        let t = theme.get();
        Style::new()
            .width(28.0)
            .height(28.0)
            .padding(0, 0)
            .radius(8.0)
            .background(t.surface_container_highest().with_alpha(0.72))
            .border(1.0, t.card_border())
            .color(t.palette.text_muted)
    })
    .hover_style(move || {
        let t = theme.get();
        Style::new()
            .background(t.surface_container_high())
            .color(t.palette.accent)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_cx| on_click())
}

pub fn window(
    cx: &Cx,
    o: &Output,
    placement: WindowPlacement,
    globals: AppearanceGlobals,
    bar_expanded: Signal<bool>,
    bar_hub_active: Signal<bool>,
    current_tab: Signal<String>,
    ocr_texts: Signal<HashMap<u64, String>>,
) -> PanelWindow {
    let theme = globals.current_theme;
    let bar_height = globals.signals.bar_height;
    let open_p = cx.animate_from(
        0.0_f32,
        {
            let bar_expanded = bar_expanded.clone();
            move || if bar_expanded.get() { 1.0 } else { 0.0 }
        },
        {
            let globals = globals.clone();
            move || Transition::spring(globals.spring())
        },
    );
    let hub_active = bar_hub_active.clone();
    cx.effect(move || {
        hub_active.set(bar_expanded.get() || open_p.get() > 0.002);
    });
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
    let window_left = cx.memo(move || ((output_w.get() - WINDOW_W) / 2.0).max(0.0));
    let panel_top = cx.memo(move || bar_height.get().round().clamp(16.0, 64.0));
    let mask_region = cx.memo(move || {
        Region::rect(
            0,
            panel_top.get() as i32,
            WINDOW_W.round() as u32,
            ((PANEL_H + SHADOW_BOTTOM_PAD) * open_p.get().max(0.0)).round() as u32,
        )
    });

    let on_select = {
        let current_tab = current_tab.clone();
        move |label: &str| {
            current_tab.set(label.to_owned());
        }
    };
    let close = {
        let bar_expanded = bar_expanded.clone();
        move |_cx: &Cx| {
            bar_expanded.set(false);
        }
    };

    let close_hover = cx.signal(false);
    let close_button = Button::new(m3_icon_fn(
        move || Icon::Close,
        move || false,
        move || theme.get().palette.text_muted,
        16.0,
    ))
    .hovered(close_hover)
    .cursor(CursorShape::Pointer)
    .style(move || {
        let t = theme.get();
        let a = if close_hover.get() { 1.0 } else { 0.0 };
        Style::new()
            .width(28.0)
            .height(28.0)
            .padding(0, 0)
            .radius(8.0)
            .background(t.palette.tonal.surface_container_highest.with_alpha(a))
            .border(1.0, t.card_border())
    })
    .on_click(close);

    let hovered_tab = cx.signal(String::new());

    let rail = Column::new()
        .gap(ITEM_GAP as u32)
        .style(Style::new().width(RAIL_CONTENT_W))
        .children_keyed(
            move || vec![current_tab.get()],
            |tab| tab.clone(),
            move |cx, _item| {
                let tabs = all_tabs(current_tab);
                let mut rail = Column::new()
                    .gap(ITEM_GAP as u32)
                    .style(Style::new().width(RAIL_CONTENT_W));
                for (label, icon) in tabs {
                    rail = rail.child(rail_row(
                        label,
                        icon,
                        current_tab,
                        hovered_tab.clone(),
                        theme,
                        on_select.clone(),
                        cx,
                    ));
                }
                rail
            },
        );

    let rail_panel = Column::new()
        .style(move || {
            let t = theme.get();
            Style::new()
                .width(RAIL_W)
                .height(BODY_H)
                .background(t.surface_container())
                .border(1.0, t.outline_variant())
                .radius(RAIL_RADIUS)
                .clip(true)
        })
        .child(
            ScrollView::new(rail)
                .scroll_bar(Style::new().width(0.0))
                .style(
                    Style::new()
                        .width(RAIL_W)
                        .height(BODY_H)
                        .padding(RAIL_PAD as u32, RAIL_PAD as u32)
                        .clip(true),
                ),
        );

    let tab_body = Column::new()
        .style(move || Style::new().width(CONTENT_W).height(CONTENT_H))
        .children_keyed(
            move || vec![(current_tab.get(), true)],
            |(tab, _)| (tab.clone(), true),
            move |cx, item| {
                let (tab, _) = item.get();
                crate::hub::tab_body(
                    cx,
                    tab.as_str(),
                    globals.clone(),
                    theme,
                    TabLayout::new(CONTENT_W, CONTENT_H),
                    ocr_texts.clone(),
                    on_select.clone(),
                )
            },
        );

    let header_actions = {
        let on_select = on_select.clone();
        let theme = theme.clone();
        move |_cx: &Cx| {
            Row::new()
                .gap(2)
                .align(Align::Center)
                .child(header_icon_button(
                    Icon::Settings,
                    move || on_select("Settings"),
                    theme.clone(),
                ))
                .child(header_icon_button(
                    Icon::Power,
                    move || on_select("Power"),
                    theme,
                ))
        }
    };
    let header = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().width(CONTENT_W).height(HEADER_H))
        .child(
            Text::new(move || {
                let hovered = hovered_tab.get();
                if hovered.is_empty() {
                    current_tab.get()
                } else {
                    hovered
                }
            })
            .style(move || {
                let t = theme.get();
                Style::new().color(t.palette.text).font(type_tab_title())
            }),
        )
        .child(Spacer::new().style(Style::new().grow(1.0)))
        .child_when(move || current_tab.get() == "Home", header_actions)
        .child(close_button);

    let content = Column::new()
        .style(move || Style::new().width(CONTENT_W).height(BODY_H))
        .child(header)
        .child(Spacer::new().style(Style::new().height(GAP as f32)))
        .child(tab_body);

    let body = Row::new()
        .gap(RAIL_GAP as u32)
        .align(Align::Start)
        .style(
            Style::new()
                .width(PANEL_W - 2.0 * PAD)
                .height(BODY_H)
                .clip(true),
        )
        .child(rail_panel)
        .child(content);

    let panel_content = Column::new()
        .gap(GAP as u32)
        .style(
            Style::new()
                .width(PANEL_W)
                .height(PANEL_H)
                .left(SHADOW_BLUR + EAR)
                .padding(PAD as u32, PAD as u32)
                .background(Color::rgba(0, 0, 0, 0))
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(0.0),
        )
        .child(body);
    let panel = Stack::new()
        .style(move || {
            Style::new()
                .left(0.0)
                .top(panel_top.get())
                .width(WINDOW_W)
                .height(PANEL_H + SHADOW_BOTTOM_PAD)
        })
        .child(hub_panel_bg(theme))
        .child(panel_content);

    PanelWindow::new(o)
        .anchors(Edge::Top)
        .width(WINDOW_W as u32)
        .height(move || {
            (panel_top.get() + (PANEL_H + SHADOW_BOTTOM_PAD) * open_p.get() + BOTTOM_MARGIN)
                .max(1.0) as u32
        })
        .layer(move || {
            let base = match placement.window_layer.get() {
                crate::tabs::settings::WindowLayer::Overlay => Layer::Overlay,
                crate::tabs::settings::WindowLayer::Top => Layer::Top,
                crate::tabs::settings::WindowLayer::Bottom => Layer::Bottom,
            };
            if placement.hide_on_fullscreen.get()
                && placement.fullscreen.get()
                && base == Layer::Overlay
            {
                Layer::Top
            } else {
                base
            }
        })
        .exclusive_zone(|| 0)
        .margins(move || Margins {
            left: window_left.get().round() as i32,
            top: placement.top_margin_px.get(),
            ..Default::default()
        })
        .namespace("nalcove-bar-hub")
        .keyboard_focus(move || {
            if bar_expanded.get() {
                KeyboardFocus::OnDemand
            } else {
                KeyboardFocus::None
            }
        })
        .mask(move || Some(mask_region.get()))
        .visible(move || bar_expanded.get() || open_p.get() > 0.002)
        .style(TRANSPARENT)
        .child(panel)
}

fn hub_panel_path(w: f32, h: f32, r: f32, ox: f32, oy: f32) -> Path {
    let x0 = ox + EAR;
    let x1 = ox + w - EAR;
    Path::new()
        // Left vampire ear: outer top-left -> body wall.
        .move_to(Point::new(ox, oy))
        .cubic_to(
            Point::new(ox + EAR * 0.65, oy),
            Point::new(x0, oy + EAR * 0.35),
            Point::new(x0, oy + EAR),
        )
        .line_to(Point::new(x0, oy + h - r))
        .arc(Point::new(x0 + r, oy + h - r), r, 180.0, -90.0)
        .line_to(Point::new(x1 - r, oy + h))
        .arc(Point::new(x1 - r, oy + h - r), r, 90.0, -90.0)
        .line_to(Point::new(x1, oy + EAR))
        // Right vampire ear: body wall -> outer top-right.
        .cubic_to(
            Point::new(x1, oy + EAR * 0.35),
            Point::new(ox + w - EAR * 0.65, oy),
            Point::new(ox + w, oy),
        )
}

fn hub_panel_bg(theme: Memo<Theme>) -> Canvas {
    Canvas::new(move |pen| {
        let t = theme.get();
        let shadow = hub_panel_path(
            crate::theme::HUB_WINDOW_W,
            PANEL_H,
            RADIUS,
            SHADOW_BLUR,
            SHADOW_OFFSET_Y,
        );
        pen.shadow(&shadow, SHADOW_BLUR, t.shadow(SHADOW_ALPHA));
        let path = hub_panel_path(
            crate::theme::HUB_WINDOW_W,
            PANEL_H,
            RADIUS,
            SHADOW_BLUR,
            0.0,
        );
        pen.fill(&path, t.hub_surface());
    })
    .style(
        Style::new()
            .width(WINDOW_W)
            .height(PANEL_H + SHADOW_BOTTOM_PAD),
    )
}

fn rail_row(
    label: &'static str,
    icon: Icon,
    current_tab: Signal<String>,
    hovered_tab: Signal<String>,
    theme: Memo<Theme>,
    on_select: impl Fn(&str) + 'static + Clone,
    cx: &Cx,
) -> Button {
    let active = move || current_tab.get() == label;
    let hovered = cx.signal(false);
    cx.effect(move || {
        hovered_tab.set(if hovered.get() {
            label.to_string()
        } else {
            String::new()
        });
    });
    Button::new(m3_icon_fn(
        move || icon,
        active.clone(),
        move || {
            let t = theme.get();
            if active() {
                t.on_primary()
            } else {
                t.palette.text_muted
            }
        },
        18.0,
    ))
    .hovered(hovered)
    .style(move || {
        let t = theme.get();
        let on = active();
        let bg = if on {
            t.primary()
        } else if hovered.get() {
            with_alpha(t.surface_container_highest(), 140)
        } else {
            Color::rgba(0, 0, 0, 0)
        };
        let fg = if on {
            t.on_primary()
        } else if hovered.get() {
            t.palette.text
        } else {
            t.palette.text_muted
        };
        Style::new()
            .width(RAIL_CONTENT_W)
            .height(ITEM_H)
            .padding(0, 0)
            .radius(ITEM_RADIUS)
            .background(bg)
            .color(fg)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_select(label))
}
