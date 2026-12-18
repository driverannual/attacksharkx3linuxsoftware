//! Button slots and wire action bindings for Report ID `0x08`
//! (reconstructed from `X3.exe` @ `0x41C4A8` and `0x4145F0`).

use serde::{Deserialize, Serialize};

use crate::constants::BUTTON_SLOT_COUNT;
use crate::keycodes;

/// Physical button slots exposed on the Attack Shark X3 hardware.
/// Indices correspond directly to the 18-slot firmware array in Report `0x08`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(usize)]
pub enum PhysicalButton {
    LeftClick = 0,
    RightClick = 1,
    MiddleClick = 2,
    DpiButton = 3,
    SideForward = 6,
    SideBackward = 7,
    ScrollDown = 16,
    ScrollUp = 17,
}

impl PhysicalButton {
    /// Physical buttons configurable on the Attack Shark X3.
    pub const ALL: &'static [PhysicalButton] = &[
        PhysicalButton::LeftClick,
        PhysicalButton::RightClick,
        PhysicalButton::MiddleClick,
        PhysicalButton::SideForward,
        PhysicalButton::SideBackward,
        PhysicalButton::DpiButton,
        PhysicalButton::ScrollUp,
        PhysicalButton::ScrollDown,
    ];

    /// 0-based index into the 18-slot firmware table.
    pub const fn slot_index(self) -> usize {
        self as usize
    }

    /// 1-based slot ID used by macro binding & Report `0x09`.
    pub const fn slot_id_1based(self) -> u8 {
        (self as usize + 1) as u8
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::LeftClick => "Left Click",
            Self::RightClick => "Right Click",
            Self::MiddleClick => "Middle Click (Wheel)",
            Self::SideForward => "Side Forward (X2)",
            Self::SideBackward => "Side Backward (X1)",
            Self::DpiButton => "DPI Button (Bottom)",
            Self::ScrollUp => "Scroll Up",
            Self::ScrollDown => "Scroll Down",
        }
    }

    pub fn from_cli_name(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "left" | "lmb" | "1" => Some(Self::LeftClick),
            "right" | "rmb" | "2" => Some(Self::RightClick),
            "middle" | "mmb" | "3" => Some(Self::MiddleClick),
            "dpi" | "4" => Some(Self::DpiButton),
            "forward" | "x2" | "7" => Some(Self::SideForward),
            "back" | "backward" | "x1" | "8" => Some(Self::SideBackward),
            "scroll-down" | "scrolldown" | "17" => Some(Self::ScrollDown),
            "scroll-up" | "scrollup" | "18" => Some(Self::ScrollUp),
            _ => None,
        }
    }
}

/// High-level action assigned to a mouse button slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ButtonAction {
    Disabled,
    LeftClick,
    RightClick,
    MiddleClick,
    Backward,
    Forward,
    DoubleClick,
    FireButton,
    ScrollUp,
    ScrollDown,
    TiltLeft,
    TiltRight,
    DpiCycle,
    DpiUp,
    DpiDown,
    EasyAim,
    LedLoop,
    ProfileCycle,
    ProfileUp,
    ProfileDown,
    MediaPlayer,
    PrevTrack,
    NextTrack,
    PlayPause,
    MediaStop,
    Mute,
    VolumeUp,
    VolumeDown,
    Calculator,
    Email,
    BrowserHome,
    BrowserForward,
    BrowserBackward,
    BrowserStop,
    BrowserRefresh,
    BrowserSearch,
    BrowserFavorites,
    MyComputer,
    /// Custom keyboard shortcut: modifier bitmask + USB HID Usage Page 0x07 keycode.
    Shortcut {
        modifiers: u8,
        hid_key: u8,
    },
    /// Assigned macro referenced by name (bound to `slot_index + 1` on upload).
    Macro {
        macro_name: String,
    },
    /// Raw 3-byte firmware command (preserves reserved/unmapped slots verbatim).
    Raw {
        bytes: [u8; 3],
    },
}

impl ButtonAction {
    /// Convert this action into its exact 3-byte wire representation for Report `0x08`.
    pub fn to_wire_bytes(&self, slot_index_0based: usize) -> [u8; 3] {
        match self {
            Self::Disabled => [0x01, 0x00, 0x00],
            Self::LeftClick => [0x02, 0x00, 0x00],
            Self::RightClick => [0x03, 0x00, 0x00],
            Self::MiddleClick => [0x04, 0x00, 0x00],
            Self::Backward => [0x05, 0x00, 0x00],
            Self::Forward => [0x06, 0x00, 0x00],
            Self::DoubleClick => [0x07, 0x00, 0x00],
            Self::FireButton => [0x08, 0x00, 0x00],
            Self::ScrollUp => [0x09, 0x00, 0x00],
            Self::ScrollDown => [0x0A, 0x00, 0x00],
            Self::TiltLeft => [0x0B, 0x00, 0x00],
            Self::TiltRight => [0x0C, 0x00, 0x00],
            Self::DpiCycle => [0x0D, 0x00, 0x00],
            Self::DpiUp => [0x0E, 0x00, 0x00],
            Self::DpiDown => [0x0F, 0x00, 0x00],
            Self::EasyAim => [0x10, 0x00, 0x03],
            Self::Shortcut { modifiers, hid_key } => [0x11, *modifiers, *hid_key],
            Self::Macro { .. } => [0x12, 0x00, (slot_index_0based + 1) as u8],
            Self::MediaPlayer => [0x15, 0x00, 0x00],
            Self::PrevTrack => [0x16, 0x00, 0x00],
            Self::NextTrack => [0x17, 0x00, 0x00],
            Self::PlayPause => [0x18, 0x00, 0x00],
            Self::MediaStop => [0x19, 0x00, 0x00],
            Self::Mute => [0x1A, 0x00, 0x00],
            Self::VolumeUp => [0x1B, 0x00, 0x00],
            Self::VolumeDown => [0x1C, 0x00, 0x00],
            Self::Calculator => [0x1D, 0x00, 0x00],
            Self::Email => [0x1E, 0x00, 0x00],
            Self::BrowserFavorites => [0x11, 0x03, 0x12], // Ctrl+Shift+O
            Self::BrowserForward => [0x20, 0x00, 0x00],
            Self::BrowserBackward => [0x21, 0x00, 0x00],
            Self::BrowserStop => [0x22, 0x00, 0x00],
            Self::MyComputer => [0x23, 0x00, 0x00],
            Self::BrowserRefresh => [0x24, 0x00, 0x00],
            Self::BrowserHome => [0x25, 0x00, 0x00],
            Self::BrowserSearch => [0x26, 0x00, 0x00],
            Self::LedLoop => [0x29, 0x00, 0x03],
            Self::ProfileCycle => [0x34, 0x00, 0x00],
            Self::ProfileUp => [0x35, 0x00, 0x00],
            Self::ProfileDown => [0x36, 0x00, 0x00],
            Self::Raw { bytes } => *bytes,
        }
    }

    /// Standard preset list for UI dropdowns.
    pub fn ui_presets() -> Vec<(&'static str, ButtonAction)> {
        vec![
            ("Left Click", Self::LeftClick),
            ("Right Click", Self::RightClick),
            ("Middle Click", Self::MiddleClick),
            ("Side Forward", Self::Forward),
            ("Side Backward", Self::Backward),
            ("Double Click", Self::DoubleClick),
            ("Fire / Triple Click", Self::FireButton),
            ("DPI Cycle", Self::DpiCycle),
            ("DPI +", Self::DpiUp),
            ("DPI -", Self::DpiDown),
            ("Easy Aim / Sniper", Self::EasyAim),
            ("Scroll Up", Self::ScrollUp),
            ("Scroll Down", Self::ScrollDown),
            ("Tilt Left", Self::TiltLeft),
            ("Tilt Right", Self::TiltRight),
            ("Play / Pause", Self::PlayPause),
            ("Next Track", Self::NextTrack),
            ("Previous Track", Self::PrevTrack),
            ("Volume Up", Self::VolumeUp),
            ("Volume Down", Self::VolumeDown),
            ("Mute", Self::Mute),
            ("Browser Back", Self::BrowserBackward),
            ("Browser Forward", Self::BrowserForward),
            ("Browser Refresh", Self::BrowserRefresh),
            ("Copy (Ctrl+C)", Self::Shortcut { modifiers: keycodes::modifiers::CTRL, hid_key: 0x06 }),
            ("Paste (Ctrl+V)", Self::Shortcut { modifiers: keycodes::modifiers::CTRL, hid_key: 0x19 }),
            ("Undo (Ctrl+Z)", Self::Shortcut { modifiers: keycodes::modifiers::CTRL, hid_key: 0x1D }),
            ("Disabled", Self::Disabled),
        ]
    }

    /// Human-readable display label.
    pub fn display_label(&self) -> String {
        match self {
            Self::Disabled => "Disabled".into(),
            Self::LeftClick => "Left Click".into(),
            Self::RightClick => "Right Click".into(),
            Self::MiddleClick => "Middle Click".into(),
            Self::Backward => "Side Backward".into(),
            Self::Forward => "Side Forward".into(),
            Self::DoubleClick => "Double Click".into(),
            Self::FireButton => "Fire / Triple Click".into(),
            Self::ScrollUp => "Scroll Up".into(),
            Self::ScrollDown => "Scroll Down".into(),
            Self::TiltLeft => "Tilt Left".into(),
            Self::TiltRight => "Tilt Right".into(),
            Self::DpiCycle => "DPI Cycle".into(),
            Self::DpiUp => "DPI +".into(),
            Self::DpiDown => "DPI -".into(),
            Self::EasyAim => "Easy Aim / Sniper".into(),
            Self::LedLoop => "LED Mode Cycle".into(),
            Self::ProfileCycle => "Profile Cycle".into(),
            Self::ProfileUp => "Profile +".into(),
            Self::ProfileDown => "Profile -".into(),
            Self::MediaPlayer => "Media Player".into(),
            Self::PrevTrack => "Previous Track".into(),
            Self::NextTrack => "Next Track".into(),
            Self::PlayPause => "Play / Pause".into(),
            Self::MediaStop => "Media Stop".into(),
            Self::Mute => "Mute".into(),
            Self::VolumeUp => "Volume Up".into(),
            Self::VolumeDown => "Volume Down".into(),
            Self::Calculator => "Calculator".into(),
            Self::Email => "Email".into(),
            Self::BrowserHome => "Browser Home".into(),
            Self::BrowserForward => "Browser Forward".into(),
            Self::BrowserBackward => "Browser Back".into(),
            Self::BrowserStop => "Browser Stop".into(),
            Self::BrowserRefresh => "Browser Refresh".into(),
            Self::BrowserSearch => "Browser Search".into(),
            Self::BrowserFavorites => "Browser Favorites".into(),
            Self::MyComputer => "File Manager".into(),
            Self::Shortcut { modifiers, hid_key } => {
                let mut parts = Vec::new();
                if modifiers & keycodes::modifiers::CTRL != 0 {
                    parts.push("Ctrl");
                }
                if modifiers & keycodes::modifiers::SHIFT != 0 {
                    parts.push("Shift");
                }
                if modifiers & keycodes::modifiers::ALT != 0 {
                    parts.push("Alt");
                }
                if modifiers & keycodes::modifiers::SUPER != 0 {
                    parts.push("Super");
                }
                parts.push(keycodes::key_name(*hid_key));
                parts.join("+")
            }
            Self::Macro { macro_name } => format!("Macro: {macro_name}"),
            Self::Raw { bytes } => format!("Raw [{:02X} {:02X} {:02X}]", bytes[0], bytes[1], bytes[2]),
        }
    }

    /// Parse a CLI action string (e.g. `left`, `dpi-cycle`, `mute`, `disabled`, `shortcut:ctrl+c`).
    pub fn from_cli_str(s: &str) -> Option<Self> {
        let lower = s.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("shortcut:") {
            let mut mods = 0u8;
            let mut key = None;
            for part in rest.split('+') {
                match part.trim() {
                    "ctrl" | "control" => mods |= keycodes::modifiers::CTRL,
                    "shift" => mods |= keycodes::modifiers::SHIFT,
                    "alt" => mods |= keycodes::modifiers::ALT,
                    "super" | "win" | "meta" => mods |= keycodes::modifiers::SUPER,
                    other => key = keycodes::key_from_name(other),
                }
            }
            return key.map(|hid_key| Self::Shortcut { modifiers: mods, hid_key });
        }
        if let Some(macro_name) = s.strip_prefix("macro:") {
            return Some(Self::Macro {
                macro_name: macro_name.to_string(),
            });
        }
        match lower.as_str() {
            "disabled" | "off" | "none" => Some(Self::Disabled),
            "left" | "click" => Some(Self::LeftClick),
            "right" | "menu" => Some(Self::RightClick),
            "middle" => Some(Self::MiddleClick),
            "forward" | "x2" => Some(Self::Forward),
            "back" | "backward" | "x1" => Some(Self::Backward),
            "double-click" | "doubleclick" => Some(Self::DoubleClick),
            "fire" => Some(Self::FireButton),
            "scroll-up" => Some(Self::ScrollUp),
            "scroll-down" => Some(Self::ScrollDown),
            "tilt-left" => Some(Self::TiltLeft),
            "tilt-right" => Some(Self::TiltRight),
            "dpi-cycle" | "dpi" => Some(Self::DpiCycle),
            "dpi-up" => Some(Self::DpiUp),
            "dpi-down" => Some(Self::DpiDown),
            "easy-aim" | "sniper" => Some(Self::EasyAim),
            "led-loop" => Some(Self::LedLoop),
            "play-pause" => Some(Self::PlayPause),
            "next-track" => Some(Self::NextTrack),
            "prev-track" => Some(Self::PrevTrack),
            "media-stop" => Some(Self::MediaStop),
            "mute" => Some(Self::Mute),
            "volume-up" | "vol-up" => Some(Self::VolumeUp),
            "volume-down" | "vol-down" => Some(Self::VolumeDown),
            _ => None,
        }
    }
}

/// Default 18-slot button configuration matching `X3.exe` @ `0x4155E0` / `0x41C9E0`.
pub fn default_button_slots() -> [ButtonAction; BUTTON_SLOT_COUNT] {
    [
        ButtonAction::LeftClick,                       // Slot 0  (Key 1)
        ButtonAction::RightClick,                      // Slot 1  (Key 2)
        ButtonAction::MiddleClick,                     // Slot 2  (Key 3)
        ButtonAction::DpiCycle,                        // Slot 3  (Key 4 - Bottom DPI)
        ButtonAction::Raw { bytes: [0x3C, 0x00, 0x00] }, // Slot 4  (Key 5 - Reserved 0x34)
        ButtonAction::DpiDown,                         // Slot 5  (Key 6)
        ButtonAction::Forward,                         // Slot 6  (Key 7 - Side Forward)
        ButtonAction::Backward,                        // Slot 7  (Key 8 - Side Backward)
        ButtonAction::Raw { bytes: [0x3C, 0x00, 0x00] }, // Slot 8  (Key 9 - Reserved 0x34)
        ButtonAction::Disabled,                        // Slot 9
        ButtonAction::Disabled,                        // Slot 10
        ButtonAction::Disabled,                        // Slot 11
        ButtonAction::Disabled,                        // Slot 12
        ButtonAction::Disabled,                        // Slot 13
        ButtonAction::Disabled,                        // Slot 14
        ButtonAction::Disabled,                        // Slot 15
        ButtonAction::ScrollDown,                      // Slot 16 (Key 17)
        ButtonAction::ScrollUp,                        // Slot 17 (Key 18)
    ]
}
