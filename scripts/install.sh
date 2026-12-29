#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
APP_ID="io.github.driverannual.attacksharkx3linuxsoftware"

PREFIX="${PREFIX:-$HOME/.local}"
BIN_DIR="$PREFIX/bin"
APP_DIR="$PREFIX/share/applications"
METAINFO_DIR="$PREFIX/share/metainfo"
ICON_DIR="$PREFIX/share/icons/hicolor"

echo "==> Building release binaries..."
cd "$ROOT_DIR"
cargo build --release --workspace

echo "==> Installing binaries to $BIN_DIR..."
install -Dm755 "target/release/attack-shark-x3-cli" "$BIN_DIR/attack-shark-x3-cli"
install -Dm755 "target/release/attack-shark-x3-gui" "$BIN_DIR/attack-shark-x3-gui"

echo "==> Installing desktop entry & AppStream metadata..."
rm -f "$APP_DIR/io.github.attackshark.X3.desktop"
install -Dm644 "assets/$APP_ID.desktop" "$APP_DIR/$APP_ID.desktop"
install -Dm644 "assets/$APP_ID.metainfo.xml" "$METAINFO_DIR/$APP_ID.metainfo.xml"

echo "==> Installing hicolor icons to $ICON_DIR..."
install -Dm644 "assets/icons/hicolor/scalable/apps/$APP_ID.svg" \
    "$ICON_DIR/scalable/apps/$APP_ID.svg"
install -Dm644 "assets/icons/hicolor/scalable/apps/$APP_ID-light.svg" \
    "$ICON_DIR/scalable/apps/$APP_ID-light.svg"
install -Dm644 "assets/icons/hicolor/symbolic/apps/$APP_ID-symbolic.svg" \
    "$ICON_DIR/symbolic/apps/$APP_ID-symbolic.svg"

for sz in 16 24 32 48 64 128 256 512; do
    install -Dm644 "assets/icons/hicolor/${sz}x${sz}/apps/$APP_ID.png" \
        "$ICON_DIR/${sz}x${sz}/apps/$APP_ID.png"
    install -Dm644 "assets/icons/hicolor/${sz}x${sz}/apps/$APP_ID-light.png" \
        "$ICON_DIR/${sz}x${sz}/apps/$APP_ID-light.png"
done

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$ICON_DIR" || true
fi

if [[ "${SKIP_UDEV:-0}" != "1" ]]; then
    echo "==> Installing udev rules (requires sudo)..."
    sudo rm -f "/etc/udev/rules.d/99-attack-shark-x3.rules"
    sudo install -Dm644 "assets/70-attack-shark-x3.rules" \
        "/etc/udev/rules.d/70-attack-shark-x3.rules"
    sudo udevadm control --reload-rules
    sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb
fi

echo "==> Done! Unplug and replug your Attack Shark X3 (or 2.4 GHz dongle), then run:"
echo "    attack-shark-x3-gui"
echo "    attack-shark-x3-cli status"
