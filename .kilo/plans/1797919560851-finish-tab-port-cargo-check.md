# Plan: Finish overflow-tab port and get `cargo check` clean

## Goal
Resolve remaining compilation errors in the 7 newly ported overflow tabs (Clipboard, Bluetooth, Network, Power, Notifs, Weather, Settings) so `cargo check` passes cleanly, then verify no session-lock code exists via `rg`.

## True state (verified on disk)

**Done — no further work needed:**
- `src/tabs/mod.rs` — all 7 modules declared (`bluetooth`, `clipboard`, `network`, `notifs`, `power`, `settings`, `weather`) plus `pub use` exports for `bluetooth_tab`, `clipboard_tab`, `network_tab`, `notifs_tab`, `power_tab`, `settings_tab`, `weather_tab`.
- `src/header.rs` — `SECONDARY_TABS` const (7 entries) defined; `is_functional()` includes secondary overflow tabs; secondary tab row rendered.
- `src/notch.rs` — imports for all 7 tab fns; match arms wiring `"Clipboard"`, `"Bluetooth"`, `"Network"`, `"Power"`, `"Notifs"`, `"Weather"`, `"Settings"` to their tab views.
- All 7 tab files exist with substantial content (200–400 lines each): `clipboard.rs`, `bluetooth.rs`, `network.rs`, `power.rs`, `notifs.rs`, `weather.rs`, `settings.rs`.
- Prior polish done: `media.rs` ♫ icon centered, `home.rs` clock font reduced, `notes.rs` note text left + actions grouped right.

**Not done (blocking):**
- `cargo check` not yet clean. Known issue: `src/tabs/weather.rs:104` — `cx.after(std::time::Duration::from_millis(700), ...)` captures `cx` (lifetime tied to fn body) inside a `'static` closure → "borrowed data escapes outside of function". Same class of `FnMut`/move-closure issues may surface in other tabs once weather.rs is fixed (cargo check stops at first error).
- `rg` scan for session-lock/screen-lock APIs not yet run (power tab must use `systemctl`/`niri` only, no ext-session-lock).

## Constraints
- Power tab: `systemctl poweroff/reboot/suspend` + `niri msg action quit` only; NO ext-session-lock or screen-lock APIs anywhere.
- `run(program, args)` helper exists in `src/tabs/mod.rs:176`.
- `Memo`/`Signal` are `Copy`/`Clone`; `Network`, `Bluetooth`, `PowerProfiles` are **not** `Copy` → clone before moving into multiple closures.
- `children_keyed` view closures require `'static` → captured `cx`, `String`, `Vec` must be pre-cloned or boxed/leaked.
- Pattern reference for `FnMut`+move closure fixes: `src/tabs/power.rs:74` uses `Rc<dyn Fn(&str)>` for `set_profile`; `src/tabs/notifs.rs` uses `Box::leak` for `'static` Vec capture.

## Implementation steps (for an implementation-capable agent)

1. Read `src/tabs/weather.rs` lines 95–130. Fix the `cx` escape in `refresh` so `cx` is not captured in a `'static` closure (e.g. restructure so the deferred call doesn't capture `cx`, or store needed clones before the closure).
2. Run `cargo check`. Address each error in order — likely `FnMut` closure move issues (clone captured values inside closures) and `'static` lifetime issues (pre-clone or leak captured data).
3. Repeat `cargo check` until clean with no errors and no warnings.
4. Run `rg -n 'ext-session-lock|screen-lock|session_lock' src/` in `/home/arch5/projects/nalcove/projects/nalcove-crabshell/` to confirm zero matches.
5. (Optional) Run lint/typecheck commands if present in the project.

## Validation
- `cargo check` exits 0 with no errors/warnings.
- `rg` for session-lock APIs returns no matches in `src/`.

## Open questions / risks
- After weather.rs is fixed, cargo check may surface additional `FnMut`/move errors in other tabs (it stops at first error). Those will need iterative fixing.
- No test command identified yet for the tabs.