//! Linux System Tray (StatusNotifierItem / AppIndicator) with live battery hover tooltip.

use std::io::Cursor;
use std::sync::mpsc::Sender;

use ksni::blocking::{Handle, TrayMethods};
use ksni::{Icon, MenuItem, ToolTip, Tray};
use x3_core::ConnectionMode;

use crate::state::DeviceSnapshot;

const TRAY_ICON_WHITE_PNG: &[u8] = include_bytes!("../../../assets/icons/iconWhite_64px.png");
const TRAY_ICON_BLACK_PNG: &[u8] = include_bytes!("../../../assets/icons/iconBlack_64px.png");

/// Commands sent from the tray D-Bus thread back to the GTK main loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    ShowWindow,
    Quit,
}

/// Decode an embedded PNG into a `ksni::Icon` (ARGB32 big-endian / network byte order).
fn decode_png_to_argb_icon(png_bytes: &[u8]) -> Option<Icon> {
    let mut decoder = png::Decoder::new(Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let raw = &buf[..info.buffer_size()];

    let width = info.width as i32;
    let height = info.height as i32;
    let mut argb = Vec::with_capacity((info.width * info.height * 4) as usize);

    match info.color_type {
        png::ColorType::Rgba => {
            for px in raw.chunks_exact(4) {
                argb.extend_from_slice(&[px[3], px[0], px[1], px[2]]);
            }
        }
        png::ColorType::Rgb => {
            for px in raw.chunks_exact(3) {
                argb.extend_from_slice(&[0xFF, px[0], px[1], px[2]]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for px in raw.chunks_exact(2) {
                argb.extend_from_slice(&[px[1], px[0], px[0], px[0]]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in raw {
                argb.extend_from_slice(&[0xFF, g, g, g]);
            }
        }
        _ => return None,
    }

    Some(Icon {
        width,
        height,
        data: argb,
    })
}

/// Format the concise hover tooltip string (e.g. `"Battery - 70%"`).
pub fn format_battery_tooltip(snap: &DeviceSnapshot) -> String {
    if !snap.connected {
        return "Attack Shark X3 - Disconnected".to_string();
    }
    match snap.mode {
        Some(ConnectionMode::Wired) => "Battery - Charging (Wired)".to_string(),
        Some(ConnectionMode::Wireless24G) => match (snap.battery_percent, snap.awake) {
            (Some(pct), true) => format!("Battery - {pct}%"),
            (Some(pct), false) => format!("Battery - {pct}% (Sleeping)"),
            (None, false) => "Battery - Sleeping".to_string(),
            (None, true) => "Battery - Reading...".to_string(),
        },
        None => "Attack Shark X3".to_string(),
    }
}

struct X3Tray {
    tooltip_title: String,
    tooltip_desc: String,
    use_dark_icon: bool,
    white_icon: Vec<Icon>,
    black_icon: Vec<Icon>,
    tx: Sender<TrayCommand>,
}

impl Tray for X3Tray {
    fn id(&self) -> String {
        "io.github.attackshark.X3".to_string()
    }

    fn title(&self) -> String {
        self.tooltip_title.clone()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        if self.use_dark_icon {
            self.black_icon.clone()
        } else {
            self.white_icon.clone()
        }
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.tooltip_title.clone(),
            description: self.tooltip_desc.clone(),
            icon_name: String::new(),
            icon_pixmap: Vec::new(),
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(TrayCommand::ShowWindow);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem {
                label: self.tooltip_title.clone(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Open Attack Shark X3".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.tx.send(TrayCommand::ShowWindow);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.tx.send(TrayCommand::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Handle wrapping the background StatusNotifierItem tray service.
pub struct TrayController {
    handle: Option<Handle<X3Tray>>,
    last_title: String,
    last_dark_icon: bool,
}

impl TrayController {
    /// Spawn the tray icon service on a dedicated background thread.
    /// Gracefully degrades to a no-op controller if D-Bus StatusNotifierWatcher is unavailable.
    pub fn spawn(tx: Sender<TrayCommand>, initial_snap: &DeviceSnapshot, use_dark_icon: bool) -> Self {
        let white_icon = decode_png_to_argb_icon(TRAY_ICON_WHITE_PNG)
            .into_iter()
            .collect();
        let black_icon = decode_png_to_argb_icon(TRAY_ICON_BLACK_PNG)
            .into_iter()
            .collect();

        let title = format_battery_tooltip(initial_snap);
        let desc = "Attack Shark X3 Mouse Driver".to_string();

        let tray = X3Tray {
            tooltip_title: title.clone(),
            tooltip_desc: desc,
            use_dark_icon,
            white_icon,
            black_icon,
            tx,
        };

        let handle = tray.spawn().ok();
        Self {
            handle,
            last_title: title,
            last_dark_icon: use_dark_icon,
        }
    }

    /// Update the live battery hover tooltip (only pushes over D-Bus when changed).
    pub fn update_telemetry(&mut self, snap: &DeviceSnapshot) {
        let new_title = format_battery_tooltip(snap);
        if new_title == self.last_title {
            return;
        }
        self.last_title = new_title.clone();
        if let Some(ref handle) = self.handle {
            handle.update(move |tray| {
                tray.tooltip_title = new_title;
            });
        }
    }

    /// Update tray icon light/dark variant if needed.
    pub fn set_use_dark_icon(&mut self, use_dark_icon: bool) {
        if use_dark_icon == self.last_dark_icon {
            return;
        }
        self.last_dark_icon = use_dark_icon;
        if let Some(ref handle) = self.handle {
            handle.update(move |tray| {
                tray.use_dark_icon = use_dark_icon;
            });
        }
    }

    /// Remove the tray icon cleanly on application exit.
    pub fn shutdown(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.shutdown();
        }
    }
}
