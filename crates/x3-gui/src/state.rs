//! Shared application state connecting the GTK4 UI thread with `x3-core`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use x3_core::{AppConfig, ConnectionMode, LiveDeviceState, MacroDefinition, MouseProfile, X3Device};

/// Live connection & telemetry snapshot shown in the window header, power page, and tray.
#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub connected: bool,
    pub mode: Option<ConnectionMode>,
    pub battery_percent: Option<u8>,
    pub awake: bool,
}

impl Default for DeviceSnapshot {
    fn default() -> Self {
        Self {
            connected: false,
            mode: None,
            battery_percent: None,
            awake: true,
        }
    }
}

/// Shared state held by the GTK4 main window and all preference pages.
pub struct AppState {
    pub config: AppConfig,
    pub device: Arc<Mutex<Option<X3Device>>>,
    /// Snapshot of the last mouse hardware profile/macros synced (or loaded from disk).
    last_applied_profile: MouseProfile,
    last_applied_macros: Vec<MacroDefinition>,
    /// Optional UI callback invoked whenever `has_mouse_changes()` transitions.
    on_dirty_change: Option<Rc<dyn Fn(bool)>>,
}

pub type SharedState = Rc<RefCell<AppState>>;

impl AppState {
    pub fn new() -> SharedState {
        let config = AppConfig::load_default().unwrap_or_default();
        let last_applied_profile = config.active_profile().clone();
        let last_applied_macros = config.macros.clone();
        let initial_dev = X3Device::open().ok();
        Rc::new(RefCell::new(Self {
            config,
            device: Arc::new(Mutex::new(initial_dev)),
            last_applied_profile,
            last_applied_macros,
            on_dirty_change: None,
        }))
    }

    /// Register a callback notified whenever pending mouse hardware changes exist.
    pub fn set_dirty_callback(&mut self, cb: Rc<dyn Fn(bool)>) {
        let changed = self.has_mouse_changes();
        cb(changed);
        self.on_dirty_change = Some(cb);
    }

    /// Returns `true` ONLY when mouse hardware settings (profile or macros) differ
    /// from the last applied baseline. App-only settings (theme, tray) are excluded.
    pub fn has_mouse_changes(&self) -> bool {
        self.config.active_profile() != &self.last_applied_profile
            || self.config.macros != self.last_applied_macros
    }

    /// Re-evaluate mouse hardware diff and update UI sensitivity (e.g. Apply button).
    pub fn notify_mouse_changed(&self) {
        if let Some(ref cb) = self.on_dirty_change {
            cb(self.has_mouse_changes());
        }
    }

    /// Mark the current profile & macros as cleanly applied to the mouse hardware.
    pub fn mark_applied(&mut self) {
        self.last_applied_profile = self.config.active_profile().clone();
        self.last_applied_macros = self.config.macros.clone();
        self.notify_mouse_changed();
    }

    /// Discard unsaved mouse hardware changes and revert to the last applied baseline.
    pub fn discard_mouse_changes(&mut self) {
        *self.config.active_profile_mut() = self.last_applied_profile.clone();
        self.config.macros = self.last_applied_macros.clone();
        self.notify_mouse_changed();
    }

    /// Attempt to (re)connect to a Wired or 2.4 GHz Attack Shark X3 mouse.
    pub fn reconnect(&mut self) -> Result<ConnectionMode, String> {
        let dev = X3Device::open().map_err(|e| e.to_string())?;
        let mode = dev.mode();
        *self.device.lock().unwrap() = Some(dev);
        Ok(mode)
    }

    /// Query the current device connection & live battery telemetry.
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
                }
            }
            None => DeviceSnapshot::default(),
        }
    }
}
