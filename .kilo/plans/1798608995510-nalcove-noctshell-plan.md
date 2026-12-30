# Plan: Nalcove NoctShell Modular Shell Port

## Goal
Re-architect nalcove-crabshell from notch-only into optional modular Wayland shell while keeping the notch anchor and all 17 tabs intact.

## Repo audit
- Worktree: `/home/arch5/projects/nalcove/projects/nalcove-crabshell`
- Entry: `src/main.rs`; shared state: `src/globals.rs`; notch surfaces: `src/notch.rs`, `src/pill.rs`, `src/peek.rs`, `src/osd.rs`, `src/lockscreen.rs`.
- Tabs: `src/tabs/*.rs` (17 modules per `src/tabs/mod.rs`).
- Shared layout: `src/shell.rs` (`TabLayout`, `WindowPlacement`).
- Config loaded via `crate::tabs::load_config()` in `main.rs`; polling intervals every 2s.

## Surface taxonomy
- Anchor: per-output `notch::window` (Pill/Peek/Expanded).
- Satellite optional surfaces behind config flags: OSD (`osd.rs`), detached control center/popup, quick launcher/switcher, wallpaper strip.
- Lockscreen: `lockscreen.rs` (session lock).
- All surfaces receive cloned `AppearanceGlobals`; no duplicate polling.

## Config schema (backwards compatible)
Add `general.surfaces` flags with defaults false:
- `osd`, `control_center`, `launcher`, `wallpaper_strip`, `bar_mode` (enum Compact/Minimal/Edge/None default None).
Existing notch users get notch only.

## Shared state bus
- Single `AppearanceGlobals` already exists; extend with `notch_opacity`, theme, palette, night light, audio/mpris, network, bluetooth signals.
- Route daemon streams through `cx.*` services, no `Process` scraping; wrap polls in popover/lazy windows.
- Propagate wallpaper palette to all surfaces via same signals.

## Tab parity matrix
Notch Expanded owns all tabs. Optional popups may host Audio, Wallpaper, Notifs, Media. Shelf drag-hover and Monitor IPC arranger remain notch-only. OSD handles volume/brightness/media. Lockscreen shows media/power/clock per LockPrefs.

## Phases
1. Config flags + surface router; keep notch default.
2. Shared theme/IPC sync + bar mode toggles.
3. Selective popup ports (Audio, Wallpaper, Notifs, Media) + lockscreen polish.
4. Verification: cargo fmt --check, cargo check (0 warnings), cargo test, Niri smoke checklist.

## Risks
- Niri layer-shell exclusive zones and fractional scaling.
- Popup keyboard interactivity and click-outside dismissal.
- wlsunset/hyprsunset conflicts.
- Headless preview lacks D-Bus/audio; test compositor behavior separately.
- Single-threaded repaint discipline.

## Open questions
- Whether bar_mode variants require new windows or notch re-skin.
- Whether control center should be xdg_popup or layer-shell.
- Whether to persist surface flags in existing config or new file.
