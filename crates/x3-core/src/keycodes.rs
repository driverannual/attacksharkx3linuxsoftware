//! Standard USB HID Keyboard/Keypad Usage Page (0x07) keycodes used by
//! the Attack Shark X3 firmware (extracted from `Hook.dll`).

/// A single USB HID keycode entry with human-readable label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidKeyEntry {
    pub usage_id: u8,
    pub name: &'static str,
}

/// Modifier bitmask bits used in custom keyboard shortcuts (`[0x11, mods, usage_id]`).
pub mod modifiers {
    pub const NONE: u8 = 0x00;
    pub const CTRL: u8 = 0x01;
    pub const SHIFT: u8 = 0x02;
    pub const ALT: u8 = 0x04;
    pub const SUPER: u8 = 0x08;
}

/// Complete keyboard usage table supported by the X3 firmware.
pub const HID_KEYS: &[HidKeyEntry] = &[
    HidKeyEntry { usage_id: 0x04, name: "A" },
    HidKeyEntry { usage_id: 0x05, name: "B" },
    HidKeyEntry { usage_id: 0x06, name: "C" },
    HidKeyEntry { usage_id: 0x07, name: "D" },
    HidKeyEntry { usage_id: 0x08, name: "E" },
    HidKeyEntry { usage_id: 0x09, name: "F" },
    HidKeyEntry { usage_id: 0x0A, name: "G" },
    HidKeyEntry { usage_id: 0x0B, name: "H" },
    HidKeyEntry { usage_id: 0x0C, name: "I" },
    HidKeyEntry { usage_id: 0x0D, name: "J" },
    HidKeyEntry { usage_id: 0x0E, name: "K" },
    HidKeyEntry { usage_id: 0x0F, name: "L" },
    HidKeyEntry { usage_id: 0x10, name: "M" },
    HidKeyEntry { usage_id: 0x11, name: "N" },
    HidKeyEntry { usage_id: 0x12, name: "O" },
    HidKeyEntry { usage_id: 0x13, name: "P" },
    HidKeyEntry { usage_id: 0x14, name: "Q" },
    HidKeyEntry { usage_id: 0x15, name: "R" },
    HidKeyEntry { usage_id: 0x16, name: "S" },
    HidKeyEntry { usage_id: 0x17, name: "T" },
    HidKeyEntry { usage_id: 0x18, name: "U" },
    HidKeyEntry { usage_id: 0x19, name: "V" },
    HidKeyEntry { usage_id: 0x1A, name: "W" },
    HidKeyEntry { usage_id: 0x1B, name: "X" },
    HidKeyEntry { usage_id: 0x1C, name: "Y" },
    HidKeyEntry { usage_id: 0x1D, name: "Z" },
    HidKeyEntry { usage_id: 0x1E, name: "1" },
    HidKeyEntry { usage_id: 0x1F, name: "2" },
    HidKeyEntry { usage_id: 0x20, name: "3" },
    HidKeyEntry { usage_id: 0x21, name: "4" },
    HidKeyEntry { usage_id: 0x22, name: "5" },
    HidKeyEntry { usage_id: 0x23, name: "6" },
    HidKeyEntry { usage_id: 0x24, name: "7" },
    HidKeyEntry { usage_id: 0x25, name: "8" },
    HidKeyEntry { usage_id: 0x26, name: "9" },
    HidKeyEntry { usage_id: 0x27, name: "0" },
    HidKeyEntry { usage_id: 0x28, name: "Enter" },
    HidKeyEntry { usage_id: 0x29, name: "Escape" },
    HidKeyEntry { usage_id: 0x2A, name: "Backspace" },
    HidKeyEntry { usage_id: 0x2B, name: "Tab" },
    HidKeyEntry { usage_id: 0x2C, name: "Space" },
    HidKeyEntry { usage_id: 0x2D, name: "-" },
    HidKeyEntry { usage_id: 0x2E, name: "=" },
    HidKeyEntry { usage_id: 0x2F, name: "[" },
    HidKeyEntry { usage_id: 0x30, name: "]" },
    HidKeyEntry { usage_id: 0x31, name: "\\" },
    HidKeyEntry { usage_id: 0x33, name: ";" },
    HidKeyEntry { usage_id: 0x34, name: "'" },
    HidKeyEntry { usage_id: 0x35, name: "`" },
    HidKeyEntry { usage_id: 0x36, name: "," },
    HidKeyEntry { usage_id: 0x37, name: "." },
    HidKeyEntry { usage_id: 0x38, name: "/" },
    HidKeyEntry { usage_id: 0x39, name: "Caps Lock" },
    HidKeyEntry { usage_id: 0x3A, name: "F1" },
    HidKeyEntry { usage_id: 0x3B, name: "F2" },
    HidKeyEntry { usage_id: 0x3C, name: "F3" },
    HidKeyEntry { usage_id: 0x3D, name: "F4" },
    HidKeyEntry { usage_id: 0x3E, name: "F5" },
    HidKeyEntry { usage_id: 0x3F, name: "F6" },
    HidKeyEntry { usage_id: 0x40, name: "F7" },
    HidKeyEntry { usage_id: 0x41, name: "F8" },
    HidKeyEntry { usage_id: 0x42, name: "F9" },
    HidKeyEntry { usage_id: 0x43, name: "F10" },
    HidKeyEntry { usage_id: 0x44, name: "F11" },
    HidKeyEntry { usage_id: 0x45, name: "F12" },
    HidKeyEntry { usage_id: 0x46, name: "Print Screen" },
    HidKeyEntry { usage_id: 0x47, name: "Scroll Lock" },
    HidKeyEntry { usage_id: 0x48, name: "Pause" },
    HidKeyEntry { usage_id: 0x49, name: "Insert" },
    HidKeyEntry { usage_id: 0x4A, name: "Home" },
    HidKeyEntry { usage_id: 0x4B, name: "Page Up" },
    HidKeyEntry { usage_id: 0x4C, name: "Delete" },
    HidKeyEntry { usage_id: 0x4D, name: "End" },
    HidKeyEntry { usage_id: 0x4E, name: "Page Down" },
    HidKeyEntry { usage_id: 0x4F, name: "Right Arrow" },
    HidKeyEntry { usage_id: 0x50, name: "Left Arrow" },
    HidKeyEntry { usage_id: 0x51, name: "Down Arrow" },
    HidKeyEntry { usage_id: 0x52, name: "Up Arrow" },
    HidKeyEntry { usage_id: 0x53, name: "Num Lock" },
    HidKeyEntry { usage_id: 0x54, name: "Numpad /" },
    HidKeyEntry { usage_id: 0x55, name: "Numpad *" },
    HidKeyEntry { usage_id: 0x56, name: "Numpad -" },
    HidKeyEntry { usage_id: 0x57, name: "Numpad +" },
    HidKeyEntry { usage_id: 0x58, name: "Numpad Enter" },
    HidKeyEntry { usage_id: 0x59, name: "Numpad 1" },
    HidKeyEntry { usage_id: 0x5A, name: "Numpad 2" },
    HidKeyEntry { usage_id: 0x5B, name: "Numpad 3" },
    HidKeyEntry { usage_id: 0x5C, name: "Numpad 4" },
    HidKeyEntry { usage_id: 0x5D, name: "Numpad 5" },
    HidKeyEntry { usage_id: 0x5E, name: "Numpad 6" },
    HidKeyEntry { usage_id: 0x5F, name: "Numpad 7" },
    HidKeyEntry { usage_id: 0x60, name: "Numpad 8" },
    HidKeyEntry { usage_id: 0x61, name: "Numpad 9" },
    HidKeyEntry { usage_id: 0x62, name: "Numpad 0" },
    HidKeyEntry { usage_id: 0x63, name: "Numpad ." },
    HidKeyEntry { usage_id: 0x65, name: "Menu" },
    HidKeyEntry { usage_id: 0xE0, name: "Left Ctrl" },
    HidKeyEntry { usage_id: 0xE1, name: "Left Shift" },
    HidKeyEntry { usage_id: 0xE2, name: "Left Alt" },
    HidKeyEntry { usage_id: 0xE3, name: "Left Super" },
    HidKeyEntry { usage_id: 0xE4, name: "Right Ctrl" },
    HidKeyEntry { usage_id: 0xE5, name: "Right Shift" },
    HidKeyEntry { usage_id: 0xE6, name: "Right Alt" },
    HidKeyEntry { usage_id: 0xE7, name: "Right Super" },
];

/// Look up a human-readable key name from a USB HID usage ID.
pub fn key_name(usage_id: u8) -> &'static str {
    HID_KEYS
        .iter()
        .find(|k| k.usage_id == usage_id)
        .map(|k| k.name)
        .unwrap_or("Unknown")
}

/// Look up a USB HID usage ID by name (case-insensitive).
pub fn key_from_name(name: &str) -> Option<u8> {
    HID_KEYS
        .iter()
        .find(|k| k.name.eq_ignore_ascii_case(name))
        .map(|k| k.usage_id)
}
