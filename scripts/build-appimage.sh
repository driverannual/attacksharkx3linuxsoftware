#!/usr/bin/env bash
# Build a portable Attack Shark X3 AppImage (`dist/AttackSharkX3-<ver>-x86_64.AppImage`).
#
# By default, uses linuxdeploy + linuxdeploy-plugin-gtk (DEPLOY_GTK_VERSION=4) to
# bundle GTK4/libadwaita libraries cleanly. Pass `--system-gtk` to package with
# appimagetool alone (smaller binary, relies on host GTK4/libadwaita).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
APP_ID="io.github.driverannual.attacksharkx3linuxsoftware"
ARCH="$(uname -m)"
VERSION="$(grep -m1 '^version' "$ROOT_DIR/Cargo.toml" | sed -E 's/.*"([^"]+)".*/\1/')"

SYSTEM_GTK=0
if [[ "${1:-}" == "--system-gtk" ]]; then
    SYSTEM_GTK=1
fi

TOOLS_DIR="$ROOT_DIR/target/appimage-tools"
WORK_DIR="$ROOT_DIR/target/appimage"
APPDIR="$WORK_DIR/AppDir"
DIST_DIR="$ROOT_DIR/dist"
OUT_APPIMAGE="$DIST_DIR/AttackSharkX3-${VERSION}-${ARCH}.AppImage"

mkdir -p "$TOOLS_DIR" "$DIST_DIR"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" \
         "$APPDIR/usr/share/applications" \
         "$APPDIR/usr/share/metainfo" \
         "$APPDIR/usr/share/icons/hicolor" \
         "$APPDIR/usr/share/udev/rules.d"

echo "==> Building release binaries..."
cd "$ROOT_DIR"
cargo build --release --workspace

echo "==> Populating AppDir..."
install -Dm755 "target/release/attack-shark-x3-gui" "$APPDIR/usr/bin/attack-shark-x3-gui"
install -Dm755 "target/release/attack-shark-x3-cli" "$APPDIR/usr/bin/attack-shark-x3-cli"

install -Dm644 "assets/${APP_ID}.desktop" "$APPDIR/usr/share/applications/${APP_ID}.desktop"
install -Dm644 "assets/${APP_ID}.metainfo.xml" "$APPDIR/usr/share/metainfo/${APP_ID}.metainfo.xml"
install -Dm644 "assets/99-attack-shark-x3.rules" "$APPDIR/usr/share/udev/rules.d/99-attack-shark-x3.rules"

install -Dm644 "assets/icons/hicolor/scalable/apps/${APP_ID}.svg" \
    "$APPDIR/usr/share/icons/hicolor/scalable/apps/${APP_ID}.svg"
install -Dm644 "assets/icons/hicolor/scalable/apps/${APP_ID}-light.svg" \
    "$APPDIR/usr/share/icons/hicolor/scalable/apps/${APP_ID}-light.svg"
install -Dm644 "assets/icons/hicolor/symbolic/apps/${APP_ID}-symbolic.svg" \
    "$APPDIR/usr/share/icons/hicolor/symbolic/apps/${APP_ID}-symbolic.svg"

for sz in 16 24 32 48 64 128 256 512; do
    install -Dm644 "assets/icons/hicolor/${sz}x${sz}/apps/${APP_ID}.png" \
        "$APPDIR/usr/share/icons/hicolor/${sz}x${sz}/apps/${APP_ID}.png"
    install -Dm644 "assets/icons/hicolor/${sz}x${sz}/apps/${APP_ID}-light.png" \
        "$APPDIR/usr/share/icons/hicolor/${sz}x${sz}/apps/${APP_ID}-light.png"
done

# Top-level desktop file and icon required by AppImage spec
ln -sf "usr/share/applications/${APP_ID}.desktop" "$APPDIR/${APP_ID}.desktop"
ln -sf "usr/share/icons/hicolor/256x256/apps/${APP_ID}.png" "$APPDIR/${APP_ID}.png"
ln -sf "usr/share/icons/hicolor/256x256/apps/${APP_ID}.png" "$APPDIR/.DirIcon"

# Custom AppRun supporting both GUI (default) and CLI (`--cli ...`)
cat > "$APPDIR/AppRun" <<'EOF'
#!/usr/bin/env bash
set -e
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="$HERE/usr/bin:$PATH"
export XDG_DATA_DIRS="$HERE/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"

if [[ -d "$HERE/usr/lib" ]]; then
    export LD_LIBRARY_PATH="$HERE/usr/lib:${LD_LIBRARY_PATH:-}"
fi
if [[ -d "$HERE/usr/share/glib-2.0/schemas" ]]; then
    export GSETTINGS_SCHEMA_DIR="$HERE/usr/share/glib-2.0/schemas:${GSETTINGS_SCHEMA_DIR:-}"
fi

# Run bundled linuxdeploy gtk hook if present
for hook in "$HERE/apprun-hooks/"*.sh; do
    [[ -f "$hook" ]] && source "$hook"
done

if [[ "${1:-}" == "--cli" ]]; then
    shift
    exec "$HERE/usr/bin/attack-shark-x3-cli" "$@"
else
    exec "$HERE/usr/bin/attack-shark-x3-gui" "$@"
fi
EOF
chmod +x "$APPDIR/AppRun"

export APPIMAGE_EXTRACT_AND_RUN=1
export ARCH

if [[ "$SYSTEM_GTK" == "0" ]]; then
    LINUXDEPLOY="$TOOLS_DIR/linuxdeploy-${ARCH}.AppImage"
    GTK_PLUGIN="$TOOLS_DIR/linuxdeploy-plugin-gtk.sh"

    if [[ ! -x "$LINUXDEPLOY" ]]; then
        echo "==> Downloading linuxdeploy (${ARCH})..."
        curl -fSL -o "$LINUXDEPLOY" \
            "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-${ARCH}.AppImage"
        chmod +x "$LINUXDEPLOY"
    fi
    if [[ ! -x "$GTK_PLUGIN" ]]; then
        echo "==> Downloading linuxdeploy-plugin-gtk..."
        curl -fSL -o "$GTK_PLUGIN" \
            "https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh"
        chmod +x "$GTK_PLUGIN"
    fi

    echo "==> Bundling GTK4 + libadwaita dependencies and building AppImage..."
    export DEPLOY_GTK_VERSION=4
    export OUTPUT="$OUT_APPIMAGE"
    PATH="$TOOLS_DIR:$PATH" "$LINUXDEPLOY" \
        --appdir "$APPDIR" \
        --executable "$APPDIR/usr/bin/attack-shark-x3-gui" \
        --executable "$APPDIR/usr/bin/attack-shark-x3-cli" \
        --desktop-file "$APPDIR/usr/share/applications/${APP_ID}.desktop" \
        --icon-file "$APPDIR/usr/share/icons/hicolor/256x256/apps/${APP_ID}.png" \
        --plugin gtk \
        --output appimage
else
    APPIMAGETOOL="$TOOLS_DIR/appimagetool-${ARCH}.AppImage"
    if [[ ! -x "$APPIMAGETOOL" ]]; then
        echo "==> Downloading appimagetool (${ARCH})..."
        curl -fSL -o "$APPIMAGETOOL" \
            "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${ARCH}.AppImage"
        chmod +x "$APPIMAGETOOL"
    fi

    echo "==> Packaging AppImage with appimagetool (using host GTK4/libadwaita)..."
    "$APPIMAGETOOL" "$APPDIR" "$OUT_APPIMAGE"
fi

echo "==> Done! AppImage created at:"
echo "    $OUT_APPIMAGE"
echo ""
echo "Usage:"
echo "    chmod +x \"$OUT_APPIMAGE\""
echo "    \"$OUT_APPIMAGE\"           # Launch GUI"
echo "    \"$OUT_APPIMAGE\" --cli status  # Run bundled CLI"
