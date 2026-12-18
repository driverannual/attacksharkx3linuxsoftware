//! Main `adw::ApplicationWindow` hosting the 5-tab ViewStack (`Performance`,
//! `Buttons`, `Macros`, `Power`, `Settings`), live status header/banner,
//! floating bottom unsaved-changes Apply/Cancel island, system tray with live
//! battery tooltip, and instant i18n switching.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

use adw::prelude::*;
use gtk4::glib;
use x3_core::{ConnectionMode, MouseProfile};

use crate::i18n::Lang;
use crate::pages::power::PowerPageHandles;
use crate::pages::{buttons, macros, performance, power, settings};
use crate::state::{AppState, SharedState};
use crate::tray::{TrayCommand, TrayController};

const ICON_DARK_THEME: &str = "io.github.driverannual.attacksharkx3linuxsoftware";
const ICON_LIGHT_THEME: &str = "io.github.driverannual.attacksharkx3linuxsoftware-light";

fn sync_window_icon(window: &adw::ApplicationWindow, is_dark: bool) {
    let icon_name = if is_dark {
        ICON_DARK_THEME
    } else {
        ICON_LIGHT_THEME
    };
    gtk4::Window::set_default_icon_name(icon_name);
    window.set_icon_name(Some(icon_name));
}

/// Remove all existing pages from an `adw::ViewStack` and rebuild all 5 tabs in `lang`.
#[allow(clippy::too_many_arguments)]
fn populate_stack(
    stack: &adw::ViewStack,
    window: &adw::ApplicationWindow,
    state: &SharedState,
    lang: Lang,
    select_tab: &str,
    on_rebuild_ui: Rc<dyn Fn(Lang)>,
    on_toast: Rc<dyn Fn(String)>,
) -> PowerPageHandles {
    for name in ["performance", "buttons", "macros", "power", "settings"] {
        if let Some(child) = stack.child_by_name(name) {
            stack.remove(&child);
        }
    }

    let perf_page = performance::build(state.clone(), lang);
    stack.add_titled_with_icon(
        &perf_page,
        Some("performance"),
        lang.tab_performance(),
        "preferences-system-symbolic",
    );

    let btn_handles = buttons::build(state.clone(), lang);
    stack.add_titled_with_icon(
        &btn_handles.page,
        Some("buttons"),
        lang.tab_buttons(),
        "input-mouse-symbolic",
    );

    let on_macros_changed: Rc<dyn Fn()> = Rc::new(move || {
        btn_handles.refresh();
    });

    let macro_page = macros::build(state.clone(), lang, on_macros_changed);
    stack.add_titled_with_icon(
        &macro_page,
        Some("macros"),
        lang.tab_macros(),
        "input-keyboard-symbolic",
    );

    let power_handles = power::build(state.clone(), lang);
    stack.add_titled_with_icon(
        &power_handles.page,
        Some("power"),
        lang.tab_power(),
        "battery-full-symbolic",
    );

    let settings_page = settings::build(
        state.clone(),
        lang,
        window.clone(),
        on_rebuild_ui,
        on_toast,
    );
    stack.add_titled_with_icon(
        &settings_page,
        Some("settings"),
        lang.tab_settings(),
        "emblem-system-symbolic",
    );

    stack.set_visible_child_name(select_tab);
    power_handles
}

/// Construct and wire the main Attack Shark X3 configuration window.
pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let state = AppState::new();

    let initial_lang = Lang::resolve(state.borrow().config.app_settings.language);
    let current_lang = Rc::new(Cell::new(initial_lang));

    // Apply saved theme immediately before building/presenting widgets
    settings::apply_theme(state.borrow().config.app_settings.theme);

    let stack = adw::ViewStack::new();

    // =========================================================================
    // HeaderBar + ViewSwitcher + Reset Button (Apply lives in the bottom island)
    // =========================================================================
    let view_switcher = adw::ViewSwitcher::builder()
        .stack(&stack)
        .policy(adw::ViewSwitcherPolicy::Wide)
        .build();

    let header_bar = adw::HeaderBar::builder()
        .title_widget(&view_switcher)
        .build();

    let status_label = gtk4::Label::builder()
        .label(initial_lang.disconnected())
        .css_classes(["caption", "dim-label"])
        .margin_start(6)
        .build();
    header_bar.pack_start(&status_label);

    let reset_btn = gtk4::Button::builder()
        .icon_name("edit-undo-symbolic")
        .tooltip_text(initial_lang.reset_tooltip())
        .build();
    header_bar.pack_end(&reset_btn);

    // =========================================================================
    // Disconnected / Asleep Banner
    // =========================================================================
    let initial_snap = state.borrow().snapshot();
    let banner = adw::Banner::builder()
        .title(initial_lang.banner_disconnected())
        .button_label(initial_lang.reconnect())
        .revealed(!initial_snap.connected)
        .build();

    let content_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content_box.append(&banner);
    content_box.append(&stack);

    // =========================================================================
    // Floating Bottom Unsaved-Changes Island (Cancel / Apply)
    // =========================================================================
    let island_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(12)
        .css_classes(["unsaved-island"])
        .build();

    let island_icon = gtk4::Image::builder()
        .icon_name("dialog-information-symbolic")
        .valign(gtk4::Align::Center)
        .css_classes(["accent"])
        .build();

    let unsaved_label = gtk4::Label::builder()
        .label(initial_lang.unsaved_prompt())
        .valign(gtk4::Align::Center)
        .css_classes(["heading"])
        .build();

    let cancel_btn = gtk4::Button::builder()
        .label(initial_lang.cancel_changes())
        .valign(gtk4::Align::Center)
        .css_classes(["flat"])
        .build();

    let apply_btn = gtk4::Button::builder()
        .label(initial_lang.apply())
        .valign(gtk4::Align::Center)
        .css_classes(["suggested-action"])
        .tooltip_text(initial_lang.apply_tooltip())
        .build();

    island_box.append(&island_icon);
    island_box.append(&unsaved_label);
    island_box.append(&cancel_btn);
    island_box.append(&apply_btn);

    let island_revealer = gtk4::Revealer::builder()
        .child(&island_box)
        .halign(gtk4::Align::Center)
        .valign(gtk4::Align::End)
        .margin_bottom(18)
        .transition_type(gtk4::RevealerTransitionType::SlideUp)
        .transition_duration(220)
        .reveal_child(false)
        .can_target(false)
        .build();

    let overlay = gtk4::Overlay::new();
    overlay.set_child(Some(&content_box));
    overlay.add_overlay(&island_revealer);
    overlay.set_measure_overlay(&island_revealer, false);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header_bar);
    toolbar_view.set_content(Some(&overlay));

    let toast_overlay = adw::ToastOverlay::new();
    toast_overlay.set_child(Some(&toolbar_view));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Attack Shark X3")
        .default_width(960)
        .default_height(700)
        .content(&toast_overlay)
        .build();

    // Wire floating island visibility: shown ONLY when mouse hardware settings change
    {
        let rev_c = island_revealer.clone();
        let apply_c = apply_btn.clone();
        let cancel_c = cancel_btn.clone();
        state.borrow_mut().set_dirty_callback(Rc::new(move |has_changes| {
            rev_c.set_reveal_child(has_changes);
            rev_c.set_can_target(has_changes);
            apply_c.set_sensitive(has_changes);
            cancel_c.set_sensitive(has_changes);
        }));
    }

    // =========================================================================
    // System Tray Service (StatusNotifierItem) with Live Battery Hover Tooltip
    // =========================================================================
    let (tray_tx, tray_rx) = mpsc::channel::<TrayCommand>();
    let style_mgr = adw::StyleManager::default();
    sync_window_icon(&window, style_mgr.is_dark());
    let tray = Rc::new(RefCell::new(TrayController::spawn(
        tray_tx,
        &initial_snap,
        !style_mgr.is_dark(),
        initial_lang,
    )));

    // Keep window header icon & tray icon color synced with light/dark theme changes
    {
        let tray_c = tray.clone();
        let win_weak = window.downgrade();
        style_mgr.connect_dark_notify(move |mgr| {
            let dark = mgr.is_dark();
            tray_c.borrow_mut().set_use_dark_icon(!dark);
            if let Some(win) = win_weak.upgrade() {
                sync_window_icon(&win, dark);
            }
        });
    }

    // =========================================================================
    // Build 5 Tabs + Live Language / Import / Discard UI Rebuild
    // =========================================================================
    let on_toast: Rc<dyn Fn(String)> = {
        let toast_c = toast_overlay.clone();
        Rc::new(move |msg: String| {
            toast_c.add_toast(adw::Toast::new(&msg));
        })
    };

    let power_handles_cell: Rc<RefCell<Option<PowerPageHandles>>> = Rc::new(RefCell::new(None));
    let rebuild_slot: Rc<RefCell<Option<Rc<dyn Fn(Lang)>>>> = Rc::new(RefCell::new(None));

    let rebuild_fn: Rc<dyn Fn(Lang)> = {
        let stack_c = stack.clone();
        let win_c = window.clone();
        let st_c = state.clone();
        let lang_cell = current_lang.clone();
        let unsaved_c = unsaved_label.clone();
        let cancel_c = cancel_btn.clone();
        let apply_c = apply_btn.clone();
        let reset_c = reset_btn.clone();
        let banner_c = banner.clone();
        let tray_c = tray.clone();
        let power_cell = power_handles_cell.clone();
        let slot_c = rebuild_slot.clone();
        let toast_fn = on_toast.clone();

        Rc::new(move |new_lang: Lang| {
            lang_cell.set(new_lang);
            unsaved_c.set_label(new_lang.unsaved_prompt());
            cancel_c.set_label(new_lang.cancel_changes());
            apply_c.set_label(new_lang.apply());
            apply_c.set_tooltip_text(Some(new_lang.apply_tooltip()));
            reset_c.set_tooltip_text(Some(new_lang.reset_tooltip()));
            banner_c.set_button_label(Some(new_lang.reconnect()));

            let self_cb = slot_c
                .borrow()
                .as_ref()
                .cloned()
                .expect("rebuild callback initialized");
            let active_tab = stack_c
                .visible_child_name()
                .map(|g| g.to_string())
                .unwrap_or_else(|| "settings".to_string());

            let handles = populate_stack(
                &stack_c,
                &win_c,
                &st_c,
                new_lang,
                &active_tab,
                self_cb,
                toast_fn.clone(),
            );
            let snap = st_c.borrow().snapshot();
            handles.update_telemetry(&snap, new_lang);
            tray_c.borrow_mut().update_telemetry(&snap, new_lang);
            *power_cell.borrow_mut() = Some(handles);
        })
    };
    *rebuild_slot.borrow_mut() = Some(rebuild_fn.clone());

    let initial_power = populate_stack(
        &stack,
        &window,
        &state,
        initial_lang,
        "performance",
        rebuild_fn,
        on_toast,
    );
    *power_handles_cell.borrow_mut() = Some(initial_power);

    // =========================================================================
    // Close Button Behavior & Tray Command Handling
    // =========================================================================
    let quitting = Rc::new(Cell::new(false));

    {
        let st = state.clone();
        let tray_c = tray.clone();
        let quit_c = quitting.clone();
        window.connect_close_request(move |win| {
            let persist = st.borrow().config.app_settings.persist_in_tray;
            if persist && !quit_c.get() {
                win.set_visible(false);
                glib::Propagation::Stop
            } else {
                tray_c.borrow_mut().shutdown();
                glib::Propagation::Proceed
            }
        });
    }

    {
        let win_weak = window.downgrade();
        let tray_c = tray.clone();
        let quit_c = quitting.clone();
        glib::timeout_add_local(Duration::from_millis(100), move || {
            while let Ok(cmd) = tray_rx.try_recv() {
                match cmd {
                    TrayCommand::ShowWindow => {
                        if let Some(win) = win_weak.upgrade() {
                            win.set_visible(true);
                            win.present();
                        }
                    }
                    TrayCommand::Quit => {
                        quit_c.set(true);
                        tray_c.borrow_mut().shutdown();
                        if let Some(win) = win_weak.upgrade() {
                            win.close();
                        }
                        return glib::ControlFlow::Break;
                    }
                }
            }
            if win_weak.upgrade().is_none() {
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }

    // =========================================================================
    // Reconnect Action
    // =========================================================================
    {
        let st = state.clone();
        let toast = toast_overlay.clone();
        let banner_c = banner.clone();
        let tray_c = tray.clone();
        let lang_cell = current_lang.clone();
        banner.connect_button_clicked(move |_| {
            let lang = lang_cell.get();
            let res = st.borrow_mut().reconnect();
            match res {
                Ok(mode) => {
                    banner_c.set_revealed(false);
                    let snap = st.borrow().snapshot();
                    tray_c.borrow_mut().update_telemetry(&snap, lang);
                    toast.add_toast(adw::Toast::new(&format!(
                        "{} {}",
                        lang.toast_connected_via(),
                        lang.mode_label(mode)
                    )));
                }
                Err(err) => {
                    toast.add_toast(adw::Toast::new(&err));
                }
            }
        });
    }

    // =========================================================================
    // Discard / Cancel Unsaved Mouse Changes Action
    // =========================================================================
    {
        let st = state.clone();
        let toast = toast_overlay.clone();
        let lang_cell = current_lang.clone();
        let slot_c = rebuild_slot.clone();
        cancel_btn.connect_clicked(move |_| {
            let lang = lang_cell.get();
            st.borrow_mut().discard_mouse_changes();
            if let Some(cb) = slot_c.borrow().as_ref().cloned() {
                cb(lang);
            }
            toast.add_toast(adw::Toast::new(lang.toast_discarded()));
        });
    }

    // =========================================================================
    // Non-Blocking Smart Apply Action (inside Floating Island)
    // =========================================================================
    {
        let st = state.clone();
        let toast = toast_overlay.clone();
        let apply_c = apply_btn.clone();
        let cancel_c = cancel_btn.clone();
        let lang_cell = current_lang.clone();
        apply_btn.connect_clicked(move |_| {
            let lang = lang_cell.get();
            if !st.borrow().has_mouse_changes() {
                toast.add_toast(adw::Toast::new(lang.toast_no_changes()));
                return;
            }

            let (profile, macros_vec, dev_arc) = {
                let s = st.borrow();
                (
                    s.config.active_profile().clone(),
                    s.config.macros.clone(),
                    Arc::clone(&s.device),
                )
            };

            if let Err(err) = st.borrow().config.save_default() {
                toast.add_toast(adw::Toast::new(&err.to_string()));
                return;
            }

            apply_c.set_sensitive(false);
            cancel_c.set_sensitive(false);
            apply_c.set_label(lang.applying());

            let (tx, rx) = mpsc::channel::<Result<String, String>>();
            thread::spawn(move || {
                let guard = dev_arc.lock().unwrap();
                let outcome = match guard.as_ref() {
                    Some(dev) => dev
                        .apply_profile(&profile, &macros_vec, true)
                        .map(|_| {
                            format!(
                                "{} {}",
                                lang.toast_applied_prefix(),
                                lang.mode_label(dev.mode())
                            )
                        })
                        .map_err(|e| e.to_string()),
                    None => Err(lang.toast_no_device_saved_local().into()),
                };
                let _ = tx.send(outcome);
            });

            let apply_done = apply_c.clone();
            let toast_done = toast.clone();
            let st_done = st.clone();
            let lang_done = lang_cell.clone();
            glib::timeout_add_local(Duration::from_millis(50), move || match rx.try_recv() {
                Ok(Ok(msg)) => {
                    apply_done.set_label(lang_done.get().apply());
                    st_done.borrow_mut().mark_applied();
                    toast_done.add_toast(adw::Toast::new(&msg));
                    glib::ControlFlow::Break
                }
                Ok(Err(err)) => {
                    apply_done.set_label(lang_done.get().apply());
                    st_done.borrow().notify_mouse_changed();
                    toast_done.add_toast(adw::Toast::new(&err));
                    glib::ControlFlow::Break
                }
                Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => {
                    apply_done.set_label(lang_done.get().apply());
                    st_done.borrow().notify_mouse_changed();
                    glib::ControlFlow::Break
                }
            });
        });
    }

    // =========================================================================
    // Reset to Factory Defaults Action
    // =========================================================================
    {
        let st = state.clone();
        let toast = toast_overlay.clone();
        let lang_cell = current_lang.clone();
        let slot_c = rebuild_slot.clone();
        reset_btn.connect_clicked(move |_| {
            let lang = lang_cell.get();
            {
                let mut s = st.borrow_mut();
                let name = s.config.active_profile().name.clone();
                let mut defaults = MouseProfile::default();
                defaults.name = name;
                *s.config.active_profile_mut() = defaults;
                let _ = s.config.save_default();
                s.notify_mouse_changed();
            }
            if let Some(cb) = slot_c.borrow().as_ref().cloned() {
                cb(lang);
            }
            toast.add_toast(adw::Toast::new(lang.toast_reset()));
        });
    }

    // =========================================================================
    // Periodic Telemetry Refresh (every 1 second: Header + Power Page + Tray)
    // =========================================================================
    {
        let st = state.clone();
        let status_c = status_label.clone();
        let banner_c = banner.clone();
        let tray_c = tray.clone();
        let power_cell = power_handles_cell.clone();
        let lang_cell = current_lang.clone();
        let win_weak = window.downgrade();
        glib::timeout_add_local(Duration::from_secs(1), move || {
            if win_weak.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            let lang = lang_cell.get();
            let snap = st.borrow().snapshot();
            if let Some(ref handles) = *power_cell.borrow() {
                handles.update_telemetry(&snap, lang);
            }
            tray_c.borrow_mut().update_telemetry(&snap, lang);

            if !snap.connected {
                status_c.set_label(lang.disconnected());
                banner_c.set_title(lang.banner_disconnected());
                banner_c.set_revealed(true);
            } else if !snap.awake {
                status_c.set_label(lang.sleeping_status());
                banner_c.set_title(lang.banner_sleeping());
                banner_c.set_revealed(true);
            } else {
                banner_c.set_revealed(false);
                let label = match snap.mode {
                    Some(ConnectionMode::Wired) => {
                        lang.mode_label(ConnectionMode::Wired).to_string()
                    }
                    Some(ConnectionMode::Wireless24G) => match snap.battery_percent {
                        Some(pct) => format!("{} - {pct}%", lang.battery_word()),
                        None => "2.4 GHz".to_string(),
                    },
                    None => lang.connected_label().to_string(),
                };
                status_c.set_label(&label);
            }
            glib::ControlFlow::Continue
        });
    }

    window
}
