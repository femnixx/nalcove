//! Nalcove notch ported to Crabshell: collapsed pill + hover peek, concave
//! "vampire ears", multi-monitor overlay panels. Lock and session handling
//! are out of scope: this crate is notch + peek only.

mod header;
mod ipc;
mod notch;
mod peek;
mod pill;
mod shelf_store;
mod shape;
mod tabs;
mod theme;

use std::cell::RefCell;
use std::rc::Rc;

use crabshell::prelude::*;
use crate::ipc::register;

fn main() {
	crabshell::run(|cx| {
		let peek = cx.signal(false);
		let expanded = cx.signal(false);
		// True while any output's notch is hovered. The peek/expanded state is
		// shared by the per-output windows, but each output must not collapse
		// it while another output is being hovered (that loop is the bug).
		let any_hovered = cx.signal(false);
		let hovereds: Rc<RefCell<Vec<Signal<bool>>>> = Rc::new(RefCell::new(Vec::new()));
		register(cx, peek, expanded);
		let windows_hovereds = Rc::clone(&hovereds);
		cx.per_output(move |cx, o| {
			notch::window(
				cx,
				o,
				peek,
				expanded,
				any_hovered,
				Rc::clone(&windows_hovereds),
			)
		});
	})
}
