//! Buttons page: Remap physical Attack Shark X3 buttons and scroll wheel (Report `0x08`).

use adw::prelude::*;
use x3_core::{ButtonAction, PhysicalButton};

use crate::i18n::Lang;
use crate::state::SharedState;

/// Build the localized Buttons `adw::PreferencesPage`.
pub fn build(state: SharedState, lang: Lang) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title(lang.tab_buttons())
        .icon_name("input-mouse-symbolic")
        .build();

    let btn_group = adw::PreferencesGroup::builder()
        .title(lang.button_mapping_group())
        .description(lang.button_mapping_desc())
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
            .title(lang.physical_button_label(phys_btn))
            .subtitle(lang.firmware_slot(phys_btn.slot_id_1based()))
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
    page
}
