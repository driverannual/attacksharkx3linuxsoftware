use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk4::{gdk, glib};
use x3_core::keycodes::HID_KEYS;
use x3_core::{
    KeyFireAction, MacroBlock, MacroCompileInfo, MacroDefinition, MacroRepeatMode, PhysicalButton,
};

use crate::i18n::Lang;
use crate::state::SharedState;

pub fn build(
    state: SharedState,
    lang: Lang,
    on_macros_changed: Rc<dyn Fn()>,
    on_profiles_changed: Rc<dyn Fn()>,
    on_profile_switched: Rc<dyn Fn()>,
    on_toast: Rc<dyn Fn(String)>,
) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title(lang.tab_macros())
        .icon_name("input-keyboard-symbolic")
        .build();

    let profiles_group = adw::PreferencesGroup::builder()
        .title(lang.profiles_group())
        .description(lang.profiles_desc())
        .build();

    let help_content = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(8)
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(12)
        .margin_end(12)
        .width_request(300)
        .build();

    let help_title = gtk4::Label::builder()
        .label(lang.profiles_help_title())
        .xalign(0.0)
        .css_classes(["heading"])
        .build();

    let help_body = gtk4::Label::builder()
        .label(lang.profiles_help_body())
        .xalign(0.0)
        .wrap(true)
        .max_width_chars(44)
        .css_classes(["body"])
        .build();

    help_content.append(&help_title);
    help_content.append(&help_body);

    let help_popover = gtk4::Popover::builder()
        .child(&help_content)
        .build();

    let help_btn = gtk4::MenuButton::builder()
        .icon_name("help-about-symbolic")
        .popover(&help_popover)
        .tooltip_text(lang.profiles_help_tooltip())
        .valign(gtk4::Align::Center)
        .css_classes(["flat", "circular"])
        .build();
    profiles_group.set_header_suffix(Some(&help_btn));

    let profile_entry = adw::EntryRow::builder()
        .title(lang.new_profile_name())
        .build();

    let create_profile_btn = gtk4::Button::builder()
        .label(lang.create_profile_btn())
        .valign(gtk4::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    profile_entry.add_suffix(&create_profile_btn);
    profiles_group.add(&profile_entry);

    let profile_list_box = gtk4::ListBox::builder()
        .selection_mode(gtk4::SelectionMode::None)
        .margin_top(12)
        .css_classes(["boxed-list"])
        .build();
    profiles_group.add(&profile_list_box);
    page.add(&profiles_group);

    let refresh_profiles_slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let refresh_profiles: Rc<dyn Fn()> = {
        let st = state.clone();
        let list_box = profile_list_box.clone();
        let page_weak = page.downgrade();
        let on_prof_ch = on_profiles_changed.clone();
        let on_prof_sw = on_profile_switched.clone();
        let toast_fn = on_toast.clone();
        let slot_c = refresh_profiles_slot.clone();

        Rc::new(move || {
            while let Some(child) = list_box.first_child() {
                list_box.remove(&child);
            }

            let (profiles, active_idx) = {
                let s = st.borrow();
                (s.config.profiles.clone(), s.config.active_profile_index)
            };
            let can_delete = profiles.len() > 1;

            for (idx, prof) in profiles.iter().enumerate() {
                let is_active = idx == active_idx;
                let active_dpi = prof
                    .dpi_stages
                    .get(prof.active_dpi_index)
                    .map(|d| d.dpi)
                    .unwrap_or(800);
                let subtitle = if is_active {
                    format!(
                        "{} · {} DPI · {} Hz",
                        lang.profile_active_badge(),
                        active_dpi,
                        prof.polling_rate.hz()
                    )
                } else {
                    format!("{} DPI · {} Hz", active_dpi, prof.polling_rate.hz())
                };

                let row = adw::ActionRow::builder()
                    .title(&prof.name)
                    .subtitle(&subtitle)
                    .activatable(true)
                    .build();

                let status_icon = if is_active {
                    gtk4::Image::builder()
                        .icon_name("emblem-ok-symbolic")
                        .css_classes(["accent"])
                        .valign(gtk4::Align::Center)
                        .build()
                } else {
                    gtk4::Image::builder()
                        .icon_name("radio-symbolic")
                        .css_classes(["dim-label"])
                        .valign(gtk4::Align::Center)
                        .build()
                };
                row.add_prefix(&status_icon);

                let open_rename: Rc<dyn Fn()> = {
                    let st_ren = st.clone();
                    let pw = page_weak.clone();
                    let on_ch = on_prof_ch.clone();
                    let toast_r = toast_fn.clone();
                    let slot_r = slot_c.clone();
                    let current_name = prof.name.clone();
                    Rc::new(move || {
                        if let Some(parent) = pw.upgrade() {
                            let refresh_after: Rc<dyn Fn()> = {
                                let slot_i = slot_r.clone();
                                let on_ch_i = on_ch.clone();
                                Rc::new(move || {
                                    on_ch_i();
                                    let slot_idle = slot_i.clone();
                                    glib::idle_add_local_once(move || {
                                        if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                            cb();
                                        }
                                    });
                                })
                            };
                            open_rename_profile_dialog(
                                &parent,
                                st_ren.clone(),
                                idx,
                                &current_name,
                                lang,
                                refresh_after,
                                toast_r.clone(),
                            );
                        }
                    })
                };

                let rename_btn = gtk4::Button::builder()
                    .icon_name("document-edit-symbolic")
                    .valign(gtk4::Align::Center)
                    .css_classes(["flat"])
                    .tooltip_text(lang.rename_action())
                    .build();
                {
                    let ren = open_rename.clone();
                    rename_btn.connect_clicked(move |_| ren());
                }

                let do_delete: Rc<dyn Fn()> = {
                    let st_del = st.clone();
                    let on_ch = on_prof_ch.clone();
                    let on_sw = on_prof_sw.clone();
                    let slot_del = slot_c.clone();
                    Rc::new(move || {
                        let (deleted, was_active) = {
                            let mut s = st_del.borrow_mut();
                            let was_act = s.config.active_profile_index == idx;
                            let ok = s.config.delete_profile(idx);
                            if ok {
                                let _ = s.config.save_default();
                                if was_act {
                                    s.notify_mouse_changed();
                                }
                            }
                            (ok, was_act)
                        };
                        if !deleted {
                            return;
                        }
                        if was_active {
                            on_sw();
                        } else {
                            on_ch();
                            let slot_idle = slot_del.clone();
                            glib::idle_add_local_once(move || {
                                if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                    cb();
                                }
                            });
                        }
                    })
                };

                let del_btn = gtk4::Button::builder()
                    .icon_name("user-trash-symbolic")
                    .valign(gtk4::Align::Center)
                    .css_classes(["flat"])
                    .sensitive(can_delete)
                    .tooltip_text(lang.delete_profile_tooltip())
                    .build();
                {
                    let del = do_delete.clone();
                    del_btn.connect_clicked(move |_| del());
                }

                row.add_suffix(&rename_btn);
                row.add_suffix(&del_btn);

                attach_profile_context_menu(
                    &row,
                    lang,
                    can_delete,
                    open_rename,
                    {
                        let st_dup = st.clone();
                        let on_ch = on_prof_ch.clone();
                        let slot_dup = slot_c.clone();
                        Rc::new(move || {
                            let ok = {
                                let mut s = st_dup.borrow_mut();
                                let res = s.config.duplicate_profile(idx, lang.copy_word()).is_some();
                                if res {
                                    let _ = s.config.save_default();
                                }
                                res
                            };
                            if ok {
                                on_ch();
                                let slot_idle = slot_dup.clone();
                                glib::idle_add_local_once(move || {
                                    if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                        cb();
                                    }
                                });
                            }
                        })
                    },
                    do_delete,
                );

                {
                    let st_sel = st.clone();
                    let on_sw = on_prof_sw.clone();
                    row.connect_activated(move |_| {
                        let switched = {
                            let mut s = st_sel.borrow_mut();
                            if s.config.active_profile_index == idx {
                                false
                            } else if s.config.select_profile(idx) {
                                let _ = s.config.save_default();
                                s.notify_mouse_changed();
                                true
                            } else {
                                false
                            }
                        };
                        if switched {
                            on_sw();
                        }
                    });
                }

                list_box.append(&row);
            }
        })
    };

    *refresh_profiles_slot.borrow_mut() = Some(refresh_profiles.clone());

    let create_profile_action: Rc<dyn Fn()> = {
        let st = state.clone();
        let entry = profile_entry.clone();
        let refresh_p = refresh_profiles.clone();
        let on_ch = on_profiles_changed.clone();
        let toast_fn = on_toast.clone();
        Rc::new(move || {
            let name = entry.text().trim().to_string();
            if name.is_empty() {
                return;
            }
            let created = {
                let mut s = st.borrow_mut();
                if s.config.create_profile(name).is_some() {
                    let _ = s.config.save_default();
                    true
                } else {
                    false
                }
            };
            if created {
                entry.set_text("");
                on_ch();
                refresh_p();
            } else {
                toast_fn(lang.toast_profile_exists().to_string());
            }
        })
    };

    {
        let act = create_profile_action.clone();
        create_profile_btn.connect_clicked(move |_| act());
    }
    {
        let act = create_profile_action;
        profile_entry.connect_entry_activated(move |_| act());
    }

    refresh_profiles();

    let manage_group = adw::PreferencesGroup::builder()
        .title(lang.macro_library_group())
        .description(lang.macro_library_desc())
        .build();

    let name_entry = adw::EntryRow::builder()
        .title(lang.new_macro_name())
        .build();

    let create_btn = gtk4::Button::builder()
        .label(lang.add_macro())
        .valign(gtk4::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    name_entry.add_suffix(&create_btn);
    manage_group.add(&name_entry);

    let macro_list_box = gtk4::ListBox::builder()
        .selection_mode(gtk4::SelectionMode::None)
        .margin_top(12)
        .css_classes(["boxed-list"])
        .build();
    manage_group.add(&macro_list_box);
    page.add(&manage_group);

    let refresh_slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let refresh_macros: Rc<dyn Fn()> = {
        let st = state.clone();
        let list_box = macro_list_box.clone();
        let page_weak = page.downgrade();
        let on_changed = on_macros_changed.clone();
        let slot_c = refresh_slot.clone();

        Rc::new(move || {
            while let Some(child) = list_box.first_child() {
                list_box.remove(&child);
            }

            let macros = st.borrow().config.macros.clone();
            if macros.is_empty() {
                let empty = adw::ActionRow::builder()
                    .title(lang.no_macros_saved())
                    .subtitle(lang.no_macros_sub())
                    .build();
                list_box.append(&empty);
                return;
            }

            for (idx, m) in macros.iter().enumerate() {
                let trigger_lbl = lang.physical_button_label(m.trigger_button);
                let subtitle = if m.timeline.is_empty() {
                    format!("{trigger_lbl} · {}", lang.macro_click_to_edit())
                } else {
                    lang.macro_row_summary(trigger_lbl, m.timeline.len(), m.events.len())
                };

                let row = adw::ActionRow::builder()
                    .title(&m.name)
                    .subtitle(&subtitle)
                    .activatable(true)
                    .build();

                let toggle = gtk4::Switch::builder()
                    .active(m.enabled)
                    .valign(gtk4::Align::Center)
                    .margin_end(6)
                    .tooltip_text(lang.toggle_macro_tooltip())
                    .build();

                {
                    let st_sw = st.clone();
                    let on_ch = on_changed.clone();
                    let slot_sw = slot_c.clone();
                    toggle.connect_state_set(move |sw, active| {
                        sw.set_state(active);
                        {
                            let mut s = st_sw.borrow_mut();
                            s.config.set_macro_enabled(idx, active);
                            s.notify_mouse_changed();
                        }
                        on_ch();
                        let slot_idle = slot_sw.clone();
                        glib::idle_add_local_once(move || {
                            if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                cb();
                            }
                        });
                        glib::Propagation::Stop
                    });
                }

                let del_btn = gtk4::Button::builder()
                    .icon_name("user-trash-symbolic")
                    .valign(gtk4::Align::Center)
                    .css_classes(["flat"])
                    .tooltip_text(lang.delete_macro_tooltip())
                    .build();

                {
                    let st_del = st.clone();
                    let on_ch = on_changed.clone();
                    let slot_del = slot_c.clone();
                    del_btn.connect_clicked(move |_| {
                        {
                            let mut s = st_del.borrow_mut();
                            s.config.delete_macro(idx);
                            s.notify_mouse_changed();
                        }
                        on_ch();
                        let slot_idle = slot_del.clone();
                        glib::idle_add_local_once(move || {
                            if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                cb();
                            }
                        });
                    });
                }

                let chevron = gtk4::Image::builder()
                    .icon_name("go-next-symbolic")
                    .valign(gtk4::Align::Center)
                    .css_classes(["dim-label"])
                    .build();

                row.add_suffix(&toggle);
                row.add_suffix(&del_btn);
                row.add_suffix(&chevron);

                attach_row_context_menu(
                    &row,
                    lang,
                    {
                        let st_dup = st.clone();
                        let on_ch = on_changed.clone();
                        let slot_dup = slot_c.clone();
                        Rc::new(move || {
                            {
                                let mut s = st_dup.borrow_mut();
                                if s.config.duplicate_macro(idx, lang.copy_word()).is_some() {
                                    s.notify_mouse_changed();
                                }
                            }
                            on_ch();
                            let slot_idle = slot_dup.clone();
                            glib::idle_add_local_once(move || {
                                if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                    cb();
                                }
                            });
                        })
                    },
                    {
                        let st_del = st.clone();
                        let on_ch = on_changed.clone();
                        let slot_del = slot_c.clone();
                        Rc::new(move || {
                            {
                                let mut s = st_del.borrow_mut();
                                s.config.delete_macro(idx);
                                s.notify_mouse_changed();
                            }
                            on_ch();
                            let slot_idle = slot_del.clone();
                            glib::idle_add_local_once(move || {
                                if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                    cb();
                                }
                            });
                        })
                    },
                );

                {
                    let st_open = st.clone();
                    let pw = page_weak.clone();
                    let on_ch = on_changed.clone();
                    let slot_open = slot_c.clone();
                    row.connect_activated(move |_| {
                        if let Some(parent) = pw.upgrade() {
                            let refresh_parent: Rc<dyn Fn()> = {
                                let slot_r = slot_open.clone();
                                Rc::new(move || {
                                    if let Some(cb) = slot_r.borrow().as_ref().cloned() {
                                        cb();
                                    }
                                })
                            };
                            open_macro_editor_dialog(
                                &parent,
                                st_open.clone(),
                                idx,
                                lang,
                                refresh_parent,
                                on_ch.clone(),
                            );
                        }
                    });
                }

                list_box.append(&row);
            }
        })
    };

    *refresh_slot.borrow_mut() = Some(refresh_macros.clone());

    let create_action: Rc<dyn Fn()> = {
        let st = state.clone();
        let entry = name_entry.clone();
        let refresh_m = refresh_macros.clone();
        let on_ch = on_macros_changed.clone();
        Rc::new(move || {
            let name = entry.text().trim().to_string();
            if name.is_empty() {
                return;
            }
            {
                let mut s = st.borrow_mut();
                if s.config.macros.iter().any(|m| m.name == name) {
                    return;
                }
                s.config.macros.push(MacroDefinition::new(name));
                s.notify_mouse_changed();
            }
            entry.set_text("");
            on_ch();
            refresh_m();
        })
    };

    {
        let act = create_action.clone();
        create_btn.connect_clicked(move |_| act());
    }
    {
        let act = create_action.clone();
        name_entry.connect_entry_activated(move |_| act());
    }

    refresh_macros();
    page
}

fn attach_profile_context_menu(
    widget: &impl IsA<gtk4::Widget>,
    lang: Lang,
    can_delete: bool,
    on_rename: Rc<dyn Fn()>,
    on_duplicate: Rc<dyn Fn()>,
    on_delete: Rc<dyn Fn()>,
) {
    let popover = gtk4::Popover::builder()
        .has_arrow(false)
        .halign(gtk4::Align::Start)
        .build();
    popover.set_parent(widget);

    let menu_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(2)
        .margin_top(4)
        .margin_bottom(4)
        .margin_start(4)
        .margin_end(4)
        .build();

    let ren_btn = make_add_menu_item("document-edit-symbolic", lang.rename_action(), None);
    let dup_btn = make_add_menu_item("edit-copy-symbolic", lang.duplicate_action(), None);
    let del_btn = make_add_menu_item("user-trash-symbolic", lang.delete_action(), None);
    del_btn.add_css_class("destructive-action");
    del_btn.set_sensitive(can_delete);

    {
        let pop_w = popover.downgrade();
        ren_btn.connect_clicked(move |_| {
            if let Some(p) = pop_w.upgrade() {
                p.popdown();
            }
            on_rename();
        });
    }
    {
        let pop_w = popover.downgrade();
        dup_btn.connect_clicked(move |_| {
            if let Some(p) = pop_w.upgrade() {
                p.popdown();
            }
            on_duplicate();
        });
    }
    {
        let pop_w = popover.downgrade();
        del_btn.connect_clicked(move |_| {
            if let Some(p) = pop_w.upgrade() {
                p.popdown();
            }
            on_delete();
        });
    }

    menu_box.append(&ren_btn);
    menu_box.append(&dup_btn);
    menu_box.append(&del_btn);
    popover.set_child(Some(&menu_box));

    let click = gtk4::GestureClick::builder().button(3).build();
    let pop_w = popover.downgrade();
    click.connect_pressed(move |_, _, x, y| {
        if let Some(p) = pop_w.upgrade() {
            p.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
            p.popup();
        }
    });
    widget.add_controller(click);

    let pop_destroy = popover;
    widget.connect_destroy(move |_| {
        pop_destroy.unparent();
    });
}

fn open_rename_profile_dialog(
    parent: &impl IsA<gtk4::Widget>,
    state: SharedState,
    profile_idx: usize,
    current_name: &str,
    lang: Lang,
    on_saved: Rc<dyn Fn()>,
    on_toast: Rc<dyn Fn(String)>,
) {
    let dialog = adw::Dialog::builder()
        .title(lang.rename_profile_title())
        .content_width(400)
        .build();

    let header = adw::HeaderBar::builder()
        .show_end_title_buttons(false)
        .show_start_title_buttons(false)
        .build();

    let cancel_btn = gtk4::Button::builder()
        .label(lang.cancel_changes())
        .build();
    let save_btn = gtk4::Button::builder()
        .label(lang.save_btn())
        .css_classes(["suggested-action"])
        .build();
    header.pack_start(&cancel_btn);
    header.pack_end(&save_btn);

    let entry = adw::EntryRow::builder()
        .title(lang.rename_profile_field())
        .text(current_name)
        .build();

    let group = adw::PreferencesGroup::new();
    group.add(&entry);

    let body = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .margin_top(16)
        .margin_bottom(20)
        .margin_start(16)
        .margin_end(16)
        .build();
    body.append(&group);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&body));
    dialog.set_child(Some(&toolbar));

    {
        let dlg_w = dialog.downgrade();
        cancel_btn.connect_clicked(move |_| {
            if let Some(d) = dlg_w.upgrade() {
                d.close();
            }
        });
    }

    let do_save: Rc<dyn Fn()> = {
        let st = state;
        let ent = entry.clone();
        let dlg_w = dialog.downgrade();
        let cb = on_saved;
        let toast_fn = on_toast;
        Rc::new(move || {
            let new_name = ent.text().trim().to_string();
            if new_name.is_empty() {
                return;
            }
            let renamed = {
                let mut s = st.borrow_mut();
                if s.config.rename_profile(profile_idx, new_name) {
                    let _ = s.config.save_default();
                    true
                } else {
                    false
                }
            };
            if renamed {
                cb();
                if let Some(d) = dlg_w.upgrade() {
                    d.close();
                }
            } else {
                toast_fn(lang.toast_profile_exists().to_string());
            }
        })
    };

    {
        let save = do_save.clone();
        save_btn.connect_clicked(move |_| save());
    }
    {
        let save = do_save;
        entry.connect_entry_activated(move |_| save());
    }

    dialog.present(Some(parent));
}

fn attach_row_context_menu(
    widget: &impl IsA<gtk4::Widget>,
    lang: Lang,
    on_duplicate: Rc<dyn Fn()>,
    on_delete: Rc<dyn Fn()>,
) {
    let popover = gtk4::Popover::builder()
        .has_arrow(false)
        .halign(gtk4::Align::Start)
        .build();
    popover.set_parent(widget);

    let menu_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(2)
        .margin_top(4)
        .margin_bottom(4)
        .margin_start(4)
        .margin_end(4)
        .build();

    let dup_btn = make_add_menu_item("edit-copy-symbolic", lang.duplicate_action(), None);
    let del_btn = make_add_menu_item("user-trash-symbolic", lang.delete_action(), None);
    del_btn.add_css_class("destructive-action");

    {
        let pop_w = popover.downgrade();
        dup_btn.connect_clicked(move |_| {
            if let Some(p) = pop_w.upgrade() {
                p.popdown();
            }
            on_duplicate();
        });
    }
    {
        let pop_w = popover.downgrade();
        del_btn.connect_clicked(move |_| {
            if let Some(p) = pop_w.upgrade() {
                p.popdown();
            }
            on_delete();
        });
    }

    menu_box.append(&dup_btn);
    menu_box.append(&del_btn);
    popover.set_child(Some(&menu_box));

    {
        let pop_destroy = popover.clone();
        widget.connect_destroy(move |_| {
            pop_destroy.unparent();
        });
    }

    let right_click = gtk4::GestureClick::builder().button(3).build();
    {
        let pop_w = popover.downgrade();
        right_click.connect_pressed(move |gesture, _, x, y| {
            gesture.set_state(gtk4::EventSequenceState::Claimed);
            if let Some(p) = pop_w.upgrade() {
                p.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                p.popup();
            }
        });
    }
    widget.add_controller(right_click);
}

fn open_macro_editor_dialog(
    parent: &impl IsA<gtk4::Widget>,
    state: SharedState,
    macro_idx: usize,
    lang: Lang,
    refresh_parent: Rc<dyn Fn()>,
    on_macros_changed: Rc<dyn Fn()>,
) {
    let (macro_name, initial_trigger, initial_info) = {
        let s = state.borrow();
        let Some(m) = s.config.macros.get(macro_idx) else {
            return;
        };
        (m.name.clone(), m.trigger_button, m.analyze_timeline())
    };

    let dialog = adw::Dialog::builder()
        .title(&macro_name)
        .content_width(660)
        .content_height(620)
        .build();

    let window_title = adw::WindowTitle::new(
        &macro_name,
        &lang.macro_dialog_subtitle(initial_info.total_events),
    );

    let header_bar = adw::HeaderBar::builder()
        .title_widget(&window_title)
        .show_end_title_buttons(true)
        .build();

    let body_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(10)
        .margin_top(16)
        .margin_bottom(16)
        .margin_start(16)
        .margin_end(16)
        .build();

    let trigger_card = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(12)
        .css_classes(["card", "macro-trigger-card"])
        .build();

    let lock_icon = gtk4::Image::builder()
        .icon_name("changes-prevent-symbolic")
        .valign(gtk4::Align::Center)
        .css_classes(["dim-label"])
        .tooltip_text(lang.trigger_locked_tooltip())
        .build();

    let trigger_icon = gtk4::Image::builder()
        .icon_name("input-mouse-symbolic")
        .valign(gtk4::Align::Center)
        .css_classes(["accent"])
        .build();

    let trigger_text_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(2)
        .hexpand(true)
        .valign(gtk4::Align::Center)
        .build();

    let trigger_title = gtk4::Label::builder()
        .label(lang.block_trigger_key())
        .xalign(0.0)
        .css_classes(["heading"])
        .build();
    let trigger_sub = gtk4::Label::builder()
        .label(lang.trigger_mandatory_sub())
        .xalign(0.0)
        .wrap(true)
        .css_classes(["caption", "dim-label"])
        .build();
    trigger_text_box.append(&trigger_title);
    trigger_text_box.append(&trigger_sub);

    let phys_labels: Vec<&str> = PhysicalButton::ALL
        .iter()
        .map(|&b| lang.physical_button_label(b))
        .collect();
    let initial_btn_pos = PhysicalButton::ALL
        .iter()
        .position(|&b| b == initial_trigger)
        .unwrap_or(3) as u32;
    let trigger_dropdown = gtk4::DropDown::builder()
        .model(&gtk4::StringList::new(&phys_labels))
        .selected(initial_btn_pos)
        .valign(gtk4::Align::Center)
        .build();

    {
        let st_tr = state.clone();
        let on_ch = on_macros_changed.clone();
        let ref_p = refresh_parent.clone();
        trigger_dropdown.connect_selected_notify(move |dd| {
            if let Some(&phys_btn) = PhysicalButton::ALL.get(dd.selected() as usize) {
                {
                    let mut s = st_tr.borrow_mut();
                    s.config.set_macro_trigger(macro_idx, phys_btn);
                    s.notify_mouse_changed();
                }
                on_ch();
                ref_p();
            }
        });
    }

    trigger_card.append(&lock_icon);
    trigger_card.append(&trigger_icon);
    trigger_card.append(&trigger_text_box);
    trigger_card.append(&trigger_dropdown);
    body_box.append(&trigger_card);

    let connector = gtk4::Image::builder()
        .icon_name("go-down-symbolic")
        .halign(gtk4::Align::Center)
        .css_classes(["dim-label"])
        .build();
    body_box.append(&connector);

    let warn_label = gtk4::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .css_classes(["caption", "warning", "macro-warn-banner"])
        .visible(false)
        .build();
    body_box.append(&warn_label);

    let timeline_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(8)
        .build();
    body_box.append(&timeline_box);

    let clamp = adw::Clamp::builder()
        .maximum_size(620)
        .child(&body_box)
        .build();

    let scrolled = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .child(&clamp)
        .build();

    let add_btn_content = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    add_btn_content.append(&gtk4::Image::from_icon_name("list-add-symbolic"));
    add_btn_content.append(&gtk4::Label::new(Some(lang.timeline_add_btn())));

    let add_popover = gtk4::Popover::builder()
        .position(gtk4::PositionType::Top)
        .build();
    let popover_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(4)
        .margin_top(6)
        .margin_bottom(6)
        .margin_start(6)
        .margin_end(6)
        .build();

    let btn_add_delay = make_add_menu_item("alarm-symbolic", lang.block_delay(), None);
    let btn_add_trigger = make_add_menu_item(
        "input-mouse-symbolic",
        lang.block_trigger_key(),
        Some(lang.trigger_pinned_badge()),
    );
    let btn_add_key = make_add_menu_item("input-keyboard-symbolic", lang.block_key_to_fire(), None);
    let btn_add_loop_start =
        make_add_menu_item("media-playlist-repeat-symbolic", lang.block_loop_start(), None);
    let btn_add_loop_end =
        make_add_menu_item("object-rotate-left-symbolic", lang.block_loop_end(), None);

    popover_box.append(&btn_add_delay);
    popover_box.append(&btn_add_trigger);
    popover_box.append(&btn_add_key);
    popover_box.append(&btn_add_loop_start);
    popover_box.append(&btn_add_loop_end);
    add_popover.set_child(Some(&popover_box));

    let add_menu_btn = gtk4::MenuButton::builder()
        .child(&add_btn_content)
        .popover(&add_popover)
        .css_classes(["suggested-action"])
        .build();

    let bottom_bar = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(8)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(12)
        .margin_end(12)
        .build();

    let clear_btn = gtk4::Button::builder()
        .label(lang.clear_blocks_btn())
        .css_classes(["destructive-action", "flat"])
        .build();
    let spacer = gtk4::Box::builder().hexpand(true).build();
    let done_btn = gtk4::Button::builder()
        .label(lang.close_btn())
        .css_classes(["suggested-action"])
        .build();

    bottom_bar.append(&add_menu_btn);
    bottom_bar.append(&clear_btn);
    bottom_bar.append(&spacer);
    bottom_bar.append(&done_btn);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header_bar);
    toolbar_view.set_content(Some(&scrolled));
    toolbar_view.add_bottom_bar(&bottom_bar);
    dialog.set_child(Some(&toolbar_view));

    let update_status: Rc<dyn Fn(MacroCompileInfo)> = {
        let wt = window_title.clone();
        let wl = warn_label.clone();
        Rc::new(move |info: MacroCompileInfo| {
            wt.set_subtitle(&lang.macro_dialog_subtitle(info.total_events));
            let mut msgs = Vec::new();
            if info.unmatched_loops {
                msgs.push(lang.warn_unmatched_loop());
            }
            if info.exceeds_limit {
                msgs.push(lang.warn_exceeds_limit());
            }
            if msgs.is_empty() {
                wl.set_visible(false);
            } else {
                wl.set_label(&msgs.join("\n"));
                wl.set_visible(true);
            }
        })
    };

    let refresh_tl_slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let refresh_timeline: Rc<dyn Fn()> = {
        let st = state.clone();
        let tl_box = timeline_box.clone();
        let upd_status = update_status.clone();
        let slot_c = refresh_tl_slot.clone();

        Rc::new(move || {
            while let Some(child) = tl_box.first_child() {
                tl_box.remove(&child);
            }

            let (blocks, info) = {
                let s = st.borrow();
                let Some(m) = s.config.macros.get(macro_idx) else {
                    return;
                };
                (m.timeline.clone(), m.analyze_timeline())
            };

            upd_status(info);

            if blocks.is_empty() {
                let empty_card = gtk4::Box::builder()
                    .orientation(gtk4::Orientation::Vertical)
                    .spacing(4)
                    .css_classes(["card", "macro-empty-card"])
                    .build();
                let title = gtk4::Label::builder()
                    .label(lang.timeline_empty_title())
                    .css_classes(["heading", "dim-label"])
                    .build();
                let sub = gtk4::Label::builder()
                    .label(lang.timeline_empty_sub())
                    .wrap(true)
                    .justify(gtk4::Justification::Center)
                    .css_classes(["caption", "dim-label"])
                    .build();
                empty_card.append(&title);
                empty_card.append(&sub);
                tl_box.append(&empty_card);
                return;
            }

            let key_names: Vec<&str> = HID_KEYS.iter().map(|k| k.name).collect();
            let key_expr = gtk4::PropertyExpression::new(
                gtk4::StringObject::static_type(),
                gtk4::Expression::NONE,
                "string",
            );
            let key_action_labels: Vec<&str> = KeyFireAction::ALL
                .iter()
                .map(|&a| lang.key_fire_action_label(a))
                .collect();
            let repeat_labels = [
                lang.repeat_fixed(),
                lang.repeat_while_held(),
                lang.repeat_toggle(),
            ];

            let mut loop_depth: usize = 0;

            for (idx, block) in blocks.iter().enumerate() {
                if matches!(block, MacroBlock::LoopEnd) {
                    loop_depth = loop_depth.saturating_sub(1);
                }

                let card = gtk4::Box::builder()
                    .orientation(gtk4::Orientation::Horizontal)
                    .spacing(10)
                    .margin_start((loop_depth.min(4) * 20) as i32)
                    .css_classes(["card", "macro-block-card"])
                    .build();

                attach_row_context_menu(
                    &card,
                    lang,
                    {
                        let st_dup = st.clone();
                        let slot_dup = slot_c.clone();
                        Rc::new(move || {
                            {
                                let mut s = st_dup.borrow_mut();
                                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                    if let Some(cloned) = m.timeline.get(idx).cloned() {
                                        m.timeline.insert(idx + 1, cloned);
                                        m.compile_timeline();
                                        s.notify_mouse_changed();
                                    }
                                }
                            }
                            let slot_idle = slot_dup.clone();
                            glib::idle_add_local_once(move || {
                                if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                    cb();
                                }
                            });
                        })
                    },
                    {
                        let st_rm = st.clone();
                        let slot_rm = slot_c.clone();
                        Rc::new(move || {
                            {
                                let mut s = st_rm.borrow_mut();
                                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                    if idx < m.timeline.len() {
                                        m.timeline.remove(idx);
                                        m.compile_timeline();
                                        s.notify_mouse_changed();
                                    }
                                }
                            }
                            let slot_idle = slot_rm.clone();
                            glib::idle_add_local_once(move || {
                                if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                    cb();
                                }
                            });
                        })
                    },
                );

                let handle = gtk4::Box::builder()
                    .valign(gtk4::Align::Fill)
                    .css_classes(["macro-drag-handle"])
                    .tooltip_text(lang.drag_handle_tooltip())
                    .build();
                handle.set_cursor_from_name(Some("grab"));
                let handle_icon = gtk4::Image::builder()
                    .icon_name("list-drag-handle-symbolic")
                    .valign(gtk4::Align::Center)
                    .css_classes(["dim-label"])
                    .build();
                handle.append(&handle_icon);

                let drag_source = gtk4::DragSource::builder()
                    .actions(gdk::DragAction::MOVE)
                    .build();
                drag_source.connect_prepare(move |_, _, _| {
                    Some(gdk::ContentProvider::for_value(&(idx as i32).to_value()))
                });
                {
                    let card_weak = card.downgrade();
                    drag_source.connect_drag_begin(move |src, _| {
                        if let Some(c) = card_weak.upgrade() {
                            let paintable = gtk4::WidgetPaintable::new(Some(&c));
                            src.set_icon(Some(&paintable), 16, 16);
                            c.add_css_class("macro-dragging");
                        }
                    });
                }
                {
                    let card_weak = card.downgrade();
                    drag_source.connect_drag_end(move |_, _, _| {
                        if let Some(c) = card_weak.upgrade() {
                            c.remove_css_class("macro-dragging");
                        }
                    });
                }
                handle.add_controller(drag_source);
                card.append(&handle);

                let drop_target = gtk4::DropTarget::new(i32::static_type(), gdk::DragAction::MOVE);
                let drop_after = Rc::new(Cell::new(false));
                {
                    let card_weak = card.downgrade();
                    let da = drop_after.clone();
                    drop_target.connect_enter(move |_, _, y| {
                        if let Some(c) = card_weak.upgrade() {
                            let after = y >= f64::from(c.height()) / 2.0;
                            da.set(after);
                            if after {
                                c.remove_css_class("drop-above");
                                c.add_css_class("drop-below");
                            } else {
                                c.remove_css_class("drop-below");
                                c.add_css_class("drop-above");
                            }
                        }
                        gdk::DragAction::MOVE
                    });
                }
                {
                    let card_weak = card.downgrade();
                    let da = drop_after.clone();
                    drop_target.connect_motion(move |_, _, y| {
                        if let Some(c) = card_weak.upgrade() {
                            let after = y >= f64::from(c.height()) / 2.0;
                            da.set(after);
                            if after {
                                c.remove_css_class("drop-above");
                                c.add_css_class("drop-below");
                            } else {
                                c.remove_css_class("drop-below");
                                c.add_css_class("drop-above");
                            }
                        }
                        gdk::DragAction::MOVE
                    });
                }
                {
                    let card_weak = card.downgrade();
                    drop_target.connect_leave(move |_| {
                        if let Some(c) = card_weak.upgrade() {
                            c.remove_css_class("drop-above");
                            c.remove_css_class("drop-below");
                        }
                    });
                }
                {
                    let st_drop = st.clone();
                    let card_weak = card.downgrade();
                    let da = drop_after.clone();
                    let slot_drop = slot_c.clone();
                    drop_target.connect_drop(move |_, val, _, _| {
                        if let Some(c) = card_weak.upgrade() {
                            c.remove_css_class("drop-above");
                            c.remove_css_class("drop-below");
                        }
                        let Ok(src_i32) = val.get::<i32>() else {
                            return false;
                        };
                        let Ok(src) = usize::try_from(src_i32) else {
                            return false;
                        };
                        let after = da.get();
                        let mut changed = false;
                        {
                            let mut s = st_drop.borrow_mut();
                            if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                if src < m.timeline.len() && idx < m.timeline.len() && src != idx {
                                    let mut dst = if after { idx + 1 } else { idx };
                                    if src < dst {
                                        dst -= 1;
                                    }
                                    if dst != src {
                                        let item = m.timeline.remove(src);
                                        let dst = dst.min(m.timeline.len());
                                        m.timeline.insert(dst, item);
                                        m.compile_timeline();
                                        changed = true;
                                    }
                                }
                            }
                            if changed {
                                s.notify_mouse_changed();
                            }
                        }
                        if changed {
                            let slot_idle = slot_drop.clone();
                            glib::idle_add_local_once(move || {
                                if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                    cb();
                                }
                            });
                        }
                        true
                    });
                }
                card.add_controller(drop_target);

                match *block {
                    MacroBlock::Delay { ms } => {
                        let icon = gtk4::Image::builder()
                            .icon_name("alarm-symbolic")
                            .valign(gtk4::Align::Center)
                            .css_classes(["warning"])
                            .build();
                        let lbl = gtk4::Label::builder()
                            .label(lang.block_delay())
                            .xalign(0.0)
                            .hexpand(true)
                            .css_classes(["heading"])
                            .build();

                        let spin = gtk4::SpinButton::with_range(10.0, 5000.0, 10.0);
                        spin.set_value(f64::from(ms.clamp(10, 5000)));
                        spin.set_valign(gtk4::Align::Center);
                        spin.set_width_chars(5);

                        let unit = gtk4::Label::builder()
                            .label("ms")
                            .css_classes(["dim-label"])
                            .build();

                        {
                            let st_d = st.clone();
                            let upd = upd_status.clone();
                            spin.connect_value_changed(move |sp| {
                                let new_ms = sp.value().round().clamp(10.0, 5000.0) as u16;
                                let mut s = st_d.borrow_mut();
                                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                    if let Some(MacroBlock::Delay { ms: ref mut v }) =
                                        m.timeline.get_mut(idx)
                                    {
                                        *v = new_ms;
                                    }
                                    let info = m.compile_timeline();
                                    s.notify_mouse_changed();
                                    upd(info);
                                }
                            });
                        }

                        card.append(&icon);
                        card.append(&lbl);
                        card.append(&spin);
                        card.append(&unit);
                    }

                    MacroBlock::KeyFire {
                        hid_keycode,
                        action,
                    } => {
                        let icon = gtk4::Image::builder()
                            .icon_name("input-keyboard-symbolic")
                            .valign(gtk4::Align::Center)
                            .css_classes(["accent"])
                            .build();
                        let lbl = gtk4::Label::builder()
                            .label(lang.block_key_to_fire())
                            .xalign(0.0)
                            .hexpand(true)
                            .css_classes(["heading"])
                            .build();

                        let key_pos = HID_KEYS
                            .iter()
                            .position(|k| k.usage_id == hid_keycode)
                            .unwrap_or(0) as u32;
                        let key_dd = gtk4::DropDown::builder()
                            .model(&gtk4::StringList::new(&key_names))
                            .expression(&key_expr)
                            .selected(key_pos)
                            .enable_search(true)
                            .search_match_mode(gtk4::StringFilterMatchMode::Substring)
                            .valign(gtk4::Align::Center)
                            .build();

                        let act_dd = gtk4::DropDown::builder()
                            .model(&gtk4::StringList::new(&key_action_labels))
                            .selected(action.index())
                            .valign(gtk4::Align::Center)
                            .build();

                        {
                            let st_k = st.clone();
                            let upd = upd_status.clone();
                            key_dd.connect_selected_notify(move |dd| {
                                if let Some(hk) = HID_KEYS.get(dd.selected() as usize) {
                                    let mut s = st_k.borrow_mut();
                                    if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                        if let Some(MacroBlock::KeyFire {
                                            hid_keycode: ref mut kc,
                                            ..
                                        }) = m.timeline.get_mut(idx)
                                        {
                                            *kc = hk.usage_id;
                                        }
                                        let info = m.compile_timeline();
                                        s.notify_mouse_changed();
                                        upd(info);
                                    }
                                }
                            });
                        }
                        {
                            let st_a = st.clone();
                            let upd = upd_status.clone();
                            act_dd.connect_selected_notify(move |dd| {
                                let new_act = KeyFireAction::from_index(dd.selected());
                                let mut s = st_a.borrow_mut();
                                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                    if let Some(MacroBlock::KeyFire {
                                        action: ref mut a, ..
                                    }) = m.timeline.get_mut(idx)
                                    {
                                        *a = new_act;
                                    }
                                    let info = m.compile_timeline();
                                    s.notify_mouse_changed();
                                    upd(info);
                                }
                            });
                        }

                        card.append(&icon);
                        card.append(&lbl);
                        card.append(&key_dd);
                        card.append(&act_dd);
                    }

                    MacroBlock::LoopStart { repeat_mode, count } => {
                        let icon = gtk4::Image::builder()
                            .icon_name("media-playlist-repeat-symbolic")
                            .valign(gtk4::Align::Center)
                            .css_classes(["success"])
                            .build();
                        let lbl = gtk4::Label::builder()
                            .label(lang.block_loop_start())
                            .xalign(0.0)
                            .hexpand(true)
                            .css_classes(["heading"])
                            .build();

                        let mode_dd = gtk4::DropDown::builder()
                            .model(&gtk4::StringList::new(&repeat_labels))
                            .selected(repeat_mode as u32)
                            .valign(gtk4::Align::Center)
                            .build();

                        let count_box = gtk4::Box::builder()
                            .orientation(gtk4::Orientation::Horizontal)
                            .spacing(4)
                            .valign(gtk4::Align::Center)
                            .visible(repeat_mode == MacroRepeatMode::FixedCount)
                            .build();
                        let count_spin = gtk4::SpinButton::with_range(1.0, 255.0, 1.0);
                        count_spin.set_value(f64::from(count.max(1)));
                        count_spin.set_width_chars(3);
                        let x_lbl = gtk4::Label::builder()
                            .label("x")
                            .css_classes(["dim-label"])
                            .build();
                        count_box.append(&count_spin);
                        count_box.append(&x_lbl);

                        {
                            let st_m = st.clone();
                            let upd = upd_status.clone();
                            let cb_vis = count_box.clone();
                            mode_dd.connect_selected_notify(move |dd| {
                                let new_mode = match dd.selected() {
                                    1 => MacroRepeatMode::WhileHeld,
                                    2 => MacroRepeatMode::Toggle,
                                    _ => MacroRepeatMode::FixedCount,
                                };
                                cb_vis.set_visible(new_mode == MacroRepeatMode::FixedCount);
                                let mut s = st_m.borrow_mut();
                                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                    if let Some(MacroBlock::LoopStart {
                                        repeat_mode: ref mut rm,
                                        ..
                                    }) = m.timeline.get_mut(idx)
                                    {
                                        *rm = new_mode;
                                    }
                                    let info = m.compile_timeline();
                                    s.notify_mouse_changed();
                                    upd(info);
                                }
                            });
                        }
                        {
                            let st_c = st.clone();
                            let upd = upd_status.clone();
                            count_spin.connect_value_changed(move |sp| {
                                let new_cnt = sp.value().round().clamp(1.0, 255.0) as u8;
                                let mut s = st_c.borrow_mut();
                                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                    if let Some(MacroBlock::LoopStart {
                                        count: ref mut c, ..
                                    }) = m.timeline.get_mut(idx)
                                    {
                                        *c = new_cnt;
                                    }
                                    let info = m.compile_timeline();
                                    s.notify_mouse_changed();
                                    upd(info);
                                }
                            });
                        }

                        card.append(&icon);
                        card.append(&lbl);
                        card.append(&mode_dd);
                        card.append(&count_box);

                        loop_depth += 1;
                    }

                    MacroBlock::LoopEnd => {
                        let icon = gtk4::Image::builder()
                            .icon_name("object-rotate-left-symbolic")
                            .valign(gtk4::Align::Center)
                            .css_classes(["success"])
                            .build();
                        let text_box = gtk4::Box::builder()
                            .orientation(gtk4::Orientation::Vertical)
                            .spacing(2)
                            .hexpand(true)
                            .valign(gtk4::Align::Center)
                            .build();
                        let lbl = gtk4::Label::builder()
                            .label(lang.block_loop_end())
                            .xalign(0.0)
                            .css_classes(["heading"])
                            .build();
                        let sub = gtk4::Label::builder()
                            .label(lang.loop_end_sub())
                            .xalign(0.0)
                            .css_classes(["caption", "dim-label"])
                            .build();
                        text_box.append(&lbl);
                        text_box.append(&sub);

                        card.append(&icon);
                        card.append(&text_box);
                    }
                }

                let remove_btn = gtk4::Button::builder()
                    .icon_name("window-close-symbolic")
                    .valign(gtk4::Align::Center)
                    .css_classes(["flat", "circular"])
                    .tooltip_text(lang.remove_block_tooltip())
                    .build();

                {
                    let st_rm = st.clone();
                    let slot_rm = slot_c.clone();
                    remove_btn.connect_clicked(move |_| {
                        {
                            let mut s = st_rm.borrow_mut();
                            if let Some(m) = s.config.macros.get_mut(macro_idx) {
                                if idx < m.timeline.len() {
                                    m.timeline.remove(idx);
                                    m.compile_timeline();
                                    s.notify_mouse_changed();
                                }
                            }
                        }
                        let slot_idle = slot_rm.clone();
                        glib::idle_add_local_once(move || {
                            if let Some(cb) = slot_idle.borrow().as_ref().cloned() {
                                cb();
                            }
                        });
                    });
                }
                card.append(&remove_btn);

                tl_box.append(&card);
            }
        })
    };

    *refresh_tl_slot.borrow_mut() = Some(refresh_timeline.clone());

    let append_block = {
        let st = state.clone();
        let pop = add_popover.clone();
        let ref_tl = refresh_timeline.clone();
        move |block: MacroBlock| {
            pop.popdown();
            {
                let mut s = st.borrow_mut();
                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                    m.timeline.push(block);
                    m.compile_timeline();
                    s.notify_mouse_changed();
                }
            }
            ref_tl();
        }
    };

    {
        let add_fn = append_block.clone();
        btn_add_delay.connect_clicked(move |_| add_fn(MacroBlock::Delay { ms: 50 }));
    }
    {
        let pop = add_popover.clone();
        let tc = trigger_card.clone();
        let td = trigger_dropdown.clone();
        btn_add_trigger.connect_clicked(move |_| {
            pop.popdown();
            tc.add_css_class("macro-trigger-highlight");
            td.grab_focus();
            let tc_weak = tc.downgrade();
            glib::timeout_add_local_once(std::time::Duration::from_millis(650), move || {
                if let Some(c) = tc_weak.upgrade() {
                    c.remove_css_class("macro-trigger-highlight");
                }
            });
        });
    }
    {
        let add_fn = append_block.clone();
        btn_add_key.connect_clicked(move |_| {
            add_fn(MacroBlock::KeyFire {
                hid_keycode: 0x04,
                action: KeyFireAction::Tap,
            });
        });
    }
    {
        let add_fn = append_block.clone();
        btn_add_loop_start.connect_clicked(move |_| {
            add_fn(MacroBlock::LoopStart {
                repeat_mode: MacroRepeatMode::FixedCount,
                count: 2,
            });
        });
    }
    {
        let add_fn = append_block;
        btn_add_loop_end.connect_clicked(move |_| add_fn(MacroBlock::LoopEnd));
    }

    {
        let st = state.clone();
        let ref_tl = refresh_timeline.clone();
        clear_btn.connect_clicked(move |_| {
            {
                let mut s = st.borrow_mut();
                if let Some(m) = s.config.macros.get_mut(macro_idx) {
                    m.timeline.clear();
                    m.compile_timeline();
                    s.notify_mouse_changed();
                }
            }
            ref_tl();
        });
    }

    {
        let dlg_weak = dialog.downgrade();
        done_btn.connect_clicked(move |_| {
            if let Some(d) = dlg_weak.upgrade() {
                d.close();
            }
        });
    }

    dialog.connect_closed(move |_| {
        refresh_parent();
    });

    refresh_timeline();
    dialog.present(Some(parent));
}

fn make_add_menu_item(icon_name: &str, label: &str, badge: Option<&str>) -> gtk4::Button {
    let row = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(10)
        .build();
    row.append(&gtk4::Image::from_icon_name(icon_name));
    let lbl = gtk4::Label::builder()
        .label(label)
        .xalign(0.0)
        .hexpand(true)
        .build();
    row.append(&lbl);

    if let Some(badge_text) = badge {
        let pill = gtk4::Label::builder()
            .label(badge_text)
            .css_classes(["caption", "dim-label"])
            .build();
        row.append(&pill);
    }

    gtk4::Button::builder()
        .child(&row)
        .css_classes(["flat"])
        .build()
}
