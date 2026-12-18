//! Combined Buttons & Macros page: Remap physical Attack Shark X3 buttons
//! (Report `0x08`) and create/edit/bind hardware macros (Report `0x09`).

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use x3_core::keycodes::{self, HID_KEYS};
use x3_core::{ButtonAction, MacroDefinition, MacroEvent, MacroRepeatMode, PhysicalButton};

use crate::state::SharedState;

/// Build the combined "Buttons and Macros" `adw::PreferencesPage`.
pub fn build(state: SharedState) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title("Buttons and Macros")
        .icon_name("input-mouse-symbolic")
        .build();

    // =========================================================================
    // Group 1: Physical Button Mapping
    // =========================================================================
    let btn_group = adw::PreferencesGroup::builder()
        .title("Button Mapping")
        .description("Assign actions or macros to physical buttons and scroll wheel")
        .build();

    let presets = ButtonAction::ui_presets();
    let preset_labels: Vec<&str> = presets.iter().map(|(lbl, _)| *lbl).collect();

    for &phys_btn in PhysicalButton::ALL {
        let current = state.borrow().config.active_profile().button(phys_btn).clone();

        let mut labels: Vec<String> = preset_labels.iter().map(|s| s.to_string()).collect();
        let mut actions: Vec<ButtonAction> = presets.iter().map(|(_, a)| a.clone()).collect();

        {
            let s = state.borrow();
            for m in &s.config.macros {
                labels.push(format!("Macro: {}", m.name));
                actions.push(ButtonAction::Macro {
                    macro_name: m.name.clone(),
                });
            }
        }

        let selected_idx = match actions.iter().position(|a| a == &current) {
            Some(i) => i,
            None => {
                labels.push(current.display_label());
                actions.push(current);
                actions.len() - 1
            }
        };

        let label_refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
        let row = adw::ComboRow::builder()
            .title(phys_btn.label())
            .subtitle(format!("Firmware slot {}", phys_btn.slot_id_1based()))
            .model(&gtk4::StringList::new(&label_refs))
            .selected(selected_idx as u32)
            .build();

        {
            let st = state.clone();
            row.connect_selected_notify(move |combo| {
                let idx = combo.selected() as usize;
                if let Some(action) = actions.get(idx) {
                    let mut s = st.borrow_mut();
                    s.config
                        .active_profile_mut()
                        .set_button(phys_btn, action.clone());
                    s.notify_mouse_changed();
                }
            });
        }

        btn_group.add(&row);
    }

    page.add(&btn_group);

    // =========================================================================
    // Group 2: Macro Library
    // =========================================================================
    let manage_group = adw::PreferencesGroup::builder()
        .title("Macro Library")
        .description("Create hardware macros (up to 46 steps, uploaded via Report 0x09)")
        .build();

    let name_entry = adw::EntryRow::builder()
        .title("New Macro Name")
        .build();

    let create_btn = gtk4::Button::builder()
        .label("Add Macro")
        .valign(gtk4::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    name_entry.add_suffix(&create_btn);
    manage_group.add(&name_entry);

    let macro_list_box = gtk4::ListBox::builder()
        .selection_mode(gtk4::SelectionMode::Single)
        .margin_top(12)
        .css_classes(["boxed-list"])
        .build();
    manage_group.add(&macro_list_box);
    page.add(&manage_group);

    // =========================================================================
    // Group 3: Macro Step Editor & Button Binding
    // =========================================================================
    let editor_group = adw::PreferencesGroup::builder()
        .title("Macro Step Editor")
        .description("Append key press/release steps (10 ms resolution) and bind to a button")
        .build();

    let key_names: Vec<&str> = HID_KEYS.iter().map(|k| k.name).collect();
    let key_combo = adw::ComboRow::builder()
        .title("Key")
        .model(&gtk4::StringList::new(&key_names))
        .selected(0) // 'A'
        .build();
    editor_group.add(&key_combo);

    let delay_row = adw::SpinRow::with_range(10.0, 5000.0, 10.0);
    delay_row.set_title("Delay After Event (ms)");
    delay_row.set_value(50.0);
    editor_group.add(&delay_row);

    let repeat_mode_row = adw::ComboRow::builder()
        .title("Repeat Mode")
        .model(&gtk4::StringList::new(&[
            "Fixed Count",
            "Repeat While Held",
            "Toggle On/Off",
        ]))
        .selected(0)
        .build();
    editor_group.add(&repeat_mode_row);

    let repeat_cnt_row = adw::SpinRow::with_range(1.0, 255.0, 1.0);
    repeat_cnt_row.set_title("Repeat Count");
    repeat_cnt_row.set_value(1.0);
    editor_group.add(&repeat_cnt_row);

    let step_actions_row = adw::ActionRow::builder()
        .title("Edit Selected Macro")
        .subtitle("Select a macro above, then append key taps or bind to a button")
        .build();

    let add_tap_btn = gtk4::Button::builder()
        .label("Add Key Tap")
        .valign(gtk4::Align::Center)
        .margin_start(6)
        .build();
    let clear_btn = gtk4::Button::builder()
        .label("Clear Steps")
        .valign(gtk4::Align::Center)
        .margin_start(6)
        .css_classes(["destructive-action"])
        .build();
    step_actions_row.add_suffix(&add_tap_btn);
    step_actions_row.add_suffix(&clear_btn);
    editor_group.add(&step_actions_row);

    let btn_labels: Vec<&str> = PhysicalButton::ALL.iter().map(|b| b.label()).collect();
    let bind_btn_row = adw::ComboRow::builder()
        .title("Bind Selected Macro to Button")
        .model(&gtk4::StringList::new(&btn_labels))
        .selected(3) // Side Forward
        .build();
    let bind_apply = gtk4::Button::builder()
        .label("Bind")
        .valign(gtk4::Align::Center)
        .margin_start(8)
        .css_classes(["suggested-action"])
        .build();
    bind_btn_row.add_suffix(&bind_apply);
    editor_group.add(&bind_btn_row);

    let steps_list_box = gtk4::ListBox::builder()
        .selection_mode(gtk4::SelectionMode::None)
        .margin_top(12)
        .css_classes(["boxed-list"])
        .build();
    editor_group.add(&steps_list_box);
    page.add(&editor_group);

    let selected_macro: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));

    let refresh_steps: Rc<dyn Fn()> = {
        let st = state.clone();
        let sel = selected_macro.clone();
        let steps_box = steps_list_box.clone();
        Rc::new(move || {
            while let Some(child) = steps_box.first_child() {
                steps_box.remove(&child);
            }
            let Some(idx) = *sel.borrow() else {
                let empty = adw::ActionRow::builder()
                    .title("No macro selected")
                    .subtitle("Create or select a macro in the library above")
                    .build();
                steps_box.append(&empty);
                return;
            };
            let s = st.borrow();
            let Some(m) = s.config.macros.get(idx) else {
                return;
            };
            if m.events.is_empty() {
                let empty = adw::ActionRow::builder()
                    .title("Macro has no steps yet")
                    .subtitle("Click 'Add Key Tap' to append key events")
                    .build();
                steps_box.append(&empty);
                return;
            }
            for (i, ev) in m.events.iter().enumerate() {
                let dir = if ev.is_down { "DOWN" } else { "UP" };
                let row = adw::ActionRow::builder()
                    .title(format!(
                        "#{}  {}  {}",
                        i + 1,
                        dir,
                        keycodes::key_name(ev.hid_keycode)
                    ))
                    .subtitle(format!("Delay: {} ms", ev.delay_ms))
                    .build();
                steps_box.append(&row);
            }
        })
    };

    let refresh_macros: Rc<dyn Fn()> = {
        let st = state.clone();
        let sel = selected_macro.clone();
        let list_box = macro_list_box.clone();
        let refresh_steps_c = refresh_steps.clone();
        Rc::new(move || {
            while let Some(child) = list_box.first_child() {
                list_box.remove(&child);
            }
            let macros = st.borrow().config.macros.clone();
            if macros.is_empty() {
                let empty = adw::ActionRow::builder()
                    .title("No macros saved")
                    .subtitle("Enter a name above and click 'Add Macro'")
                    .build();
                list_box.append(&empty);
                *sel.borrow_mut() = None;
                refresh_steps_c();
                return;
            }

            for (idx, m) in macros.iter().enumerate() {
                let row = adw::ActionRow::builder()
                    .title(&m.name)
                    .subtitle(format!("{} events · repeat {}x", m.events.len(), m.repeat_count))
                    .build();

                let del_btn = gtk4::Button::builder()
                    .icon_name("user-trash-symbolic")
                    .valign(gtk4::Align::Center)
                    .css_classes(["flat"])
                    .tooltip_text("Delete macro")
                    .build();

                let st_del = st.clone();
                let sel_del = sel.clone();
                let list_weak = list_box.downgrade();
                let steps_c = refresh_steps_c.clone();
                del_btn.connect_clicked(move |_| {
                    {
                        let mut s = st_del.borrow_mut();
                        if idx < s.config.macros.len() {
                            s.config.macros.remove(idx);
                            s.notify_mouse_changed();
                        }
                    }
                    *sel_del.borrow_mut() = None;
                    if let Some(lb) = list_weak.upgrade() {
                        if let Some(r) = lb.row_at_index(idx as i32) {
                            lb.remove(&r);
                        }
                    }
                    steps_c();
                });

                row.add_suffix(&del_btn);
                list_box.append(&row);
            }
            refresh_steps_c();
        })
    };

    {
        let sel = selected_macro.clone();
        let st = state.clone();
        let steps_c = refresh_steps.clone();
        let rmode_row = repeat_mode_row.clone();
        let rcnt_row = repeat_cnt_row.clone();
        macro_list_box.connect_row_selected(move |_, row_opt| {
            let idx = row_opt.and_then(|r| usize::try_from(r.index()).ok());
            let valid = idx.filter(|&i| i < st.borrow().config.macros.len());
            *sel.borrow_mut() = valid;
            if let Some(i) = valid {
                let s = st.borrow();
                if let Some(m) = s.config.macros.get(i) {
                    rmode_row.set_selected(m.repeat_mode as u32);
                    rcnt_row.set_value(f64::from(m.repeat_count));
                }
            }
            steps_c();
        });
    }

    {
        let st = state.clone();
        let sel = selected_macro.clone();
        let entry = name_entry.clone();
        let refresh_m = refresh_macros.clone();
        create_btn.connect_clicked(move |_| {
            let name = entry.text().trim().to_string();
            if name.is_empty() {
                return;
            }
            let new_idx = {
                let mut s = st.borrow_mut();
                if s.config.macros.iter().any(|m| m.name == name) {
                    return;
                }
                s.config.macros.push(MacroDefinition::new(name));
                s.notify_mouse_changed();
                s.config.macros.len() - 1
            };
            entry.set_text("");
            *sel.borrow_mut() = Some(new_idx);
            refresh_m();
        });
    }

    {
        let st = state.clone();
        let sel = selected_macro.clone();
        let key_c = key_combo.clone();
        let delay_c = delay_row.clone();
        let rmode_c = repeat_mode_row.clone();
        let rcnt_c = repeat_cnt_row.clone();
        let refresh_m = refresh_macros.clone();
        add_tap_btn.connect_clicked(move |_| {
            let Some(idx) = *sel.borrow() else {
                return;
            };
            let key_idx = key_c.selected() as usize;
            let Some(hid_key) = HID_KEYS.get(key_idx) else {
                return;
            };
            let delay = delay_c.value().round() as u16;
            {
                let mut s = st.borrow_mut();
                if let Some(m) = s.config.macros.get_mut(idx) {
                    m.repeat_mode = match rmode_c.selected() {
                        1 => MacroRepeatMode::WhileHeld,
                        2 => MacroRepeatMode::Toggle,
                        _ => MacroRepeatMode::FixedCount,
                    };
                    m.repeat_count = rcnt_c.value().round().clamp(1.0, 255.0) as u8;
                    m.events.push(MacroEvent {
                        hid_keycode: hid_key.usage_id,
                        is_down: true,
                        delay_ms: delay,
                    });
                    m.events.push(MacroEvent {
                        hid_keycode: hid_key.usage_id,
                        is_down: false,
                        delay_ms: delay,
                    });
                    s.notify_mouse_changed();
                }
            }
            refresh_m();
        });
    }

    {
        let st = state.clone();
        let sel = selected_macro.clone();
        let refresh_m = refresh_macros.clone();
        clear_btn.connect_clicked(move |_| {
            let Some(idx) = *sel.borrow() else {
                return;
            };
            {
                let mut s = st.borrow_mut();
                if let Some(m) = s.config.macros.get_mut(idx) {
                    m.events.clear();
                    s.notify_mouse_changed();
                }
            }
            refresh_m();
        });
    }

    {
        let st = state.clone();
        let sel = selected_macro.clone();
        let bind_combo = bind_btn_row.clone();
        let row_weak = step_actions_row.downgrade();
        bind_apply.connect_clicked(move |_| {
            let Some(idx) = *sel.borrow() else {
                return;
            };
            let btn_idx = bind_combo.selected() as usize;
            let Some(&phys_btn) = PhysicalButton::ALL.get(btn_idx) else {
                return;
            };
            let macro_name = {
                let s = st.borrow();
                s.config.macros.get(idx).map(|m| m.name.clone())
            };
            if let Some(name) = macro_name {
                {
                    let mut s = st.borrow_mut();
                    s.config.active_profile_mut().set_button(
                        phys_btn,
                        ButtonAction::Macro {
                            macro_name: name.clone(),
                        },
                    );
                    s.notify_mouse_changed();
                }
                if let Some(r) = row_weak.upgrade() {
                    r.set_subtitle(&format!("Bound macro '{name}' → {}", phys_btn.label()));
                }
            }
        });
    }

    refresh_macros();
    page
}
