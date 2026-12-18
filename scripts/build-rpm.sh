#!/usr/bin/env bash
# Build an installable Fedora / DNF `.rpm` package (`dist/attack-shark-x3-*.rpm`).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
VERSION="$(grep -m1 '^version' "$ROOT_DIR/Cargo.toml" | sed -E 's/.*"([^"]+)".*/\1/')"
RPM_TOP="$ROOT_DIR/target/rpmbuild"
DIST_DIR="$ROOT_DIR/dist"

echo "==> Building release binaries..."
cd "$ROOT_DIR"
cargo build --release --workspace

rm -rf "$RPM_TOP"
mkdir -p "$RPM_TOP"/{BUILD,RPMS,SOURCES,SPECS,SRPMS} "$DIST_DIR"

echo "==> Packaging RPM (version $VERSION)..."
rpmbuild -bb \
    --define "_topdir $RPM_TOP" \
    --define "pkg_version $VERSION" \
    --define "src_dir $ROOT_DIR" \
    "$ROOT_DIR/packaging/rpm/attack-shark-x3.spec"

cp "$RPM_TOP"/RPMS/*/*.rpm "$DIST_DIR/"
echo "==> Done! Install on Fedora / DNF with:"
ls -1 "$DIST_DIR"/*.rpm | sed 's/^/    sudo dnf install /'
