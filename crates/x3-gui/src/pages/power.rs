//! Power page: Live connection & battery gauge plus wireless sleep timers.

use adw::prelude::*;
use x3_core::ConnectionMode;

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
            self.connection_row
                .set_subtitle("Disconnected — plug in USB-C or 2.4 GHz dongle");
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
            self.battery_row.set_subtitle(&format!("Battery - {pct}%"));
            self.battery_bar.set_value(f64::from(pct) / 100.0);
        } else {
            self.battery_row
                .set_subtitle("Waiting for 2.4 GHz heartbeat (move mouse)...");
            self.battery_bar.set_value(0.0);
        }
    }
}

/// Build the Power `adw::PreferencesPage`.
pub fn build(state: SharedState) -> PowerPageHandles {
    let page = adw::PreferencesPage::builder()
        .title("Power")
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

    let (init_sleep_min, init_deep_min) = {
        let s = state.borrow();
        let p = s.config.active_profile();
        (
            f64::from(p.sleep_time_half_min) * 0.5,
            f64::from(p.deep_sleep_min),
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
            s.notify_mouse_changed();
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
            s.notify_mouse_changed();
        });
    }
    power_group.add(&deep_sleep_row);
    page.add(&power_group);

    let handles = PowerPageHandles {
        page,
        connection_row,
        battery_row,
        battery_bar,
    };
    handles.update_telemetry(&state.borrow().snapshot());
    handles
}
