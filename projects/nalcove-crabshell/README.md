# nalcove-crabshell

Material Design 3 dynamic notch shell for Niri/Wayland, ported to Rust/Crabshell.

## Quick Install

```sh
git clone <repo> nalcove-crabshell
cd nalcove-crabshell
./install.sh
```

The script detects your distro (Arch/CachyOS, Fedora, Debian/Ubuntu), installs
build/runtime deps, compiles the release binary, and optionally wires Niri autostart.

### Manual build

```sh
cargo build --release
install -Dm755 target/release/nalcove-crabshell ~/.local/bin/nalcove-crabshell
```

Niri autostart (`~/.config/niri/config.kdl`):

```kdl
spawn-at-startup "nalcove-crabshell"
```

## Dependencies

### Required (build + core runtime)
- Rust toolchain (`cargo`, `rustup`)
- Wayland + xkbcommon + Vulkan headers, PAM dev headers
- PipeWire + WirePlumber, NetworkManager, BlueZ (`bluetoothctl`), `wl-clipboard`, `brightnessctl`

### Optional (per feature)
- Night light: `wlsunset` / `hyprsunset`
- DDC/CI brightness: `ddcutil`
- Wallpaper: `swww`, `swaybg`
- Clipboard history: `cliphist`
- Screenshots/OCR: `grim`, `slurp`, `tesseract`, `wl-copy`
