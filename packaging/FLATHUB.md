# Flathub Submission Checklist

This repository is prepared to comply with the official [Flathub App Submission Guidelines](https://docs.flathub.org/docs/for-app-authors/submission).

## What Is Already Configured
- **Flathub-compliant App ID:** `io.github.driverannual.attacksharkx3linuxsoftware` (matches GitHub owner `@driverannual`)
- **AppStream MetaInfo:** `assets/io.github.driverannual.attacksharkx3linuxsoftware.metainfo.xml` (OARS content rating, branding colors, immutable screenshot URL, developer metadata, GPL-3.0-or-later license, and release notes)
- **Desktop Entry & Hicolor Icons:** `assets/io.github.driverannual.attacksharkx3linuxsoftware.desktop` and all SVG/PNG icon sizes under `assets/icons/hicolor/`
- **Flathub Manifest & Offline Cargo Sources:**
  - `packaging/flatpak/io.github.driverannual.attacksharkx3linuxsoftware.yml`
  - `packaging/flatpak/cargo-sources.json` (generated from `Cargo.lock` via `scripts/generate-cargo-sources.py`)
  - `packaging/flatpak/flathub.json`

## Steps to Submit to Flathub

1. **Make sure your GitHub repository is Public** so Flathub's build servers and `flatpak-builder-lint` can fetch the git tag and screenshot URL.
2. **Tag a release (e.g. `v0.1.0`) and update the commit SHA in the manifest:**
   ```fish
   git tag -a v0.1.0 -m "Release v0.1.0"
   git push origin v0.1.0
   git rev-parse v0.1.0
   ```
   Copy that 40-character SHA into `commit:` inside `packaging/flatpak/io.github.driverannual.attacksharkx3linuxsoftware.yml`, and run:
   ```fish
   python3 scripts/generate-cargo-sources.py
   ```
3. **Test building and linting locally with `org.flatpak.Builder`:**
   ```fish
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream assets/io.github.driverannual.attacksharkx3linuxsoftware.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.driverannual.attacksharkx3linuxsoftware.yml
   ./scripts/build-flatpak.sh
   ```
4. **Open the Flathub Pull Request:**
   - Fork [flathub/flathub](https://github.com/flathub/flathub) **without** copying only `master` (you need the `new-pr` branch).
   - Clone your fork and branch from `new-pr`:
     ```fish
     git clone --branch new-pr git@github.com:driverannual/flathub.git
     cd flathub
     git checkout -b io.github.driverannual.attacksharkx3linuxsoftware
     ```
   - Copy these 3 files into the root of that branch:
     - `packaging/flatpak/io.github.driverannual.attacksharkx3linuxsoftware.yml`
     - `packaging/flatpak/cargo-sources.json`
     - `packaging/flatpak/flathub.json`
   - Commit, push, and open a PR against `flathub/flathub` (`new-pr` branch).
   - In the PR description, note that `--device=all` is required for direct USB HID (`/dev/hidraw*`) communication with the Attack Shark X3 mouse (and `--talk-name=org.kde.StatusNotifierWatcher` is required for the system tray battery indicator).
