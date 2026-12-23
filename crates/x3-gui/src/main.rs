mod autostart;
mod i18n;
mod pages;
mod state;
mod tray;
mod tray_daemon;
mod window;

use std::path::PathBuf;

use adw::prelude::*;
use gtk4::{gdk, glib};

const APP_ID: &str = "io.github.driverannual.attacksharkx3linuxsoftware";

fn register_local_icon_theme() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let theme = gtk4::IconTheme::for_display(&display);

    let cwd_icons = PathBuf::from("assets/icons");
    if cwd_icons.is_dir() {
        theme.add_search_path(&cwd_icons);
    }

    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1).take(4) {
            let candidate = ancestor.join("assets/icons");
            if candidate.is_dir() {
                theme.add_search_path(&candidate);
                break;
            }
        }
    }
}

const APP_CSS: &str = r#"
.macro-trigger-card {
    padding: 12px 14px;
    transition: background-color 220ms ease;
}

.macro-trigger-highlight {
    background-color: alpha(@accent_bg_color, 0.22);
}

.macro-block-card {
    padding: 10px 12px;
    transition: opacity 150ms ease, box-shadow 120ms ease;
}

.macro-drag-handle {
    padding: 4px 2px;
}

.macro-dragging {
    opacity: 0.45;
}

.drop-above {
    box-shadow: inset 0 3px 0 0 @accent_bg_color;
}

.drop-below {
    box-shadow: inset 0 -3px 0 0 @accent_bg_color;
}

.macro-empty-card {
    padding: 24px 16px;
}

.macro-warn-banner {
    padding: 8px 12px;
    border-radius: 8px;
    background-color: alpha(@warning_color, 0.14);
}

.unsaved-island {
    padding: 10px 14px 10px 18px;
    border-radius: 16px;
    background-color: @popover_bg_color;
    color: @popover_fg_color;
    border: 1px solid alpha(@window_fg_color, 0.14);
    box-shadow: 0 6px 24px alpha(black, 0.35);
}
"#;

fn load_app_css() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(APP_CSS);
    gtk4::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let is_tray = args.iter().any(|a| a == "--tray");
    let is_hidden = args.iter().any(|a| a == "--hidden");
    if is_tray || is_hidden {
        let persist = x3_core::AppConfig::load_default()
            .map(|c| c.app_settings.persist_in_tray)
            .unwrap_or(true);
        if is_tray || persist {
            tray_daemon::run();
            return glib::ExitCode::SUCCESS;
        }
    }

    let app = adw::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_startup(|_| {
        register_local_icon_theme();
        load_app_css();
        gtk4::Window::set_default_icon_name(APP_ID);
    });

    app.connect_activate(move |app| {
        if let Some(existing) = app.windows().into_iter().next() {
            existing.set_visible(true);
            existing.present();
            return;
        }
        let win = window::build_window(app);
        if let Ok(tok) = std::env::var("XDG_ACTIVATION_TOKEN")
            .or_else(|_| std::env::var("DESKTOP_STARTUP_ID"))
        {
            if !tok.is_empty() {
                win.set_startup_id(&tok);
            }
        }
        win.present();
    });

    app.run_with_args::<&str>(&[])
}
