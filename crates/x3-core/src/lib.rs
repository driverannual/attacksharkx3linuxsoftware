//! Core hardware protocol, profile models, config persistence, and Linux
//! `hidraw` transport for the Attack Shark X3 mouse.

pub mod button;
pub mod config;
pub mod constants;
pub mod device;
pub mod error;
pub mod keycodes;
pub mod profile;
pub mod protocol;

pub use button::{ButtonAction, PhysicalButton};
pub use config::{AppConfig, AppLanguage, AppSettings, AppTheme};
pub use device::{discover_devices, ConnectionMode, DiscoveredDevice, LiveDeviceState, X3Device};
pub use error::{Result, X3Error};
pub use profile::{
    DpiStage, KeyFireAction, LiftOffDistance, LightMode, MacroBlock, MacroCompileInfo,
    MacroDefinition, MacroEvent, MacroRepeatMode, MouseProfile, PollingRate, Rgb,
};
pub use protocol::DeviceEvent;
