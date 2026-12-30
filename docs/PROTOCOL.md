# Attack Shark X3: USB HID & BLE Protocol Specification

Reverse-engineered directly from `X3.exe`, `hiddriver_1.dll` (`hiddriver_2.dll`), `Hook.dll`, and `res/MS/MS_1/ms_1_page.xml` for building a native Linux driver/GUI in **Rust + GTK4 + libadwaita**.

---

## 1. Device Identification & Transport Channels

| Connection Mode | VID | PID | Transport | Notes |
|---|---|---|---|---|
| **Wired USB** | `0x1D57` | `0xFA61` | USB HID Feature + Input reports | Handled by `hiddriver_2.dll` |
| **2.4 GHz Dongle** | `0x1D57` | `0xFA60` | USB HID Feature + Input reports | Handled by `hiddriver_1.dll`; requires ACK (`0x5010`) |
| **Bluetooth LE** | `0x045E` | `0x0040` | BLE GATT (`0xFEE3` write, `0xFEE4` notify) | Polling rate (`0x06`) not supported |

### USB HID Collections (Wired & 2.4 GHz)
From `hiddriver_1.dll` (`OpenMatchingHidDevice` @ `0x10001d70`):

1. **Configuration Channel (Feature Reports: Host → Mouse)**
   - **Usage Page:** `0x000B`, **Usage:** `0x0000`
   - Uses `HIDIOCSFEATURE` / `hidapi::HidDevice::send_feature_report(&buf)` (Windows `HidD_SetFeature`).
2. **Monitor / Event Channel (Input Reports: Mouse → Host)**
   - **Usage Page:** `0x000A`, **Usage:** `0x0000`
   - Uses `read()` / `hidapi::HidDevice::read_timeout(&mut buf, ms)`.
   - Delivers **Report ID `0x03`** notifications (battery level, sleep/wake, active DPI stage, wireless command ACKs).

### Linux `udev` Rules (Non-Root Access)
Create `/etc/udev/rules.d/70-attack-shark-x3.rules` (must sort before systemd's `73-seat-late.rules` so `TAG+="uaccess"` grants the user ACL):
```udev
# Attack Shark X3 (Wired USB & 2.4 GHz Wireless Dongle)
KERNEL=="hidraw*", ATTRS{idVendor}=="1d57", ATTRS{idProduct}=="fa61", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTRS{idVendor}=="1d57", ATTRS{idProduct}=="fa61", MODE="0660", TAG+="uaccess"
KERNEL=="hidraw*", ATTRS{idVendor}=="1d57", ATTRS{idProduct}=="fa60", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTRS{idVendor}=="1d57", ATTRS{idProduct}=="fa60", MODE="0660", TAG+="uaccess"
```
Reload with `sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb`.

> **Rust `hidapi` tip:** When using the `hidapi` crate on Linux, prefer the `linux-native` (hidraw) backend so `device_info.usage_page()` and `device_info.usage()` are populated directly from the HID report descriptor, allowing you to open the `usage_page == 0x000B` path for `send_feature_report` and the `usage_page == 0x000A` path for reading `0x03` notifications.

---

## 2. Checksum Formula

Reports `0x04`, `0x05`, `0x08`, and `0x09` all use the exact same **16-bit big-endian additive checksum** over the payload starting at byte index `3`:

```rust
fn checksum16(payload: &[u8]) -> [u8; 2] {
    let sum: u16 = payload.iter().fold(0u16, |acc, &b| acc.wrapping_add(b as u16));
    sum.to_be_bytes()
}
```

---

## 3. Host → Mouse Packets (HID Feature Reports / BLE `0xFEE3`)

### 3.1 Report `0x0C`: Full Profile Sync Preamble (10 bytes)
Sent once before pushing a full profile reset/sync:
```text
Offset  Value   Description
0       0x0C    Report ID
1       0x0A    Length (10)
2       0x01    Fixed
3       0xFE    Fixed
4       0x01    Fixed
5       0xFE    Fixed
6..9    0x00    Zero padding
```

### 3.2 Report `0x04`: DPI, Sensor Settings & DPI Colors (56 bytes)
```text
Offset  Size  Description
0       1     Report ID = 0x04
1       1     Length = 0x38 (56)
2       1     Fixed = 0x01
3       1     Lift-Off Distance (LOD): 0 = 1 mm, 1 = 2 mm
4       1     Ripple Control: 0 = Off, 1 = On
5       1     Enabled DPI stage bitmask (bit i = stage i+1 enabled; default 0x3F = stages 1..6)
6       1     Angle Snapping: 0 = Off, 1 = On
7       1     Motion Sync: 0 = Off, 1 = On
8..15   8     DPI stage 1..8 raw value LOW byte:  raw = (dpi / 50) - 1  (0 if stage disabled)
16..23  8     DPI stage 1..8 raw value HIGH byte: raw >> 8              (0 if stage disabled)
24      1     Active DPI stage (1-based: 1..8)
25..48  24    DPI stage 1..8 indicator RGB colors (8 x [R, G, B])
49      1     Fixed = 0x01
50..51  2     Big-endian checksum16(buf[3..50])
52..55  4     Zero padding
```
- **DPI Range:** `50` to `26,000` DPI in `50` DPI increments (`step = 1..520`, `raw = step - 1 = 0..519`).
- **Default 6 stages:** `800` (Red), `1600` (Green, active), `2400` (Blue), `3200` (Yellow), `5000` (Cyan), `26000` (Magenta).

### 3.3 Report `0x05`: Lighting, Sleep Timers & Key Debounce (15 bytes)
```text
Offset  Size  Description
0       1     Report ID = 0x05
1       1     Length = 0x0F (15)
2       1     Fixed = 0x01
3       1     (light_mode << 4) & 0xFF
                0 = Off, 1 = Static, 2 = Breathing, 3 = Neon,
                4 = Color Breathing, 5 = Color Static, 6 = Mixed Breathing
4       1     (deep_sleep_min & 0xF0) | ((9 - breath_speed) & 0x0F)
                deep_sleep_min: 1..60 (minutes; default 10)
                breath_speed:   4..8  (default 6 -> wire nibble 3)
5       1     ((deep_sleep_min & 0x0F) << 4) | brightness_nibble
                brightness: 1..8 when light_mode is 1 (Static) or 9; otherwise 0x08
6       1     Light color R (0..255)
7       1     Light color G (0..255)
8       1     Light color B (0..255)
9       1     Sleep timer (1..60 -> 0.5 .. 30.0 minutes, step 0.5 min; default 1 = 30s)
10      1     Key debounce step (2..25 -> 4 .. 50 ms, debounce_ms = step * 2; default 4 = 8 ms)
11..12  2     Big-endian checksum16(buf[3..11])
13..14  2     Zero padding
```

### 3.4 Report `0x06`: Polling Rate (9 bytes, USB & 2.4 GHz only)
```text
Offset  Size  Description
0       1     Report ID = 0x06
1       1     Length = 0x09 (9)
2       1     Fixed = 0x01
3       1     Polling interval (ms):
                0x08 = 125 Hz
                0x04 = 250 Hz
                0x02 = 500 Hz
                0x01 = 1000 Hz (default)
4       1     Bitwise NOT of byte 3 (~byte[3]: 0xF7, 0xFB, 0xFD, 0xFE)
5..8    4     Zero padding
```

### 3.5 Report `0x08`: Button Remapping (59 bytes)
```text
Offset  Size  Description
0       1     Report ID = 0x08
1       1     Length = 0x3B (59)
2       1     Fixed = 0x01
3..56   54    18 button slots x 3 bytes [b0, b1, b2]
57..58  2     Big-endian checksum16(buf[3..57])
```

#### Physical Attack Shark X3 Button Slots
| Slot Index (0-based) | Physical Button | Default Wire Bytes `[b0, b1, b2]` |
|---|---|---|
| `0` | Left Click | `[0x02, 0x00, 0x00]` |
| `1` | Right Click | `[0x03, 0x00, 0x00]` |
| `2` | Middle Click (Wheel) | `[0x04, 0x00, 0x00]` |
| `6` | Side Button Forward (X2) | `[0x06, 0x00, 0x00]` |
| `7` | Side Button Backward (X1) | `[0x05, 0x00, 0x00]` |
| `3` | (Hidden/Bottom DPI) | `[0x0D, 0x00, 0x00]` (DPI Cycle) |
| `16` | Scroll Down | `[0x0A, 0x00, 0x00]` |
| `17` | Scroll Up | `[0x09, 0x00, 0x00]` |

#### Key Action Wire Encodings (see `src/x3_defaults.c` for all 63 entries)
- **Disabled:** `[0x01, 0x00, 0x00]`
- **Mouse Buttons:** Left=`0x02`, Right=`0x03`, Middle=`0x04`, Back=`0x05`, Forward=`0x06`, DoubleClick=`0x07`, Fire=`0x08`, ScrollUp=`0x09`, ScrollDown=`0x0A`, TiltLeft=`0x0B`, TiltRight=`0x0C`
- **DPI Controls:** Cycle=`0x0D`, Up=`0x0E`, Down=`0x0F`, Sniper/EasyAim=`[0x10, 0x00, 0x03]`
- **Custom Keyboard Shortcut:** `[0x11, modifier_mask, usb_hid_usage_id]`
  - `modifier_mask`: `0x01`=Ctrl, `0x02`=Shift, `0x04`=Alt, `0x08`=Super/Win
  - `usb_hid_usage_id`: Standard USB HID Keyboard Usage Page `0x07` keycode (full table in `src/hook.c`)
- **Macro:** `[0x12, 0x00, slot_index + 1]` (1-based slot index)
- **Media:** Player=`0x15`, Prev=`0x16`, Next=`0x17`, Play/Pause=`0x18`, Stop=`0x19`, Mute=`0x1A`, VolUp=`0x1B`, VolDown=`0x1C`

### 3.6 Report `0x09`: Macro Upload (131 bytes logical / 3×64 bytes USB)
First construct the 131-byte logical packet:
```text
Offset    Size  Description
0         1     Report ID = 0x09
1         1     Logical length = 0x83 (131)
2         1     1-based button slot index (1..18)
3         1     macro_type
4..6      3     repeat_mode (repeated 3 times)
7         1     repeat_count (min 1)
8..27     20    Reserved (0x00)
28        1     Total encoded event pairs (event_count + extra_long_delay_pairs)
29..128   100   Up to 50 encoded event pairs [flags_delay, hid_key]
129..130  2     Big-endian checksum16(buf[3..129])
```
- **Event pair encoding:**
  - `ticks = round(delay_ms / 10.0)` (10 ms units, `delay_ms` clamped `>= 1`)
  - `byte0 = (ticks as u8) | (if is_down { 0x01 } else { 0x81 })`
  - `byte1 = usb_hid_usage_id`
  - If `delay_ms > 1270`: emit key event with `rem = delay_ms % 200`, followed by extra pair `[delay_ms / 200, 0x03]`.
- **USB Chunking (Wired & 2.4 GHz):** Split `buf[3..131]` (128 bytes) into 3×64-byte feature reports:
  - `pkt[0] = 0x09`
  - `pkt[1] = 0x40` (for 2.4 GHz wireless chunk `2`, set `pkt[1] = 0x0C`)
  - `pkt[2] = button_slot_1based`
  - `pkt[3] = chunk_index` (`0`, `1`, `2`)
  - `pkt[4..64] = payload[chunk_index * 60 ..]` (zero-padded on chunk 2)
  - Delay `200 ms` between wired chunks (`1000 ms` between wireless chunks).

---

## 4. Mouse → Host Notifications (Input Report `0x03` / BLE `0xFEE4`)

- **USB Input Report (`UsagePage 0x000A`):**
  - `report[0] == 0x03`
  - `event_id   = u16::from_le_bytes([report[1], report[2]])`
  - `event_data = u16::from_le_bytes([report[3], report[4]])`
- **BLE GATT Notify (`0xFEE4`):**
  - `event_id   = u16::from_le_bytes([data[0], data[1]])`
  - `event_data = u16::from_le_bytes([data[2], data[3]])`

| `event_id` | Meaning | `event_data` Decoding |
|---|---|---|
| `0x0010` | External USB charging (2.4 GHz) | `0xFE00` indicates the mouse was plugged into an external USB charger while still active over the 2.4 GHz dongle. `0x4010` heartbeats pause while charging and resume when unplugged. |
| `0x1000` | Active DPI stage changed | `1..=8` (1-based stage index) |
| `0x2000` | Polling rate changed | `1..=8` |
| `0x4010` | Wireless heartbeat & battery | Low byte: `0` = sleeping, non-zero = awake.<br>High byte: `1..=10` → **battery `% = high_byte * 10`** (`10%..100%`).<br>If no heartbeat arrives for 6 s (while not externally charging), mouse is asleep/disconnected.<br>Note: the very first `0x4010` packet after waking or unplugging an external charger briefly reports a stale `0x07` (`70%`) before reporting the true battery level ~2 s later. |
| `0x5010` | 2.4 GHz command ACK | Low byte == `0x00` confirms last feature report was received by the mouse. |
| `0x6000` | Battery level update | `1..=10` → **battery `% = event_data * 10`** |
| `0x7000` | Lighting mode changed | `0..=7` |
| `0x8000` | Profile changed | `1..=5` |

---

## 5. Important 2.4 GHz Wireless Behavior for Your Rust Driver

1. **No direct settings read-back:** The Windows software does **not** call `GetFeature` to read settings back from the mouse. It stores profiles locally on disk (`Data/ms_1/pro.data`) and pushes settings to the mouse via `SetFeature`. Keep a local config file (e.g. `~/.config/attack-shark-x3/config.toml` or JSON) in your Rust app!
2. **Wireless ACK, Sleep & External Charging handling:** Over the 2.4 GHz dongle (`1D57:FA60`), keep a background thread reading Input Report `0x03` from `UsagePage 0x000A`:
   - Track battery percentage and awake/sleep state from `0x4010` heartbeats.
   - Treat `0x0010` with `event_data == 0xFE00` as external USB charging (mouse stays active over 2.4 GHz, heartbeats pause until unplugged, and heartbeat staleness should not mark the mouse asleep).
   - Discard the single transient first `0x4010` battery reading after waking from sleep or unplugging an external charger, waiting for the stabilized sample ~2 s later.
   - Before sending a feature report over 2.4 GHz, clear an `ack` atomic flag, send via `send_feature_report`, and wait up to 500 ms (retrying up to 10 times) for an `0x5010` (`lo == 0`) ACK.
   - Wait ~500 ms between successive feature reports so the mouse MCU finishes writing to flash.
