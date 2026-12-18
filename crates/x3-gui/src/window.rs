//! Main `adw::ApplicationWindow` hosting the ViewStack, live status header/banner,
//! system tray integration with live battery tooltip, non-blocking Apply, and Reset.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

use adw::prelude::*;
use gtk4::glib;
use x3_core::{ConnectionMode, MouseProfile};

use crate::pages::{buttons_macros, performance, power, settings};
use crate::state::AppState;
use crate::tray::{TrayCommand, TrayController};

const ICON_DARK_THEME: &str = "io.github.attackshark.X3";
const ICON_LIGHT_THEME: &str = "io.github.attackshark.X3-light";

fn sync_window_icon(window: &adw::ApplicationWindow, is_dark: bool) {
    let icon_name = if is_dark {
        ICON_DARK_THEME
    } else {
        ICON_LIGHT_THEME
    };
    gtk4::Window::set_default_icon_name(icon_name);
    window.set_icon_name(Some(icon_name));
}

/// Construct and wire the main Attack Shark X3 configuration window.
pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let state = AppState::new();

    // Apply saved theme immediately before building/presenting widgets
    settings::apply_theme(state.borrow().config.app_settings.theme);

    // =========================================================================
    // ViewStack + 4 Modular Pages
    // =========================================================================
    let stack = adw::ViewStack::new();

    let perf_page = performance::build(state.clone());
    stack.add_titled_with_icon(
        &perf_page,
        Some("performance"),
        "Performance",
        "preferences-system-symbolic",
    );

    let btn_macro_page = buttons_macros::build(state.clone());
    stack.add_titled_with_icon(
        &btn_macro_page,
        Some("buttons_macros"),
        "Buttons and Macros",
        "input-mouse-symbolic",
    );

    let power_handles = power::build(state.clone());
    stack.add_titled_with_icon(
        &power_handles.page,
        Some("power"),
        "Power",
        "battery-full-symbolic",
    );

    let settings_page = settings::build(state.clone());
    stack.add_titled_with_icon(
        &settings_page,
        Some("settings"),
        "Settings",
        "emblem-system-symbolic",
    );

    // =========================================================================
    // HeaderBar + ViewSwitcher + Action Buttons
    // =========================================================================
    let view_switcher = adw::ViewSwitcher::builder()
        .stack(&stack)
        .policy(adw::ViewSwitcherPolicy::Wide)
        .build();

    let header_bar = adw::HeaderBar::builder()
        .title_widget(&view_switcher)
        .build();

    let status_label = gtk4::Label::builder()
        .label("Disconnected")
        .css_classes(["caption", "dim-label"])
        .margin_start(6)
        .build();
    header_bar.pack_start(&status_label);

    let apply_btn = gtk4::Button::builder()
        .label("Apply")
        .sensitive(false)
        .css_classes(["suggested-action"])
        .tooltip_text("Write modified mouse settings to the Attack Shark X3")
        .build();

    let reset_btn = gtk4::Button::builder()
        .icon_name("edit-undo-symbolic")
        .tooltip_text("Reset active profile to factory defaults")
        .build();

    header_bar.pack_end(&apply_btn);
    header_bar.pack_end(&reset_btn);

    // =========================================================================
    // Disconnected / Asleep Banner
    // =========================================================================
    let initial_snap = state.borrow().snapshot();
    let banner = adw::Banner::builder()
        .title("Attack Shark X3 not detected — connect via USB-C or 2.4 GHz dongle")
        .button_label("Reconnect")
        .revealed(!initial_snap.connected)
        .build();

    let content_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content_box.append(&banner);
    content_box.append(&stack);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header_bar);
    toolbar_view.set_content(Some(&content_box));

    let toast_overlay = adw::ToastOverlay::new();
    toast_overlay.set_child(Some(&toolbar_view));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Attack Shark X3")
        .default_width(920)
        .default_height(700)
        .content(&toast_overlay)
        .build();

    // Wire smart Apply sensitivity: enabled ONLY when mouse hardware settings change
    {
        let apply_c = apply_btn.clone();
        state.borrow_mut().set_dirty_callback(Rc::new(move |has_changes| {
            apply_c.set_sensitive(has_changes);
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

    // Track explicit quit from tray menu vs window close button
    let quitting = Rc::new(Cell::new(false));

    // Close button behavior: hide to tray if `persist_in_tray` is enabled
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

    // Poll TrayCommand channel (ShowWindow / Quit) on GTK main thread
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
        banner.connect_button_clicked(move |_| {
            let res = st.borrow_mut().reconnect();
            match res {
                Ok(mode) => {
                    banner_c.set_revealed(false);
                    let snap = st.borrow().snapshot();
                    tray_c.borrow_mut().update_telemetry(&snap);
                    toast.add_toast(adw::Toast::new(&format!("Connected via {}", mode.label())));
                }
                Err(err) => {
                    toast.add_toast(adw::Toast::new(&format!("Reconnect failed: {err}")));
                }
            }
        });
    }

    // =========================================================================
    // Non-Blocking Apply Action (runs HID writes on a worker thread)
    // =========================================================================
    {
        let st = state.clone();
        let toast = toast_overlay.clone();
        let apply_c = apply_btn.clone();
        apply_btn.connect_clicked(move |_| {
            if !st.borrow().has_mouse_changes() {
                toast.add_toast(adw::Toast::new("No mouse settings changed"));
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
                toast.add_toast(adw::Toast::new(&format!("Config save failed: {err}")));
                return;
            }

            apply_c.set_sensitive(false);
            apply_c.set_label("Applying...");

            let (tx, rx) = mpsc::channel::<Result<String, String>>();
            thread::spawn(move || {
                let guard = dev_arc.lock().unwrap();
                let outcome = match guard.as_ref() {
                    Some(dev) => dev
                        .apply_profile(&profile, &macros_vec, true)
                        .map(|_| format!("Applied settings via {}", dev.mode().label()))
                        .map_err(|e| e.to_string()),
                    None => Err("No Attack Shark X3 connected (saved locally only)".into()),
                };
                let _ = tx.send(outcome);
            });

            let apply_done = apply_c.clone();
            let toast_done = toast.clone();
            let st_done = st.clone();
            glib::timeout_add_local(Duration::from_millis(50), move || match rx.try_recv() {
                Ok(Ok(msg)) => {
                    apply_done.set_label("Apply");
                    st_done.borrow_mut().mark_applied();
                    toast_done.add_toast(adw::Toast::new(&msg));
                    glib::ControlFlow::Break
                }
                Ok(Err(err)) => {
                    apply_done.set_label("Apply");
                    st_done.borrow().notify_mouse_changed();
                    toast_done.add_toast(adw::Toast::new(&err));
                    glib::ControlFlow::Break
                }
                Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => {
                    apply_done.set_label("Apply");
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
        reset_btn.connect_clicked(move |_| {
            {
                let mut s = st.borrow_mut();
                let name = s.config.active_profile().name.clone();
                let mut defaults = MouseProfile::default();
                defaults.name = name;
                *s.config.active_profile_mut() = defaults;
                let _ = s.config.save_default();
                s.notify_mouse_changed();
            }
            toast.add_toast(adw::Toast::new(
                "Profile reset to factory defaults — reopen or click Apply to sync to mouse",
            ));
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
        let win_weak = window.downgrade();
        glib::timeout_add_local(Duration::from_secs(1), move || {
            if win_weak.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            let snap = st.borrow().snapshot();
            power_handles.update_telemetry(&snap);
            tray_c.borrow_mut().update_telemetry(&snap);

            if !snap.connected {
                status_c.set_label("Disconnected");
                banner_c.set_title(
                    "Attack Shark X3 not detected — connect via USB-C or 2.4 GHz dongle",
                );
                banner_c.set_revealed(true);
            } else if !snap.awake {
                status_c.set_label("2.4 GHz · Sleeping");
                banner_c.set_title("Mouse is asleep — move or click it before applying settings");
                banner_c.set_revealed(true);
            } else {
                banner_c.set_revealed(false);
                let label = match snap.mode {
                    Some(ConnectionMode::Wired) => "Wired USB".to_string(),
                    Some(ConnectionMode::Wireless24G) => match snap.battery_percent {
                        Some(pct) => format!("Battery - {pct}%"),
                        None => "2.4 GHz".to_string(),
                    },
                    None => "Connected".to_string(),
                };
                status_c.set_label(&label);
            }
            glib::ControlFlow::Continue
        });
    }

    window
}
