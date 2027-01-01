use std::collections::HashMap;

use crate::globals::AppearanceGlobals;
use crate::header::all_tabs;
use crate::icons::Icon;
use crate::shell::{TabLayout, WindowPlacement};
use crate::theme::{BAR_H, TRANSPARENT, Theme, type_tab_title, with_alpha};
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;
use crabshell_reactive::Memo;
use crabshell_reactive::Signal;

const PANEL_W: f32 = crate::theme::HUB_W;
const PANEL_H: f32 = 520.0;
const RAIL_W: f32 = 52.0;
const PAD: f32 = 12.0;
const HEADER_H: f32 = 28.0;
const GAP: f32 = 10.0;
const BODY_H: f32 = PANEL_H - 2.0 * PAD - HEADER_H - GAP;
const CONTENT_W: f32 = PANEL_W - 2.0 * PAD - RAIL_W - GAP;
const CONTENT_H: f32 = BODY_H;
const BOTTOM_MARGIN: f32 = 0.0;
const RADIUS: f32 = 20.0;
const EAR: f32 = 16.0;
const RAIL_PAD: f32 = 6.0;
const ITEM_H: f32 = 36.0;
const ITEM_GAP: f32 = 4.0;
const ITEM_RADIUS: f32 = 10.0;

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
    let window_left =
        cx.memo(move || ((output_w.get() - crate::theme::HUB_WINDOW_W) / 2.0).max(0.0));
    let panel_top = BAR_H;
    let mask_region = cx.memo(move || {
        Region::rect(
            0,
            panel_top.round() as i32,
            crate::theme::HUB_WINDOW_W.round() as u32,
            PANEL_H.round() as u32,
        )
        .radii(
            0.0,
            0.0,
            RADIUS * open_p.get().max(0.0),
            RADIUS * open_p.get().max(0.0),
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
        .style(Style::new().width(RAIL_W - 2.0 * RAIL_PAD))
        .children_keyed(
            move || vec![current_tab.get()],
            |tab| tab.clone(),
            move |cx, _item| {
                let tabs = all_tabs(current_tab);
                let mut rail = Column::new()
                    .gap(ITEM_GAP as u32)
                    .style(Style::new().width(RAIL_W - 2.0 * RAIL_PAD));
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
                .background(with_alpha(t.surface_container_low(), 255))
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
        .style(move || {
            Style::new()
                .width(CONTENT_W)
                .height(BODY_H - 36.0 - GAP as f32)
        })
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
                    TabLayout {
                        content_width: CONTENT_W,
                        content_height: CONTENT_H,
                    },
                    ocr_texts.clone(),
                    on_select.clone(),
                )
            },
        );

    let header = Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().width(CONTENT_W).height(36.0))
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
        .child(close_button);

    let content = Column::new()
        .style(move || Style::new().width(CONTENT_W).height(BODY_H))
        .child(header)
        .child(Spacer::new().style(Style::new().height(GAP as f32)))
        .child(tab_body);

    let divider = Column::new().style(move || {
        Style::new()
            .width(1.0)
            .height(BODY_H)
            .background(theme.get().card_border())
    });

    let body = Row::new()
        .align(Align::Start)
        .style(Style::new().width(PANEL_W - 2.0 * PAD).height(BODY_H))
        .child(rail_panel)
        .child(divider)
        .child(Spacer::new().style(Style::new().width(GAP as f32).height(BODY_H)))
        .child(content);

    let panel_content = Column::new()
        .gap(GAP as u32)
        .style(
            Style::new()
                .width(PANEL_W)
                .height(PANEL_H)
                .left(EAR)
                .padding(PAD as u32, PAD as u32)
                .background(Color::rgba(0, 0, 0, 0))
                .border(0.0, Color::rgba(0, 0, 0, 0))
                .radius(0.0),
        )
        .child(body);
    let panel = Stack::new()
        .style(
            Style::new()
                .left(0.0)
                .top(panel_top)
                .width(crate::theme::HUB_WINDOW_W)
                .height(PANEL_H),
        )
        .child(hub_panel_bg(theme))
        .child(panel_content);

    PanelWindow::new(o)
        .anchors(Edge::Top)
        .width(crate::theme::HUB_WINDOW_W as u32)
        .height(move || (BAR_H + PANEL_H * open_p.get() + BOTTOM_MARGIN).max(1.0) as u32)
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

fn hub_panel_path(w: f32, h: f32, r: f32) -> Path {
    let x0 = EAR;
    let x1 = w - EAR;
    Path::new()
        // Left vampire ear: outer top-left -> body wall.
        .move_to(Point::new(0.0, 0.0))
        .cubic_to(
            Point::new(EAR * 0.65, 0.0),
            Point::new(x0, EAR * 0.35),
            Point::new(x0, EAR),
        )
        .line_to(Point::new(x0, h - r))
        .arc(Point::new(x0 + r, h - r), r, 180.0, -90.0)
        .line_to(Point::new(x1 - r, h))
        .arc(Point::new(x1 - r, h - r), r, 90.0, -90.0)
        .line_to(Point::new(x1, EAR))
        // Right vampire ear: body wall -> outer top-right.
        .cubic_to(
            Point::new(x1, EAR * 0.35),
            Point::new(w - EAR * 0.65, 0.0),
            Point::new(w, 0.0),
        )
}

fn hub_panel_bg(theme: Memo<Theme>) -> Canvas {
    Canvas::new(move |pen| {
        let t = theme.get();
        let path = hub_panel_path(crate::theme::HUB_WINDOW_W, PANEL_H, RADIUS);
        pen.fill(&path, t.hub_surface());
        pen.stroke(&path, &Stroke::new(1.0, t.card_border()));
    })
    .style(Style::new().width(PANEL_W).height(PANEL_H).clip(true))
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
                t.on_secondary_container()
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
            t.secondary_container()
        } else if hovered.get() {
            with_alpha(t.surface_container_highest(), 140)
        } else {
            Color::rgba(0, 0, 0, 0)
        };
        let fg = if on {
            t.on_secondary_container()
        } else if hovered.get() {
            t.palette.text
        } else {
            t.palette.text_muted
        };
        Style::new()
            .width(ITEM_H)
            .height(ITEM_H)
            .padding(0, 0)
            .radius(ITEM_RADIUS)
            .background(bg)
            .color(fg)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| on_select(label))
}
