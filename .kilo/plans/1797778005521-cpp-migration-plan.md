# C++ Migration Plan — notch-niri QML shell → C++ Wayland shell

**Target:** Migrate `/home/arch3/projects/notch-niri` (Quickshell/QtQuick QML shell for Niri/Wayland) to native C++ (UI + logic), using the Noctalia repo (github.com/noctalia-dev/noctalia) as the architectural reference. No Qt/GTK; direct Wayland + OpenGL ES.

**Plan file:** `.kilo/plans/1797778005521-cpp-migration-plan.md`

---

## Context (from code inspection)

Local project is a pure QML shell (`shell.qml` root + 30 `.qml` components). Runtime deps: Quickshell (Qt 6.12), Wayland layer-shell, Mpris, Pipewire, Notifications, SystemTray (Quickshell services), plus subprocess calls to `niri`, `pactl`, `wpctl`, `brightnessctl`, `bluetoothctl`, `xdg-open`, `grim`, `slurp`, `systemd-inhibit`. State persisted as JSON under `~/.config/notch-niri` and `~/.local/share/glossy-notch-*.json`.

Feature set to port:
- 3 shell states: collapsed pill / hover peek / expanded hub (spring-animated width/height)
- Tabs: Home, Media, Shelf, Notes, Calendar, Clipboard, Audio, Timer, Network, Power, Bluetooth, Notifs, Apps, Wallpaper, Weather, System, Monitor, Settings
- Live pill (workspace badge, clock, date, media marquee + visualizer), peek (Nook media + week strip / Tray shelf), expanded bento hub
- Bluetooth pairing/connect via `bluetoothctl` parse; audio sinks/sources via `pactl -f json`; volume/brightness via `wpctl`/`brightnessctl`
- D-Bus notification daemon + toasts/history; shelf drag-drop URI persistence; wallpaper crossfade; lock screen; dock; system tray (StatusNotifierItem); IPC handlers (open/collapse/peek/lock)

Noctalia reference architecture (`lib/` = `noctalia-ui` static lib; `src/` = shell app):
- Poll-based `MainLoop` + `PollSource` (Wayland, D-Bus, inotify, timers)
- UI phases per frame: `PrepareFrame` → `Update` → `Layout` → `Render`; setters schedule via `requestUpdate()`/`requestLayout()`/`requestRedraw()`
- Scene graph: `Node` + `InputArea` + `InputDispatcher`; controls in `lib/ui/controls`; shell-only drawing in `src/shell/render/` via `CustomDrawNode`
- `WaylandConnection` (protocol transport) + `WaylandExtension`s (compositor-specific globals, e.g. layer shell, session lock, idle, clipboard, foreign-toplevels, ext-workspace-v1)
- `LayerSurface` for layer-shell surfaces; `ToplevelSurface` for xdg-toplevels; popups parented to a layer surface
- Compositor detection (`isNiri()`, etc.), `CompositorPlatform`
- `ConfigService` + hot reload + TOML (`config_types`, per-area schema builders); internal state in `state.toml` via `StateStore`
- IPC via Unix socket; D-Bus services release well-known names on disable/destroy
- Rendering: OpenGL ES via `RenderContext`/`RenderBackend`/`TextureManager`; Pango+Cairo text; async image decode; GLES programs in `lib/render/programs/`
- Build: meson; `.clang-format`/`.clang-tidy`

---

## Decisions

1. **Language / standard:** C++20, compiled with `g++`/`clang++`, `-Wall -Wextra -Werror`, clang-tidy + clang-format.
2. **Build system:** CMake 3.22+ (chosen over meson to keep the migrated repo self-bootstrapping and broadly toolchain-friendly; Noctalia uses meson but this is a fresh C++ port). Top-level `CMakeLists.txt` + `src/CMakeLists.txt` + `lib/CMakeLists.txt`.
3. **UI toolkit:** Custom retained scene graph over OpenGL ES (Noctalia pattern), NOT Qt. Replicate QML visuals (rounded rects, borders, spring animations, marquee, visualizer bars, glyph icons via FontAwesome/Tabler glyphs, text with Pango+Cairo).
4. **Wayland:** `wayland-client` + `wayland-protocols` directly. Layer-shell for bar/peek/hub/toasts/wallpaper; xdg-shell for dock/lock-screen popups; session-lock, idle, clipboard, foreign-toplevels, ext-workspace-v1 as `WaylandExtension`s; compositor-specific Niri backend via IPC socket (`niri msg`) where ext-workspace-v1 is unavailable.
5. **Services (replace Quickshell services):** Mpris via D-Bus (`org.mpris.MediaPlayer2`) or `playerctl` fallback; Pipewire/Pulse via `pactl`/`wpctl` subprocess (or libpulse); Notifications D-Bus server (`org.freedesktop.Notifications`); SystemTray via StatusNotifierItem D-Bus; Bluetooth via `bluetoothctl` subprocess parsing; calendar/notes/shelf/wallpaper as JSON file state.
6. **IPC:** Unix-socket command IPC (open/collapse/peek/lock/select-tab), mirroring `shell.qml` `IpcHandler`.
7. **Config/state:** TOML config via a small header-only parser (e.g. `toml11` or `cpptoml`); hot reload; persistent state in JSON under XDG dirs (keep existing paths so user data migrates unchanged).
8. **Branch:** `migration/cpp` (created by implementation agent; git is blocked in this planning environment).

---

## Risks

- Reproducing the exact QML visual fidelity (spring animations, marquee, visualizer, blur/shadow, glyph font rendering) in raw OpenGL ES is the largest risk. Mitigate by porting one component at a time against screenshot references from the QML build.
- Wayland layer-shell surface sizing: the QML version keeps a static surface height to avoid configure floods; the C++ port must commit stable sizes and only renegotiate on real geometry changes.
- Niri workspace integration relies on `niri msg` IPC socket path discovery; must handle socket-not-available gracefully.
- Drag-and-drop (text/uri-list) and Wayland drag-out proxy require data-device source/sink handling.
- D-Bus notification server must run even when the notifs tab is closed (daemonize or keep a persistent service object).

---

## Phase 0 — Prerequisites (implementation agent)

1. Create branch `migration/cpp` off `main`; do not push to main.
2. Confirm C++ toolchain + dev packages: `wayland-client`, `wayland-protocols`, `libegl1/gles`, `glm`, `nlohmann-json`, `toml11`, `spdlog`, `dbus`/`sd-bus`, `pango`, `cairo`, `freetype`, `fontconfig`, `ninja`/`make`.
3. Verify the QML build runs under Quickshell on Niri to capture reference screenshots of each state/tab (for visual regression comparison).

---

## Phase 1 — Foundation & build (lib/ + src/ skeleton)

1. `CMakeLists.txt`: project, C++20, find packages, link wayland-client/egl/gles/glm/nlohmann_json/toml11/spdlog/dbus/pango/cairo.
2. `lib/CMakeLists.txt` + `src/CMakeLists.txt`: mirror Noctalia's `lib/` (self-contained UI lib) / `src/` (shell app) split.
3. `core/application_identity`, `core/files/resource_paths`, logging (spdlog).
4. `MainLoop` + `PollSource` (epoll/poll) integrating Wayland fd, D-Bus fd, timers, inotify.
5. `WaylandConnection`: display, registry, globals (compositor, shm, seat, outputs/xdg-output, xdg-shell, viewporter, fractional-scale, text-input, cursor-shape, activation).
6. `WaylandExtension` framework; `CompositorPlatform` + `compositors::detect()` / `isNiri()`.
7. OpenGL ES context (EGL) + `RenderContext` + `RenderBackend` + `TextureManager`.
8. `Node` scene graph base, `InputArea`, `InputDispatcher`; frame-tick / redraw scheduling.
9. Build sanity check: empty window + clear color + wayland roundtrip.

Validation: `cmake -B build && cmake --build build` clean; binary starts, connects to Wayland, draws a frame, exits cleanly.

---

## Phase 2 — Surface & input infrastructure

1. `LayerSurface` wrapper for layer-shell surfaces (bar/peek/hub/toast/wallpaper/lock) with namespace, layer, zone, anchors, exclusive zone, margins, configure handling.
2. `ToplevelSurface` for dock/lock-screen top-level windows.
3. Popup support (`xdg_popup` parented to a layer surface via `PopupParentAttach` hook; `PopupKeyboardGrab`).
4. Output handling: mode/logical scale, transform, fractional scale via viewporter; `set_buffer_scale(1)`, render at preferred scale, `wp_viewport.set_destination()`.
5. Pointer/touch/keyboard input: seat capabilities, enter/leave/motion/button/axis/key; keymap via xkbcommon.
6. `Region`/blur region publishing for bar/dock/toast surfaces.
7. Animation manager: spring + numeric animations (mirror QML `SpringAnimation`/`NumberAnimation`); timer sources.

Validation: a layer-shell bar surface maps on an output, pointer moves over it, configure/resize handled without configure flood.

---

## Phase 3 — Theme, palette & primitive controls (lib/ui/)

1. `lib/ui/palette.h`, `lib/ui/style.h`: port `Theme.qml` glossy dark palette (obsidian/surface/rim/text/accent/playGreen/warn/glow/shadow, chip/card/slider colors, fonts Cantarell + FontAwesome/Tabler glyph registry).
2. Geometry constants: pillW/peekW/expandedW, pillH/peekH/expandedH, headerH, radii, spring/damping/mass, hoverGrace (220ms).
3. `GlyphRegistry`: curated aliases + `U+`/`0x` codepoints + Tabler names (port `iconForTab`, `batGlyph`).
4. Primitive controls: `Box` (rounded rect, border, per-corner radii), `Label` (Pango/Cairo text, cap-height vertical centering), `Button`, `Separator`, `Slider` (GlossySlider port), `Scrubber`, `DropArea`/drag handling, `ListView`/`VirtualListView`, `GridView`.
5. Image node: async load, PreserveAspectCrop, placeholder glyph fallback.
6. `NotchShape` custom draw node (flare + bottom-radius body).

Validation: unit-style render test for each primitive at 1080p; palette colors match `Theme.qml` hex values.

---

## Phase 4 — Shell state machine & top-level layout (src/shell/)

1. `Shell` application object owning state: `notchState` (0 collapsed / 1 peek / 2 expanded), `currentTab`, `lastOpenedTab`, `userSelected`, `dragOpened`, `dragOver`, wallpaper, Bluetooth power/devices, DND, toast, notification history.
2. State transitions: `peek()`, `open()`, `openShelf()`, `collapse()`, `lockSession()`, `selectTab(tab)`; collapse-grace timer (220ms); hover/tap/drop handlers on the container (zero-flicker hover, tap never blocks list drag).
3. Root surface: layer-shell Top namespace `notch`, static height, keyboardFocus on-demand, focusable, aboveWindows; size driven by state (pill/peek/expanded) with spring animation.
4. Background wallpaper layer (Background layer, crossfade with prev/next image, 600ms fade-out / 700ms fade-in + scale behavior).
5. Top bar (notch container) + header (`NotchXHeader`: primary tab row, "More" toggle, secondary tab row, date/time, battery readout + glyph, action pill pin/notes/close, system tray).
6. Tab loader: instantiate the selected tab view; lazy-load Monitor/Settings; keyboard shortcuts (Meta+letter, F12, Escape).
7. Toast layers (notification toast + volume/brightness toast), top-right overlay.

Validation: shell starts collapsed; hover→peek→open transitions animate; tabs switch; Escape/F12 toggle; toasts show and auto-hide.

---

## Phase 5 — Tab views (port each QML tab to C++ controls)

Port in this order: Home → Media → Shelf → Notes → Calendar → Clipboard → Audio → Timer → Network → Power → Bluetooth → Notifs → Apps → Wallpaper → Weather → System → Monitor → Settings.

Each tab: a `Panel`/`Widget` subclass implementing `create()`/`layout()`/`update()` lifecycle, using only `lib/ui/controls` plus shell-owned controls, no raw scene nodes (except `InputArea`).

Key logic to port per tab:
- Home: bento 5-column grid (clock/date, volume+mic+brightness sliders + floating sink/source selectors, notes list, bluetooth paired devices, workspaces grid + WS nav, 3x2 quick actions incl. caffeine/systemd-inhibit, mic mute, screenshot `grim -g "$(slurp)" | wl-copy`). Audio sink/source scan via `pactl -f json`; volume via `wpctl`; brightness via `brightnessctl`; `focusWorkspace` via `niri msg`.
- Media: Mpris player selection (smart active player: ignore WhatsApp/Telegram/Discord/Signal/Slack/Teams/Zoom stubs; prefer playing, then oldest first-seen), track title/artist/art, transport buttons, seek scrubber.
- Shelf: file drag-drop (`text/uri-list`), URI → local path canonicalization, dedupe, JSON persistence, drag-out (`text/uri-list`), open with `xdg-open`, delete.
- Notes: JSON/text file list, add/done toggle, open Notes tab.
- Calendar: week strip, today reminders, `openCalendarReminder`.
- Clipboard: history, paste.
- Audio/Timer/Network/Power/Bluetooth/Notifs/Apps/Wallpaper/Weather/System: mirror QML behavior; Bluetooth reuses shell's `bluetoothctl` parse loop (5s refresh); power via session-lock/logout (`uwsm stop` or compositor-native).
- Monitor: niri workspace/output info.

Validation: each tab renders, responds to input, and updates when underlying state changes (e.g. volume slider moves → `wpctl` called → toast shown).

---

## Phase 6 — Services & daemons

1. Mpris service: D-Bus `org.mpris.MediaPlayer2.*` name watching + `PropertiesChanged`; smart player selection.
2. Bluetooth service: `bluetoothctl` subprocess parse loop (POWER/PAIRED/ALL sections), power on/off, connect/disconnect, revision counter.
3. Audio/brightness service: `pactl`/`wpctl`/`brightnessctl` subprocess calls with debounce timers (40ms apply).
4. Notification server: D-Bus `org.freedesktop.Notifications`, history cap 100, DND, active toast, `pushNotification`/`dismissNotification`/`clearAllNotifications`.
5. Shelf/notes/calendar/wallpaper JSON state store (read/write, atomic write, dir creation).
6. SystemClock (minute precision).
7. Lock screen: layer-shell surface, full screen, unlock via session-lock release; `lockSession()` collapses then locks.
8. Dock: xdg-toplevel bottom center, macOS-style.

Validation: notifications arrive when notifs tab closed; bluetooth device list populates; volume/brightness change reflected; shelf persists across restart.

---

## Phase 7 — IPC, config & hot reload

1. IPC Unix-socket server: handlers `open`, `collapse`, `peek`, `lock`, `select-tab` (port `IpcHandler` target `notch`).
2. `ConfigService`: TOML schema, hot reload via inotify, `StateStore` for internal state (`state.toml` owner tables); overrides in `settings.toml`.
3. Settings GUI entries routed through group coalescing (mirror Noctalia settings registry).

Validation: `noctalia-cli`-style IPC command `open` expands the shell from a terminal; config change reloads without restart.

---

## Phase 8 — Polish, build config, validation

1. `meson`/`CMake` install rules, `.clang-format`, `.clang-tidy`, `justfile` dev commands mirroring Noctalia.
2. Run clang-tidy + clang-format; fix all warnings (`-Werror`).
3. Visual comparison: run QML build and C++ build side by side on Niri; screenshot each state/tab; verify parity.
4. Edge cases: no Mpris players, no Bluetooth adapter, no battery (sysfs fallback in header), no wallpaper set, empty shelf, zero-network, scale change/hotplug, compositor without layer-shell.

---

## Open questions (to resolve before/during implementation)

1. **Build system:** CMake (selected) vs meson (Noctalia's choice) — confirm CMake acceptable, or switch to meson for Noctalia parity.
2. **Mpris transport:** native D-Bus (`sd-bus`/`libdbus`) vs `playerctl` subprocess — D-Bus is more robust; confirm dependency availability.
3. **Glyph font:** bundle FontAwesome + Tabler TTFs and rasterize via Pango/Cairo, or use a glyph atlas texture — confirm font files available/licensed for bundling.
4. **Niri workspace integration:** `niri msg` IPC socket vs `ext-workspace-v1` — Niri may not implement ext-workspace-v1; plan on `niri msg` IPC with graceful fallback.
5. **TOML library:** vendor `toml11` (header-only) or add as dependency.

---

## Exit criteria (plan implementation-ready)

All phase task lists above are concrete enough that an implementation agent can start at Phase 0 and proceed sequentially without further design decisions, except the open questions above which should be confirmed at Phase 0/1. The plan does NOT include source edits; those are for the implementation agent after `plan_exit`.