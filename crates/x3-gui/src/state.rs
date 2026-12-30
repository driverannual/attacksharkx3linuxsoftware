use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use x3_core::{AppConfig, ConnectionMode, LiveDeviceState, MacroDefinition, MouseProfile, X3Device};

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub connected: bool,
    pub mode: Option<ConnectionMode>,
    pub battery_percent: Option<u8>,
    pub awake: bool,
    pub charging: bool,
}

impl Default for DeviceSnapshot {
    fn default() -> Self {
        Self {
            connected: false,
            mode: None,
            battery_percent: None,
            awake: true,
            charging: false,
        }
    }
}

pub struct AppState {
    pub config: AppConfig,
    pub device: Arc<Mutex<Option<X3Device>>>,
    last_snapshot: RefCell<DeviceSnapshot>,
    last_applied_profile: MouseProfile,
    last_applied_macros: Vec<MacroDefinition>,
    on_dirty_change: Option<Rc<dyn Fn(bool)>>,
}

pub type SharedState = Rc<RefCell<AppState>>;

impl AppState {
    pub fn new() -> SharedState {
        let config = AppConfig::load_default().unwrap_or_default();
        let last_applied_profile = config.active_profile().clone();
        let last_applied_macros = config.macros.clone();
        let initial_dev = X3Device::open().ok();
        if std::env::var("X3_INITIAL_CHARGING").as_deref() == Ok("1") {
            if let Some(ref dev) = initial_dev {
                dev.set_initial_charging_hint();
            }
        }
        Rc::new(RefCell::new(Self {
            config,
            device: Arc::new(Mutex::new(initial_dev)),
            last_snapshot: RefCell::new(DeviceSnapshot::default()),
            last_applied_profile,
            last_applied_macros,
            on_dirty_change: None,
        }))
    }

    pub fn set_dirty_callback(&mut self, cb: Rc<dyn Fn(bool)>) {
        let changed = self.has_mouse_changes();
        cb(changed);
        self.on_dirty_change = Some(cb);
    }

    pub fn has_mouse_changes(&self) -> bool {
        self.config.active_profile() != &self.last_applied_profile
            || self.config.macros != self.last_applied_macros
    }

    pub fn notify_mouse_changed(&self) {
        if let Some(ref cb) = self.on_dirty_change {
            cb(self.has_mouse_changes());
        }
    }

    pub fn mark_applied(&mut self) {
        self.last_applied_profile = self.config.active_profile().clone();
        self.last_applied_macros = self.config.macros.clone();
        self.notify_mouse_changed();
    }

    pub fn discard_mouse_changes(&mut self) {
        *self.config.active_profile_mut() = self.last_applied_profile.clone();
        self.config.macros = self.last_applied_macros.clone();
        self.notify_mouse_changed();
    }

    pub fn reconnect(&mut self) -> Result<ConnectionMode, String> {
        let dev = X3Device::open().map_err(|e| e.to_string())?;
        let mode = dev.mode();
        *self.device.lock().unwrap() = Some(dev);
        Ok(mode)
    }

    pub fn snapshot(&self) -> DeviceSnapshot {
        let Ok(mut guard) = self.device.try_lock() else {
            return self.last_snapshot.borrow().clone();
        };
        let snap = match guard.as_ref() {
            Some(dev) => {
                let live: LiveDeviceState = dev.live_state();
                if live.disconnected {
                    *guard = None;
                    DeviceSnapshot::default()
                } else {
                    DeviceSnapshot {
                        connected: true,
                        mode: Some(dev.mode()),
                        battery_percent: live.battery_percent,
                        awake: live.awake && !live.is_heartbeat_stale(),
                        charging: live.charging,
                    }
                }
            }
            None => DeviceSnapshot::default(),
        };
        *self.last_snapshot.borrow_mut() = snap.clone();
        snap
    }
}
