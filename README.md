# nalcove-crabshell

[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](https://www.rust-lang.org/)
[![Wayland](https://img.shields.io/badge/Wayland-Niri-blue.svg)](https://niri-wm.github.io/)
[![Material Design 3](https://img.shields.io/badge/Material_Design_3-M3-purple.svg)](https://m3.material.io/)
[![RAM](https://img.shields.io/badge/RAM-~68_MiB-green.svg)](#performance)

> Alcove meets NotchX for Niri & Wayland — a native Rust dynamic notch and all-in-one desktop productivity hub built with Crabshell and Material Design 3.

<!-- Hero demo video / screenshot showcase -->
<p align="center">
  <video src="assets/demo.mp4" controls width="800"></video>
</p>
<!-- Add hero demo GIF/MP4 & tab screenshots here -->

## Performance

Verified in `btop`: **~68 MiB RAM**, **<1% idle CPU**, zero Electron/web bloat. Native Rust + Crabshell Wayland layer-shell, single-threaded event loop, repaint-on-change discipline.

## Three-State Notch & Gestures

- **Shrunken `Pill`** — interactive scroll-wheel / two-finger right-click carousel cycling through **Media** (`"Nothing playing"` fallback), **Live Weather**, and **Time & Date** with directional slide transitions.
- **`Peek` Strip** — hover preview bar with a **Pin-Lock toggle** that keeps Peek anchored without collapsing back to Pill.
- **Drag-and-Drop Auto-Expand** — hovering any dragged file over the collapsed notch automatically expands directly into the **Shelf** dropzone.
- **Noctalia-Style Wayland Lockscreen (`ext-session-lock-v1`)** — native PAM authentication, live MPRIS controls, and session power actions inheriting the active theme and opacity.

## Modules (18 Tabs)

### Core & Productivity
| Tab | Capabilities |
|---|---|
| **Home** | Overview, quick toggles, live sliders, workspaces |
| **Media** | MPRIS player, album art, lyrics |
| **Shelf** | Persistent file staging dropzone |
| **Notes** | Quick scratchpad |
| **Calendar** | Month view + daily reminders |
| **Timer** | Pomodoro focus timer + 7-day vertical analytics chart |
| **Apps** | Keyboard-navigable launcher |

### Audio, Display & Hardware
| Tab | Capabilities |
|---|---|
| **Audio** | Independent global + per-application PipeWire stream volume & routing |
| **Monitor** | Interactive drag-and-drop Niri multi-display arranger, resolution/refresh/scale/orientation + `ddcutil` external brightness |
| **Network** | NetworkManager Wi-Fi scanner + PSK & Enterprise auth |
| **Bluetooth** | BlueZ device pairing & power |
| **Power** | Battery health/rate, performance profiles, confirmed session controls + Lockscreen trigger |
| **System** | Live CPU/RAM/thermal telemetry |
| **Weather** | Live forecast & °C/°F support |

### Customization & Utilities
| Tab | Capabilities |
|---|---|
| **Wallpaper** | Live preview grid with spring-pop selection |
| **Clipboard** | `cliphist` history search |
| **Notifications** | Grouped alert center |
| **Settings** | M3 HCT theme engine, named presets (Nord, Catppuccin, …), custom accent picker, dynamic wallpaper chroma extraction, `notch_opacity`, system-wide Wayland Night Light gamma, modular tab toggles |

## Installation

### Interactive (recommended)

```sh
git clone <repo> nalcove-crabshell
cd nalcove-crabshell
./install.sh
```

Auto-detects Arch/CachyOS, Fedora, Debian/Ubuntu. Prompts for build/core deps, optional feature tools, compile & install, Niri autostart, and launch.

### Manual

```sh
cargo build --release
install -Dm755 target/release/nalcove-crabshell ~/.local/bin/nalcove-crabshell
```

### Dependencies

**Required:** `cargo`/`rustup`, Wayland + xkbcommon + Vulkan + PAM dev headers, PipeWire + WirePlumber, NetworkManager, BlueZ (`bluetoothctl`), `wl-clipboard`, `brightnessctl`.

**Optional:** `wlsunset`/`hyprsunset` (night light), `ddcutil` (DDC/CI), `swww`/`swaybg` (wallpaper), `cliphist` (clipboard history), `grim`/`slurp`/`tesseract`/`wl-copy` (screenshots/OCR).

## Niri Setup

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

## Built on Crabshell

nalcove-crabshell uses Crabshell's native services instead of shell-scraping:
`cx.per_output`, `cx.audio`, `cx.mpris`, `cx.tray`, `cx.upower`, `cx.network`,
`cx.bluetooth`, `cx.notifications`, `cx.brightness`, `cx.system_stats`,
`cx.clipboard`, `cx.desktop_entries`, `cx.session_lock`, `cx.pam`, `cx.ipc_toggle`,
`cx.lazy_window`, `cx.popover`, `cx.json_file`, `cx.interval`, `cx.after`.

## Credits


Design inspiration: **Crabshell**, **Alcove** (macOS), **NotchX** (Windows), **Noctalia** / **end-4**.

## IPC Commands

```sh
crabshell ipc notch toggle
crabshell ipc notch peek
crabshell ipc notch expand
crabshell ipc notch collapse
crabshell ipc notch tab <TabName>
crabshell ipc notch pin
crabshell ipc lock on|off|toggle
```
