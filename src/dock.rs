//! macOS-style floating bottom dock (scaffold).

use crabshell::prelude::*;
use crate::theme::*;

pub fn dock(cx: &Cx, theme: Signal<Theme>) -> Stack {
    let _ = cx;
    Stack::new().style(move || {
        let t = theme.get();
        Style::new()
            .width(200.0)
            .height(60.0)
            .background(t.palette.surface_alt)
            .border(1.0, t.palette.border)
            .radius(RADIUS_LG)
    })
}
