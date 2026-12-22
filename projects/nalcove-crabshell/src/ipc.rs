//! IPC registration: `crabshell ipc notch toggle|open|close` and
//! `crabshell ipc notch peek` and `crabshell ipc notch expand`. No
//! `lock` function exists here (no ext-session-lock / lockscreen API).

use crabshell::prelude::*;

pub fn register(cx: &Cx, peek: Signal<bool>, expanded: Signal<bool>) {
	// `crabshell ipc notch toggle|open|close` -> sets the peek state.
	cx.ipc_toggle("notch", peek);

	// `crabshell ipc notch peek` -> force the peek state open.
	cx.ipc("notch", "peek", move |_| {
		peek.set(true);
		Ok("peek".into())
	});

	// `crabshell ipc notch expand` -> expand into the full hub (state 2).
	cx.ipc("notch", "expand", move |_| {
		expanded.set(true);
		peek.set(false);
		Ok("expand".into())
	});
}
