# Attack Shark X3 — Linux Driver, CLI & GTK4/libadwaita App

Native open-source Linux driver, scriptable CLI, and GNOME/libadwaita configuration app for the **Attack Shark X3** gaming mouse (Wired USB `1D57:FA61` and 2.4 GHz Wireless Dongle `1D57:FA60`), built in pure Rust using the reverse-engineered USB HID protocol.

## Architecture (Modular Cargo Workspace)

```text
Attack Shark X3 Linux Driver/
├── crates/
│   ├── x3-core/   # Zero-GUI hardware library: HID protocol, packets, checksums,
│   │              # button/keycode tables, hidraw transport, 2.4 GHz ACK, JSON config
│   ├── x3-cli/    # Headless CLI (`attack-shark-x3-cli`) for scripts / Waybar / systemd
│   └── x3-gui/    # Native GTK4 + libadwaita GUI (`attack-shark-x3-gui`)
├── assets/
│   ├── icons/hicolor/                   # Custom Attack Shark X3 SVG + PNG icons
│   ├── io.github.attackshark.X3.desktop # Desktop launcher entry
│   └── 99-attack-shark-x3.rules         # Non-root Linux udev rules
└── scripts/
    └── install.sh                       # One-step build & install script
```

### Supported Features
- **Wired USB (`1D57:FA61`)** and **2.4 GHz Wireless Dongle (`1D57:FA60`)** with automatic ACK retries (`0x5010`)
- **System Tray Persistence:** Minimizes to the Linux system tray (StatusNotifierItem / AppIndicator) with a live battery hover tooltip (e.g. `Battery - 70%`) that updates automatically (configurable in Settings)
- **Performance:** Up to 8 DPI stages (`50–26,000 DPI` in `50 DPI` steps), Polling Rate (`125 / 250 / 500 / 1000 Hz`), Lift-Off Distance (`1 mm` / `2 mm`), Motion Sync, Ripple Control, Angle Snapping, and Key Debounce (`4–50 ms`)
- **Buttons and Macros:** Physical button & scroll remapping + hardware macro editor (up to 46 steps, chunked `Report 0x09` upload)
- **Power:** Live 2.4 GHz battery percentage (`10%–100%`) & sleep/wake status, Sleep Timer (`0.5–30.0 min`), Deep Sleep Timer (`1–60 min`)
- **Settings & Appearance:** Follow System / Light / Dark theme switching with theme-adaptive logo, tray persistence toggle, and local config persistence (`~/.config/attack-shark-x3/config.json`)

> **Disclaimer:** This is an independent, community-developed open-source project licensed under **GPL-3.0**. It has no affiliation, endorsement, or relationship with Attack Shark or its parent company.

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

## Quick Install

```bash
./scripts/install.sh
```

Or build and run directly without installing:

```bash
# Install udev rules once for non-root access
sudo cp assets/99-attack-shark-x3.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger

# Run unit tests (protocol packet & checksum verification)
cargo test --workspace

# Launch the GTK4 + libadwaita app
cargo run --release -p x3-gui
```

---

## CLI Examples

```bash
# Show detected mouse & active profile
attack-shark-x3-cli status

# Live wireless battery percentage (great for Waybar/Polybar)
attack-shark-x3-cli battery --raw

# Set Stage 2 to 1600 DPI with green LED and activate it
attack-shark-x3-cli dpi --stage 2 --value 1600 --color '#00FF00' --activate

# Set polling rate to 1000 Hz
attack-shark-x3-cli polling 1000

# Enable Motion Sync and set 1 mm LOD
attack-shark-x3-cli sensor --lod 1 --motion-sync true --ripple false --angle-snap false

# Set 4 ms click debounce
attack-shark-x3-cli debounce 4

# Remap Side Forward to Ctrl+C
attack-shark-x3-cli button forward shortcut:ctrl+c

# Push saved profile to mouse / Reset to factory defaults
attack-shark-x3-cli apply --full
attack-shark-x3-cli reset
```
