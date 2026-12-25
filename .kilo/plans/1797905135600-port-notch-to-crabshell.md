# Plan: Port Quickshell notch to Crabshell (notch + peek only)

## Goal
Port the nalcove Quickshell notch (collapsed pill + hover peek, concave "vampire ears") into a new Crabshell crate with **zero session-lock / lockscreen code**. Multi-monitor overlay panel, transparent background, pointer hit-testing restricted to drawn notch bounds via `mask_content(true)`.

## Location
New crate: `/home/arch5/projects/nalcove/projects/nalcove-crabshell/`
- `Cargo.toml` — package `nalcove-crabshell`, edition 2024, depends on crabshell 1.3.0 via path to `/home/arch5/projects/references/crabshell/crates/crabshell` (plus `crabshell-ui`, `crabshell-reactive` re-exported through `crabshell::prelude`).
- No `gpu` feature — CPU renderer (tiny-skia + frus-cosmic-text), matching notch-island.
- `src/main.rs`, `src/theme.rs`, `src/notch.rs`, `src/shape.rs`, `src/pill.rs`, `src/peek.rs`, `src/header.rs`, `src/ipc.rs`

## Critical invariants (non-negotiable)
1. **No session lock anywhere.** Do not use `cx.session_lock`, `cx.pam`, `SessionLock`, `WlSessionLock`, `WlSessionLockSurface`, `lock()`, `LockScreen`, or any lockscreen surface. The old `LockScreen.qml`/`lock.rs` pattern is explicitly excluded (this crate is notch+peek only).
2. **Panel is a normal overlay, never locks input.**
   - `PanelWindow::new(output)`
   - `.anchors(Edge::Top | Edge::Left | Edge::Right)`
   - `.exclusive_zone(0)` — reserves no work area, covers nothing.
   - `.layer(Layer::Top)` (or `Overlay`; Top is the Quickshell default and sufficient).
   - `.keyboard_focus(KeyboardFocus::None)` — never `OnDemand`/`Exclusive`; no text input in this scope, so the window never takes the keyboard.
   - No `focus_grab`, no `inhibit_idle`, no `inhibit_shortcuts`.
   - `.mask_content(true)` — pointer input only where content paints (notch body + ears); clicks pass through everywhere else. Background fully transparent.
3. **Multi-monitor:** `cx.per_output(|cx, output| ...)` attaches one panel per output; shared state (open/peek) lives in the root closure and is moved into each output closure.
4. **Renderer:** CPU only (default). No `ShaderEffect`, no `gpu` feature.
5. **Verification:** `cargo check` must pass; `rg` for `session_lock|SessionLock|lockscreen|LockScreen|WlSessionLock|ext-session-lock` must return zero hits in the crate.

## States (QML `notchState` 0/1 only; state 2 expanded hub deferred)
- `0 = collapsed pill`: `pillW=290`, `pillH=38`, radius = `pillH/2 = 19`
- `1 = hover peek`: `peekW=495`, `peekH=158`, radius = `20`
- Hover enters → peek; hover leaves (+grace) → collapse. Click pill/peek → toggle 0↔1 (expand to state 2 is out of scope).

## Theme (`src/theme.rs`) — ported from `Theme.qml`
Constants:
- `OBSIDIAN #0C0C0F`, `SURFACE #141418`, `SURFACE_LITE #1B1B20`, `RIM_LIGHT #3A3A42`
- `TEXT #F2F2F5`, `TEXT_MUTED #A1A1AA`, `TEXT_DIM #72727A`, `ACCENT #A78BFA`
- `CHIP_ACTIVE_BG #2A2535`, `CARD_BG #17171B`, `CARD_BORDER #2D2D35`
- `PILL_W 290.0`, `PILL_H 38.0`, `PEEK_W 495.0`, `PEEK_H 158.0`, `RADIUS_EXPANDED 20.0`, `RADIUS_COLLAPSED 16.0`
- `HOVER_GRACE 220ms`
- Fonts: `UI_FONT = "Cantarell"`, `ICON_FONT = "FontAwesome"` (loaded via `cx.add_font` if TTFs bundled; otherwise `Font::named`).
- `const Style`s: `ROOT`, `PILL`, `PEEK`, `CHIP`, etc.

## Notch shape (`src/shape.rs`)
Port of `NotchShape.qml` drawn with `Canvas` (tiny-skia):
- Body: rounded rect, bottom corners radius 18, top corners 0, fill `#050505`, stroke `#3A3A42` width 1.
- Left/right concave "vampire ears": cubic curves at the outer top corners (`flare=12`), matching the QML `PathCubic` control points.
- Drawn only within the notch bounds; nothing paints outside so `mask_content(true)` tightly hugs the notch.

## Windows (`src/notch.rs`)
`PanelWindow` per output:
- Spring-animated width/height/radius via `cx.spring` targeting the active state's goal (like notch-island's `Shape`).
- Content stacked in `Stack`: body canvas + pill (state 0) / peek (state 1), cross-faded with `cx.animate` opacity.
- `mask_content(true)` on the panel; transparent `Style` background on the root stack.
- `on_key` handler — Escape collapses (harmless, window never has keyboard focus so it rarely fires; kept for parity).
- Hover/tap via `Button` (or `HoverHandler` equivalent) on the notch body; pointer passes through outside the drawn shape.

## Pill (`src/pill.rs`) — collapsed state
Port of `LivePill.qml` (subset):
- Workspace badge + clock (`cx.clock(Precision::Minute)`) + date.
- Media marquee + visualizer bars when Mpris player active (subset: title scroll + play/pause). Full Mpris transport deferred.
- No `Process`/niri event-stream polling — use `cx.niri()` for active workspace if available; fall back to a static badge.

## Peek (`src/peek.rs`) — peek state
Port of `PeekPill.qml` Nook mode (subset):
- Media info (title/artist), album art placeholder, week-day strip, date.
- Tray mode: empty "Drop files here" prompt only (shelf drag-and-drop deferred).
- Lock button and expand button retained visually (expand toggles to collapsed since state 2 is deferred).

## Header (`src/header.rs`) — out of scope for this iteration
NotchXHeader / expanded hub (state 2) is explicitly deferred. A stub may exist but is not wired.

## IPC (`src/ipc.rs`)
- `cx.ipc_toggle("notch", open)` — `crabshell ipc notch open|close|toggle`.
- `cx.ipc("notch", "peek", ...)` — force peek state.
- **No `lock` function.** The old `IpcHandler { function lock() { shell.lockSession() } }` is removed entirely.

## Tasks
1. Scaffold crate (`Cargo.toml`, `src/main.rs` skeleton) + path dependency to reference crabshell.
2. Write `theme.rs` (colors, fonts, styles).
3. Write `shape.rs` (Canvas notch body + vampire ears).
4. Write `notch.rs` (PanelWindow, springs, states, mask_content, per_output).
5. Write `pill.rs` + `peek.rs` (collapsed + peek content).
6. Write `ipc.rs` (toggle/peek IPC, no lock).
7. Wire `main.rs`: shared signals, `cx.per_output`, fonts, IPC registration.
8. `cargo check` — zero errors/warnings.
9. `rg` audit — zero session-lock/lockscreen hits in crate.
10. Write before/after report summary.

## Validation
- `cargo check` from `/home/arch5/projects/nalcove/projects/nalcove-crabshell` exits 0.
- `rg -n "session_lock|SessionLock|lockscreen|LockScreen|WlSessionLock|ext-session-lock|setup lock|cx.pam" . --glob '!target/**'` returns nothing.
- Panel uses `KeyboardFocus::None`, `exclusive_zone(0)`, `mask_content(true)`, `Layer::Top`.
- No `cx.session_lock`, `cx.pam`, `cx.greetd`, `cx.polkit_agent` calls.

## Out of scope (explicitly deferred)
- Expanded hub state 2 and all 14 tabs (Home/Media/Shelf/Notes/Calendar/Clipboard/Audio/TIMER/Connect/Power/Bluetooth/Notifs/Apps/Wallpaper/Weather/System).
- Mpris transport, shelf drag-and-drop, Bluetooth, wallpaper layer, toasts, lock screen, greeter.
- These are noted as follow-up work; none involve session locking.
