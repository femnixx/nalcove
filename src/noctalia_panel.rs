//! Standalone Noctalia Shell v5 + Material Design 3 Expressive control center.

use crate::icons::Icon;
use crate::theme::{Theme, type_title_medium, with_alpha};
use crate::ui::m3_icon_fn;
use crabshell::prelude::*;

#[allow(dead_code)]
pub fn panel(cx: &Cx) -> Stack {
    let theme = Theme::default();
    let current_tab = cx.signal("Home".to_owned());
    let on_select = {
        let current_tab = current_tab.clone();
        move |label: &str| current_tab.set(label.to_owned())
    };

    let rail_tabs: Vec<(&str, Icon)> = vec![
        ("Home", Icon::Home),
        ("Media", Icon::Media),
        ("Audio", Icon::Audio),
        ("Bluetooth", Icon::Bluetooth),
        ("Notes", Icon::Notes),
        ("Workspaces", Icon::Shelf),
        ("System", Icon::System),
    ];

    let rail = Column::new()
        .gap(6)
        .padding(8, 0)
        .style(Style::new().width(44.0));
    let theme_for_rail = theme.clone();
    let rail = rail.children_keyed(
        move || rail_tabs.clone(),
        |(label, _)| label.to_string(),
        move |_cx: &Cx, item: crabshell_reactive::Memo<(&str, Icon)>| {
            let (label, icon) = item.get();
            let label = label.to_string();
            let label_filled = label.clone();
            let label_style = label.clone();
            let lbl = label.clone();
            let on_select = on_select.clone();
            let theme_color = theme_for_rail.clone();
            let theme_style = theme_for_rail.clone();
            Button::new(m3_icon_fn(
                move || icon,
                move || false,
                move || {
                    if current_tab.get() == label_filled {
                        theme_color.primary()
                    } else {
                        theme_color.on_surface_variant()
                    }
                },
                18.0,
            ))
            .style(move || {
                if current_tab.get() == label_style {
                    Style::new()
                        .width(36.0)
                        .height(36.0)
                        .radius(12.0)
                        .background(theme_style.primary_container())
                } else {
                    Style::new().width(36.0).height(36.0).radius(12.0)
                }
            })
            .on_click(move |_cx| on_select(&lbl))
        },
    );

    let theme_title = theme.clone();
    let theme_close = theme.clone();
    let theme_close_bg = theme.clone();
    let content = Column::new().gap(10).child(
        Row::new()
            .style(Style::new().height(32.0))
            .align(Align::Center)
            .justify(Justify::SpaceBetween)
            .child(Text::new(move || current_tab.get()).style(move || {
                Style::new()
                    .font(type_title_medium())
                    .color(theme_title.on_surface())
            }))
            .child(
                Row::new().gap(6).child(
                    Button::new(m3_icon_fn(
                        move || Icon::Close,
                        || false,
                        move || theme_close.on_surface(),
                        16.0,
                    ))
                    .style(
                        Style::new()
                            .width(28.0)
                            .height(28.0)
                            .radius(14.0)
                            .background(theme_close_bg.surface_container_high()),
                    ),
                ),
            ),
    );

    Stack::new()
        .style(move || {
            Style::new()
                .width(600.0)
                .radius(22.0)
                .background(with_alpha(theme.surface_container_low(), 245))
                .border(1.0, theme.outline_variant())
        })
        .child(
            Row::new()
                .padding(12, 12)
                .gap(12)
                .child(rail)
                .child(content.style(Style::new().grow(1.0))),
        )
}
