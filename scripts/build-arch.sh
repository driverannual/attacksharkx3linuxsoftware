#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
VERSION="$(grep -m1 '^version' "$ROOT_DIR/Cargo.toml" | sed -E 's/.*"([^"]+)".*/\1/')"
WORK_DIR="$ROOT_DIR/target/arch-build"
DIST_DIR="$ROOT_DIR/dist"

rm -rf "$WORK_DIR"
mkdir -p "$WORK_DIR" "$DIST_DIR"

echo "==> Staging Arch Linux source archive (v$VERSION)..."
git -C "$ROOT_DIR" archive \
    --format=tar.gz \
    --prefix="attacksharkx3linuxsoftware-${VERSION}/" \
    -o "$WORK_DIR/attack-shark-x3-${VERSION}.tar.gz" \
    HEAD

cp "$ROOT_DIR/packaging/arch/PKGBUILD" "$WORK_DIR/PKGBUILD"
cp "$ROOT_DIR/packaging/arch/attack-shark-x3.install" "$WORK_DIR/attack-shark-x3.install"
sed -i "s/^pkgver=.*/pkgver=${VERSION}/" "$WORK_DIR/PKGBUILD"
sed -i "s|^source=.*|source=(\"attack-shark-x3-${VERSION}.tar.gz\")|" "$WORK_DIR/PKGBUILD"

echo "==> Building .pkg.tar.zst with makepkg..."
if [[ "$(id -u)" -eq 0 ]]; then
    if ! id -u builder >/dev/null 2>&1; then
        useradd -m builder
    fi
    TMP_BUILD="/tmp/attack-shark-x3-arch-build"
    rm -rf "$TMP_BUILD"
    cp -a "$WORK_DIR" "$TMP_BUILD"
    chown -R builder:builder "$TMP_BUILD"
    su - builder -c "cd '$TMP_BUILD' && makepkg -f --noconfirm"
    cp "$TMP_BUILD"/*.pkg.tar.zst "$DIST_DIR/"
    rm -rf "$TMP_BUILD"
else
    (cd "$WORK_DIR" && makepkg -f --noconfirm)
    cp "$WORK_DIR"/*.pkg.tar.zst "$DIST_DIR/"
fi

echo "==> Done! Install on Arch / CachyOS / Manjaro with:"
ls -1 "$DIST_DIR"/*.pkg.tar.zst | sed 's/^/    sudo pacman -U /'
