//! Hardware identifiers, HID report IDs, event codes, and value bounds
//! reverse-engineered from `X3.exe` and `hiddriver_1.dll`.

/// Wired USB Vendor ID.
pub const WIRED_VID: u16 = 0x1D57;
/// Wired USB Product ID.
pub const WIRED_PID: u16 = 0xFA61;

/// 2.4 GHz Wireless Dongle Vendor ID.
pub const WIRELESS_VID: u16 = 0x1D57;
/// 2.4 GHz Wireless Dongle Product ID.
pub const WIRELESS_PID: u16 = 0xFA60;

/// Bluetooth LE HOGP Vendor ID (for reference / future BlueZ GATT support).
pub const BLE_VID: u16 = 0x045E;
/// Bluetooth LE HOGP Product ID.
pub const BLE_PID: u16 = 0x0040;
/// BLE GATT Write Characteristic 16-bit UUID.
pub const BLE_GATT_WRITE_UUID: u16 = 0xFEE3;
/// BLE GATT Notify Characteristic 16-bit UUID.
pub const BLE_GATT_NOTIFY_UUID: u16 = 0xFEE4;

/// HID Usage Page for device-to-host Input Reports (Report ID 0x03).
pub const HID_MONITOR_USAGE_PAGE: u16 = 0x000A;
/// HID Usage ID for the monitor collection.
pub const HID_MONITOR_USAGE: u16 = 0x0000;

/// HID Usage Page for host-to-device Feature Reports (configuration channel).
pub const HID_FEATURE_USAGE_PAGE: u16 = 0x000B;
/// HID Usage ID for the feature collection.
pub const HID_FEATURE_USAGE: u16 = 0x0000;

/// HID Report IDs.
pub mod report_id {
    /// Device -> Host input notifications (battery, DPI, wireless ACK).
    pub const EVENT: u8 = 0x03;
    /// Host -> Device: DPI stages, LOD, sensor options, DPI LED colors (56 bytes).
    pub const DPI_SENSOR: u8 = 0x04;
    /// Host -> Device: Lighting mode/color, sleep timers, key debounce (15 bytes).
    pub const LIGHT_POWER: u8 = 0x05;
    /// Host -> Device: Polling rate (9 bytes; USB & 2.4 GHz only).
    pub const POLLING_RATE: u8 = 0x06;
    /// Host -> Device: 18 button slots x 3 bytes (59 bytes).
    pub const BUTTON_MAP: u8 = 0x08;
    /// Host -> Device: Macro payload (131 bytes logical, 3 x 64-byte USB chunks).
    pub const MACRO: u8 = 0x09;
    /// Host -> Device: Full profile sync preamble (10 bytes).
    pub const SYNC_PREAMBLE: u8 = 0x0C;
}

/// Incoming event IDs delivered via Report ID `0x03` (or BLE GATT `0xFEE4`).
pub mod event_id {
    /// Active DPI stage changed (`data` = 1..=8).
    pub const DPI_CHANGED: u16 = 0x1000;
    /// Polling rate changed (`data` = 1..=8).
    pub const POLL_CHANGED: u16 = 0x2000;
    /// 2.4 GHz heartbeat: low byte = awake(1)/sleep(0), high byte = battery(1..=10).
    pub const WIRELESS_STATUS: u16 = 0x4010;
    /// 2.4 GHz command ACK (`low_byte == 0` means acknowledged).
    pub const WIRELESS_ACK: u16 = 0x5010;
    /// Direct battery level update (`data` = 1..=10 -> 10%..=100%).
    pub const BATTERY: u16 = 0x6000;
    /// Lighting mode changed (`data` = 0..=7).
    pub const LIGHT_CHANGED: u16 = 0x7000;
    /// Profile index changed (`data` = 1..=5).
    pub const PROFILE_CHANGED: u16 = 0x8000;
}

/// Hardware value bounds.
pub const DPI_STAGE_COUNT: usize = 8;
pub const DPI_STEP_UNIT: u16 = 50;
pub const DPI_MIN: u16 = 50;
pub const DPI_MAX: u16 = 26_000;
pub const DPI_STEP_MIN: u16 = 1;
pub const DPI_STEP_MAX: u16 = 520;

pub const BUTTON_SLOT_COUNT: usize = 18;

pub const DEBOUNCE_MIN_MS: u8 = 4;
pub const DEBOUNCE_MAX_MS: u8 = 50;
pub const DEBOUNCE_STEP_MIN: u8 = 2;
pub const DEBOUNCE_STEP_MAX: u8 = 25;

pub const SLEEP_HALF_MIN_MIN: u8 = 1;
pub const SLEEP_HALF_MIN_MAX: u8 = 60;
pub const DEEP_SLEEP_MIN_MIN: u8 = 1;
pub const DEEP_SLEEP_MIN_MAX: u8 = 60;

pub const BRIGHTNESS_MIN: u8 = 1;
pub const BRIGHTNESS_MAX: u8 = 8;
pub const BREATH_SPEED_MIN: u8 = 4;
pub const BREATH_SPEED_MAX: u8 = 8;

pub const MAX_MACRO_EVENTS: usize = 46;
pub const MAX_EXTRA_LONG_DELAY_PAIRS: usize = 10;
pub const WIRELESS_HEARTBEAT_TIMEOUT_MS: u64 = 6_000;
pub const WIRELESS_MAX_RETRIES: u32 = 10;
