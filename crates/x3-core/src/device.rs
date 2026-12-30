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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionMode {
    Wired,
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

#[derive(Debug, Clone)]
pub struct DiscoveredDevice {
    pub mode: ConnectionMode,
    pub feature_path: CString,
    pub monitor_path: Option<CString>,
    pub input_path: Option<CString>,
    pub product_string: Option<String>,
    pub serial_number: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LiveDeviceState {
    pub mode: ConnectionMode,
    pub battery_percent: Option<u8>,
    pub awake: bool,
    pub charging: bool,
    pub disconnected: bool,
    pub last_heartbeat: Option<Instant>,
    pub reported_dpi_index: Option<usize>,
    pub last_event: Option<DeviceEvent>,
}

impl LiveDeviceState {
    fn new(mode: ConnectionMode) -> Self {
        Self {
            mode,
            battery_percent: None,
            awake: true,
            charging: mode == ConnectionMode::Wired,
            disconnected: false,
            last_heartbeat: None,
            reported_dpi_index: None,
            last_event: None,
        }
    }

    pub fn is_heartbeat_stale(&self) -> bool {
        if self.mode != ConnectionMode::Wireless24G || self.charging {
            return false;
        }
        match self.last_heartbeat {
            Some(ts) => ts.elapsed() > Duration::from_millis(WIRELESS_HEARTBEAT_TIMEOUT_MS),
            None => false,
        }
    }
}

pub fn discover_devices() -> Result<Vec<DiscoveredDevice>> {
    let api = HidApi::new()?;
    let mut found = Vec::new();

    for mode in [ConnectionMode::Wired, ConnectionMode::Wireless24G] {
        let (vid, pid) = mode.vid_pid();
        let mut feature_path: Option<CString> = None;
        let mut monitor_path: Option<CString> = None;
        let mut input_path: Option<CString> = None;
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
            } else if info.usage_page() == HID_MOUSE_USAGE_PAGE
                && info.usage() == HID_MOUSE_USAGE
            {
                input_path = Some(info.path().to_owned());
            }
        }

        if let Some(fp) = feature_path {
            found.push(DiscoveredDevice {
                mode,
                feature_path: fp,
                monitor_path,
                input_path,
                product_string,
                serial_number,
            });
        }
    }

    Ok(found)
}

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
    pub fn open() -> Result<Self> {
        let devices = discover_devices()?;
        let target = devices.into_iter().next().ok_or(X3Error::DeviceNotFound)?;
        Self::open_discovered(&target)
    }

    pub fn open_mode(mode: ConnectionMode) -> Result<Self> {
        let devices = discover_devices()?;
        let target = devices
            .into_iter()
            .find(|d| d.mode == mode)
            .ok_or(X3Error::DeviceNotFound)?;
        Self::open_discovered(&target)
    }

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
                let input_path_clone = if info.mode == ConnectionMode::Wireless24G {
                    info.input_path.clone()
                } else {
                    None
                };

                monitor_thread = Some(thread::spawn(move || {
                    monitor_loop(
                        mon_dev,
                        input_path_clone,
                        state_clone,
                        ack_clone,
                        stop_clone,
                    );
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

    pub fn live_state(&self) -> LiveDeviceState {
        self.live_state.lock().unwrap().clone()
    }

    pub fn set_initial_charging_hint(&self) {
        let mut st = self.live_state.lock().unwrap();
        if st.mode == ConnectionMode::Wireless24G && st.battery_percent.is_none() {
            st.charging = true;
            st.awake = true;
            st.last_heartbeat = Instant::now().checked_sub(Duration::from_secs(60));
        }
    }

    pub fn wait_for_battery(&self, timeout: Duration) -> Option<u8> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            let st = self.live_state.lock().unwrap();
            if st.charging {
                return None;
            }
            if let Some(pct) = st.battery_percent {
                return Some(pct);
            }
            drop(st);
            thread::sleep(Duration::from_millis(50));
        }
        self.live_state.lock().unwrap().battery_percent
    }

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

    pub fn send_sync_preamble(&self) -> Result<()> {
        let pkt = build_sync_preamble();
        self.send_feature_packet(&pkt)
    }

    pub fn apply_dpi_and_sensor(&self, profile: &MouseProfile) -> Result<()> {
        profile.validate()?;
        let pkt = build_dpi_sensor_report(profile);
        self.send_feature_packet(&pkt)
    }

    pub fn apply_light_power_debounce(&self, profile: &MouseProfile) -> Result<()> {
        profile.validate()?;
        let pkt = build_light_power_debounce_report(profile);
        self.send_feature_packet(&pkt)
    }

    pub fn apply_polling_rate(&self, rate: PollingRate) -> Result<()> {
        let pkt = build_polling_rate_report(rate);
        self.send_feature_packet(&pkt)
    }

    pub fn apply_button_mappings(&self, profile: &MouseProfile) -> Result<()> {
        let pkt = build_button_map_report(profile);
        self.send_feature_packet(&pkt)
    }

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

    pub fn apply_profile(
        &self,
        profile: &MouseProfile,
        macros: &[MacroDefinition],
        send_preamble: bool,
    ) -> Result<()> {
        profile.validate()?;

        if self.mode == ConnectionMode::Wireless24G {
            let state = self.live_state();
            if (!state.awake || state.is_heartbeat_stale()) && !state.charging {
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

fn apply_monitor_event(
    st: &mut LiveDeviceState,
    evt: DeviceEvent,
    skip_next_battery: &mut bool,
    now: Instant,
) {
    st.last_event = Some(evt);
    match evt {
        DeviceEvent::ExternalCharging => {
            st.charging = true;
            st.awake = true;
            st.battery_percent = None;
            st.last_heartbeat = Some(now);
            *skip_next_battery = true;
        }
        DeviceEvent::DpiStageChanged { stage_index } => {
            st.reported_dpi_index = Some(stage_index);
        }
        DeviceEvent::WirelessStatus {
            awake,
            battery_percent,
        } => {
            let heartbeat_gap = st.last_heartbeat.is_some_and(|ts| {
                now.saturating_duration_since(ts)
                    > Duration::from_millis(WIRELESS_HEARTBEAT_TIMEOUT_MS)
            });
            let waking_up = !st.awake || heartbeat_gap;
            st.awake = awake;
            st.last_heartbeat = Some(now);
            if !awake {
                st.charging = false;
                *skip_next_battery = true;
            } else if *skip_next_battery || waking_up {
                *skip_next_battery = false;
            } else {
                st.charging = false;
                if let Some(pct) = battery_percent {
                    st.battery_percent = Some(pct);
                }
            }
        }
        DeviceEvent::BatteryLevel { percent } => {
            if !st.charging {
                st.battery_percent = Some(percent);
            }
        }
        _ => {}
    }
}

fn open_nonblocking_input(path: &CString) -> Option<HidDevice> {
    let api = HidApi::new().ok()?;
    let dev = api.open_path(path).ok()?;
    let _ = dev.set_blocking_mode(false);
    Some(dev)
}

fn drain_input_activity(dev: &HidDevice) -> bool {
    let mut buf = [0u8; 64];
    let mut saw_any = false;
    for _ in 0..64 {
        match dev.read(&mut buf) {
            Ok(n) if n > 0 => {
                saw_any = true;
            }
            _ => break,
        }
    }
    saw_any
}

fn monitor_loop(
    dev: HidDevice,
    input_path: Option<CString>,
    live_state: Arc<Mutex<LiveDeviceState>>,
    wireless_ack: Arc<AtomicBool>,
    stop_flag: Arc<AtomicBool>,
) {
    let mut buf = [0u8; 64];
    let mut skip_next_battery = false;
    let mut consecutive_errors = 0u8;
    let mut input_dev: Option<HidDevice> = None;
    let mut input_active_since: Option<Instant> = None;
    let mut last_input_poll = Instant::now();

    while !stop_flag.load(Ordering::Relaxed) {
        match dev.read_timeout(&mut buf, 100) {
            Ok(len) if len >= 5 => {
                consecutive_errors = 0;
                if let Some(evt) = parse_usb_input_report(&buf[..len]) {
                    if let DeviceEvent::WirelessAck { acked } = evt {
                        if acked {
                            wireless_ack.store(true, Ordering::SeqCst);
                        }
                    }
                    let mut st = live_state.lock().unwrap();
                    apply_monitor_event(&mut st, evt, &mut skip_next_battery, Instant::now());
                    if matches!(
                        evt,
                        DeviceEvent::WirelessStatus { .. } | DeviceEvent::ExternalCharging
                    ) {
                        input_dev = None;
                        input_active_since = None;
                    }
                }
            }
            Ok(_) => {
                consecutive_errors = 0;
            }
            Err(_) => {
                consecutive_errors = consecutive_errors.saturating_add(1);
                if consecutive_errors >= 4 {
                    live_state.lock().unwrap().disconnected = true;
                    break;
                }
                thread::sleep(Duration::from_millis(250));
            }
        }

        if let Some(ref in_path) = input_path {
            if last_input_poll.elapsed() >= Duration::from_millis(400) {
                last_input_poll = Instant::now();
                let need_probe = {
                    let st = live_state.lock().unwrap();
                    !st.charging
                        && st.last_heartbeat.map_or(true, |ts| {
                            ts.elapsed() >= Duration::from_millis(EXTERNAL_CHARGING_SILENCE_MS)
                        })
                };

                if need_probe {
                    if input_dev.is_none() {
                        input_dev = open_nonblocking_input(in_path);
                        if let Some(ref d) = input_dev {
                            let _ = drain_input_activity(d);
                        }
                    }
                    if let Some(ref d) = input_dev {
                        if drain_input_activity(d) {
                            let start = *input_active_since.get_or_insert_with(Instant::now);
                            if start.elapsed()
                                >= Duration::from_millis(EXTERNAL_CHARGING_INPUT_CONFIRM_MS)
                            {
                                let mut st = live_state.lock().unwrap();
                                st.charging = true;
                                st.awake = true;
                                st.battery_percent = None;
                                skip_next_battery = true;
                                input_dev = None;
                                input_active_since = None;
                            }
                        } else if input_active_since
                            .is_some_and(|s| s.elapsed() > Duration::from_secs(6))
                        {
                            input_active_since = None;
                        }
                    }
                } else {
                    input_dev = None;
                    input_active_since = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heartbeat_stale_suppressed_while_charging() {
        let mut st = LiveDeviceState::new(ConnectionMode::Wireless24G);
        st.last_heartbeat = Some(Instant::now() - Duration::from_secs(30));
        assert!(st.is_heartbeat_stale());

        st.charging = true;
        assert!(!st.is_heartbeat_stale());
    }

    #[test]
    fn test_external_charging_and_unplug_skips_70_glitch() {
        let mut st = LiveDeviceState::new(ConnectionMode::Wireless24G);
        let mut skip = false;
        let t0 = Instant::now();

        apply_monitor_event(
            &mut st,
            DeviceEvent::WirelessStatus {
                awake: true,
                battery_percent: Some(90),
            },
            &mut skip,
            t0,
        );
        assert!(!st.charging);
        assert_eq!(st.battery_percent, Some(90));

        apply_monitor_event(
            &mut st,
            DeviceEvent::ExternalCharging,
            &mut skip,
            t0 + Duration::from_secs(2),
        );
        assert!(st.charging);
        assert!(st.awake);
        assert_eq!(st.battery_percent, None);

        apply_monitor_event(
            &mut st,
            DeviceEvent::WirelessStatus {
                awake: true,
                battery_percent: Some(70),
            },
            &mut skip,
            t0 + Duration::from_secs(30),
        );
        assert!(st.charging);
        assert_eq!(st.battery_percent, None);

        apply_monitor_event(
            &mut st,
            DeviceEvent::WirelessStatus {
                awake: true,
                battery_percent: Some(100),
            },
            &mut skip,
            t0 + Duration::from_secs(32),
        );
        assert!(!st.charging);
        assert_eq!(st.battery_percent, Some(100));
    }

    #[test]
    fn test_external_charging_survives_single_stray_heartbeat() {
        let mut st = LiveDeviceState::new(ConnectionMode::Wireless24G);
        let mut skip = false;
        let t0 = Instant::now();

        apply_monitor_event(&mut st, DeviceEvent::ExternalCharging, &mut skip, t0);
        assert!(st.charging);

        apply_monitor_event(
            &mut st,
            DeviceEvent::WirelessStatus {
                awake: true,
                battery_percent: Some(90),
            },
            &mut skip,
            t0 + Duration::from_millis(200),
        );
        assert!(st.charging);
        assert_eq!(st.battery_percent, None);

        apply_monitor_event(
            &mut st,
            DeviceEvent::WirelessStatus {
                awake: true,
                battery_percent: Some(70),
            },
            &mut skip,
            t0 + Duration::from_secs(20),
        );
        assert!(st.charging);
        assert_eq!(st.battery_percent, None);

        apply_monitor_event(
            &mut st,
            DeviceEvent::WirelessStatus {
                awake: true,
                battery_percent: Some(100),
            },
            &mut skip,
            t0 + Duration::from_secs(22),
        );
        assert!(!st.charging);
        assert_eq!(st.battery_percent, Some(100));
    }
}
