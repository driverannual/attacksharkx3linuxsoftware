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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MacroRepeatMode {
    /// Play a fixed number of times (`repeat_count`).
    #[default]
    FixedCount = 0,
    /// Repeat while button is held down.
    WhileHeld = 1,
    /// Toggle repeat on/off on press.
    Toggle = 2,
}

/// How a key-fire timeline block triggers its keyboard key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyFireAction {
    /// Press and immediately release the key.
    #[default]
    Tap,
    /// Press and hold the key down.
    Down,
    /// Release a previously pressed key.
    Up,
}

impl KeyFireAction {
    pub const ALL: &'static [KeyFireAction] = &[
        KeyFireAction::Tap,
        KeyFireAction::Down,
        KeyFireAction::Up,
    ];

    pub const fn index(self) -> u32 {
        match self {
            Self::Tap => 0,
            Self::Down => 1,
            Self::Up => 2,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            1 => Self::Down,
            2 => Self::Up,
            _ => Self::Tap,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_repeat_count() -> u8 {
    2
}

fn default_trigger_button() -> PhysicalButton {
    PhysicalButton::SideForward
}

/// A single reorderable block in the visual macro timeline.
///
/// The mandatory trigger button (`MacroDefinition::trigger_button`) always lives
/// pinned above all timeline blocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MacroBlock {
    /// Pause between actions in milliseconds (`10..=5000` ms).
    Delay { ms: u16 },
    /// Fire a keyboard key (`Tap`, `Down`, or `Up`).
    KeyFire {
        hid_keycode: u8,
        #[serde(default)]
        action: KeyFireAction,
    },
    /// Begin a repeating loop section.
    LoopStart {
        #[serde(default)]
        repeat_mode: MacroRepeatMode,
        #[serde(default = "default_repeat_count")]
        count: u8,
    },
    /// End the matching `LoopStart` block.
    LoopEnd,
}

/// Diagnostic summary returned when compiling a macro timeline to firmware events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MacroCompileInfo {
    /// Number of flat firmware key events generated (capped at [`MAX_MACRO_EVENTS`] = 46 on wire).
    pub total_events: usize,
    /// `true` if generated events exceeded [`MAX_MACRO_EVENTS`] (46) and were truncated.
    pub exceeds_limit: bool,
    /// `true` if any `LoopStart` or `LoopEnd` block does not have a matching pair.
    pub unmatched_loops: bool,
}

/// A named macro that can be bound to any button slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroDefinition {
    pub name: String,
    /// Whether this macro is switched ON (active and bound to `trigger_button`).
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Mandatory top-level trigger button that activates this macro on the mouse.
    #[serde(default = "default_trigger_button")]
    pub trigger_button: PhysicalButton,
    /// Ordered timeline blocks placed below the mandatory trigger block.
    #[serde(default)]
    pub timeline: Vec<MacroBlock>,
    pub macro_type: u8,
    pub repeat_mode: MacroRepeatMode,
    pub repeat_count: u8,
    pub events: Vec<MacroEvent>,
}

impl MacroDefinition {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            enabled: false,
            trigger_button: PhysicalButton::SideForward,
            timeline: Vec::new(),
            macro_type: 0,
            repeat_mode: MacroRepeatMode::FixedCount,
            repeat_count: 1,
            events: Vec::new(),
        }
    }

    /// Migrate legacy macros (that only stored flat `events`) into timeline blocks.
    pub fn ensure_timeline_from_legacy(&mut self) {
        if !self.timeline.is_empty() || self.events.is_empty() {
            return;
        }
        let wrap_loop = self.repeat_mode != MacroRepeatMode::FixedCount || self.repeat_count > 1;
        if wrap_loop {
            self.timeline.push(MacroBlock::LoopStart {
                repeat_mode: self.repeat_mode,
                count: self.repeat_count.max(1),
            });
        }
        let mut i = 0;
        while i < self.events.len() {
            let ev = &self.events[i];
            // Collapse adjacent Down + Up of the same key with short press delay into Tap
            if ev.is_down
                && ev.delay_ms <= 20
                && i + 1 < self.events.len()
                && !self.events[i + 1].is_down
                && self.events[i + 1].hid_keycode == ev.hid_keycode
            {
                self.timeline.push(MacroBlock::KeyFire {
                    hid_keycode: ev.hid_keycode,
                    action: KeyFireAction::Tap,
                });
                let after = self.events[i + 1].delay_ms;
                if after > 10 {
                    self.timeline.push(MacroBlock::Delay { ms: after });
                }
                i += 2;
            } else {
                self.timeline.push(MacroBlock::KeyFire {
                    hid_keycode: ev.hid_keycode,
                    action: if ev.is_down {
                        KeyFireAction::Down
                    } else {
                        KeyFireAction::Up
                    },
                });
                if ev.delay_ms > 10 {
                    self.timeline.push(MacroBlock::Delay { ms: ev.delay_ms });
                }
                i += 1;
            }
        }
        if wrap_loop {
            self.timeline.push(MacroBlock::LoopEnd);
        }
    }

    /// Compile `self.timeline` into firmware `events`, `repeat_mode`, and `repeat_count`.
    pub fn compile_timeline(&mut self) -> MacroCompileInfo {
        let (mode, count, events, info) = compile_timeline_blocks(&self.timeline);
        self.repeat_mode = mode;
        self.repeat_count = count;
        self.events = events;
        info
    }

    /// Analyze `self.timeline` without mutating `self`.
    pub fn analyze_timeline(&self) -> MacroCompileInfo {
        compile_timeline_blocks(&self.timeline).3
    }
}

/// Compile a slice of [`MacroBlock`]s into firmware `(repeat_mode, repeat_count, events, info)`.
pub fn compile_timeline_blocks(
    blocks: &[MacroBlock],
) -> (MacroRepeatMode, u8, Vec<MacroEvent>, MacroCompileInfo) {
    let mut unmatched_loops = false;
    let mut depth: i32 = 0;
    for b in blocks {
        match b {
            MacroBlock::LoopStart { .. } => depth += 1,
            MacroBlock::LoopEnd => {
                depth -= 1;
                if depth < 0 {
                    unmatched_loops = true;
                    depth = 0;
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        unmatched_loops = true;
    }

    // Check if the entire timeline is wrapped by a single matching outer LoopStart..LoopEnd.
    // In that case, use native firmware repeat_mode & repeat_count with zero event unrolling!
    let mut outer_repeat_mode = MacroRepeatMode::FixedCount;
    let mut outer_repeat_count: u8 = 1;
    let slice_to_compile: &[MacroBlock] = if blocks.len() >= 2 {
        if let MacroBlock::LoopStart { repeat_mode, count } = blocks[0] {
            if matches!(blocks.last(), Some(MacroBlock::LoopEnd))
                && find_matching_loop_end(blocks, 0) == Some(blocks.len() - 1)
            {
                outer_repeat_mode = repeat_mode;
                outer_repeat_count = count.max(1);
                &blocks[1..blocks.len() - 1]
            } else {
                blocks
            }
        } else {
            blocks
        }
    } else {
        blocks
    };

    let mut out = Vec::new();
    let mut last_explicit_delay = false;
    let mut exceeds_limit = false;

    compile_slice(
        slice_to_compile,
        &mut out,
        &mut last_explicit_delay,
        &mut outer_repeat_mode,
        &mut exceeds_limit,
    );

    let total_events = out.len();
    if total_events > MAX_MACRO_EVENTS {
        exceeds_limit = true;
        out.truncate(MAX_MACRO_EVENTS);
    }

    let info = MacroCompileInfo {
        total_events,
        exceeds_limit,
        unmatched_loops,
    };
    (outer_repeat_mode, outer_repeat_count, out, info)
}

fn find_matching_loop_end(blocks: &[MacroBlock], start_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, b) in blocks.iter().enumerate().skip(start_idx) {
        match b {
            MacroBlock::LoopStart { .. } => depth += 1,
            MacroBlock::LoopEnd => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn compile_slice(
    blocks: &[MacroBlock],
    out: &mut Vec<MacroEvent>,
    last_explicit_delay: &mut bool,
    outer_repeat_mode: &mut MacroRepeatMode,
    exceeds_limit: &mut bool,
) {
    let mut i = 0;
    while i < blocks.len() {
        match blocks[i] {
            MacroBlock::Delay { ms } => {
                let d = ms.clamp(10, 50_000);
                if let Some(prev) = out.last_mut() {
                    if !*last_explicit_delay {
                        prev.delay_ms = d;
                    } else {
                        prev.delay_ms = prev.delay_ms.saturating_add(d);
                    }
                    *last_explicit_delay = true;
                }
                i += 1;
            }
            MacroBlock::KeyFire {
                hid_keycode,
                action,
            } => {
                match action {
                    KeyFireAction::Tap => {
                        out.push(MacroEvent {
                            hid_keycode,
                            is_down: true,
                            delay_ms: 10,
                        });
                        out.push(MacroEvent {
                            hid_keycode,
                            is_down: false,
                            delay_ms: 10,
                        });
                    }
                    KeyFireAction::Down => {
                        out.push(MacroEvent {
                            hid_keycode,
                            is_down: true,
                            delay_ms: 10,
                        });
                    }
                    KeyFireAction::Up => {
                        out.push(MacroEvent {
                            hid_keycode,
                            is_down: false,
                            delay_ms: 10,
                        });
                    }
                }
                *last_explicit_delay = false;
                i += 1;
            }
            MacroBlock::LoopStart { repeat_mode, count } => {
                let end_idx = find_matching_loop_end(blocks, i);
                let inner_end = end_idx.unwrap_or(blocks.len());
                let inner = &blocks[i + 1..inner_end];

                match repeat_mode {
                    MacroRepeatMode::FixedCount => {
                        let reps = usize::from(count.max(1));
                        for _ in 0..reps {
                            if out.len() > MAX_MACRO_EVENTS {
                                *exceeds_limit = true;
                                break;
                            }
                            compile_slice(
                                inner,
                                out,
                                last_explicit_delay,
                                outer_repeat_mode,
                                exceeds_limit,
                            );
                        }
                    }
                    MacroRepeatMode::WhileHeld | MacroRepeatMode::Toggle => {
                        *outer_repeat_mode = repeat_mode;
                        compile_slice(
                            inner,
                            out,
                            last_explicit_delay,
                            outer_repeat_mode,
                            exceeds_limit,
                        );
                    }
                }

                i = end_idx.map(|e| e + 1).unwrap_or(blocks.len());
            }
            MacroBlock::LoopEnd => {
                // Stray unmatched LoopEnd — skip safely
                i += 1;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compile_tap_and_delays() {
        let mut m = MacroDefinition::new("Combo");
        m.timeline = vec![
            MacroBlock::KeyFire {
                hid_keycode: 0x04, // A
                action: KeyFireAction::Tap,
            },
            MacroBlock::Delay { ms: 120 },
            MacroBlock::Delay { ms: 80 },
            MacroBlock::KeyFire {
                hid_keycode: 0x05, // B
                action: KeyFireAction::Tap,
            },
        ];
        let info = m.compile_timeline();
        assert!(!info.unmatched_loops);
        assert!(!info.exceeds_limit);
        assert_eq!(info.total_events, 4);
        assert_eq!(m.repeat_mode, MacroRepeatMode::FixedCount);
        assert_eq!(m.repeat_count, 1);
        assert_eq!(m.events[0], MacroEvent { hid_keycode: 0x04, is_down: true, delay_ms: 10 });
        assert_eq!(m.events[1], MacroEvent { hid_keycode: 0x04, is_down: false, delay_ms: 200 });
        assert_eq!(m.events[2], MacroEvent { hid_keycode: 0x05, is_down: true, delay_ms: 10 });
        assert_eq!(m.events[3], MacroEvent { hid_keycode: 0x05, is_down: false, delay_ms: 10 });
    }

    #[test]
    fn test_compile_outer_loop_uses_native_repeat() {
        let mut m = MacroDefinition::new("AutoFire");
        m.timeline = vec![
            MacroBlock::LoopStart {
                repeat_mode: MacroRepeatMode::WhileHeld,
                count: 1,
            },
            MacroBlock::KeyFire {
                hid_keycode: 0x2C, // Space
                action: KeyFireAction::Tap,
            },
            MacroBlock::Delay { ms: 50 },
            MacroBlock::LoopEnd,
        ];
        let info = m.compile_timeline();
        assert!(!info.unmatched_loops);
        assert_eq!(info.total_events, 2);
        assert_eq!(m.repeat_mode, MacroRepeatMode::WhileHeld);
        assert_eq!(m.events[1].delay_ms, 50);
    }

    #[test]
    fn test_compile_inner_loop_unrolls() {
        let mut m = MacroDefinition::new("Burst");
        m.timeline = vec![
            MacroBlock::KeyFire {
                hid_keycode: 0xE0, // Ctrl
                action: KeyFireAction::Down,
            },
            MacroBlock::LoopStart {
                repeat_mode: MacroRepeatMode::FixedCount,
                count: 3,
            },
            MacroBlock::KeyFire {
                hid_keycode: 0x06, // C
                action: KeyFireAction::Tap,
            },
            MacroBlock::LoopEnd,
            MacroBlock::KeyFire {
                hid_keycode: 0xE0, // Ctrl
                action: KeyFireAction::Up,
            },
        ];
        let info = m.compile_timeline();
        assert!(!info.unmatched_loops);
        assert_eq!(info.total_events, 1 + 3 * 2 + 1);
        assert_eq!(m.events.len(), 8);
    }

    #[test]
    fn test_unmatched_loop_detected() {
        let mut m = MacroDefinition::new("Broken");
        m.timeline = vec![
            MacroBlock::LoopStart {
                repeat_mode: MacroRepeatMode::FixedCount,
                count: 2,
            },
            MacroBlock::KeyFire {
                hid_keycode: 0x04,
                action: KeyFireAction::Tap,
            },
        ];
        let info = m.compile_timeline();
        assert!(info.unmatched_loops);
    }
}
