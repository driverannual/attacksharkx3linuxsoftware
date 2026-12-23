use adw::prelude::*;
use x3_core::{DpiStage, LiftOffDistance, PollingRate};

use crate::i18n::Lang;
use crate::state::SharedState;

pub fn build(state: SharedState, lang: Lang) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title(lang.tab_performance())
        .icon_name("preferences-system-symbolic")
        .build();

    let sensor_group = adw::PreferencesGroup::builder()
        .title(lang.perf_sensor_group())
        .description(lang.perf_sensor_desc())
        .build();

    let (init_poll_rate, init_lod, init_debounce, init_msync, init_ripple, init_angle) = {
        let s = state.borrow();
        let p = s.config.active_profile();
        (
            p.polling_rate,
            p.lod as u32,
            f64::from(p.debounce_ms),
            p.motion_sync,
            p.ripple_control,
            p.angle_snap,
        )
    };

    let poll_row = adw::ActionRow::builder()
        .title(lang.polling_rate())
        .subtitle(lang.polling_rate_sub())
        .build();

    let poll_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(10)
        .valign(gtk4::Align::Center)
        .build();

    let poll_adj = gtk4::Adjustment::new(f64::from(init_poll_rate as u8), 0.0, 3.0, 1.0, 1.0, 0.0);
    let poll_scale = gtk4::Scale::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .adjustment(&poll_adj)
        .digits(0)
        .round_digits(0)
        .draw_value(false)
        .width_request(156)
        .valign(gtk4::Align::Center)
        .build();
    for i in 0..4 {
        poll_scale.add_mark(f64::from(i), gtk4::PositionType::Bottom, None);
    }

    let poll_value_lbl = gtk4::Label::builder()
        .label(format!("{} Hz", init_poll_rate.hz()))
        .width_chars(7)
        .xalign(1.0)
        .valign(gtk4::Align::Center)
        .css_classes(["numeric"])
        .build();

    {
        let st = state.clone();
        let lbl = poll_value_lbl.clone();
        poll_scale.connect_value_changed(move |scale| {
            let idx = scale.value().round().clamp(0.0, 3.0) as usize;
            if (scale.value() - idx as f64).abs() > f64::EPSILON {
                scale.set_value(idx as f64);
                return;
            }
            if let Some(&rate) = PollingRate::ALL.get(idx) {
                lbl.set_label(&format!("{} Hz", rate.hz()));
                let mut s = st.borrow_mut();
                if s.config.active_profile().polling_rate != rate {
                    s.config.active_profile_mut().polling_rate = rate;
                    s.notify_mouse_changed();
                }
            }
        });
    }

    poll_box.append(&poll_scale);
    poll_box.append(&poll_value_lbl);
    poll_row.add_suffix(&poll_box);
    sensor_group.add(&poll_row);

    let lod_row = adw::ComboRow::builder()
        .title(lang.lod_title())
        .subtitle(lang.lod_sub())
        .model(&gtk4::StringList::new(&[lang.lod_1mm(), lang.lod_2mm()]))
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

    let debounce_row = adw::SpinRow::with_range(4.0, 50.0, 2.0);
    debounce_row.set_title(lang.debounce_title());
    debounce_row.set_subtitle(lang.debounce_sub());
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

    let msync_row = adw::SwitchRow::builder()
        .title(lang.motion_sync())
        .subtitle(lang.motion_sync_sub())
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

    let ripple_row = adw::SwitchRow::builder()
        .title(lang.ripple_control())
        .subtitle(lang.ripple_control_sub())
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

    let angle_row = adw::SwitchRow::builder()
        .title(lang.angle_snapping())
        .subtitle(lang.angle_snapping_sub())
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

    let dpi_group = adw::PreferencesGroup::builder()
        .title(lang.dpi_stages_group())
        .description(lang.dpi_stages_desc())
        .build();

    let (active_stage, stages) = {
        let s = state.borrow();
        let p = s.config.active_profile();
        (p.active_dpi_index as u32, p.dpi_stages)
    };

    let stage_word = lang.stage_word();
    let stage_names: Vec<String> = (1..=8).map(|n| format!("{stage_word} {n}")).collect();
    let stage_refs: Vec<&str> = stage_names.iter().map(|s| s.as_str()).collect();
    let active_stage_row = adw::ComboRow::builder()
        .title(lang.active_dpi_stage())
        .subtitle(lang.active_dpi_stage_sub())
        .model(&gtk4::StringList::new(&stage_refs))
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

    let stages_list = gtk4::ListBox::builder()
        .selection_mode(gtk4::SelectionMode::None)
        .margin_top(12)
        .css_classes(["boxed-list"])
        .build();

    for (idx, stage) in stages.iter().enumerate() {
        let row = adw::ActionRow::builder()
            .title(format!("{stage_word} {}", idx + 1))
            .subtitle(format!("{} DPI", stage.dpi))
            .build();

        let enable_switch = gtk4::Switch::builder()
            .active(stage.enabled)
            .valign(gtk4::Align::Center)
            .tooltip_text(lang.enable_stage_tooltip())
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
        stages_list.append(&row);
    }

    dpi_group.add(&stages_list);

    page.add(&dpi_group);
    page
}
