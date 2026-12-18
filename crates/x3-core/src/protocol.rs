//! Pure USB HID packet builders and incoming Report `0x03` parser for the
//! Attack Shark X3 mouse (bit-exact match to `X3.exe` @ `0x4132D0..0x414815`).

use crate::constants::*;
use crate::profile::{MacroDefinition, MouseProfile, PollingRate};

/// Compute the 16-bit big-endian additive checksum used across Reports
/// `0x04`, `0x05`, `0x08`, and `0x09`.
#[inline]
pub fn checksum16(slice: &[u8]) -> [u8; 2] {
    let sum: u16 = slice
        .iter()
        .fold(0u16, |acc, &b| acc.wrapping_add(b as u16));
    sum.to_be_bytes()
}

/// Build Report `0x0C` — Full profile sync preamble (10 bytes).
pub fn build_sync_preamble() -> [u8; 10] {
    [
        report_id::SYNC_PREAMBLE,
        0x0A,
        0x01,
        0xFE,
        0x01,
        0xFE,
        0x00,
        0x00,
        0x00,
        0x00,
    ]
}

/// Build Report `0x04` — DPI stages, LOD, sensor toggles, and DPI LED colors (56 bytes).
pub fn build_dpi_sensor_report(profile: &MouseProfile) -> [u8; 56] {
    let mut buf = [0u8; 56];
    buf[0] = report_id::DPI_SENSOR;
    buf[1] = 0x38; // 56 bytes
    buf[2] = 0x01;
    buf[3] = profile.lod.wire_byte();
    buf[4] = u8::from(profile.ripple_control);

    let mut mask = 0u8;
    for (i, stage) in profile.dpi_stages.iter().enumerate() {
        if stage.enabled {
            mask |= 1u8 << i;
            let raw = stage.step().saturating_sub(1);
            buf[8 + i] = (raw & 0xFF) as u8;
            buf[16 + i] = ((raw >> 8) & 0xFF) as u8;
        }
    }
    buf[5] = mask;
    buf[6] = u8::from(profile.angle_snap);
    buf[7] = u8::from(profile.motion_sync);

    buf[24] = (profile.active_dpi_index.min(DPI_STAGE_COUNT - 1) + 1) as u8;

    for (i, stage) in profile.dpi_stages.iter().enumerate() {
        buf[25 + i * 3] = stage.color.r;
        buf[25 + i * 3 + 1] = stage.color.g;
        buf[25 + i * 3 + 2] = stage.color.b;
    }

    buf[49] = 0x01;

    let [hi, lo] = checksum16(&buf[3..50]);
    buf[50] = hi;
    buf[51] = lo;
    buf
}

/// Build Report `0x05` — Lighting mode/color, sleep timers, and key debounce (15 bytes).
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
    buf[1] = 0x0F; // 15 bytes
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

/// Build Report `0x06` — Polling rate (9 bytes; USB & 2.4 GHz only).
pub fn build_polling_rate_report(rate: PollingRate) -> [u8; 9] {
    let interval = rate.interval_ms();
    [
        report_id::POLLING_RATE,
        0x09,
        0x01,
        interval,
        !interval,
        0x00,
        0x00,
        0x00,
        0x00,
    ]
}

/// Build Report `0x08` — 18 button bindings (59 bytes).
pub fn build_button_map_report(profile: &MouseProfile) -> [u8; 59] {
    let mut buf = [0u8; 59];
    buf[0] = report_id::BUTTON_MAP;
    buf[1] = 0x3B; // 59 bytes
    buf[2] = 0x01;

    for (slot_idx, action) in profile.buttons.iter().enumerate() {
        let [b0, b1, b2] = action.to_wire_bytes(slot_idx);
        buf[3 + slot_idx * 3] = b0;
        buf[3 + slot_idx * 3 + 1] = b1;
        buf[3 + slot_idx * 3 + 2] = b2;
    }

    let [hi, lo] = checksum16(&buf[3..57]);
    buf[57] = hi;
    buf[58] = lo;
    buf
}

/// Build logical Report `0x09` — Macro payload (131 bytes before 3x64-byte USB chunking).
pub fn build_macro_logical_report(button_slot_1based: u8, macro_def: &MacroDefinition) -> [u8; 131] {
    let mut buf = [0u8; 131];
    buf[0] = report_id::MACRO;
    buf[1] = 0x83; // 131 bytes
    buf[2] = button_slot_1based;
    buf[3] = macro_def.macro_type;
    let rmode = macro_def.repeat_mode as u8;
    buf[4] = rmode;
    buf[5] = rmode;
    buf[6] = rmode;
    buf[7] = macro_def.repeat_count.max(1);

    let mut extra_pairs = 0usize;
    let mut out_pos = 29usize;
    let mut emitted_events = 0usize;

    for ev in macro_def.events.iter().take(MAX_MACRO_EVENTS) {
        if out_pos + 2 > 129 {
            break;
        }
        let dir_flag: u8 = if ev.is_down { 0x01 } else { 0x81 };

        if ev.delay_ms > 1270 {
            let mult200 = (ev.delay_ms / 200) as u8;
            let rem = (ev.delay_ms % 200).max(1);
            let ticks = ((rem as f32 / 10.0) as f64 + 0.5) as u8;
            buf[out_pos] = ticks | dir_flag;
            buf[out_pos + 1] = ev.hid_keycode;
            out_pos += 2;
            emitted_events += 1;

            if extra_pairs < MAX_EXTRA_LONG_DELAY_PAIRS && out_pos + 2 <= 129 {
                extra_pairs += 1;
                buf[out_pos] = mult200;
                buf[out_pos + 1] = 0x03; // Long-delay sentinel
                out_pos += 2;
            }
        } else {
            let d = ev.delay_ms.max(1);
            let ticks = ((d as f32 / 10.0) as f64 + 0.5) as u8;
            buf[out_pos] = ticks | dir_flag;
            buf[out_pos + 1] = ev.hid_keycode;
            out_pos += 2;
            emitted_events += 1;
        }
    }

    buf[28] = (emitted_events + extra_pairs) as u8;

    let [hi, lo] = checksum16(&buf[3..129]);
    buf[129] = hi;
    buf[130] = lo;
    buf
}

/// Split a 131-byte logical macro report into the 3 x 64-byte HID Feature report chunks
/// sent over Wired USB or 2.4 GHz Wireless (`X3.exe` @ `0x4135BB..0x41386B`).
pub fn chunk_macro_report(logical: &[u8; 131], is_wireless: bool) -> [[u8; 64]; 3] {
    let mut padded = [0u8; 180];
    padded[..128].copy_from_slice(&logical[3..131]);

    let mut chunks = [[0u8; 64]; 3];
    for (idx, chunk) in chunks.iter_mut().enumerate() {
        chunk[0] = report_id::MACRO;
        chunk[1] = if is_wireless && idx == 2 { 0x0C } else { 0x40 };
        chunk[2] = logical[2]; // 1-based button slot
        chunk[3] = idx as u8;
        chunk[4..64].copy_from_slice(&padded[idx * 60..(idx + 1) * 60]);
    }
    chunks
}

/// Decoded device-to-host notification from USB Input Report `0x03` (or BLE `0xFEE4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceEvent {
    /// Active DPI stage changed on the mouse (0-based index `0..8`).
    DpiStageChanged { stage_index: usize },
    /// Polling rate index changed on the mouse.
    PollingRateChanged { raw_value: u16 },
    /// 2.4 GHz wireless status heartbeat.
    WirelessStatus {
        awake: bool,
        battery_percent: Option<u8>,
    },
    /// 2.4 GHz command acknowledgement (`acked == true` when `low_byte == 0`).
    WirelessAck { acked: bool },
    /// Battery level update (`10..=100` percent).
    BatteryLevel { percent: u8 },
    /// Lighting mode changed (`0..=7`).
    LightModeChanged { mode: u8 },
    /// Onboard profile changed (`1..=5`).
    ProfileChanged { profile_index: u8 },
    /// Unrecognized event ID.
    Unknown { event_id: u16, event_data: u16 },
}

/// Parse a USB Input Report buffer (starting with Report ID `0x03`).
pub fn parse_usb_input_report(report: &[u8]) -> Option<DeviceEvent> {
    if report.len() < 5 || report[0] != report_id::EVENT {
        return None;
    }
    let id = u16::from_le_bytes([report[1], report[2]]);
    let data = u16::from_le_bytes([report[3], report[4]]);
    Some(decode_event(id, data))
}

/// Parse a raw 4-byte BLE GATT notification payload from characteristic `0xFEE4`.
pub fn parse_ble_notification(data: &[u8]) -> Option<DeviceEvent> {
    if data.len() < 4 {
        return None;
    }
    let id = u16::from_le_bytes([data[0], data[1]]);
    let val = u16::from_le_bytes([data[2], data[3]]);
    Some(decode_event(id, val))
}

/// Decode `(event_id, event_data)` pair into a typed [`DeviceEvent`].
pub fn decode_event(id: u16, data: u16) -> DeviceEvent {
    match id {
        event_id::DPI_CHANGED if (1..=8).contains(&data) => DeviceEvent::DpiStageChanged {
            stage_index: (data - 1) as usize,
        },
        event_id::POLL_CHANGED => DeviceEvent::PollingRateChanged { raw_value: data },
        event_id::WIRELESS_STATUS => {
            let awake = (data & 0xFF) != 0;
            let lvl = ((data >> 8) & 0xFF) as u8;
            let battery_percent = if (1..=10).contains(&lvl) {
                Some(lvl * 10)
            } else {
                None
            };
            DeviceEvent::WirelessStatus {
                awake,
                battery_percent,
            }
        }
        event_id::WIRELESS_ACK => DeviceEvent::WirelessAck {
            acked: (data & 0xFF) == 0,
        },
        event_id::BATTERY if (1..=10).contains(&data) => DeviceEvent::BatteryLevel {
            percent: (data as u8) * 10,
        },
        event_id::LIGHT_CHANGED if data <= 7 => DeviceEvent::LightModeChanged { mode: data as u8 },
        event_id::PROFILE_CHANGED if (1..=5).contains(&data) => DeviceEvent::ProfileChanged {
            profile_index: data as u8,
        },
        _ => DeviceEvent::Unknown {
            event_id: id,
            event_data: data,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{MacroEvent, MacroRepeatMode};

    #[test]
    fn test_polling_rate_packets() {
        assert_eq!(build_polling_rate_report(PollingRate::Hz1000), [0x06, 0x09, 0x01, 0x01, 0xFE, 0, 0, 0, 0]);
        assert_eq!(build_polling_rate_report(PollingRate::Hz500),  [0x06, 0x09, 0x01, 0x02, 0xFD, 0, 0, 0, 0]);
        assert_eq!(build_polling_rate_report(PollingRate::Hz250),  [0x06, 0x09, 0x01, 0x04, 0xFB, 0, 0, 0, 0]);
        assert_eq!(build_polling_rate_report(PollingRate::Hz125),  [0x06, 0x09, 0x01, 0x08, 0xF7, 0, 0, 0, 0]);
    }

    #[test]
    fn test_default_dpi_sensor_packet() {
        let profile = MouseProfile::default();
        let pkt = build_dpi_sensor_report(&profile);
        assert_eq!(pkt[0], 0x04);
        assert_eq!(pkt[1], 0x38);
        assert_eq!(pkt[2], 0x01);
        assert_eq!(pkt[3], 0x00); // 1 mm LOD
        assert_eq!(pkt[5], 0x3F); // 6 stages enabled
        // Stage 1: 800 DPI -> step 16 -> raw 15 (0x000F)
        assert_eq!(pkt[8], 0x0F);
        assert_eq!(pkt[16], 0x00);
        // Stage 6: 26000 DPI -> step 520 -> raw 519 (0x0207)
        assert_eq!(pkt[13], 0x07);
        assert_eq!(pkt[21], 0x02);
        // Active stage 2 (1-based)
        assert_eq!(pkt[24], 0x02);
        assert_eq!(pkt[49], 0x01);
        assert_eq!([pkt[50], pkt[51]], checksum16(&pkt[3..50]));
    }

    #[test]
    fn test_default_light_power_debounce_packet() {
        let profile = MouseProfile::default();
        let pkt = build_light_power_debounce_report(&profile);
        assert_eq!(pkt[0], 0x05);
        assert_eq!(pkt[1], 0x0F);
        assert_eq!(pkt[3], 0x00); // Light off
        // deep_sleep=10 (0x0A), breath_speed=6 -> 9-6=3
        assert_eq!(pkt[4], 0x03);
        assert_eq!(pkt[5], 0xA8); // (0x0A << 4) | 0x08
        assert_eq!(pkt[9], 0x01); // 0.5 min sleep
        assert_eq!(pkt[10], 0x04); // 8 ms debounce
        assert_eq!([pkt[11], pkt[12]], checksum16(&pkt[3..11]));
    }

    #[test]
    fn test_default_button_map_packet() {
        let profile = MouseProfile::default();
        let pkt = build_button_map_report(&profile);
        assert_eq!(pkt[0], 0x08);
        assert_eq!(pkt[1], 0x3B);
        assert_eq!(&pkt[3..6], &[0x02, 0x00, 0x00]); // Left
        assert_eq!(&pkt[6..9], &[0x03, 0x00, 0x00]); // Right
        assert_eq!(&pkt[9..12], &[0x04, 0x00, 0x00]); // Middle
        assert_eq!([pkt[57], pkt[58]], checksum16(&pkt[3..57]));
    }

    #[test]
    fn test_macro_chunking_and_checksum() {
        let mut m = MacroDefinition::new("Test");
        m.repeat_mode = MacroRepeatMode::FixedCount;
        m.repeat_count = 2;
        m.events.push(MacroEvent { hid_keycode: 0x04, is_down: true, delay_ms: 50 });
        m.events.push(MacroEvent { hid_keycode: 0x04, is_down: false, delay_ms: 50 });

        let logical = build_macro_logical_report(7, &m);
        assert_eq!(logical[0], 0x09);
        assert_eq!(logical[1], 0x83);
        assert_eq!(logical[2], 7);
        assert_eq!(logical[28], 2);
        assert_eq!([logical[129], logical[130]], checksum16(&logical[3..129]));

        let wired_chunks = chunk_macro_report(&logical, false);
        assert_eq!(wired_chunks[2][1], 0x40);
        let wireless_chunks = chunk_macro_report(&logical, true);
        assert_eq!(wireless_chunks[2][1], 0x0C);
    }

    #[test]
    fn test_parse_wireless_battery_and_ack() {
        // 0x4010: awake=1, battery=8 -> 80%
        let evt = parse_usb_input_report(&[0x03, 0x10, 0x40, 0x01, 0x08]).unwrap();
        assert_eq!(evt, DeviceEvent::WirelessStatus { awake: true, battery_percent: Some(80) });

        // 0x5010: ACK
        let ack = parse_usb_input_report(&[0x03, 0x10, 0x50, 0x00, 0x00]).unwrap();
        assert_eq!(ack, DeviceEvent::WirelessAck { acked: true });
    }
}
