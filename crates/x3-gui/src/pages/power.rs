//! Power page: Live connection & battery gauge plus wireless sleep timers.

use adw::prelude::*;
use x3_core::ConnectionMode;

use crate::i18n::Lang;
use crate::state::{DeviceSnapshot, SharedState};

/// Handles exposed so the main window can live-update telemetry without rebuilding widgets.
#[derive(Clone)]
pub struct PowerPageHandles {
    pub page: adw::PreferencesPage,
    pub connection_row: adw::ActionRow,
    pub battery_row: adw::ActionRow,
    pub battery_bar: gtk4::LevelBar,
}

impl PowerPageHandles {
    /// Refresh localized connection & battery display from a live [`DeviceSnapshot`].
    pub fn update_telemetry(&self, snap: &DeviceSnapshot, lang: Lang) {
        if !snap.connected {
            self.connection_row.set_subtitle(lang.disconnected_detail());
            self.battery_row.set_subtitle(lang.unavailable());
            self.battery_bar.set_value(0.0);
            return;
        }

        let mode_str = snap
            .mode
            .map(|m| lang.mode_label(m))
            .unwrap_or_else(|| lang.connected_label());
        let awake_str = if snap.awake {
            lang.awake_word()
        } else {
            lang.sleeping_word()
        };
        self.connection_row
            .set_subtitle(&format!("{mode_str} · {awake_str}"));

        if snap.mode == Some(ConnectionMode::Wired) {
            self.battery_row.set_subtitle(lang.charging_usb());
            self.battery_bar.set_value(1.0);
        } else if let Some(pct) = snap.battery_percent {
            self.battery_row
                .set_subtitle(&format!("{} - {pct}%", lang.battery_word()));
            self.battery_bar.set_value(f64::from(pct) / 100.0);
        } else {
            self.battery_row.set_subtitle(lang.waiting_heartbeat());
            self.battery_bar.set_value(0.0);
        }
    }
}

/// Build the localized Power `adw::PreferencesPage`.
pub fn build(state: SharedState, lang: Lang) -> PowerPageHandles {
    let page = adw::PreferencesPage::builder()
        .title(lang.tab_power())
        .icon_name("battery-full-symbolic")
        .build();

    let status_group = adw::PreferencesGroup::builder()
        .title(lang.device_status_group())
        .description(lang.device_status_desc())
        .build();

    let connection_row = adw::ActionRow::builder()
        .title(lang.connection_title())
        .subtitle("...")
        .build();
    status_group.add(&connection_row);

    let battery_row = adw::ActionRow::builder()
        .title(lang.battery_level_title())
        .subtitle("...")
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

    let power_group = adw::PreferencesGroup::builder()
        .title(lang.power_mgmt_group())
        .description(lang.power_mgmt_desc())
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
    sleep_row.set_title(lang.sleep_timer_title());
    sleep_row.set_subtitle(lang.sleep_timer_sub());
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
    deep_sleep_row.set_title(lang.deep_sleep_title());
    deep_sleep_row.set_subtitle(lang.deep_sleep_sub());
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
    handles.update_telemetry(&state.borrow().snapshot(), lang);
    handles
}
