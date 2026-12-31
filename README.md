# nalcove-crabshell

[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](https://www.rust-lang.org/)
[![Wayland](https://img.shields.io/badge/Wayland-Niri-blue.svg)](https://niri-wm.github.io/niri/)
[![Material Design 3](https://img.shields.io/badge/Material_Design_3-M3-purple.svg)](https://m3.material.io/)
[![UI](https://img.shields.io/badge/UI-Crabshell-red.svg)](#)
[![RAM](https://img.shields.io/badge/RAM-~68_MiB-green.svg)](#performance)

> **Alcove meets NotchX for Niri & Wayland.** A native Rust dynamic notch and all-in-one desktop productivity hub — built on [Crabshell](https://github.com/w0x7y/crabshell) and styled with Material Design 3.

<p align="center">
  <video src="assets/demo.mp4" controls width="800"></video>
</p>

---

## What is this?

`nalcove-crabshell` is a dynamic island-style notch that lives at the top of your screen, plus an 18-tab productivity hub that expands out of it. It replaces shell-scraping with Crabshell's native services (`cx.mpris`, `cx.audio`, `cx.bluetooth`, `cx.session_lock`, …), renders with a CPU-only skia pipeline at **~68 MiB RAM and <1% idle CPU**, and repaints only on change.

## Performance

Verified in `btop`: **~68 MiB RAM**, **<1% idle CPU**, zero Electron/web bloat.

- Native Rust + Crabshell Wayland layer-shell
- Single-threaded event loop, repaint-on-change discipline
- CPU-only rendering (tiny-skia), no GPU shader dependency

## The Notch

### Three states

| State | What it does |
|---|---|
| **Pill** (collapsed) | Interactive scroll-wheel / two-finger right-click carousel cycling through **Media** (with `"Nothing playing"` fallback), **Live Weather**, and **Time & Date** — with directional slide transitions. Shows album-art thumbnail, track title, and a live audio visualizer while playing. |
| **Peek** (hover) | Hover preview bar: header row + 2-column body (media left, calendar right). Includes a **Pin-Lock toggle** that keeps Peek anchored without collapsing back to Pill. |
| **Expanded hub** | The full 18-tab productivity hub (below). |

### Gestures & interactions

- **Hover-to-peek** with grace period; click toggles states.
- **Drag-and-drop auto-expand** — hover any dragged file over the collapsed notch and it expands directly into the **Shelf** dropzone.
- **Concave "vampire ears"** SDF notch shape with square top and rounded bottom.
- **Multi-monitor** — one overlay panel per output via `cx.per_output`, with shared open/peek state so hovering one output never collapses another's.
- Pointer input restricted to the drawn notch bounds (`mask_content`) — everything else passes through.

## Lockscreen

A **Noctalia-style Wayland lockscreen** over `ext-session-lock-v1`:

- Full-screen exclusive surface on every output
- Native **PAM authentication** (`cx.pam`)
- Live **MPRIS media controls** on the lock (toggleable)
- Session **power actions** (shutdown / reboot / suspend) with confirmation
- Inherits the active theme — including wallpaper-derived palette — plus `notch_opacity` and lock-module toggles, all reacting live while locked

## The Hub — 18 tabs

### Core & Productivity

| Tab | Capabilities |
|---|---|
| **Home** | Overview dashboard, quick toggles, live sliders, Niri workspaces |
| **Media** | MPRIS player control, album art, lyrics; dynamic player list (players discovered after startup are detected) |
| **Shelf** | Persistent file staging dropzone. Reference-only model: items are file paths persisted to a JSON manifest (`~/.local/share/nalcove-shelf.json`), shared with the tray so both stay in sync without copying files |
| **Notes** | Quick scratchpad |
| **Calendar** | Month view + daily reminders |
| **Timer** | Pomodoro focus timer + 7-day vertical analytics chart |
| **Apps** | Keyboard-navigable application launcher |

### Audio, Display & Hardware

| Tab | Capabilities |
|---|---|
| **Audio** | Independent global + per-application PipeWire stream volume & output routing |
| **Monitor** | Interactive drag-and-drop Niri multi-display arranger; resolution / refresh / scale / orientation; `ddcutil` external-monitor brightness |
| **Network** | NetworkManager Wi-Fi scanner with PSK **and** Enterprise (802.1X) auth |
| **Bluetooth** | BlueZ device pairing, connect/disconnect, scanning, adapter power & rfkill |
| **Power** | Battery health & charge rate, performance profiles, confirmed session controls, lockscreen trigger |
| **System** | Live CPU / RAM / thermal telemetry |
| **Weather** | Live forecast with °C/°F support |

### Customization & Utilities

| Tab | Capabilities |
|---|---|
| **Wallpaper** | Live preview grid with spring-pop selection |
| **Clipboard** | `cliphist` history with search |
| **Notifications** | Grouped alert center |
| **Settings** | M3 **HCT theme engine**, named presets (Nord, Catppuccin, …), custom accent picker, dynamic **wallpaper chroma extraction**, `notch_opacity`, system-wide Wayland Night Light gamma, reduce-motion & high-contrast toggles, modular per-tab visibility toggles |

## Satellite surfaces

Optional, per-output surfaces mounted behind Settings flags:

- **OSD overlay** — speaker/mic volume & mute notifications
- **Control center** — detached satellite surface sharing the global theme
- **Launcher** and **wallpaper strip** satellites (scaffold)

## IPC

Script the shell from anywhere:

```sh
crabshell ipc notch toggle           # toggle peek/expanded state
crabshell ipc notch peek             # force the peek state open
crabshell ipc notch expand           # expand into the full hub
crabshell ipc notch collapse         # close back to the pill
crabshell ipc notch tab <TabName>    # expand and switch to a tab
crabshell ipc notch pin              # toggle the pin lock
crabshell ipc lock on|off|toggle     # lockscreen control
```

## Built on Crabshell

nalcove-crabshell uses Crabshell's native services instead of shell-scraping:
`cx.per_output`, `cx.audio`, `cx.mpris`, `cx.tray`, `cx.upower`, `cx.network`,
`cx.bluetooth`, `cx.notifications`, `cx.brightness`, `cx.system_stats`,
`cx.clipboard`, `cx.desktop_entries`, `cx.session_lock`, `cx.pam`,
`cx.ipc_toggle`, `cx.lazy_window`, `cx.popover`, `cx.json_file`, `cx.interval`, `cx.after`.

## Installation

### Interactive (recommended)

```sh
git clone <repo> nalcove-crabshell
cd nalcove-crabshell
./install.sh
```

`install.sh` auto-detects Arch/CachyOS, Fedora, and Debian/Ubuntu, then prompts for build/core dependencies, optional feature tools, compile & install, Niri autostart, and launch.

### Manual

```sh
cargo build --release
install -Dm755 target/release/nalcove-crabshell ~/.local/bin/nalcove-crabshell
```

### Dependencies

**Required:** `cargo`/`rustup`, Wayland + xkbcommon + Vulkan + PAM dev headers, PipeWire + WirePlumber, NetworkManager, BlueZ (`bluetoothctl`), `wl-clipboard`, `brightnessctl`.

**Optional:** `wlsunset`/`hyprsunset` (night light), `ddcutil` (DDC/CI brightness), `swww`/`swaybg` (wallpaper), `cliphist` (clipboard history), `grim`/`slurp`/`tesseract`/`wl-copy` (screenshots/OCR).

## Niri setup

`~/.config/niri/config.kdl`:

```kdl
spawn-at-startup "nalcove-crabshell"
```

Example keybinds:

```kdl
binds {
    Mod+Space { spawn "nalcove-crabshell"; }
}
```

## Development

- `cargo build --release` — build the binary
- `cargo test` — runs the color-discipline regression guard (UI source must use the theme palette, not legacy globals or hardcoded colors)

## Credits

Design inspiration: **Crabshell**, **Alcove** (macOS), **NotchX** (Windows), **Noctalia** / **end-4**.

## Image-to-UI Replication Rules
- When given a reference UI image, replicate its layout structure, proportions, and hierarchy in Rust using `crabshell` (`crabshell-ui` / `crabshell-reactive`)—never generate HTML/CSS or external frameworks.
- Map all colors, corner radii, fonts, and spacing to existing tokens in `src/theme.rs` and `src/globals.rs` (do not hardcode hex colors from the reference image).
- Reuse existing icons, assets, and Niri/system state hooks already in `src/` so the new component matches the rest of `nalcove`.
