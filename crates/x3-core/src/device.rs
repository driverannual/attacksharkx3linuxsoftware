//! USB HID (`hidraw`) transport, background notification listener, and 2.4 GHz
//! ACK retry logic for the Attack Shark X3 mouse.

use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use hidapi::{HidApi, HidDevice};

use crate::button::ButtonAction;
use crate::constants::*;
use crate::error::{Result, X3Error};
use crate::profile::{MacroDefinition, MouseProfile, PollingRate};
use crate::protocol::{
    build_button_map_report, build_dpi_sensor_report, build_light_power_debounce_report,
    build_macro_logical_report, build_polling_rate_report, build_sync_preamble, chunk_macro_report,
    parse_usb_input_report, DeviceEvent,
};

/// Active physical transport mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionMode {
    /// Direct USB-C cable (`VID 0x1D57, PID 0xFA61`).
    Wired,
    /// 2.4 GHz USB receiver dongle (`VID 0x1D57, PID 0xFA60`).
    Wireless24G,
}

impl ConnectionMode {
    pub const fn vid_pid(self) -> (u16, u16) {
        match self {
            Self::Wired => (WIRED_VID, WIRED_PID),
            Self::Wireless24G => (WIRELESS_VID, WIRELESS_PID),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Wired => "Wired USB",
            Self::Wireless24G => "2.4 GHz Wireless",
        }
    }
}

/// Discovered Attack Shark X3 HID paths for one connection mode.
#[derive(Debug, Clone)]
pub struct DiscoveredDevice {
    pub mode: ConnectionMode,
    pub feature_path: CString,
    pub monitor_path: Option<CString>,
    pub product_string: Option<String>,
    pub serial_number: Option<String>,
}

/// Live device telemetry updated asynchronously by the Report `0x03` monitor thread.
#[derive(Debug, Clone)]
pub struct LiveDeviceState {
    pub mode: ConnectionMode,
    /// Battery percentage (`10..=100`), if reported by wireless heartbeat / battery event.
    pub battery_percent: Option<u8>,
    /// Whether the mouse is awake (always `true` when wired; tracks `0x4010` heartbeat on 2.4 GHz).
    pub awake: bool,
    /// Timestamp of the last received `0x4010` heartbeat.
    pub last_heartbeat: Option<Instant>,
    /// Most recently reported active DPI stage index (`0..8`), if the user pressed the DPI button.
    pub reported_dpi_index: Option<usize>,
    /// Most recently decoded [`DeviceEvent`].
    pub last_event: Option<DeviceEvent>,
}

impl LiveDeviceState {
    fn new(mode: ConnectionMode) -> Self {
        Self {
            mode,
            battery_percent: None,
            awake: true,
            last_heartbeat: None,
            reported_dpi_index: None,
            last_event: None,
        }
    }

    /// Returns `true` if a 2.4 GHz mouse has gone silent beyond the 6-second heartbeat window.
    pub fn is_heartbeat_stale(&self) -> bool {
        if self.mode != ConnectionMode::Wireless24G {
            return false;
        }
        match self.last_heartbeat {
            Some(ts) => ts.elapsed() > Duration::from_millis(WIRELESS_HEARTBEAT_TIMEOUT_MS),
            None => false,
        }
    }
}

/// Enumerate all connected Attack Shark X3 devices (Wired USB and/or 2.4 GHz Dongle).
pub fn discover_devices() -> Result<Vec<DiscoveredDevice>> {
    let api = HidApi::new()?;
    let mut found = Vec::new();

    for mode in [ConnectionMode::Wired, ConnectionMode::Wireless24G] {
        let (vid, pid) = mode.vid_pid();
        let mut feature_path: Option<CString> = None;
        let mut monitor_path: Option<CString> = None;
        let mut product_string: Option<String> = None;
        let mut serial_number: Option<String> = None;

        for info in api.device_list() {
            if info.vendor_id() != vid || info.product_id() != pid {
                continue;
            }
            if product_string.is_none() {
                product_string = info.product_string().map(|s| s.to_string());
            }
            if serial_number.is_none() {
                serial_number = info.serial_number().map(|s| s.to_string());
            }

            if info.usage_page() == HID_FEATURE_USAGE_PAGE && info.usage() == HID_FEATURE_USAGE {
                feature_path = Some(info.path().to_owned());
            } else if info.usage_page() == HID_MONITOR_USAGE_PAGE
                && info.usage() == HID_MONITOR_USAGE
            {
                monitor_path = Some(info.path().to_owned());
            }
        }

        if let Some(fp) = feature_path {
            found.push(DiscoveredDevice {
                mode,
                feature_path: fp,
                monitor_path,
                product_string,
                serial_number,
            });
        }
    }

    Ok(found)
}

/// Active handle to an Attack Shark X3 mouse with background Report `0x03` monitoring.
pub struct X3Device {
    mode: ConnectionMode,
    feature_dev: Mutex<HidDevice>,
    live_state: Arc<Mutex<LiveDeviceState>>,
    wireless_ack: Arc<AtomicBool>,
    has_monitor: bool,
    stop_flag: Arc<AtomicBool>,
    monitor_thread: Option<JoinHandle<()>>,
}

impl X3Device {
    /// Auto-detect and open the Attack Shark X3 (prefers Wired USB over 2.4 GHz Dongle).
    pub fn open() -> Result<Self> {
        let devices = discover_devices()?;
        let target = devices.into_iter().next().ok_or(X3Error::DeviceNotFound)?;
        Self::open_discovered(&target)
    }

    /// Open a specific connection mode (`Wired` or `Wireless24G`).
    pub fn open_mode(mode: ConnectionMode) -> Result<Self> {
        let devices = discover_devices()?;
        let target = devices
            .into_iter()
            .find(|d| d.mode == mode)
            .ok_or(X3Error::DeviceNotFound)?;
        Self::open_discovered(&target)
    }

    /// Open a previously discovered device descriptor.
    pub fn open_discovered(info: &DiscoveredDevice) -> Result<Self> {
        let api = HidApi::new()?;
        let feature_dev = api.open_path(&info.feature_path)?;

        let live_state = Arc::new(Mutex::new(LiveDeviceState::new(info.mode)));
        let wireless_ack = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::new(AtomicBool::new(false));

        let mut monitor_thread = None;
        let mut has_monitor = false;

        if let Some(ref mon_path) = info.monitor_path {
            if let Ok(mon_dev) = api.open_path(mon_path) {
                has_monitor = true;
                let state_clone = Arc::clone(&live_state);
                let ack_clone = Arc::clone(&wireless_ack);
                let stop_clone = Arc::clone(&stop_flag);

                monitor_thread = Some(thread::spawn(move || {
                    monitor_loop(mon_dev, state_clone, ack_clone, stop_clone);
                }));
            }
        }

        Ok(Self {
            mode: info.mode,
            feature_dev: Mutex::new(feature_dev),
            live_state,
            wireless_ack,
            has_monitor,
            stop_flag,
            monitor_thread,
        })
    }

    pub fn mode(&self) -> ConnectionMode {
        self.mode
    }

    /// Snapshot of the latest live telemetry (battery, awake state, reported DPI stage).
    pub fn live_state(&self) -> LiveDeviceState {
        self.live_state.lock().unwrap().clone()
    }

    /// Wait up to `timeout` for at least one wireless heartbeat/battery event (useful for CLI `battery`).
    pub fn wait_for_battery(&self, timeout: Duration) -> Option<u8> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if let Some(pct) = self.live_state.lock().unwrap().battery_percent {
                return Some(pct);
            }
            thread::sleep(Duration::from_millis(50));
        }
        self.live_state.lock().unwrap().battery_percent
    }

    /// Send a raw feature report with 2.4 GHz ACK retry handling when operating wirelessly.
    pub fn send_feature_packet(&self, packet: &[u8]) -> Result<()> {
        match self.mode {
            ConnectionMode::Wired => {
                let dev = self.feature_dev.lock().unwrap();
                dev.send_feature_report(packet)?;
                drop(dev);
                thread::sleep(Duration::from_millis(120));
                Ok(())
            }
            ConnectionMode::Wireless24G => {
                if !self.has_monitor {
                    let dev = self.feature_dev.lock().unwrap();
                    dev.send_feature_report(packet)?;
                    drop(dev);
                    thread::sleep(Duration::from_millis(500));
                    return Ok(());
                }

                self.wireless_ack.store(false, Ordering::SeqCst);
                for _attempt in 0..WIRELESS_MAX_RETRIES {
                    {
                        let dev = self.feature_dev.lock().unwrap();
                        dev.send_feature_report(packet)?;
                    }
                    // Poll for 0x5010 ACK for up to 500 ms
                    for _ in 0..20 {
                        if self.wireless_ack.load(Ordering::SeqCst) {
                            thread::sleep(Duration::from_millis(150));
                            return Ok(());
                        }
                        thread::sleep(Duration::from_millis(25));
                    }
                }
                Err(X3Error::WirelessAckTimeout {
                    attempts: WIRELESS_MAX_RETRIES,
                })
            }
        }
    }

    /// Send Report `0x0C` full sync preamble.
    pub fn send_sync_preamble(&self) -> Result<()> {
        let pkt = build_sync_preamble();
        self.send_feature_packet(&pkt)
    }

    /// Send Report `0x04` (DPI stages, active stage, LOD, Ripple, Angle Snap, Motion Sync, DPI LEDs).
    pub fn apply_dpi_and_sensor(&self, profile: &MouseProfile) -> Result<()> {
        profile.validate()?;
        let pkt = build_dpi_sensor_report(profile);
        self.send_feature_packet(&pkt)
    }

    /// Send Report `0x05` (RGB mode/color/brightness/speed, sleep timers, key debounce).
    pub fn apply_light_power_debounce(&self, profile: &MouseProfile) -> Result<()> {
        profile.validate()?;
        let pkt = build_light_power_debounce_report(profile);
        self.send_feature_packet(&pkt)
    }

    /// Send Report `0x06` (Polling rate: 125 / 250 / 500 / 1000 Hz).
    pub fn apply_polling_rate(&self, rate: PollingRate) -> Result<()> {
        let pkt = build_polling_rate_report(rate);
        self.send_feature_packet(&pkt)
    }

    /// Send Report `0x08` (All 18 button bindings).
    pub fn apply_button_mappings(&self, profile: &MouseProfile) -> Result<()> {
        let pkt = build_button_map_report(profile);
        self.send_feature_packet(&pkt)
    }

    /// Upload Report `0x09` (Macro split into 3 x 64-byte HID Feature chunks).
    pub fn upload_macro(
        &self,
        button_slot_1based: u8,
        macro_def: &MacroDefinition,
    ) -> Result<()> {
        let logical = build_macro_logical_report(button_slot_1based, macro_def);
        let is_wireless = self.mode == ConnectionMode::Wireless24G;
        let chunks = chunk_macro_report(&logical, is_wireless);

        if !is_wireless {
            for chunk in &chunks {
                let dev = self.feature_dev.lock().unwrap();
                dev.send_feature_report(chunk)?;
                drop(dev);
                thread::sleep(Duration::from_millis(200));
            }
            thread::sleep(Duration::from_millis(300));
            Ok(())
        } else {
            self.wireless_ack.store(false, Ordering::SeqCst);
            for _attempt in 0..WIRELESS_MAX_RETRIES {
                for chunk in &chunks {
                    {
                        let dev = self.feature_dev.lock().unwrap();
                        dev.send_feature_report(chunk)?;
                    }
                    thread::sleep(Duration::from_millis(350));
                }
                for _ in 0..20 {
                    if self.wireless_ack.load(Ordering::SeqCst) {
                        thread::sleep(Duration::from_millis(200));
                        return Ok(());
                    }
                    thread::sleep(Duration::from_millis(25));
                }
            }
            Err(X3Error::WirelessAckTimeout {
                attempts: WIRELESS_MAX_RETRIES,
            })
        }
    }

    /// Push a complete [`MouseProfile`] (and any assigned macros) to the mouse.
    pub fn apply_profile(
        &self,
        profile: &MouseProfile,
        macros: &[MacroDefinition],
        send_preamble: bool,
    ) -> Result<()> {
        profile.validate()?;

        if self.mode == ConnectionMode::Wireless24G {
            let state = self.live_state();
            if !state.awake {
                return Err(X3Error::DeviceAsleep);
            }
        }

        if send_preamble {
            self.send_sync_preamble()?;
        }
        self.apply_dpi_and_sensor(profile)?;
        self.apply_light_power_debounce(profile)?;
        self.apply_polling_rate(profile.polling_rate)?;
        self.apply_button_mappings(profile)?;

        for (slot_idx, action) in profile.buttons.iter().enumerate() {
            if let ButtonAction::Macro { macro_name } = action {
                if let Some(m) = macros.iter().find(|m| &m.name == macro_name && m.enabled) {
                    self.upload_macro((slot_idx + 1) as u8, m)?;
                }
            }
        }

        Ok(())
    }
}

impl Drop for X3Device {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.monitor_thread.take() {
            let _ = handle.join();
        }
    }
}

/// Background reader loop for `UsagePage 0x000A` Input Reports (Report ID `0x03`).
fn monitor_loop(
    dev: HidDevice,
    live_state: Arc<Mutex<LiveDeviceState>>,
    wireless_ack: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
) {
    let mut buf = [0u8; 64];
    while !stop_flag.load(Ordering::Relaxed) {
        match dev.read_timeout(&mut buf, 100) {
            Ok(len) if len >= 5 => {
                if let Some(evt) = parse_usb_input_report(&buf[..len]) {
                    if let DeviceEvent::WirelessAck { acked } = evt {
                        if acked {
                            wireless_ack.store(true, Ordering::SeqCst);
                        }
                    }
                    let mut st = live_state.lock().unwrap();
                    st.last_event = Some(evt);
                    match evt {
                        DeviceEvent::DpiStageChanged { stage_index } => {
                            st.reported_dpi_index = Some(stage_index);
                        }
                        DeviceEvent::WirelessStatus {
                            awake,
                            battery_percent,
                        } => {
                            st.awake = awake;
                            st.last_heartbeat = Some(Instant::now());
                            if let Some(pct) = battery_percent {
                                st.battery_percent = Some(pct);
                            }
                        }
                        DeviceEvent::BatteryLevel { percent } => {
                            st.battery_percent = Some(percent);
                        }
                        _ => {}
                    }
                }
            }
            Ok(_) => {}
            Err(_) => {
                // Device was likely unplugged; back off briefly until Drop or replug.
                thread::sleep(Duration::from_millis(250));
            }
        }
    }
}
