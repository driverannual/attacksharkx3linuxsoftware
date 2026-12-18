//! Buttons page: Remap physical Attack Shark X3 buttons to mouse actions,
//! media controls, custom keyboard shortcuts, or macros.

use adw::prelude::*;
use x3_core::keycodes::{self, HID_KEYS};
use x3_core::{ButtonAction, PhysicalButton};

use crate::state::SharedState;

/// Build the Buttons `adw::PreferencesPage`.
pub fn build(state: SharedState) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title("Buttons")
        .icon_name("input-mouse-symbolic")
        .build();

    // =========================================================================
    // Group 1: Physical Button Assignments
    // =========================================================================
    let btn_group = adw::PreferencesGroup::builder()
        .title("Button Mapping")
        .description("Assign actions to the physical buttons and scroll wheel (sent via Report 0x08)")
        .build();

    let presets = ButtonAction::ui_presets();
    let preset_labels: Vec<&str> = presets.iter().map(|(lbl, _)| *lbl).collect();

    for &phys_btn in PhysicalButton::ALL {
        let current = state.borrow().config.active_profile().button(phys_btn).clone();

        let mut labels: Vec<String> = preset_labels.iter().map(|s| s.to_string()).collect();
        let mut actions: Vec<ButtonAction> = presets.iter().map(|(_, a)| a.clone()).collect();

        // Append saved macros so the user can bind any macro directly to a button
        {
            let s = state.borrow();
            for m in &s.config.macros {
                labels.push(format!("Macro: {}", m.name));
                actions.push(ButtonAction::Macro {
                    macro_name: m.name.clone(),
                });
            }
        }

        // If current binding is a custom shortcut or raw action not in the list, add it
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
                    s.config.active_profile_mut().set_button(phys_btn, action.clone());
                    s.dirty = true;
                }
            });
        }

        btn_group.add(&row);
    }

    page.add(&btn_group);

    // =========================================================================
    // Group 2: Custom Keyboard Shortcut Builder
    // =========================================================================
    let shortcut_group = adw::PreferencesGroup::builder()
        .title("Custom Keyboard Shortcut")
        .description("Bind any modifier + USB HID key combination to a mouse button")
        .build();

    let btn_names: Vec<&str> = PhysicalButton::ALL.iter().map(|b| b.label()).collect();
    let target_btn_row = adw::ComboRow::builder()
        .title("Target Button")
        .model(&gtk4::StringList::new(&btn_names))
        .selected(3) // Side Forward by default
        .build();
    shortcut_group.add(&target_btn_row);

    let ctrl_row = adw::SwitchRow::builder().title("Ctrl").active(true).build();
    let shift_row = adw::SwitchRow::builder().title("Shift").active(false).build();
    let alt_row = adw::SwitchRow::builder().title("Alt").active(false).build();
    let super_row = adw::SwitchRow::builder().title("Super / Meta").active(false).build();
    shortcut_group.add(&ctrl_row);
    shortcut_group.add(&shift_row);
    shortcut_group.add(&alt_row);
    shortcut_group.add(&super_row);

    let key_names: Vec<&str> = HID_KEYS.iter().map(|k| k.name).collect();
    let key_row = adw::ComboRow::builder()
        .title("Key")
        .model(&gtk4::StringList::new(&key_names))
        .selected(2) // 'C'
        .build();
    shortcut_group.add(&key_row);

    let assign_row = adw::ActionRow::builder()
        .title("Assign Shortcut")
        .subtitle("Stores the shortcut in the profile; click Apply in the top bar to write to the mouse")
        .build();
    let assign_btn = gtk4::Button::builder()
        .label("Assign to Button")
        .valign(gtk4::Align::Center)
        .css_classes(["suggested-action"])
        .build();

    {
        let st = state.clone();
        let target_clone = target_btn_row.clone();
        let ctrl_c = ctrl_row.clone();
        let shift_c = shift_row.clone();
        let alt_c = alt_row.clone();
        let super_c = super_row.clone();
        let key_c = key_row.clone();
        let row_weak = assign_row.downgrade();

        assign_btn.connect_clicked(move |_| {
            let btn_idx = target_clone.selected() as usize;
            let key_idx = key_c.selected() as usize;
            if let (Some(&phys_btn), Some(hid_key)) =
                (PhysicalButton::ALL.get(btn_idx), HID_KEYS.get(key_idx))
            {
                let mut mods = keycodes::modifiers::NONE;
                if ctrl_c.is_active() {
                    mods |= keycodes::modifiers::CTRL;
                }
                if shift_c.is_active() {
                    mods |= keycodes::modifiers::SHIFT;
                }
                if alt_c.is_active() {
                    mods |= keycodes::modifiers::ALT;
                }
                if super_c.is_active() {
                    mods |= keycodes::modifiers::SUPER;
                }

                let action = ButtonAction::Shortcut {
                    modifiers: mods,
                    hid_key: hid_key.usage_id,
                };
                let label = action.display_label();
                {
                    let mut s = st.borrow_mut();
                    s.config.active_profile_mut().set_button(phys_btn, action);
                    s.dirty = true;
                }
                if let Some(r) = row_weak.upgrade() {
                    r.set_subtitle(&format!("Assigned {label} → {}", phys_btn.label()));
                }
            }
        });
    }

    assign_row.add_suffix(&assign_btn);
    shortcut_group.add(&assign_row);
    page.add(&shortcut_group);

    page
}
