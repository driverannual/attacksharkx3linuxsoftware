#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
APP_ID="io.github.driverannual.attacksharkx3linuxsoftware"
RUNTIME_VER="51"
STAGE_DIR="$ROOT_DIR/target/flatpak-stage"
DIST_DIR="$ROOT_DIR/dist"
BUNDLE="$DIST_DIR/AttackSharkX3-x86_64.flatpak"

echo "==> Regenerating offline Cargo sources from Cargo.lock..."
python3 "$ROOT_DIR/scripts/generate-cargo-sources.py"

echo "==> Preparing clean sandbox-safe Flatpak staging directory..."
rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR" "$DIST_DIR"

git -C "$ROOT_DIR" archive --format=tar.gz -o "$STAGE_DIR/source.tar.gz" HEAD
cp "$ROOT_DIR/packaging/flatpak/cargo-sources.json" "$STAGE_DIR/cargo-sources.json"

cat > "$STAGE_DIR/${APP_ID}.yml" <<EOF
id: ${APP_ID}
runtime: org.gnome.Platform
runtime-version: '${RUNTIME_VER}'
sdk: org.gnome.Sdk
sdk-extensions:
  - org.freedesktop.Sdk.Extension.rust-stable
command: attack-shark-x3-gui

finish-args:
  - --share=ipc
  - --socket=fallback-x11
  - --socket=wayland
  - --device=all
  - --talk-name=org.kde.StatusNotifierWatcher

build-options:
  append-path: /usr/lib/sdk/rust-stable/bin
  env:
    CARGO_HOME: /run/build/attack-shark-x3/cargo

modules:
  - name: attack-shark-x3
    buildsystem: simple
    build-commands:
      - cargo --offline build --release --workspace
      - install -Dm755 target/release/attack-shark-x3-gui /app/bin/attack-shark-x3-gui
      - install -Dm755 target/release/attack-shark-x3-cli /app/bin/attack-shark-x3-cli
      - install -Dm644 assets/${APP_ID}.desktop /app/share/applications/${APP_ID}.desktop
      - install -Dm644 assets/${APP_ID}.metainfo.xml /app/share/metainfo/${APP_ID}.metainfo.xml
      - install -Dm644 assets/icons/hicolor/scalable/apps/${APP_ID}.svg /app/share/icons/hicolor/scalable/apps/${APP_ID}.svg
      - install -Dm644 assets/icons/hicolor/scalable/apps/${APP_ID}-light.svg /app/share/icons/hicolor/scalable/apps/${APP_ID}-light.svg
      - install -Dm644 assets/icons/hicolor/symbolic/apps/${APP_ID}-symbolic.svg /app/share/icons/hicolor/symbolic/apps/${APP_ID}-symbolic.svg
      - |
        for sz in 16 24 32 48 64 128 256 512; do
          install -Dm644 "assets/icons/hicolor/\${sz}x\${sz}/apps/${APP_ID}.png" \
            "/app/share/icons/hicolor/\${sz}x\${sz}/apps/${APP_ID}.png"
          install -Dm644 "assets/icons/hicolor/\${sz}x\${sz}/apps/${APP_ID}-light.png" \
            "/app/share/icons/hicolor/\${sz}x\${sz}/apps/${APP_ID}-light.png"
        done
    sources:
      - type: archive
        path: source.tar.gz
        strip-components: 0
      - cargo-sources.json
EOF

echo "==> Running Flathub sandboxed build & user install..."
cd "$STAGE_DIR"
flatpak run --command=flathub-build org.flatpak.Builder --install "${APP_ID}.yml"

echo "==> Running Flathub linter on built repository..."
flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo "$STAGE_DIR/repo" || true

echo "==> Exporting single-file bundle: $BUNDLE"
flatpak build-bundle "$STAGE_DIR/repo" "$BUNDLE" "$APP_ID"

echo "==> Done! Run with:"
echo "    flatpak run $APP_ID"
