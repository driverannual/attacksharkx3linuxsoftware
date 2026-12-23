# Attack Shark X3 — Linux Software & Driver

> **Disclaimer:** Independent, community-developed open-source project licensed under **GNU GPL v3.0**. Not affiliated with, endorsed by, or associated with Attack Shark or its parent company.

A native Linux driver, scriptable CLI, and **GTK4 + libadwaita** configuration app for the **Attack Shark X3** gaming mouse (**Wired USB `1D57:FA61`** and **2.4 GHz Wireless Dongle `1D57:FA60`**), written in pure Rust.

<p align="center">
  <img src="assets/screenshots/screenshot.png" alt="Attack Shark X3 Linux Software GUI" width="820" />
</p>

---

## Features

### Desktop App (`attack-shark-x3-gui`)
- **Ultra-Light System Tray Mode (~27 MiB RSS / ~3.6 MiB private RAM):** Closing the window exits the GTK4/GPU process completely and keeps only a zero-GTK resident tray daemon (`--tray`) running for live battery telemetry (`Battery - 90%`) and instant profile switching. Clicking the tray icon uses Wayland `xdg-activation-v1` to open the window directly in the foreground.
- **Performance:**
  - Discrete 4-step **Response Speed** slider (`125`, `250`, `500`, `1000 Hz`)
  - Up to **8 DPI levels** (`50–26,000 DPI`, `50 DPI` steps) with a dedicated **Active Speed** selector
  - **Lift-Off Height** (`1 mm` / `2 mm`), **Double-Click Protection** (`4–50 ms`), **Smooth Tracking** (Motion Sync), **Jitter Smoothing** (Ripple Control), and **Straight-Line Assist** (Angle Snapping)
- **Macros & Profiles:**
  - **Multi-Profile Management:** Create, activate, rename, duplicate, and delete named profiles — all stored in a single `config.json` (and included automatically in single-file backups) and switchable anytime via the **tray icon right-click menu** or the built-in `?` guide.
  - **Visual Timeline Macro Editor:** Per-macro On/Off switches, right-click Duplicate/Delete, pinned top **Trigger Button**, drag-and-drop reorderable blocks (**Pause**, **Key to Press**, **Start Loop**, **End Loop**), and searchable key picker compiled to hardware `Report 0x09` (up to 46 actions).
- **Power:** Live connection and battery status gauge plus **Light Sleep** (`0.5–30 min`) and **Deep Sleep** (`1–60 min`) timers.
- **Settings & Backup:**
  - **Start with System:** Auto-launches straight into the lightweight zero-GTK tray mode on login (`~/.config/autostart/`).
  - **Keep in System Tray**, **Appearance** (`Follow System`, `Light`, `Dark`), and live **Multi-Language UI** (**English**, **Português**, **Español**, **Français**).
  - **One-Click Backup & Restore:** Export all profiles, macros, and preferences to a single JSON file, or restore a backup and automatically apply it to the mouse.

### Headless CLI (`attack-shark-x3-cli`)
- Scriptable control for DPI, polling rate, lift-off distance, sensor toggles, debounce, sleep timers, button remapping, and live battery queries (great for **Waybar**, **Polybar**, **Hyprland**, **Sway**, or `systemd`).
- See the full command reference and usage guide in [**docs/CLI.md**](docs/CLI.md).

---

## Documentation

- [**CLI Reference (`docs/CLI.md`)**](docs/CLI.md) — Every supported CLI command, flag, button/action token, and Waybar scripting examples.
- [**Backend & Architecture (`docs/BACKEND.md`)**](docs/BACKEND.md) — Crate responsibilities, HID/2.4 GHz transport & ACK state machine, single-file JSON config, macro compiler, dual-process tray daemon, and packaging.
- [**USB HID Protocol (`docs/PROTOCOL.md`)**](docs/PROTOCOL.md) — Reverse-engineered packet layouts, report IDs, and checksum specs.
- [**Legacy Code Archive (`docs/LEGACY_ARCHIVE.md`)**](docs/LEGACY_ARCHIVE.md) — Archived legacy/unused code preserved for reference.
- [**Changelog (`CHANGELOG.md`)**](CHANGELOG.md) — Full version history.

---

## Project Structure

```text
.
├── Cargo.toml
├── CHANGELOG.md
├── docs/
│   ├── CLI.md
│   ├── BACKEND.md
│   ├── PROTOCOL.md
│   └── LEGACY_ARCHIVE.md
├── crates/
│   ├── x3-core/                       # Pure Rust HID protocol, hidraw transport, profiles, macros & JSON config
│   ├── x3-cli/                        # Headless CLI (`attack-shark-x3-cli`)
│   └── x3-gui/                        # GTK4 + libadwaita app & zero-GTK tray daemon (`attack-shark-x3-gui`)
│       └── src/
│           ├── main.rs                # Dual-mode entry point (--tray/--hidden vs GTK window)
│           ├── tray_daemon.rs         # Zero-GTK resident tray (battery monitor, profile switcher, Unix IPC)
│           ├── tray.rs                # StatusNotifierItem D-Bus service & Wayland activation token
│           ├── autostart.rs           # XDG autostart desktop entry manager
│           ├── i18n.rs                # EN, PT, ES & FR translations
│           ├── state.rs               # Shared state & hardware diffing
│           ├── window.rs              # 5-tab main window & floating Apply/Cancel bar
│           └── pages/
│               ├── performance.rs     # Hz slider, sensor controls, debounce & DPI levels
│               ├── buttons.rs         # Adaptive mouse SVG illustration & button remapping
│               ├── macros.rs          # Profiles manager (? help, rename/duplicate) & visual macro editor
│               ├── power.rs           # Live battery gauge & sleep timers
│               └── settings.rs        # Autostart, tray, theme, language, auto-apply backup & About
├── assets/
│   ├── icons/hicolor/                 # Adaptive light/dark SVG & PNG icons
│   ├── illustrations/                 # Theme-adaptive Attack Shark X3 vector SVGs
│   ├── screenshots/
│   ├── io.github.driverannual.attacksharkx3linuxsoftware.desktop
│   ├── io.github.driverannual.attacksharkx3linuxsoftware.metainfo.xml
│   └── 99-attack-shark-x3.rules
├── packaging/
│   ├── arch/                          # Arch/CachyOS PKGBUILD & install hook
│   ├── deb/                           # Debian/Ubuntu postinst
│   └── rpm/                           # Fedora/DNF RPM spec
├── .github/workflows/release.yml      # Automated Arch, DEB, RPM & AppImage Release CI
└── scripts/                           # install.sh, build-arch.sh, build-rpm.sh, build-appimage.sh
```

---

## Installation

Pre-built **`.pkg.tar.zst` (Arch/CachyOS)**, **`.deb` (Debian/Ubuntu)**, **`.rpm` (Fedora/DNF)**, and **`.AppImage`** packages are attached to every [GitHub Release](https://github.com/driverannual/attacksharkx3linuxsoftware/releases).

### Arch Linux / CachyOS / EndeavourOS / Manjaro (`.pkg.tar.zst`)
```bash
sudo pacman -U ./attack-shark-x3-*.pkg.tar.zst
```

### Debian / Ubuntu / Mint / Pop!_OS (`.deb`)
```bash
sudo apt install ./attack-shark-x3_*.deb
```

### Fedora / RHEL / openSUSE (`dnf` / `.rpm`)
```bash
sudo dnf install ./attack-shark-x3-*.rpm
```

*(Unplug and replug your mouse or 2.4 GHz dongle once after installing so the bundled `udev` rules take effect.)*

### Portable AppImage
```bash
./scripts/build-appimage.sh
./dist/AttackSharkX3-0.2.0-x86_64.AppImage
./dist/AttackSharkX3-0.2.0-x86_64.AppImage --cli status
```

*(For AppImage, copy `assets/99-attack-shark-x3.rules` to `/etc/udev/rules.d/` for non-root `/dev/hidraw*` access.)*

### Build from Source

Prerequisites:
- **Arch / CachyOS:** `sudo pacman -S rust gtk4 libadwaita pkgconf`
- **Fedora:** `sudo dnf install rust cargo gtk4-devel libadwaita-devel pkgconf-pkg-config`
- **Ubuntu / Debian:** `sudo apt install cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config`

```bash
git clone https://github.com/driverannual/attacksharkx3linuxsoftware.git
cd attacksharkx3linuxsoftware
./scripts/install.sh
```

---

## CLI Examples

Quick preview (see [**docs/CLI.md**](docs/CLI.md) for all commands, options, and button/action names):

```bash
attack-shark-x3-cli status
attack-shark-x3-cli battery --raw
attack-shark-x3-cli dpi --stage 2 --value 1600 --activate
attack-shark-x3-cli polling 1000
attack-shark-x3-cli sensor --lod 1 --motion-sync true --ripple false --angle-snap false
attack-shark-x3-cli debounce 4
attack-shark-x3-cli button forward play-pause
attack-shark-x3-cli apply --full
attack-shark-x3-cli reset
```

---

## Development & Testing

```bash
cargo test --workspace
cargo run -p x3-gui
```

---

## Author & License

- **Author:** [@driverannual](https://github.com/driverannual)
- **License:** [GNU General Public License v3.0](LICENSE)
