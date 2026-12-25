//! macOS-style floating bottom dock (scaffold).

use crabshell::prelude::*;
use crate::theme::*;

pub fn dock(cx: &Cx) -> Stack {
    Stack::new().style(Style::new().width(200.0).height(60.0).background(CARD_BG).border(1.0, CARD_BORDER).radius(RADIUS_LG))
}
