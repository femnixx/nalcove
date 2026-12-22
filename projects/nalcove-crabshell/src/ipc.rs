//! IPC registration: `crabshell ipc notch toggle|open|close` and
//! `crabshell ipc notch peek`. No `lock` function exists here.

use crabshell::prelude::*;

pub fn register(cx: &Cx, peek: Signal<bool>) {
	// `crabshell ipc notch toggle|open|close` -> sets the peek state.
	cx.ipc_toggle("notch", peek);

	// `crabshell ipc notch peek` -> force the peek state open.
	cx.ipc("notch", "peek", move |_| {
		peek.set(true);
		Ok("peek".into())
	});
}
