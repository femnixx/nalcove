#!/usr/bin/env bash
set -euo pipefail

# Colors
RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; BLUE='\033[0;34m'; NC='\033[0m'
info() { echo -e "${BLUE}[*]${NC} $*"; }
ok()   { echo -e "${GREEN}[+]${NC} $*"; }
warn() { echo -e "${YELLOW}[!]${NC} $*"; }
err()  { echo -e "${RED}[x]${NC} $*"; }

ask() {
    # ask "prompt" default Y|N -> sets REPLY
    local prompt="$1" default="${2:-Y}"
    local hint
    if [[ "$default" == "Y" ]]; then hint="[Y/n]"; else hint="[y/N]"; fi
    read -r -p "$prompt $hint " REPLY
    REPLY="${REPLY:-$default}"
}

# Detect distro / package manager
PKG=""
AUR=""
if command -v pacman >/dev/null 2>&1; then
    PKG="pacman"
    if command -v paru >/dev/null 2>&1; then AUR="paru"
    elif command -v yay >/dev/null 2>&1; then AUR="yay"
    fi
elif command -v dnf >/dev/null 2>&1; then
    PKG="dnf"
elif command -v apt >/dev/null 2>&1; then
    PKG="apt"
else
    err "Unsupported package manager (need pacman/dnf/apt)."
    exit 1
fi
info "Detected package manager: $PKG ${AUR:+(AUR: $AUR)}"

install_pkgs() {
    # install_pkgs pkg1 pkg2 ... (best effort, warns on failure)
    case "$PKG" in
        pacman)
            sudo pacman -S --needed --noconfirm "$@" 2>&1 | tail -5 || warn "Some packages failed: $*"
            ;;
        dnf)
            sudo dnf install -y "$@" 2>&1 | tail -5 || warn "Some packages failed: $*"
            ;;
        apt)
            sudo apt update -qq && sudo apt install -y "$@" 2>&1 | tail -5 || warn "Some packages failed: $*"
            ;;
    esac
}

install_aur() {
    if [[ -z "$AUR" ]]; then
        warn "No AUR helper found; skipping AUR packages: $*"
        return
    fi
    $AUR -S --needed --noconfirm "$@" 2>&1 | tail -5 || warn "Some AUR packages failed: $*"
}

# 1. Required build & core runtime
ask "Install required build & core runtime dependencies?" Y
if [[ "$REPLY" =~ ^[Yy]$ ]]; then
    case "$PKG" in
        pacman)
            install_pkgs rustup cargo base-devel wayland libxkbcommon vulkan-headers pam pipewire wireplumber networkmanager bluez bluez-utils wl-clipboard brightnessctl
            ;;
        dnf)
            install_pkgs rustup cargo gcc make wayland-devel libxkbcommon-devel vulkan-headers pam-devel pipewire wireplumber NetworkManager bluez bluez-tools wl-clipboard brightnessctl
            ;;
        apt)
            install_pkgs rustup cargo build-essential libwayland-dev libxkbcommon-dev libvulkan-dev libpam0g-dev pipewire wireplumber network-manager bluez wl-clipboard brightnessctl
            ;;
    esac
    # ensure rustup toolchain
    if ! command -v cargo >/dev/null 2>&1; then
        info "Installing Rust via rustup..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        # shellcheck disable=SC1091
        source "$HOME/.cargo/env" 2>/dev/null || true
    fi
    ok "Required dependencies installed."
fi

# 2. Optional feature tools
ask "Install optional feature tools (night light, DDC/CI, wallpaper, clipboard history)?" Y
if [[ "$REPLY" =~ ^[Yy]$ ]]; then
    ask "  - Night light (wlsunset/hyprsunset)?" Y
    if [[ "$REPLY" =~ ^[Yy]$ ]]; then
        case "$PKG" in
            pacman) install_pkgs wlsunset hyprsunset 2>/dev/null || install_aur wlsunset hyprsunset ;;
            dnf) install_pkgs wlsunset hyprsunset 2>/dev/null || warn "wlsunset/hyprsunset not in repos" ;;
            apt) install_pkgs wlsunset 2>/dev/null || warn "wlsunset not in repos" ;;
        esac
    fi
    ask "  - DDC/CI brightness (ddcutil)?" Y
    if [[ "$REPLY" =~ ^[Yy]$ ]]; then
        install_pkgs ddcutil
    fi
    ask "  - Wallpaper (swww) & clipboard history (cliphist)?" Y
    if [[ "$REPLY" =~ ^[Yy]$ ]]; then
        case "$PKG" in
            pacman) install_pkgs swww cliphist grim slurp tesseract ;;
            dnf) install_pkgs grim slurp tesseract 2>/dev/null; install_aur swww cliphist 2>/dev/null || warn "swww/cliphist may need manual install" ;;
            apt) install_pkgs grim slurp tesseract-ocr 2>/dev/null; warn "swww/cliphist may need manual install on Debian" ;;
        esac
    fi
    ok "Optional tools processed."
fi

# 3. Compile & install binary
ask "Compile nalcove-crabshell in release mode and install binary?" Y
if [[ "$REPLY" =~ ^[Yy]$ ]]; then
    cargo build --release
    BIN="target/release/nalcove-crabshell"
    if [[ ! -x "$BIN" ]]; then
        err "Build failed: $BIN not found."
        exit 1
    fi
    ask "Install to ~/.local/bin (default) or /usr/local/bin?" Y
    # default local
    read -r -p "  Choose [1] ~/.local/bin  [2] /usr/local/bin (default 1): " CHOICE
    CHOICE="${CHOICE:-1}"
    if [[ "$CHOICE" == "2" ]]; then
        sudo install -Dm755 "$BIN" /usr/local/bin/nalcove-crabshell
        ok "Installed to /usr/local/bin/nalcove-crabshell"
    else
        mkdir -p "$HOME/.local/bin"
        install -Dm755 "$BIN" "$HOME/.local/bin/nalcove-crabshell"
        ok "Installed to $HOME/.local/bin/nalcove-crabshell"
        # ensure PATH
        case ":$PATH:" in
            *":$HOME/.local/bin:"*) ;;
            *)
                warn "$HOME/.local/bin is not on PATH. Add to your shell rc:"
                echo '  export PATH="$HOME/.local/bin:$PATH"'
                ;;
        esac
    fi
fi

# 4. Optional Niri autostart
ask "Add nalcove-crabshell to Niri autostart (spawn-at-startup)?" N
if [[ "$REPLY" =~ ^[Yy]$ ]]; then
    CFG="$HOME/.config/niri/config.kdl"
    if [[ -f "$CFG" ]]; then
        if grep -q "nalcove-crabshell" "$CFG"; then
            info "Already present in $CFG"
        else
            cp "$CFG" "$CFG.bak"
            printf '\nspawn-at-startup "nalcove-crabshell"\n' >> "$CFG"
            ok "Appended spawn-at-startup to $CFG (backup: $CFG.bak)"
        fi
    else
        warn "$CFG not found; skipping autostart integration."
    fi
fi

# 5. Launch now
ask "Launch nalcove-crabshell now in background?" Y
if [[ "$REPLY" =~ ^[Yy]$ ]]; then
    nohup nalcove-crabshell >/tmp/nalcove-crabshell.log 2>&1 &
    ok "Launched (logs: /tmp/nalcove-crabshell.log)"
fi

ok "Setup complete."
