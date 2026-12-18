//! Strongly-typed Attack Shark X3 profile, DPI, sensor, lighting, power, and macro models.

use serde::{Deserialize, Serialize};

use crate::button::{default_button_slots, ButtonAction, PhysicalButton};
use crate::constants::*;
use crate::error::{Result, X3Error};

/// RGB color triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(s: &str) -> Option<Self> {
        let hex = s.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }
}

/// Single DPI stage configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiStage {
    /// Whether this stage is enabled in the hardware DPI cycle.
    pub enabled: bool,
    /// DPI value in 50-DPI increments (`50..=26000`).
    pub dpi: u16,
    /// Indicator LED color when this DPI stage is active.
    pub color: Rgb,
}

impl DpiStage {
    /// Convert DPI (`50..=26000`) to firmware step (`1..=520`).
    pub fn step(&self) -> u16 {
        (self.dpi.clamp(DPI_MIN, DPI_MAX) / DPI_STEP_UNIT).clamp(DPI_STEP_MIN, DPI_STEP_MAX)
    }

    /// Snap an arbitrary DPI value to the nearest valid 50-DPI increment.
    pub fn clamp_dpi(dpi: u16) -> u16 {
        let clamped = dpi.clamp(DPI_MIN, DPI_MAX);
        ((clamped + DPI_STEP_UNIT / 2) / DPI_STEP_UNIT) * DPI_STEP_UNIT
    }
}

/// USB / 2.4 GHz polling rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PollingRate {
    Hz125 = 0,
    Hz250 = 1,
    Hz500 = 2,
    Hz1000 = 3,
}

impl PollingRate {
    pub const ALL: &'static [PollingRate] = &[
        PollingRate::Hz125,
        PollingRate::Hz250,
        PollingRate::Hz500,
        PollingRate::Hz1000,
    ];

    /// Polling interval in milliseconds sent on the wire (`Report 0x06`, byte 3).
    pub const fn interval_ms(self) -> u8 {
        match self {
            Self::Hz125 => 8,
            Self::Hz250 => 4,
            Self::Hz500 => 2,
            Self::Hz1000 => 1,
        }
    }

    pub const fn hz(self) -> u16 {
        match self {
            Self::Hz125 => 125,
            Self::Hz250 => 250,
            Self::Hz500 => 500,
            Self::Hz1000 => 1000,
        }
    }

    pub fn from_hz(hz: u16) -> Option<Self> {
        match hz {
            125 => Some(Self::Hz125),
            250 => Some(Self::Hz250),
            500 => Some(Self::Hz500),
            1000 => Some(Self::Hz1000),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Hz125 => "125 Hz (Power Saving)",
            Self::Hz250 => "250 Hz (Office)",
            Self::Hz500 => "500 Hz (Gaming)",
            Self::Hz1000 => "1000 Hz (E-Sports)",
        }
    }
}

/// Lift-Off Distance (LOD).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LiftOffDistance {
    Mm1 = 0,
    Mm2 = 1,
}

impl LiftOffDistance {
    pub const fn wire_byte(self) -> u8 {
        self as u8
    }

    pub const fn mm(self) -> u8 {
        match self {
            Self::Mm1 => 1,
            Self::Mm2 => 2,
        }
    }
}

/// Lighting effect mode (Report `0x05`, byte 3 high nibble).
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

/// A single key press or release step in a hardware macro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroEvent {
    /// Standard USB HID Usage Page 0x07 keycode.
    pub hid_keycode: u8,
    /// `true` = key down, `false` = key up.
    pub is_down: bool,
    /// Delay after this event in milliseconds (`>= 1`).
    pub delay_ms: u16,
}

/// Macro playback repeat mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroRepeatMode {
    /// Play a fixed number of times (`repeat_count`).
    FixedCount = 0,
    /// Repeat while button is held down.
    WhileHeld = 1,
    /// Toggle repeat on/off on press.
    Toggle = 2,
}

/// A named macro that can be bound to any button slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroDefinition {
    pub name: String,
    pub macro_type: u8,
    pub repeat_mode: MacroRepeatMode,
    pub repeat_count: u8,
    pub events: Vec<MacroEvent>,
}

impl MacroDefinition {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            macro_type: 0,
            repeat_mode: MacroRepeatMode::FixedCount,
            repeat_count: 1,
            events: Vec::new(),
        }
    }
}

/// Complete Attack Shark X3 configuration profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MouseProfile {
    pub name: String,

    // --- Sensor & DPI (Report 0x04) ---
    pub dpi_stages: [DpiStage; DPI_STAGE_COUNT],
    /// 0-based index of the active DPI stage (`0..8`).
    pub active_dpi_index: usize,
    pub lod: LiftOffDistance,
    pub ripple_control: bool,
    pub angle_snap: bool,
    pub motion_sync: bool,

    // --- Polling Rate (Report 0x06) ---
    pub polling_rate: PollingRate,

    // --- Lighting, Power & Debounce (Report 0x05) ---
    pub light_mode: LightMode,
    /// Brightness (`1..=8`).
    pub light_brightness: u8,
    /// Breathing speed (`4..=8`).
    pub light_breath_speed: u8,
    pub light_color: Rgb,
    /// Sleep timer in 0.5-minute increments (`1..=60` -> `0.5..=30.0 min`).
    pub sleep_time_half_min: u8,
    /// Deep sleep timer in minutes (`1..=60 min`).
    pub deep_sleep_min: u8,
    /// Key debounce in milliseconds (`4..=50 ms`, even steps).
    pub debounce_ms: u8,

    // --- Button Mappings (Report 0x08) ---
    pub buttons: [ButtonAction; BUTTON_SLOT_COUNT],
}

impl Default for MouseProfile {
    /// Factory defaults matching `X3.exe` @ `0x4155E0`.
    fn default() -> Self {
        Self {
            name: "Default".to_string(),
            dpi_stages: [
                DpiStage { enabled: true,  dpi: 800,    color: Rgb::new(0xFF, 0x00, 0x00) },
                DpiStage { enabled: true,  dpi: 1600,   color: Rgb::new(0x00, 0xFF, 0x00) },
                DpiStage { enabled: true,  dpi: 2400,   color: Rgb::new(0x00, 0x00, 0xFF) },
                DpiStage { enabled: true,  dpi: 3200,   color: Rgb::new(0xFF, 0xFF, 0x00) },
                DpiStage { enabled: true,  dpi: 5000,   color: Rgb::new(0x00, 0xFF, 0xFF) },
                DpiStage { enabled: true,  dpi: 26_000, color: Rgb::new(0xFF, 0x00, 0xFF) },
                DpiStage { enabled: false, dpi: 800,    color: Rgb::new(0xFF, 0x40, 0x00) },
                DpiStage { enabled: false, dpi: 800,    color: Rgb::new(0xFF, 0xFF, 0xFF) },
            ],
            active_dpi_index: 1, // 1600 DPI
            lod: LiftOffDistance::Mm1,
            ripple_control: false,
            angle_snap: false,
            motion_sync: false,
            polling_rate: PollingRate::Hz1000,
            light_mode: LightMode::Off,
            light_brightness: 8,
            light_breath_speed: 6,
            light_color: Rgb::new(0x00, 0x00, 0xFF),
            sleep_time_half_min: 1, // 0.5 min (30s)
            deep_sleep_min: 10,     // 10 min
            debounce_ms: 8,         // 8 ms (step 4)
            buttons: default_button_slots(),
        }
    }
}

impl MouseProfile {
    /// Get the action assigned to a physical button.
    pub fn button(&self, btn: PhysicalButton) -> &ButtonAction {
        &self.buttons[btn.slot_index()]
    }

    /// Assign an action to a physical button.
    pub fn set_button(&mut self, btn: PhysicalButton, action: ButtonAction) {
        self.buttons[btn.slot_index()] = action;
    }

    /// Debounce wire step (`2..=25`, where `debounce_ms = step * 2`).
    pub fn debounce_step(&self) -> u8 {
        (self.debounce_ms.clamp(DEBOUNCE_MIN_MS, DEBOUNCE_MAX_MS) / 2)
            .clamp(DEBOUNCE_STEP_MIN, DEBOUNCE_STEP_MAX)
    }

    /// Validate all fields before building wire packets.
    pub fn validate(&self) -> Result<()> {
        if self.active_dpi_index >= DPI_STAGE_COUNT {
            return Err(X3Error::InvalidParameter {
                field: "active_dpi_index",
                reason: format!("must be 0..{DPI_STAGE_COUNT}"),
            });
        }
        if !self.dpi_stages.iter().any(|s| s.enabled) {
            return Err(X3Error::InvalidParameter {
                field: "dpi_stages",
                reason: "at least one DPI stage must be enabled".into(),
            });
        }
        for (idx, st) in self.dpi_stages.iter().enumerate() {
            if st.enabled && (st.dpi < DPI_MIN || st.dpi > DPI_MAX) {
                return Err(X3Error::InvalidParameter {
                    field: "dpi",
                    reason: format!("stage {} DPI {} out of range {}..={}", idx + 1, st.dpi, DPI_MIN, DPI_MAX),
                });
            }
        }
        if !(DEBOUNCE_MIN_MS..=DEBOUNCE_MAX_MS).contains(&self.debounce_ms) {
            return Err(X3Error::InvalidParameter {
                field: "debounce_ms",
                reason: format!("must be {DEBOUNCE_MIN_MS}..={DEBOUNCE_MAX_MS} ms"),
            });
        }
        if !(SLEEP_HALF_MIN_MIN..=SLEEP_HALF_MIN_MAX).contains(&self.sleep_time_half_min) {
            return Err(X3Error::InvalidParameter {
                field: "sleep_time_half_min",
                reason: format!("must be {SLEEP_HALF_MIN_MIN}..={SLEEP_HALF_MIN_MAX}"),
            });
        }
        if !(DEEP_SLEEP_MIN_MIN..=DEEP_SLEEP_MIN_MAX).contains(&self.deep_sleep_min) {
            return Err(X3Error::InvalidParameter {
                field: "deep_sleep_min",
                reason: format!("must be {DEEP_SLEEP_MIN_MIN}..={DEEP_SLEEP_MIN_MAX}"),
            });
        }
        Ok(())
    }
}
