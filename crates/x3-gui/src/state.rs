//! Shared application state connecting the GTK4 UI thread with `x3-core`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use x3_core::{AppConfig, ConnectionMode, LiveDeviceState, X3Device};

/// Live connection & telemetry snapshot shown in the window header and power page.
#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub connected: bool,
    pub mode: Option<ConnectionMode>,
    pub battery_percent: Option<u8>,
    pub awake: bool,
    pub reported_dpi_index: Option<usize>,
}

impl Default for DeviceSnapshot {
    fn default() -> Self {
        Self {
            connected: false,
            mode: None,
            battery_percent: None,
            awake: true,
            reported_dpi_index: None,
        }
    }
}

/// Shared state held by the GTK4 main window and all preference pages.
pub struct AppState {
    pub config: AppConfig,
    pub device: Arc<Mutex<Option<X3Device>>>,
    pub dirty: bool,
}

pub type SharedState = Rc<RefCell<AppState>>;

impl AppState {
    pub fn new() -> SharedState {
        let config = AppConfig::load_default().unwrap_or_default();
        let initial_dev = X3Device::open().ok();
        Rc::new(RefCell::new(Self {
            config,
            device: Arc::new(Mutex::new(initial_dev)),
            dirty: false,
        }))
    }

    /// Attempt to (re)connect to a Wired or 2.4 GHz Attack Shark X3 mouse.
    pub fn reconnect(&mut self) -> Result<ConnectionMode, String> {
        let dev = X3Device::open().map_err(|e| e.to_string())?;
        let mode = dev.mode();
        *self.device.lock().unwrap() = Some(dev);
        Ok(mode)
    }

    /// Query the current device connection & live battery/DPI telemetry.
    pub fn snapshot(&self) -> DeviceSnapshot {
        let guard = self.device.lock().unwrap();
        match guard.as_ref() {
            Some(dev) => {
                let live: LiveDeviceState = dev.live_state();
                DeviceSnapshot {
                    connected: true,
                    mode: Some(dev.mode()),
                    battery_percent: live.battery_percent,
                    awake: live.awake && !live.is_heartbeat_stale(),
                    reported_dpi_index: live.reported_dpi_index,
                }
            }
            None => DeviceSnapshot::default(),
        }
    }
}
