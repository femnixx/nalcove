//! Nalcove notch ported to Crabshell: collapsed pill + hover peek, concave
//! "vampire ears", multi-monitor overlay panels. Lock and session handling
//! are out of scope: this crate is notch + peek only.

mod header;
mod ipc;
mod notch;
mod peek;
mod pill;
mod shape;
mod theme;

use crabshell::prelude::*;
use crate::ipc::register;

fn main() {
	crabshell::run(|cx| {
		let peek = cx.signal(false);
		register(cx, peek);
		cx.per_output(move |cx, o| notch::window(cx, o, peek));
	})
}
