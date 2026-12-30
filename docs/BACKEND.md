# Backend & Architecture Documentation (Attack Shark X3 Linux Software)

This document describes the complete backend and desktop architecture of the **Attack Shark X3 Linux Software** workspace (`x3-core`, `x3-cli`, and `x3-gui`). For byte-level USB HID report layouts and checksum formulas, see [PROTOCOL.md](PROTOCOL.md). For archived legacy/unused code removed from upstream, see [LEGACY_ARCHIVE.md](LEGACY_ARCHIVE.md).

---

## 1. Workspace Overview

```text
.
├── crates/
│   ├── x3-core/    Pure Rust HID driver, protocol encoder/decoder, profile & macro models, JSON config
│   ├── x3-cli/     Scriptable headless CLI binary (`attack-shark-x3-cli`)
│   └── x3-gui/     GTK4 + libadwaita desktop app, system tray (`ksni`), XDG autostart (`attack-shark-x3-gui`)
├── assets/         App icons, SVG mouse illustrations, .desktop, AppStream metainfo, udev rules
├── docs/           PROTOCOL.md, BACKEND.md, LEGACY_ARCHIVE.md
├── packaging/      Arch PKGBUILD, Debian postinst, Fedora RPM spec
└── scripts/        Local installers and package builders
```

- **App ID:** `io.github.driverannual.attacksharkx3linuxsoftware`
- **License:** `GPL-3.0-or-later`
- **Config storage:** Single JSON file at `$XDG_CONFIG_HOME/attack-shark-x3/config.json` (defaults to `~/.config/attack-shark-x3/config.json`)

---

## 2. Core Driver (`crates/x3-core`)

`x3-core` has zero GUI dependencies and encapsulates all hardware communication, data models, validation, and configuration persistence.

### 2.1 USB HID Transport & Discovery (`device.rs`, `constants.rs`)
- **Supported PIDs (`VID 0x1D57`):**
  - Wired USB-C: `PID 0xFA61`
  - 2.4 GHz Wireless Receiver: `PID 0xFA60`
- **Linux `hidraw` Interface Matching:**
  - Feature interface (host -> mouse writes): Usage Page `0x000B`
  - Input monitor interface (mouse -> host events): Usage Page `0x000A`
- **`X3Device` Lifecycle:**
  1. `discover_devices()` enumerates connected Attack Shark X3 interfaces via `hidapi` (`linux-native` / `hidraw` backend).
  2. `X3Device::open()` prefers Wired USB if present, otherwise opens the 2.4 GHz receiver.
  3. On open, `X3Device` spawns a background `monitor_loop` thread polling Report `0x03` (`read_timeout` 100 ms).
  4. Incoming events update a shared `Arc<Mutex<LiveDeviceState>>` (battery percentage `10..=100%`, awake flag, external USB charging flag from `0x0010 / 0xFE00`, disconnected flag, last heartbeat timestamp, reported DPI stage) and signal `wireless_ack: Arc<AtomicBool>`.
  5. When `0x0010` (`DeviceEvent::ExternalCharging`) arrives over 2.4 GHz, `monitor_loop` sets `charging = true` and `awake = true`, pauses heartbeat staleness checks, and keeps the charging state across the single transient `0x4010` battery reading (`70%`) emitted on unplug until the stabilized level (~2 s later) arrives. As a zero-overhead fallback (for apps launched after an external charger was already plugged in), if `0x4010` telemetry is silent for 3 s while the passive mouse input HID interface (`UsagePage 0x0001 / Usage 0x0002`) reports sustained cursor/click activity for 3.5 s, `monitor_loop` infers external charging automatically and closes the input probe immediately.
  6. After 4 consecutive HID read errors, `monitor_loop` sets `disconnected = true` and exits cleanly so the GUI and tray daemon drop stale handles and reconnect automatically.
  7. `Drop` sets `stop_flag` and cleanly joins the monitor thread.
- **Reliable Packet Transmission:**
  - **Wired:** sends HID Feature report and sleeps `120 ms` (`200 ms` per macro chunk + `300 ms` settle).
  - **2.4 GHz Wireless:** checks awake state first (`X3Error::DeviceAsleep` if sleeping), clears `wireless_ack`, sends the Feature report, and waits up to `500 ms` for Report `0x03` event `0x5010` (`WirelessAck { acked: true }`), retrying up to `WIRELESS_MAX_RETRIES` (`10`) times before returning `X3Error::WirelessAckTimeout`.
- **Full Profile Sync (`apply_profile`):**
  1. Validates `MouseProfile` parameters.
  2. Optionally sends `Report 0x0C` sync preamble.
  3. Sends `Report 0x04` (DPI stages, LOD, Ripple Control, Angle Snapping, Motion Sync).
  4. Sends `Report 0x05` (Sleep / Deep Sleep timers and Key Debounce).
  5. Sends `Report 0x06` (Polling Rate `125`/`250`/`500`/`1000 Hz`).
  6. Sends `Report 0x08` (18-slot Button Map).
  7. Uploads `Report 0x09` (3 × 64-byte chunks) for every enabled macro currently bound to a physical button slot.

### 2.2 Packet Encoding & Checksums (`protocol.rs`)
- `checksum16(slice)` computes the 16-bit big-endian wrapping byte sum used across packets `0x04`, `0x05`, `0x08`, and `0x09`.
- Builders:
  - `build_sync_preamble()` -> 10 bytes (`0x0C`)
  - `build_dpi_sensor_report(profile)` -> 56 bytes (`0x04`)
  - `build_light_power_debounce_report(profile)` -> 15 bytes (`0x05`, fixed factory non-LED bytes since X3 has no body RGB LEDs)
  - `build_polling_rate_report(rate)` -> 9 bytes (`0x06`, interval ms + bitwise complement)
  - `build_button_map_report(profile)` -> 59 bytes (`0x08`, 18 × 3-byte slots; preserves reserved slots 4 and 8 as `[0x3C, 0x00, 0x00]`)
  - `build_macro_logical_report(slot_1based, macro_def)` -> 131 bytes (`0x09`, up to 46 events, long delays `> 1270 ms` emit auxiliary `[mult200, 0x03]` pairs)
  - `chunk_macro_report(logical, is_wireless)` -> `[[u8; 64]; 3]` (`chunk[1]` is `0x0C` on the final wireless chunk, `0x40` otherwise)
- Parser:
  - `parse_usb_input_report(report)` decodes Report `0x03` notifications into `DeviceEvent` (`ExternalCharging`, `DpiStageChanged`, `PollingRateChanged`, `WirelessStatus`, `WirelessAck`, `BatteryLevel`, `ProfileChanged`, `Unknown`).

### 2.3 Button Mapping & HID Keycodes (`button.rs`, `keycodes.rs`)
- `PhysicalButton` maps user-facing controls to 0-based indices in the 18-slot firmware table:
  - `LeftClick = 0`, `RightClick = 1`, `MiddleClick = 2`, `DpiButton = 3`, `SideForward = 6`, `SideBackward = 7`, `ScrollDown = 16`, `ScrollUp = 17`.
- `ButtonAction::to_wire_bytes(slot_index)` encodes mouse clicks, DPI controls, scroll/tilt, media/browser keys, keyboard shortcuts (`[0x11, modifiers, hid_key]`), and hardware macro bindings (`[0x12, 0x00, slot_index + 1]`).
- `ButtonAction::ui_presets()` exposes a static slice (`&'static [ButtonAction]`) with zero heap allocation per refresh.
- `keycodes.rs` maps USB HID Usage Page `0x07` scancodes (`A–Z`, `0–9`, `F1–F12`, navigation, numpad, modifiers `0xE0..0xE7`).

### 2.4 Profiles & Visual Macro Timeline Compiler (`profile.rs`)
- **`MouseProfile`** holds DPI stages (`50–26,000 DPI` in `50 DPI` steps), active DPI stage, polling rate, LOD (`1`/`2 mm`), Motion Sync, Ripple Control, Angle Snapping, key debounce (`4–50 ms` in `2 ms` steps), sleep (`0.5–30 min`), deep sleep (`1–60 min`), and 18 button slots.
- **Visual Timeline Macro Compiler (`compile_timeline_blocks`):**
  - Users compose macros from high-level `MacroBlock` items (`Delay`, `KeyFire { Tap | Down | Up }`, `LoopStart { FixedCount | WhileHeld | Toggle }`, `LoopEnd`).
  - If the entire timeline is wrapped in a single matching outer `LoopStart..LoopEnd`, the compiler maps it directly to native firmware `repeat_mode` / `repeat_count` without unrolling.
  - Inner `FixedCount` loops are unrolled into flat `MacroEvent` items (capped at `MAX_MACRO_EVENTS = 46`, flagging `MacroCompileInfo::exceeds_limit`).
  - Explicit `Delay` blocks replace the default `10 ms` post-key delay; consecutive delays sum together.
  - Unbalanced loops are detected and reported via `MacroCompileInfo::unmatched_loops`.
  - `MacroDefinition::ensure_timeline_from_legacy()` upgrades legacy pre-timeline flat-event macros when loading older configs.

### 2.5 Single-File Configuration & Multi-Profile Storage (`config.rs`)
- All profiles, macros, active profile index, and app preferences live inside one `AppConfig` struct serialized as pretty JSON (`~/.config/attack-shark-x3/config.json`) via atomic write-and-rename (`config.json.tmp` -> `config.json`).
- **No per-profile files are ever created:** exporting a backup (`AppConfig::save_to`) writes the complete `AppConfig` (including every profile and macro) into a single `.json` file, and importing (`AppConfig::load_from`) validates every profile in the bundle.
- Profile CRUD helpers:
  - `create_profile(name)` (rejects empty/case-insensitive duplicates)
  - `select_profile(idx)` (switches active profile and calls `sync_macros_with_active_profile()`)
  - `rename_profile(idx, new_name)`
  - `duplicate_profile(idx, copy_word)`
  - `delete_profile(idx)` (prevents deleting the last remaining profile and keeps `active_profile_index` valid)
- Macro binding helpers (`set_macro_enabled`, `set_macro_trigger`, `delete_macro`, `duplicate_macro`) keep per-profile button slots synchronized with macro toggle states.

---

## 3. Headless CLI (`crates/x3-cli`)

`attack-shark-x3-cli` provides scriptable access to `x3-core` (for Waybar, Polybar, Hyprland/Sway keybinds, or shell scripts):
- Subcommands: `status`, `battery [--raw] [--timeout N]`, `dpi`, `polling`, `sensor`, `debounce`, `sleep`, `button`, `apply [--full]`, `reset`.
- Global `--mode wired|wireless` override for selecting transport explicitly.

---

## 4. Desktop Application (`crates/x3-gui`)

Built with GTK4 (`0.11`) + libadwaita (`0.9`) and `ksni` (`0.3`, blocking D-Bus SNI client).

### 4.1 Dual-Process Architecture, Startup & Autostart (`main.rs`, `tray_daemon.rs`, `autostart.rs`)
- `attack-shark-x3-gui` is a single binary with two execution modes:
  - **Zero-GTK Tray Daemon (`--tray` / `--hidden`):** runs `tray_daemon::run()` without ever initializing GTK4, libadwaita, Pango, Cairo, Mesa, OpenGL, or Vulkan. Only `x3-core` (battery monitor + profile switching) and `ksni` (D-Bus `StatusNotifierItem`) are loaded in memory.
  - **On-Demand GUI Window (default / `--window`):** runs the single-instance `adw::Application` (`APP_ID = io.github.driverannual.attacksharkx3linuxsoftware`). When the user closes the window with `persist_in_tray == true`, the GTK4 process exits completely and returns 100% of GUI/GPU memory to the OS while the lightweight `--tray` daemon stays resident.
- **Wayland Foreground Activation:** clicking the tray icon or **Open** captures `ksni::current_xdg_activation_token()` (`xdg-activation-v1`) and forwards it via `XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID` (`win.set_startup_id`), raising the window cleanly to the foreground on KDE Plasma 6 Wayland and other compositors.
- **Local IPC (`$XDG_RUNTIME_DIR/attack-shark-x3-tray.sock`):** lightweight Unix domain socket enforces single-instance `--tray` and lets the GUI send `SYNC [dark|light]` (instant profile/theme/language updates) or `QUIT`.
- `autostart.rs` manages `$XDG_CONFIG_HOME/autostart/io.github.driverannual.attacksharkx3linuxsoftware.desktop` (`Exec="<bin_or_appimage>" --hidden`), launching directly into the zero-GTK tray daemon at login.

### 4.2 State & Hardware Change Diffing (`state.rs`, `window.rs`)
- `AppState` compares `config.active_profile()` and `config.macros` against `last_applied_profile` and `last_applied_macros`.
- App-only preferences (theme, language, autostart, tray persistence) save immediately and never trigger hardware writes.
- When hardware fields differ, the bottom floating `gtk4::Revealer` island (`Apply` / `Cancel`) slides up; clicking **Apply** saves locally and writes to the mouse on a background thread so GTK never blocks.
- **Non-Blocking Device Snapshots:** Both `tray_daemon.rs` and `AppState::snapshot()` inspect the HID device via `try_lock()` with a cached `DeviceSnapshot` fallback, so background wireless profile writes or HID reconnects never stall the tray event loop or the GTK4 main thread.
- A 1-second `glib::timeout_add_local` timer updates header status, disconnected/sleeping banners, `PowerPageHandles`, tray battery telemetry, and attempts automatic reconnect every 3 seconds when disconnected.

### 4.3 System Tray (`tray.rs`)
- Exposes a D-Bus `StatusNotifierItem` (`Category::Hardware`, `Status::Active`, `watcher_offline() -> true` for Plasma restarts).
- Automatic sandbox fallback: tries standard well-known D-Bus name registration first, then falls back to `disable_dbus_name(true)` if restricted.
- Right-click menu exposes live battery status, a **Profiles** submenu (`RadioGroup`) for instant profile switching (applies directly to hardware in a background thread and updates the GUI), **Open**, and **Quit**.
- Only keeps the currently active theme icon (light/dark 64×64 ARGB pixmap) decoded in memory.

### 4.4 UI Pages & Resource Hygiene (`pages/`, `i18n.rs`)
- **`performance.rs`**: Discrete 4-mark Hz slider (`125/250/500/1000 Hz`), LOD, debounce, sensor toggles, separated Active Speed card, and 8 DPI level rows.
- **`buttons.rs`**: Two-column layout with clamped theme-adaptive SVG mouse illustration (`whiteMouse.svg` / `blackMouse.svg`, `375×714` intrinsic size clamped to `250×475`) on the left and localized button mapping rows on the right. Disconnects `StyleManager` dark-mode signal on widget destroy.
- **`macros.rs`**: Combined **Macros & Profiles** page with top Profiles management (create, activate, rename dialog, right-click duplicate/delete, `?` interactive help popover) and bottom Macro Library + modal Visual Timeline Editor (`adw::Dialog` with drag-and-drop reordering and right-click context menus). All context popovers unparent cleanly on `connect_destroy`.
- **`power.rs`**: Live connection/battery gauge and Light/Deep Sleep spin rows.
- **`settings.rs`**: Autostart, tray persistence, theme, live EN/PT/ES/FR language switching, single-file JSON backup Export/Import, and About card with theme-adaptive logo (disconnects `StyleManager` signal on destroy).
- **`i18n.rs`**: Concise, jargon-free UX copy across English, Português, Español, and Français.

---

## 5. Packaging & Release Pipeline

Automated via [`.github/workflows/release.yml`](../.github/workflows/release.yml) on `v*` tag pushes and manual `workflow_dispatch`:
- **Arch / CachyOS (`.pkg.tar.zst`)**: `packaging/arch/PKGBUILD` + `attack-shark-x3.install`
- **Debian / Ubuntu (`.deb`)**: `cargo-deb` metadata in `crates/x3-gui/Cargo.toml` + `packaging/deb/postinst`
- **Fedora / DNF (`.rpm`)**: `packaging/rpm/attack-shark-x3.spec`
- **Portable AppImage (`.AppImage`)**: `scripts/build-appimage.sh`
- Includes `assets/70-attack-shark-x3.rules` (non-root `hidraw` udev permissions ordered before systemd `73-seat-late.rules`) and `SHA256SUMS.txt`.
