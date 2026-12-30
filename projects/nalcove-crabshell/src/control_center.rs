#![allow(dead_code)]
//! Optional detached control center satellite surface. Mounted per output
//! behind `general.control_center_enabled`. Shares the global theme via the
//! passed-in `AppearanceGlobals`.

use crabshell::prelude::*;

use crate::globals::AppearanceGlobals;
use crate::theme::{RADIUS_LG, Theme, type_title_medium};
use crabshell_reactive::Memo;

pub struct ControlCenter {
    pub theme: Memo<Theme>,
}

impl ControlCenter {
    pub fn new(cx: &Cx, globals: &AppearanceGlobals) -> Self {
        let theme = globals.current_theme.clone();
        let _ = cx;
        Self { theme }
    }

    pub fn window(&self, _cx: &Cx, o: &Output, enabled: Signal<bool>) -> PanelWindow {
        let theme = self.theme;
        PanelWindow::new(o)
            .layer(Layer::Overlay)
            .anchors(Edge::Top | Edge::Right)
            .exclusive_zone(-1)
            .keyboard_focus(KeyboardFocus::OnDemand)
            .width(320)
            .height(480)
            .margins(Margins::new(48, 12, 0, 0))
            .namespace("nalcove-control-center")
            .visible(move || enabled.get())
            .style(move || {
                Style::new()
                    .background(theme.get().palette.surface)
                    .border(1.0, theme.get().palette.border)
                    .radius(RADIUS_LG)
            })
            .child(
                Column::new()
                    .padding(16, 16)
                    .child(Text::new("Control Center").style(move || {
                        Style::new()
                            .color(theme.get().palette.text)
                            .font(type_title_medium())
                    })),
            )
    }
}
