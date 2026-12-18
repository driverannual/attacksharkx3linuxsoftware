pub const WIRED_VID: u16 = 0x1D57;
pub const WIRED_PID: u16 = 0xFA61;

pub const WIRELESS_VID: u16 = 0x1D57;
pub const WIRELESS_PID: u16 = 0xFA60;

pub const BLE_VID: u16 = 0x045E;
pub const BLE_PID: u16 = 0x0040;
pub const BLE_GATT_WRITE_UUID: u16 = 0xFEE3;
pub const BLE_GATT_NOTIFY_UUID: u16 = 0xFEE4;

pub const HID_MONITOR_USAGE_PAGE: u16 = 0x000A;
pub const HID_MONITOR_USAGE: u16 = 0x0000;

pub const HID_FEATURE_USAGE_PAGE: u16 = 0x000B;
pub const HID_FEATURE_USAGE: u16 = 0x0000;

pub mod report_id {
    pub const EVENT: u8 = 0x03;
    pub const DPI_SENSOR: u8 = 0x04;
    pub const LIGHT_POWER: u8 = 0x05;
    pub const POLLING_RATE: u8 = 0x06;
    pub const BUTTON_MAP: u8 = 0x08;
    pub const MACRO: u8 = 0x09;
    pub const SYNC_PREAMBLE: u8 = 0x0C;
}

pub mod event_id {
    pub const DPI_CHANGED: u16 = 0x1000;
    pub const POLL_CHANGED: u16 = 0x2000;
    pub const WIRELESS_STATUS: u16 = 0x4010;
    pub const WIRELESS_ACK: u16 = 0x5010;
    pub const BATTERY: u16 = 0x6000;
    pub const LIGHT_CHANGED: u16 = 0x7000;
    pub const PROFILE_CHANGED: u16 = 0x8000;
}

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
