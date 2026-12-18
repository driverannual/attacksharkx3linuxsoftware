//! Entry point for the Attack Shark X3 GTK4 + libadwaita Linux configuration utility.

mod pages;
mod state;
mod window;

use std::path::PathBuf;

use adw::prelude::*;
use gtk4::{gdk, glib};

const APP_ID: &str = "io.github.attackshark.X3";

/// Register local development `assets/icons` search path alongside system hicolor themes,
/// so the custom Attack Shark X3 SVG icon displays even when run directly via `cargo run`.
fn register_local_icon_theme() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let theme = gtk4::IconTheme::for_display(&display);

    // 1. Current working directory `./assets/icons`
    let cwd_icons = PathBuf::from("assets/icons");
    if cwd_icons.is_dir() {
        theme.add_search_path(&cwd_icons);
    }

    // 2. Executable-relative fallback (e.g. `target/release/../../assets/icons`)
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

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_startup(|_| {
        register_local_icon_theme();
        gtk4::Window::set_default_icon_name(APP_ID);
    });

    app.connect_activate(|app| {
        let win = window::build_window(app);
        win.present();
    });

    app.run()
}
