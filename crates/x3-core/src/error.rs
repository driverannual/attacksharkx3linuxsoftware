use thiserror::Error;

pub type Result<T> = std::result::Result<T, X3Error>;

#[derive(Debug, Error)]
pub enum X3Error {
    #[error("Attack Shark X3 mouse not found (check USB/2.4 GHz dongle connection and udev rules)")]
    DeviceNotFound,

    #[error("HID configuration interface (UsagePage 0x000B) not found on device")]
    FeatureInterfaceNotFound,

    #[error("mouse is currently asleep; move or click it to wake before applying settings")]
    DeviceAsleep,

    #[error("2.4 GHz wireless device did not acknowledge command after {attempts} attempts")]
    WirelessAckTimeout { attempts: u32 },

    #[error("invalid parameter `{field}`: {reason}")]
    InvalidParameter {
        field: &'static str,
        reason: String,
    },

    #[error("HID transport error: {0}")]
    Hid(#[from] hidapi::HidError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("configuration serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}
