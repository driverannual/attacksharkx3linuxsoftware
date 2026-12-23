# Legacy & Archived Code Reference

This archive documents functions, structs, constants, and protocol helpers that were previously part of the codebase and later removed from upstream to keep the compiled binaries lean and aligned with the actual **Attack Shark X3** hardware.

Nothing is lost: the exact original Rust code and wire details are preserved below for future reference or hardware variants (e.g., sibling mice with RGB LEDs or Bluetooth GATT support).

---

## 1. Body RGB / LED Lighting Subsystem

**Why removed:** The Attack Shark X3 hardware does not have body RGB LEDs (only a fixed DPI indicator LED, whose colors remain encoded in Report `0x04`). Report `0x05` (`LIGHT_POWER`) still carries lighting bytes in the wire format, so upstream emits the verified factory "LED Off" bytes (`buf[3] = 0x00`, `buf[4] = (deep_sleep & 0xF0) | 0x03`, `buf[5] = ((deep_sleep & 0x0F) << 4) | 0x08`, `buf[6..9] = [0, 0, 0]`) without keeping unused RGB state or UI helpers in `MouseProfile`.

### Archived Constants (`constants.rs`)
```rust
pub const BRIGHTNESS_MIN: u8 = 1;
pub const BRIGHTNESS_MAX: u8 = 8;
pub const BREATH_SPEED_MIN: u8 = 4;
pub const BREATH_SPEED_MAX: u8 = 8;

pub mod event_id {
    pub const LIGHT_CHANGED: u16 = 0x7000;
}
```

### Archived `LightMode` & `MouseProfile` RGB Fields (`profile.rs`)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightMode {
    Off = 0,
    Static = 1,
    Breathing = 2,
    Neon = 3,
    ColorBreathing = 4,
    ColorStatic = 5,
    MixedBreathing = 6,
}

impl LightMode {
    pub const ALL: &'static [LightMode] = &[
        LightMode::Off,
        LightMode::Static,
        LightMode::Breathing,
        LightMode::Neon,
        LightMode::ColorBreathing,
        LightMode::ColorStatic,
        LightMode::MixedBreathing,
    ];

    pub const fn wire_nibble(self) -> u8 {
        self as u8
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "LED Off",
            Self::Static => "Static",
            Self::Breathing => "Breathing",
            Self::Neon => "Neon",
            Self::ColorBreathing => "Color Breathing",
            Self::ColorStatic => "Color Static",
            Self::MixedBreathing => "Mixed Breathing",
        }
    }
}

// Archived fields previously inside MouseProfile:
// pub light_mode: LightMode,       // default: LightMode::Off
// pub light_brightness: u8,        // default: 8 (range 1..=8)
// pub light_breath_speed: u8,      // default: 6 (range 4..=8)
// pub light_color: Rgb,            // default: Rgb::new(0x00, 0x00, 0xFF)
```

### Archived Report `0x05` RGB Encoder (`protocol.rs`)
```rust
pub fn build_light_power_debounce_report(profile: &MouseProfile) -> [u8; 15] {
    let mut buf = [0u8; 15];
    let mode = profile.light_mode.wire_nibble();
    let speed = profile.light_breath_speed.clamp(BREATH_SPEED_MIN, BREATH_SPEED_MAX);
    let speed_inv = 9u8.saturating_sub(speed) & 0x0F;
    let deep_sleep = profile.deep_sleep_min.clamp(DEEP_SLEEP_MIN_MIN, DEEP_SLEEP_MIN_MAX);
    let bright = if mode == 1 || mode == 9 {
        profile.light_brightness.clamp(BRIGHTNESS_MIN, BRIGHTNESS_MAX) & 0x0F
    } else {
        0x08
    };

    buf[0] = report_id::LIGHT_POWER;
    buf[1] = 0x0F;
    buf[2] = 0x01;
    buf[3] = mode << 4;
    buf[4] = (deep_sleep & 0xF0) | speed_inv;
    buf[5] = ((deep_sleep & 0x0F) << 4) | bright;
    buf[6] = profile.light_color.r;
    buf[7] = profile.light_color.g;
    buf[8] = profile.light_color.b;
    buf[9] = profile.sleep_time_half_min.clamp(SLEEP_HALF_MIN_MIN, SLEEP_HALF_MIN_MAX);
    buf[10] = profile.debounce_step();

    let [hi, lo] = checksum16(&buf[3..11]);
    buf[11] = hi;
    buf[12] = lo;
    buf
}
```

### Archived Button Action & Event (`button.rs`, `protocol.rs`)
```rust
// ButtonAction variant:
ButtonAction::LedLoop // wire bytes: [0x29, 0x00, 0x03], CLI token: "led-loop"

// DeviceEvent variant:
DeviceEvent::LightModeChanged { mode: u8 }
// Decoded from event_id::LIGHT_CHANGED (0x7000) when data <= 7.
```

---

## 2. Bluetooth LE (BLE GATT) Protocol Stub

**Why removed:** The Linux driver uses USB HID (`hidraw`) for both Wired USB-C (`1D57:FA61`) and the 2.4 GHz wireless receiver (`1D57:FA60`). BLE GATT transport was never wired into `device.rs`.

### Archived BLE Constants & Parser (`constants.rs`, `protocol.rs`)
```rust
pub const BLE_VID: u16 = 0x045E;
pub const BLE_PID: u16 = 0x0040;
pub const BLE_GATT_WRITE_UUID: u16 = 0xFEE3;
pub const BLE_GATT_NOTIFY_UUID: u16 = 0xFEE4;

pub fn parse_ble_notification(data: &[u8]) -> Option<DeviceEvent> {
    if data.len() < 4 {
        return None;
    }
    let id = u16::from_le_bytes([data[0], data[1]]);
    let val = u16::from_le_bytes([data[2], data[3]]);
    Some(decode_event(id, val))
}
```

---

## 3. Legacy English-Only Label Helpers

**Why removed:** Replaced by the localized `x3-gui::i18n::Lang` system (EN, PT, ES, FR) and the discrete Hz slider in the Performance tab.

```rust
// PollingRate::label (profile.rs)
pub const fn label(self) -> &'static str {
    match self {
        Self::Hz125 => "125 Hz (Power Saving)",
        Self::Hz250 => "250 Hz (Office)",
        Self::Hz500 => "500 Hz (Gaming)",
        Self::Hz1000 => "1000 Hz (E-Sports)",
    }
}

// AppTheme::ALL & AppTheme::label (config.rs)
pub const ALL: &'static [AppTheme] = &[AppTheme::System, AppTheme::Light, AppTheme::Dark];

pub const fn label(self) -> &'static str {
    match self {
        Self::System => "Follow System",
        Self::Light => "Light",
        Self::Dark => "Dark",
    }
}

// AppLanguage::ALL (config.rs)
pub const ALL: &'static [AppLanguage] = &[
    AppLanguage::System,
    AppLanguage::En,
    AppLanguage::Pt,
    AppLanguage::Es,
    AppLanguage::Fr,
];
```

---

## 4. Legacy Flat-Event Macro Format

Earlier versions stored macros solely as flat `Vec<MacroEvent>` arrays without visual `timeline: Vec<MacroBlock>` blocks. Backwards-compatible migration remains active in `MacroDefinition::ensure_timeline_from_legacy()` so old `config.json` files and backups continue to load seamlessly.
