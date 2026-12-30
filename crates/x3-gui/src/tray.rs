use std::io::Cursor;
use std::sync::mpsc::Sender;

use ksni::blocking::{Handle, TrayMethods};
use ksni::{Category, Icon, MenuItem, OfflineReason, Status, ToolTip, Tray};
use x3_core::ConnectionMode;

use crate::i18n::Lang;
use crate::state::DeviceSnapshot;

const TRAY_ICON_WHITE_PNG: &[u8] = include_bytes!("../../../assets/icons/iconWhite_64px.png");
const TRAY_ICON_BLACK_PNG: &[u8] = include_bytes!("../../../assets/icons/iconBlack_64px.png");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayCommand {
    ShowWindow(Option<String>),
    SelectProfile(usize),
    Quit,
}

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

pub fn format_battery_tooltip(snap: &DeviceSnapshot, lang: Lang) -> String {
    if !snap.connected {
        return lang.tray_disconnected().to_string();
    }
    if snap.charging {
        return lang.battery_charging().to_string();
    }
    match snap.mode {
        Some(ConnectionMode::Wired) => lang.battery_charging().to_string(),
        Some(ConnectionMode::Wireless24G) => match (snap.battery_percent, snap.awake) {
            (Some(pct), true) => format!("{} - {pct}%", lang.battery_word()),
            (Some(pct), false) => format!(
                "{} - {pct}% ({})",
                lang.battery_word(),
                lang.sleeping_word()
            ),
            (None, false) => lang.battery_sleeping().to_string(),
            (None, true) => lang.battery_reading().to_string(),
        },
        None => "Attack Shark X3".to_string(),
    }
}

#[derive(Clone)]
struct X3Tray {
    tooltip_title: String,
    tooltip_desc: String,
    profiles_label: String,
    profile_names: Vec<String>,
    active_profile_idx: usize,
    open_label: String,
    quit_label: String,
    active_icon: Vec<Icon>,
    tx: Sender<TrayCommand>,
}

impl Tray for X3Tray {
    fn id(&self) -> String {
        "io.github.driverannual.attacksharkx3linuxsoftware".to_string()
    }

    fn category(&self) -> Category {
        Category::Hardware
    }

    fn status(&self) -> Status {
        Status::Active
    }

    fn title(&self) -> String {
        "Attack Shark X3".to_string()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        self.active_icon.clone()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.tooltip_title.clone(),
            description: self.tooltip_desc.clone(),
            icon_name: String::new(),
            icon_pixmap: Vec::new(),
        }
    }

    fn watcher_offline(&self, _reason: OfflineReason) -> bool {
        true
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let token = ksni::current_xdg_activation_token();
        let _ = self.tx.send(TrayCommand::ShowWindow(token));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        use ksni::menu::*;
        let profile_options: Vec<RadioItem> = self
            .profile_names
            .iter()
            .map(|name| RadioItem {
                label: name.clone(),
                ..Default::default()
            })
            .collect();

        vec![
            StandardItem {
                label: self.tooltip_title.clone(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            SubMenu {
                label: self.profiles_label.clone(),
                submenu: vec![RadioGroup {
                    selected: self.active_profile_idx,
                    select: Box::new(|tray: &mut Self, idx| {
                        let _ = tray.tx.send(TrayCommand::SelectProfile(idx));
                    }),
                    options: profile_options,
                }
                .into()],
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: self.open_label.clone(),
                activate: Box::new(|tray: &mut Self| {
                    let token = ksni::current_xdg_activation_token();
                    let _ = tray.tx.send(TrayCommand::ShowWindow(token));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: self.quit_label.clone(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.tx.send(TrayCommand::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub struct TrayController {
    handle: Option<Handle<X3Tray>>,
    last_title: String,
    last_dark_icon: bool,
    last_lang: Lang,
    last_profiles: Vec<String>,
    last_active_profile: usize,
}

impl TrayController {
    pub fn spawn(
        tx: Sender<TrayCommand>,
        initial_snap: &DeviceSnapshot,
        use_dark_icon: bool,
        lang: Lang,
        profile_names: Vec<String>,
        active_profile_idx: usize,
    ) -> Self {
        let png_bytes = if use_dark_icon {
            TRAY_ICON_BLACK_PNG
        } else {
            TRAY_ICON_WHITE_PNG
        };
        let active_icon = decode_png_to_argb_icon(png_bytes).into_iter().collect();

        let title = format_battery_tooltip(initial_snap, lang);
        let desc = "Attack Shark X3".to_string();

        let tray = X3Tray {
            tooltip_title: title.clone(),
            tooltip_desc: desc,
            profiles_label: lang.tray_profiles_menu().to_string(),
            profile_names: profile_names.clone(),
            active_profile_idx,
            open_label: lang.tray_open().to_string(),
            quit_label: lang.tray_quit().to_string(),
            active_icon,
            tx,
        };

        let handle = tray
            .clone()
            .assume_sni_available(true)
            .spawn()
            .or_else(|_| {
                tray.disable_dbus_name(true)
                    .assume_sni_available(true)
                    .spawn()
            })
            .ok();

        Self {
            handle,
            last_title: title,
            last_dark_icon: use_dark_icon,
            last_lang: lang,
            last_profiles: profile_names,
            last_active_profile: active_profile_idx,
        }
    }

    pub fn update_telemetry(&mut self, snap: &DeviceSnapshot, lang: Lang) {
        let new_title = format_battery_tooltip(snap, lang);
        if new_title == self.last_title && lang == self.last_lang {
            return;
        }
        self.last_title = new_title.clone();
        self.last_lang = lang;
        let profiles_lbl = lang.tray_profiles_menu().to_string();
        let open_lbl = lang.tray_open().to_string();
        let quit_lbl = lang.tray_quit().to_string();
        if let Some(ref handle) = self.handle {
            handle.update(move |tray| {
                tray.tooltip_title = new_title;
                tray.profiles_label = profiles_lbl;
                tray.open_label = open_lbl;
                tray.quit_label = quit_lbl;
            });
        }
    }

    pub fn update_profiles(&mut self, names: Vec<String>, active_idx: usize, lang: Lang) {
        if names == self.last_profiles
            && active_idx == self.last_active_profile
            && lang == self.last_lang
        {
            return;
        }
        self.last_profiles = names.clone();
        self.last_active_profile = active_idx;
        let profiles_lbl = lang.tray_profiles_menu().to_string();
        if let Some(ref handle) = self.handle {
            handle.update(move |tray| {
                tray.profiles_label = profiles_lbl;
                tray.profile_names = names;
                tray.active_profile_idx = active_idx;
            });
        }
    }

    pub fn set_use_dark_icon(&mut self, use_dark_icon: bool) {
        if use_dark_icon == self.last_dark_icon {
            return;
        }
        self.last_dark_icon = use_dark_icon;
        let png_bytes = if use_dark_icon {
            TRAY_ICON_BLACK_PNG
        } else {
            TRAY_ICON_WHITE_PNG
        };
        let new_icon: Vec<Icon> = decode_png_to_argb_icon(png_bytes).into_iter().collect();
        if let Some(ref handle) = self.handle {
            handle.update(move |tray| {
                tray.active_icon = new_icon;
            });
        }
    }

    pub fn shutdown(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.shutdown();
        }
    }
}
