//! IPC registration: `crabshell ipc notch toggle|peek|expand|collapse`,
//! `notch tab <TabName>`, and `notch pin`. Lock control lives in
//! `lockscreen.rs` as `lock on|off|toggle`.

use crabshell::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

static REGISTERED: AtomicBool = AtomicBool::new(false);

pub fn register(
    cx: &Cx,
    peek: Signal<bool>,
    expanded: Signal<bool>,
    bar_expanded: Signal<bool>,
    current_tab: Signal<String>,
    toggle_pin: impl Fn() + 'static + Clone,
) {
    if REGISTERED.swap(true, Ordering::SeqCst) {
        return;
    }

    // `crabshell ipc notch toggle` -> toggles the peek/expanded state.
    cx.ipc_toggle("notch", peek);

    // `crabshell ipc notch peek` -> force the peek state open.
    cx.ipc("notch", "peek", move |_| {
        bar_expanded.set(false);
        peek.set(true);
        Ok("peek".into())
    });

    // `crabshell ipc notch expand` -> expand into the full hub (state 2).
    cx.ipc("notch", "expand", move |_| {
        bar_expanded.set(false);
        expanded.set(true);
        peek.set(false);
        Ok("expand".into())
    });

    // `crabshell ipc notch collapse` -> close back to the pill.
    cx.ipc("notch", "collapse", move |_| {
        bar_expanded.set(false);
        expanded.set(false);
        peek.set(false);
        Ok("collapse".into())
    });

    // `crabshell ipc notch tab <TabName>` -> expand and switch the hub tab.
    cx.ipc("notch", "tab", move |args| {
        let name = args.first().cloned().unwrap_or_default();
        current_tab.set(name.clone());
        bar_expanded.set(false);
        expanded.set(true);
        peek.set(false);
        Ok(name)
    });

    // `crabshell ipc notch pin` -> toggle the pin lock.
    cx.ipc("notch", "pin", move |_| {
        toggle_pin();
        Ok("pin".into())
    });
}
