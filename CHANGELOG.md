# Changelog

All notable changes to **Attack Shark X3 Linux Software** are documented in this file.

## [0.2.1] - 2026-12-29

### Fixed
- **Systemd udev `uaccess` ACL ordering:** Renamed `99-attack-shark-x3.rules` to `70-attack-shark-x3.rules` across Arch (`.pkg.tar.zst`), Debian (`.deb`), Fedora (`.rpm`), AppImage, `scripts/install.sh`, and GitHub Releases so `TAG+="uaccess"` executes before systemd's `73-seat-late.rules` and grants non-root user ACL access to `/dev/hidraw*`.
- Updated `udevadm trigger` in package hooks and `scripts/install.sh` to match both `hidraw` and `usb` subsystems, and removed stale `/etc/udev/rules.d/99-attack-shark-x3.rules` during native installs.

---

## [0.2.0] - 2026-12-23

### Added
- **Multi-Profile Management (`Macros & Profiles` tab):** Create, activate, rename, duplicate, and delete named mouse profiles stored inside the single `config.json` and single backup export/import file (no per-profile files created).
- **Tray Right-Click Profile Switcher:** Switch active profiles directly from the system tray **Profiles** submenu with immediate hardware application and GUI sync.
- **Interactive Profiles Help (`?`):** Built-in step-by-step guide popover right in the Profiles section header.
- **Buttons Page Mouse Illustration:** New two-column Buttons tab layout featuring a crisp, theme-adaptive vector illustration of the Attack Shark X3 (`whiteMouse.svg` / `blackMouse.svg`) aligned with the localized button mapping list.
- **Discrete Response Speed (Hz) Slider:** Replaced the polling rate dropdown with a 4-stop slider (`125`, `250`, `500`, `1000 Hz`) and live numeric readout.
- **Public Backend & Legacy Docs:** Added [docs/BACKEND.md](docs/BACKEND.md) and [docs/LEGACY_ARCHIVE.md](docs/LEGACY_ARCHIVE.md).

### Improved & Performance
- **Zero-GTK Resident Tray Daemon (~78% Less RAM When Minimized):** Split the tray into a lightweight resident mode (`--tray` / `--hidden`) that runs only the battery monitor and profile switcher without loading GTK4/libadwaita/GPU stacks (~27 MiB RSS / ~3.6 MiB private RAM, 0.0% CPU vs ~120 MiB with the GUI open). Closing the window exits the GTK process completely.
- **Wayland Foreground Activation:** Clicking the system tray icon or **Open** now forwards `xdg-activation-v1` tokens (`ksni::current_xdg_activation_token()`), raising the window directly to the foreground on KDE Plasma 6 Wayland and other compositors.
- **Complete Non-Technical UX Writing Overhaul:** Rewrote all subtitles, descriptions, and button hints across English, Português, Español, and Français to be concise, single-line, and jargon-free, with a slightly wider default window (`1120×720`).
- **Auto-Apply Restored Backups:** Restoring a JSON backup now automatically applies settings to the mouse without requiring an extra Apply confirmation.
- **Upstream Code Cleanup:** Archived unused body RGB/LED structs, BLE GATT stubs, and legacy label helpers into `docs/LEGACY_ARCHIVE.md` while maintaining 100% wire and backup compatibility.

### Fixed
- Fixed `GtkPopover` parent leaks (`unparent()` on row destroy) and `StyleManager` signal handler accumulation across UI rebuilds.

---

## [0.1.2] - 2026-12-18

### Added
- **Start on Login (`autostart.rs`):** Launches automatically hidden in the system tray when logging into the desktop session via `~/.config/autostart/`.

---

## [0.1.1] - 2026-12-18

### Fixed
- Fixed `StatusNotifierItem` tray icon registration (with automatic sandbox D-Bus fallback), live battery tooltip, and automatic hardware reconnect every 3 seconds.
- Separated **Active DPI Stage** into its own card above the 8 DPI stage rows.

### Added
- Arch Linux / CachyOS (`.pkg.tar.zst`) automated package builds and faster Fedora RPM CI packaging.

---

## [0.1.0] - 2026-12-18

### Added
- Initial release of Attack Shark X3 Linux Software (`x3-core`, `x3-cli`, `x3-gui`).
- Full Wired USB-C (`1D57:FA61`) and 2.4 GHz wireless dongle (`1D57:FA60`) HID protocol support.
- Performance, Buttons, Visual Timeline Macros, Power, and Settings tabs with floating Apply/Cancel island.
- System tray persistence with live battery hover tooltip, JSON backup export/import, Light/Dark themes, and EN/PT/ES/FR translations.
