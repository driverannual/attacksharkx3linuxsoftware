# Attack Shark X3 — Linux Software & Driver

> **Disclaimer:** This is an independent, community-developed open-source project licensed under **GNU GPL v3.0**. It is **not** affiliated with, endorsed by, or associated with Attack Shark or its parent company.

A native Linux driver, scriptable CLI, and **GTK4 + libadwaita** configuration app for the **Attack Shark X3** gaming mouse (**Wired USB `1D57:FA61`** and **2.4 GHz Wireless Dongle `1D57:FA60`**), written in pure Rust from the reverse-engineered USB HID protocol (documented in [docs/PROTOCOL.md](docs/PROTOCOL.md)).

<p align="center">
  <img src="assets/screenshots/screenshot.png" alt="Attack Shark X3 Linux Software GUI" width="820" />
</p>

---

## Features

### Desktop App (`attack-shark-x3-gui`)
- **System Tray Persistence:** Minimizes to the Linux system tray (`StatusNotifierItem` / AppIndicator) with a **live battery hover tooltip** (e.g. `Battery - 70%`) that updates automatically as battery status arrives. Can be enabled/disabled anytime in **Settings**.
- **Floating Unsaved-Changes Island (Smart Apply & Cancel):** Only appears at the bottom of the window when actual mouse hardware settings have changed, letting you **Apply** or **Cancel** changes with one click — changing app preferences like theme, language, or tray persistence never overwrites your mouse flash memory.
- **Performance:**
  - Up to **8 DPI stages** (`50–26,000 DPI` in `50 DPI` increments) + active stage selector
  - **Polling Rate:** `125 Hz`, `250 Hz`, `500 Hz`, `1000 Hz`
  - **PAW3395 Sensor Controls:** Lift-Off Distance (`1 mm` / `2 mm`), Motion Sync, Ripple Control, Angle Snapping
  - **Key Debounce:** `4–50 ms` (`2 ms` increments)
- **Buttons:** Remap physical buttons & scroll wheel to mouse actions, DPI controls, media keys, or hardware macros
- **Macros:** Dedicated **Macro Library & Visual Timeline Popup** tab right next to Buttons:
  - Per-macro **On/Off switch** to enable or disable hardware binding, plus **right-click to Duplicate** macros or timeline blocks
  - Clicking any macro opens a modal **Timeline Editor popup** with a mandatory top **Trigger Key** block, drag-and-drop **reorder handles**, searchable key picker, and **Delay**, **Key to Fire** (`Tap` / `Press` / `Release`), **Loop Start** (`Fixed Nx` / `While Held` / `Toggle`), and **Loop End** blocks compiled to `Report 0x09` (up to 46 hardware steps)
- **Power:**
  - Live connection status (Wired / 2.4 GHz / Sleeping) and battery level gauge (`10%–100%`)
  - **Sleep Timer** (`0.5–30.0 min`) and **Deep Sleep Timer** (`1–60 min`)
- **Settings & About:**
  - **Start on Login:** launches the app hidden in the system tray when you log in (creates/removes `~/.config/autostart/` entry)
  - Toggle **Persist in System Tray** on close
  - **Theme Selector:** `Follow System`, `Light`, or `Dark` with theme-adaptive app logo & window icon
  - **Multi-language UI (i18n):** Instant live switching between **English**, **Português**, **Español**, **Français**, or **Follow System** (covers both the app and the system tray)
  - **Backup & Restore:** Export all profiles, macros, and settings to a human-readable JSON file or import a saved JSON backup
  - Local JSON persistence at `~/.config/attack-shark-x3/config.json`

*(Note: RGB/LED controls are intentionally omitted because the Attack Shark X3 hardware does not have RGB LEDs.)*

### Headless CLI (`attack-shark-x3-cli`)
- Scriptable control for DPI, polling rate, LOD, sensor toggles, debounce, sleep timers, button remapping, and live battery queries (ideal for **Waybar**, **Polybar**, **Hyprland**, **Sway**, or `systemd`).

---

## Project Architecture

```text
.
├── Cargo.toml                         # Modular Cargo workspace
├── docs/
│   ├── PROTOCOL.md                    # Full reverse-engineered USB HID & BLE protocol spec
│   ├── BACKEND.md                     # Complete backend, driver, state, and GUI architecture docs
│   └── LEGACY_ARCHIVE.md              # Archived legacy/unused functions & hardware code reference
├── crates/
│   ├── x3-core/                       # Pure Rust protocol, hidraw transport, 2.4 GHz ACK, JSON config
│   ├── x3-cli/                        # Headless CLI binary (`attack-shark-x3-cli`)
│   └── x3-gui/                        # GTK4 + libadwaita GUI + System Tray (`attack-shark-x3-gui`)
│       └── src/
│           ├── main.rs                # Single-instance AdwApplication entry point
│           ├── i18n.rs                # English, Português, Español & Français translations
│           ├── window.rs              # 5-tab main window, smart Apply, adaptive icon, live i18n
│           ├── tray.rs                # StatusNotifierItem tray icon + localized battery tooltip
│           ├── state.rs               # Shared state & hardware change diffing
│           └── pages/
│               ├── performance.rs     # Sensor, polling rate, debounce & DPI stages
│               ├── buttons.rs         # Physical button & scroll remapping
│               ├── macros.rs          # Macro library & step editor
│               ├── power.rs           # Live battery gauge & sleep timers
│               └── settings.rs        # Tray toggle, theme, language, adaptive logo & About
├── assets/
│   ├── icons/hicolor/                                       # Adaptive light/dark SVG & PNG hicolor icons
│   ├── screenshots/                                         # App preview screenshots for README
│   ├── io.github.driverannual.attacksharkx3linuxsoftware.desktop
│   ├── io.github.driverannual.attacksharkx3linuxsoftware.metainfo.xml
│   └── 99-attack-shark-x3.rules                             # Non-root Linux udev rules (1D57:FA61 & 1D57:FA60)
├── packaging/
│   ├── arch/                                                # Arch/CachyOS PKGBUILD & pacman install hook
│   ├── deb/                                                 # Debian/Ubuntu postinst script
│   └── rpm/                                                 # Fedora/DNF RPM spec file
├── .github/workflows/
│   └── release.yml                                          # Automated DEB, RPM/DNF, Arch & AppImage Release CI
└── scripts/
    ├── install.sh                                           # Native build & install script
    ├── build-arch.sh                                        # Local Arch/CachyOS .pkg.tar.zst builder
    ├── build-rpm.sh                                         # Local Fedora/DNF .rpm builder
    └── build-appimage.sh                                    # Portable AppImage builder
```

---

## Prerequisites

### Arch Linux / CachyOS
```bash
sudo pacman -S rust gtk4 libadwaita pkgconf
```

### Fedora
```bash
sudo dnf install rust cargo gtk4-devel libadwaita-devel pkgconf-pkg-config
```

### Ubuntu / Debian
```bash
sudo apt install cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config
```

---

## Installation

Pre-built **`.pkg.tar.zst` (Arch/CachyOS)**, **`.deb` (Debian/Ubuntu)**, **`.rpm` (Fedora/DNF)**, and **`.AppImage`** packages are automatically built and attached to every [GitHub Release](https://github.com/driverannual/attacksharkx3linuxsoftware/releases).

### Arch Linux / CachyOS / EndeavourOS / Manjaro (`.pkg.tar.zst`)

Includes `udev` rules automatically (just unplug/replug your mouse or dongle after installing):

```bash
sudo pacman -U ./attack-shark-x3-*.pkg.tar.zst
```

### Debian / Ubuntu / Mint / Pop!_OS (`.deb`)

Includes `udev` rules automatically (just unplug/replug your mouse or dongle after installing):

```bash
sudo apt install ./attack-shark-x3_*.deb
```

### Fedora / RHEL / openSUSE (`dnf` / `.rpm`)

Includes `udev` rules automatically (just unplug/replug your mouse or dongle after installing):

```bash
sudo dnf install ./attack-shark-x3-*.rpm
```

### Native Build (`install.sh`)

Clone and run the installer script (compiles release binaries, installs to `~/.local/bin`, installs hicolor icons + `.desktop` + AppStream metadata, and configures `udev` rules):

```bash
git clone https://github.com/driverannual/attacksharkx3linuxsoftware.git
cd attacksharkx3linuxsoftware
./scripts/install.sh
```

Unplug and replug your mouse (or 2.4 GHz dongle) once after installing the `udev` rules, then launch:

```bash
attack-shark-x3-gui
```

### AppImage

Download the `.AppImage` from GitHub Releases or build it locally (bundles GTK4 + libadwaita via `linuxdeploy` + `linuxdeploy-plugin-gtk`, or pass `--system-gtk` for a lightweight bundle):

```bash
./scripts/build-appimage.sh
./dist/AttackSharkX3-0.2.0-x86_64.AppImage          # Launch GUI
./dist/AttackSharkX3-0.2.0-x86_64.AppImage --cli status
```

*(Note: For AppImage on Linux, make sure `assets/99-attack-shark-x3.rules` is installed to `/etc/udev/rules.d/` so your user has non-root access to `/dev/hidraw*`.)*

---

## CLI Usage Examples

```bash
# Show detected mouse & active profile
attack-shark-x3-cli status

# Print raw wireless battery percentage (great for Waybar/Polybar)
attack-shark-x3-cli battery --raw

# Configure DPI stage 2 to 1600 DPI and activate it
attack-shark-x3-cli dpi --stage 2 --value 1600 --activate

# Set polling rate to 1000 Hz
attack-shark-x3-cli polling 1000

# Enable Motion Sync and set 1 mm lift-off distance
attack-shark-x3-cli sensor --lod 1 --motion-sync true --ripple false --angle-snap false

# Set 4 ms click debounce
attack-shark-x3-cli debounce 4

# Push saved profile / Reset to factory defaults
attack-shark-x3-cli apply --full
attack-shark-x3-cli reset
```

---

## Development & Testing

```bash
# Run protocol & checksum unit tests
cargo test --workspace

# Run GUI directly without installing
cargo run -p x3-gui
```

---

## Author & License

- **Author:** [@driverannual](https://github.com/driverannual)
- **License:** [GNU General Public License v3.0](LICENSE)
