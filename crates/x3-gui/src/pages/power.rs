//! Power, Lighting & Profile page: Live battery indicator, sleep timers,
//! RGB LED configuration (Report `0x05`), and local profile management.

use adw::prelude::*;
use gtk4::gdk;
use x3_core::{ConnectionMode, LightMode, Rgb};

use crate::state::{DeviceSnapshot, SharedState};

/// Handles exposed so the main window can live-update telemetry without rebuilding widgets.
pub struct PowerPageHandles {
    pub page: adw::PreferencesPage,
    pub connection_row: adw::ActionRow,
    pub battery_row: adw::ActionRow,
    pub battery_bar: gtk4::LevelBar,
}

impl PowerPageHandles {
    /// Refresh connection & battery display from a live [`DeviceSnapshot`].
    pub fn update_telemetry(&self, snap: &DeviceSnapshot) {
        if !snap.connected {
            self.connection_row.set_subtitle("Disconnected — plug in USB-C or 2.4 GHz dongle");
            self.battery_row.set_subtitle("Unavailable");
            self.battery_bar.set_value(0.0);
            return;
        }

        let mode_str = snap.mode.map(|m| m.label()).unwrap_or("Unknown");
        let awake_str = if snap.awake { "Awake" } else { "Sleeping" };
        self.connection_row
            .set_subtitle(&format!("{mode_str} · {awake_str}"));

        if snap.mode == Some(ConnectionMode::Wired) {
            self.battery_row.set_subtitle("Charging / USB Powered");
            self.battery_bar.set_value(1.0);
        } else if let Some(pct) = snap.battery_percent {
            self.battery_row.set_subtitle(&format!("{pct}%"));
            self.battery_bar.set_value(f64::from(pct) / 100.0);
        } else {
            self.battery_row
                .set_subtitle("Waiting for 2.4 GHz heartbeat (move mouse)...");
            self.battery_bar.set_value(0.0);
        }
    }
}

/// Build the Power & Lighting `adw::PreferencesPage`.
pub fn build(state: SharedState) -> PowerPageHandles {
    let page = adw::PreferencesPage::builder()
        .title("Power & LED")
        .icon_name("battery-full-symbolic")
        .build();

    // =========================================================================
    // Group 1: Live Hardware Status & Battery
    // =========================================================================
    let status_group = adw::PreferencesGroup::builder()
        .title("Device Status")
        .description("Live telemetry from HID Input Report 0x03 (UsagePage 0x000A)")
        .build();

    let connection_row = adw::ActionRow::builder()
        .title("Connection")
        .subtitle("Checking...")
        .build();
    status_group.add(&connection_row);

    let battery_row = adw::ActionRow::builder()
        .title("Battery Level")
        .subtitle("Checking...")
        .build();
    let battery_bar = gtk4::LevelBar::builder()
        .min_value(0.0)
        .max_value(1.0)
        .value(0.0)
        .width_request(140)
        .valign(gtk4::Align::Center)
        .build();
    battery_row.add_suffix(&battery_bar);
    status_group.add(&battery_row);
    page.add(&status_group);

    // =========================================================================
    // Group 2: Wireless Power Management (Report 0x05)
    // =========================================================================
    let power_group = adw::PreferencesGroup::builder()
        .title("Power Management")
        .description("Configure idle sleep and deep sleep timers for 2.4 GHz wireless mode")
        .build();

    let (init_sleep_min, init_deep_min, init_mode, init_bright, init_speed, init_color) = {
        let s = state.borrow();
        let p = s.config.active_profile();
        (
            f64::from(p.sleep_time_half_min) * 0.5,
            f64::from(p.deep_sleep_min),
            p.light_mode as u32,
            f64::from(p.light_brightness),
            f64::from(p.light_breath_speed),
            p.light_color,
        )
    };

    let sleep_row = adw::SpinRow::with_range(0.5, 30.0, 0.5);
    sleep_row.set_digits(1);
    sleep_row.set_title("Sleep Timer (minutes)");
    sleep_row.set_subtitle("0.5 to 30.0 minutes before entering light sleep");
    sleep_row.set_value(init_sleep_min);
    {
        let st = state.clone();
        sleep_row.connect_value_notify(move |row| {
            let steps = (row.value() * 2.0).round().clamp(1.0, 60.0) as u8;
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().sleep_time_half_min = steps;
            s.dirty = true;
        });
    }
    power_group.add(&sleep_row);

    let deep_sleep_row = adw::SpinRow::with_range(1.0, 60.0, 1.0);
    deep_sleep_row.set_title("Deep Sleep Timer (minutes)");
    deep_sleep_row.set_subtitle("1 to 60 minutes before entering deep power-saving sleep");
    deep_sleep_row.set_value(init_deep_min);
    {
        let st = state.clone();
        deep_sleep_row.connect_value_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().deep_sleep_min =
                row.value().round().clamp(1.0, 60.0) as u8;
            s.dirty = true;
        });
    }
    power_group.add(&deep_sleep_row);
    page.add(&power_group);

    // =========================================================================
    // Group 3: Lighting Settings (Report 0x05)
    // =========================================================================
    let light_group = adw::PreferencesGroup::builder()
        .title("Lighting")
        .description("LED effect, brightness, breathing speed, and static color")
        .build();

    let mode_labels: Vec<&str> = LightMode::ALL.iter().map(|m| m.label()).collect();
    let light_mode_row = adw::ComboRow::builder()
        .title("LED Mode")
        .model(&gtk4::StringList::new(&mode_labels))
        .selected(init_mode)
        .build();
    {
        let st = state.clone();
        light_mode_row.connect_selected_notify(move |row| {
            let idx = row.selected() as usize;
            if let Some(&mode) = LightMode::ALL.get(idx) {
                let mut s = st.borrow_mut();
                s.config.active_profile_mut().light_mode = mode;
                s.dirty = true;
            }
        });
    }
    light_group.add(&light_mode_row);

    let bright_row = adw::SpinRow::with_range(1.0, 8.0, 1.0);
    bright_row.set_title("Brightness");
    bright_row.set_subtitle("1 (dimmest) to 8 (brightest) for Static mode");
    bright_row.set_value(init_bright);
    {
        let st = state.clone();
        bright_row.connect_value_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().light_brightness =
                row.value().round().clamp(1.0, 8.0) as u8;
            s.dirty = true;
        });
    }
    light_group.add(&bright_row);

    let speed_row = adw::SpinRow::with_range(4.0, 8.0, 1.0);
    speed_row.set_title("Breathing Speed");
    speed_row.set_subtitle("4 (slowest) to 8 (fastest)");
    speed_row.set_value(init_speed);
    {
        let st = state.clone();
        speed_row.connect_value_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().light_breath_speed =
                row.value().round().clamp(4.0, 8.0) as u8;
            s.dirty = true;
        });
    }
    light_group.add(&speed_row);

    let color_row = adw::ActionRow::builder()
        .title("LED Color")
        .subtitle("Color used for Static / Breathing LED modes")
        .build();
    let color_dialog = gtk4::ColorDialog::builder()
        .title("LED Color")
        .with_alpha(false)
        .build();
    let color_btn = gtk4::ColorDialogButton::new(Some(color_dialog));
    color_btn.set_valign(gtk4::Align::Center);
    color_btn.set_rgba(&gdk::RGBA::new(
        f32::from(init_color.r) / 255.0,
        f32::from(init_color.g) / 255.0,
        f32::from(init_color.b) / 255.0,
        1.0,
    ));
    {
        let st = state.clone();
        color_btn.connect_rgba_notify(move |btn| {
            let rgba = btn.rgba();
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().light_color = Rgb::new(
                (rgba.red() * 255.0).round() as u8,
                (rgba.green() * 255.0).round() as u8,
                (rgba.blue() * 255.0).round() as u8,
            );
            s.dirty = true;
        });
    }
    color_row.add_suffix(&color_btn);
    light_group.add(&color_row);

    page.add(&light_group);

    let handles = PowerPageHandles {
        page,
        connection_row,
        battery_row,
        battery_bar,
    };
    handles.update_telemetry(&state.borrow().snapshot());
    handles
}
