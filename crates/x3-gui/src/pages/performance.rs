//! Performance page: DPI stages (50–26,000 DPI), Polling Rate (125–1000 Hz),
//! LOD (1/2 mm), Motion Sync, Ripple Control, Angle Snapping, and Key Debounce (4–50 ms).

use adw::prelude::*;
use x3_core::{DpiStage, LiftOffDistance, PollingRate};

use crate::state::SharedState;

/// Build the Performance `adw::PreferencesPage`.
pub fn build(state: SharedState) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title("Performance")
        .icon_name("preferences-system-symbolic")
        .build();

    // =========================================================================
    // Group 1: Polling Rate & Sensor Hardware
    // =========================================================================
    let sensor_group = adw::PreferencesGroup::builder()
        .title("Sensor & Polling")
        .description("PAW3395 sensor parameters and USB / 2.4 GHz report rate")
        .build();

    let (init_poll, init_lod, init_debounce, init_msync, init_ripple, init_angle) = {
        let s = state.borrow();
        let p = s.config.active_profile();
        (
            p.polling_rate as u32,
            p.lod as u32,
            f64::from(p.debounce_ms),
            p.motion_sync,
            p.ripple_control,
            p.angle_snap,
        )
    };

    // Polling Rate ComboRow
    let poll_labels: Vec<&str> = PollingRate::ALL.iter().map(|r| r.label()).collect();
    let poll_row = adw::ComboRow::builder()
        .title("Polling Rate")
        .subtitle("USB & 2.4 GHz report frequency")
        .model(&gtk4::StringList::new(&poll_labels))
        .selected(init_poll)
        .build();
    {
        let st = state.clone();
        poll_row.connect_selected_notify(move |row| {
            let idx = row.selected() as usize;
            if let Some(&rate) = PollingRate::ALL.get(idx) {
                let mut s = st.borrow_mut();
                s.config.active_profile_mut().polling_rate = rate;
                s.notify_mouse_changed();
            }
        });
    }
    sensor_group.add(&poll_row);

    // Lift-Off Distance (LOD)
    let lod_row = adw::ComboRow::builder()
        .title("Lift-Off Distance (LOD)")
        .subtitle("Height at which the optical sensor stops tracking")
        .model(&gtk4::StringList::new(&["1 mm (Low)", "2 mm (High)"]))
        .selected(init_lod)
        .build();
    {
        let st = state.clone();
        lod_row.connect_selected_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().lod = if row.selected() == 0 {
                LiftOffDistance::Mm1
            } else {
                LiftOffDistance::Mm2
            };
            s.notify_mouse_changed();
        });
    }
    sensor_group.add(&lod_row);

    // Key Debounce SpinRow (4..=50 ms, step 2 ms)
    let debounce_row = adw::SpinRow::with_range(4.0, 50.0, 2.0);
    debounce_row.set_title("Key Debounce Time (ms)");
    debounce_row.set_subtitle("Filter switch chatter (4–50 ms in 2 ms increments)");
    debounce_row.set_snap_to_ticks(true);
    debounce_row.set_value(init_debounce);
    {
        let st = state.clone();
        debounce_row.connect_value_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().debounce_ms = row.value().round() as u8;
            s.notify_mouse_changed();
        });
    }
    sensor_group.add(&debounce_row);

    // Motion Sync SwitchRow
    let msync_row = adw::SwitchRow::builder()
        .title("Motion Sync")
        .subtitle("Synchronize sensor SPI reads with USB polling intervals")
        .active(init_msync)
        .build();
    {
        let st = state.clone();
        msync_row.connect_active_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().motion_sync = row.is_active();
            s.notify_mouse_changed();
        });
    }
    sensor_group.add(&msync_row);

    // Ripple Control SwitchRow
    let ripple_row = adw::SwitchRow::builder()
        .title("Ripple Control")
        .subtitle("Smooth high-DPI jitter at the cost of slight smoothing latency")
        .active(init_ripple)
        .build();
    {
        let st = state.clone();
        ripple_row.connect_active_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().ripple_control = row.is_active();
            s.notify_mouse_changed();
        });
    }
    sensor_group.add(&ripple_row);

    // Angle Snapping SwitchRow
    let angle_row = adw::SwitchRow::builder()
        .title("Angle Snapping")
        .subtitle("Straighten near-horizontal and near-vertical cursor movements")
        .active(init_angle)
        .build();
    {
        let st = state.clone();
        angle_row.connect_active_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().angle_snap = row.is_active();
            s.notify_mouse_changed();
        });
    }
    sensor_group.add(&angle_row);

    page.add(&sensor_group);

    // =========================================================================
    // Group 2: DPI Stages (1..=8, 50..=26000 DPI in 50 DPI steps)
    // =========================================================================
    let dpi_group = adw::PreferencesGroup::builder()
        .title("DPI Stages")
        .description("Configure up to 8 DPI presets (50–26,000 DPI in 50 DPI steps)")
        .build();

    let (active_stage, stages) = {
        let s = state.borrow();
        let p = s.config.active_profile();
        (p.active_dpi_index as u32, p.dpi_stages)
    };

    let active_stage_row = adw::ComboRow::builder()
        .title("Active DPI Stage")
        .subtitle("Stage selected immediately upon Apply")
        .model(&gtk4::StringList::new(&[
            "Stage 1", "Stage 2", "Stage 3", "Stage 4", "Stage 5", "Stage 6", "Stage 7", "Stage 8",
        ]))
        .selected(active_stage)
        .build();
    {
        let st = state.clone();
        active_stage_row.connect_selected_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.active_profile_mut().active_dpi_index = row.selected() as usize;
            s.notify_mouse_changed();
        });
    }
    dpi_group.add(&active_stage_row);

    for (idx, stage) in stages.iter().enumerate() {
        let row = adw::ActionRow::builder()
            .title(format!("Stage {}", idx + 1))
            .subtitle(format!("{} DPI", stage.dpi))
            .build();

        let enable_switch = gtk4::Switch::builder()
            .active(stage.enabled)
            .valign(gtk4::Align::Center)
            .tooltip_text("Enable stage in DPI cycle")
            .build();

        let adj = gtk4::Adjustment::new(f64::from(stage.dpi), 50.0, 26_000.0, 50.0, 200.0, 0.0);
        let spin = gtk4::SpinButton::builder()
            .adjustment(&adj)
            .numeric(true)
            .snap_to_ticks(true)
            .valign(gtk4::Align::Center)
            .width_chars(6)
            .sensitive(stage.enabled)
            .build();

        {
            let st = state.clone();
            let spin_clone = spin.clone();
            enable_switch.connect_active_notify(move |sw| {
                let on = sw.is_active();
                spin_clone.set_sensitive(on);
                let mut s = st.borrow_mut();
                s.config.active_profile_mut().dpi_stages[idx].enabled = on;
                s.notify_mouse_changed();
            });
        }

        {
            let st = state.clone();
            let row_weak = row.downgrade();
            spin.connect_value_changed(move |sb| {
                let snapped = DpiStage::clamp_dpi(sb.value().round() as u16);
                if let Some(r) = row_weak.upgrade() {
                    r.set_subtitle(&format!("{snapped} DPI"));
                }
                let mut s = st.borrow_mut();
                s.config.active_profile_mut().dpi_stages[idx].dpi = snapped;
                s.notify_mouse_changed();
            });
        }

        row.add_prefix(&enable_switch);
        row.add_suffix(&spin);
        dpi_group.add(&row);
    }

    page.add(&dpi_group);
    page
}
