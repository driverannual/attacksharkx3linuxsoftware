//! Main `adw::ApplicationWindow` hosting the ViewStack, live status header/banner,
//! non-blocking background Apply action, and Reset action.

use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

use adw::prelude::*;
use gtk4::glib;
use x3_core::{ConnectionMode, MouseProfile};

use crate::pages::{buttons, macros, performance, power};
use crate::state::AppState;

/// Construct and present the main Attack Shark X3 configuration window.
pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let state = AppState::new();

    // =========================================================================
    // ViewStack + Pages
    // =========================================================================
    let stack = adw::ViewStack::new();

    let perf_page = performance::build(state.clone());
    stack.add_titled_with_icon(
        &perf_page,
        Some("performance"),
        "Performance",
        "preferences-system-symbolic",
    );

    let btn_page = buttons::build(state.clone());
    stack.add_titled_with_icon(
        &btn_page,
        Some("buttons"),
        "Buttons",
        "input-mouse-symbolic",
    );

    let macro_page = macros::build(state.clone());
    stack.add_titled_with_icon(
        &macro_page,
        Some("macros"),
        "Macros",
        "input-keyboard-symbolic",
    );

    let power_handles = power::build(state.clone());
    stack.add_titled_with_icon(
        &power_handles.page,
        Some("power"),
        "Power & LED",
        "battery-full-symbolic",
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

    // Left side: Live status badge
    let status_label = gtk4::Label::builder()
        .label("Disconnected")
        .css_classes(["caption", "dim-label"])
        .margin_start(6)
        .build();
    header_bar.pack_start(&status_label);

    // Right side: Reset + Apply buttons
    let apply_btn = gtk4::Button::builder()
        .label("Apply")
        .css_classes(["suggested-action"])
        .tooltip_text("Write settings to Attack Shark X3 and save locally")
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
    let banner = adw::Banner::builder()
        .title("Attack Shark X3 not detected — connect via USB-C or 2.4 GHz dongle")
        .button_label("Reconnect")
        .revealed(!state.borrow().snapshot().connected)
        .build();

    // Main content container
    let content_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    content_box.append(&banner);
    content_box.append(&stack);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header_bar);
    toolbar_view.set_content(Some(&content_box));

    let toast_overlay = adw::ToastOverlay::new();
    toast_overlay.set_child(Some(&toolbar_view));

    // =========================================================================
    // Reconnect Action
    // =========================================================================
    {
        let st = state.clone();
        let toast = toast_overlay.clone();
        let banner_c = banner.clone();
        banner.connect_button_clicked(move |_| {
            let res = st.borrow_mut().reconnect();
            match res {
                Ok(mode) => {
                    banner_c.set_revealed(false);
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
                    st_done.borrow_mut().dirty = false;
                    apply_done.set_sensitive(true);
                    apply_done.set_label("Apply");
                    toast_done.add_toast(adw::Toast::new(&msg));
                    glib::ControlFlow::Break
                }
                Ok(Err(err)) => {
                    apply_done.set_sensitive(true);
                    apply_done.set_label("Apply");
                    toast_done.add_toast(adw::Toast::new(&err));
                    glib::ControlFlow::Break
                }
                Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => {
                    apply_done.set_sensitive(true);
                    apply_done.set_label("Apply");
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
                s.dirty = true;
                let _ = s.config.save_default();
            }
            toast.add_toast(adw::Toast::new(
                "Profile reset to factory defaults — reopen or click Apply to sync to mouse",
            ));
        });
    }

    // =========================================================================
    // Periodic Telemetry Refresh (every 1 second)
    // =========================================================================
    {
        let st = state.clone();
        let status_c = status_label.clone();
        let banner_c = banner.clone();
        glib::timeout_add_local(Duration::from_secs(1), move || {
            let snap = st.borrow().snapshot();
            power_handles.update_telemetry(&snap);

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
                        Some(pct) => format!("2.4 GHz · {pct}%"),
                        None => "2.4 GHz".to_string(),
                    },
                    None => "Connected".to_string(),
                };
                status_c.set_label(&label);
            }
            glib::ControlFlow::Continue
        });
    }

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Attack Shark X3")
        .default_width(880)
        .default_height(700)
        .content(&toast_overlay)
        .build();

    window
}
