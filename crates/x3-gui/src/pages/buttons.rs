//! Buttons page: Remap physical Attack Shark X3 buttons and scroll wheel (Report `0x08`).

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use x3_core::{ButtonAction, PhysicalButton};

use crate::i18n::Lang;
use crate::state::SharedState;

/// Handles for the Buttons page so macro toggles/trigger changes stay live-synced.
pub struct ButtonsPageHandles {
    pub page: adw::PreferencesPage,
    refresh_cb: Rc<dyn Fn()>,
}

impl ButtonsPageHandles {
    pub fn refresh(&self) {
        (self.refresh_cb)();
    }
}

/// Build the localized Buttons `adw::PreferencesPage`.
pub fn build(state: SharedState, lang: Lang) -> ButtonsPageHandles {
    let page = adw::PreferencesPage::builder()
        .title(lang.tab_buttons())
        .icon_name("input-mouse-symbolic")
        .build();

    let current_group: Rc<RefCell<Option<adw::PreferencesGroup>>> = Rc::new(RefCell::new(None));

    let refresh_cb: Rc<dyn Fn()> = {
        let page_c = page.clone();
        let st = state.clone();
        let grp_cell = current_group.clone();

        Rc::new(move || {
            if let Some(old) = grp_cell.borrow_mut().take() {
                page_c.remove(&old);
            }

            let btn_group = adw::PreferencesGroup::builder()
                .title(lang.button_mapping_group())
                .description(lang.button_mapping_desc())
                .build();

            let presets = ButtonAction::ui_presets();
            let preset_labels: Vec<&str> = presets.iter().map(|(lbl, _)| *lbl).collect();

            for &phys_btn in PhysicalButton::ALL {
                let current = st.borrow().config.active_profile().button(phys_btn).clone();

                let mut labels: Vec<String> = preset_labels.iter().map(|s| s.to_string()).collect();
                let mut actions: Vec<ButtonAction> =
                    presets.iter().map(|(_, a)| a.clone()).collect();

                {
                    let s = st.borrow();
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
                    let st_row = st.clone();
                    row.connect_selected_notify(move |combo| {
                        let idx = combo.selected() as usize;
                        if let Some(action) = actions.get(idx) {
                            let mut s = st_row.borrow_mut();
                            s.config
                                .active_profile_mut()
                                .set_button(phys_btn, action.clone());
                            if let ButtonAction::Macro { macro_name } = action {
                                if let Some(m_idx) =
                                    s.config.macros.iter().position(|m| &m.name == macro_name)
                                {
                                    s.config.set_macro_trigger(m_idx, phys_btn);
                                    s.config.set_macro_enabled(m_idx, true);
                                }
                            }
                            s.notify_mouse_changed();
                        }
                    });
                }

                btn_group.add(&row);
            }

            page_c.add(&btn_group);
            *grp_cell.borrow_mut() = Some(btn_group);
        })
    };

    refresh_cb();
    ButtonsPageHandles { page, refresh_cb }
}
