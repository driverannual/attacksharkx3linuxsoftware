#!/usr/bin/env bash
# Build and export a standalone Attack Shark X3 Flatpak bundle (.flatpak)
# using org.flatpak.Builder (Flathub's official sandboxed builder).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
APP_ID="io.github.driverannual.attacksharkx3linuxsoftware"
RUNTIME_VER="51"
MANIFEST="$ROOT_DIR/packaging/flatpak/${APP_ID}.local.yml"
BUILD_DIR="$ROOT_DIR/target/flatpak-build"
REPO_DIR="$ROOT_DIR/target/flatpak-repo"
DIST_DIR="$ROOT_DIR/dist"
BUNDLE="$DIST_DIR/AttackSharkX3-x86_64.flatpak"

echo "==> Regenerating offline Cargo sources from Cargo.lock..."
python3 "$ROOT_DIR/scripts/generate-cargo-sources.py"

echo "==> Ensuring GNOME $RUNTIME_VER SDK, Rust extension, and org.flatpak.Builder are installed..."
flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install -y --user flathub \
    org.flatpak.Builder \
    "org.gnome.Platform//$RUNTIME_VER" \
    "org.gnome.Sdk//$RUNTIME_VER" \
    "org.freedesktop.Sdk.Extension.rust-stable//26.08" || true

mkdir -p "$DIST_DIR"

echo "==> Building Flatpak from local workspace..."
flatpak run --command=flatpak-builder org.flatpak.Builder \
    --force-clean \
    --user \
    --install-deps-from=flathub \
    --repo="$REPO_DIR" \
    "$BUILD_DIR" \
    "$MANIFEST"

echo "==> Running Flathub linter on built repository..."
flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo "$REPO_DIR" || true

echo "==> Exporting single-file bundle: $BUNDLE"
flatpak build-bundle "$REPO_DIR" "$BUNDLE" "$APP_ID"

echo "==> Done! Install locally with:"
echo "    flatpak install --user $BUNDLE"
echo "    flatpak run $APP_ID"
