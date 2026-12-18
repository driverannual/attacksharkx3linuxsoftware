//! Settings & About page: System tray persistence toggle, Light/Dark/System
//! theme selector, theme-adaptive logo, GitHub repository link, author,
//! GPL-3.0 license, and independent/unofficial project disclaimer.

use adw::prelude::*;
use gtk4::{gdk, glib};
use x3_core::AppTheme;

use crate::state::SharedState;

const LOGO_WHITE_PNG: &[u8] = include_bytes!("../../../../assets/icons/iconWhite_256px.png");
const LOGO_BLACK_PNG: &[u8] = include_bytes!("../../../../assets/icons/iconBlack_256px.png");

const REPO_URL: &str = "https://github.com/driverannual/attacksharkx3linuxsoftware";
const GITHUB_USER: &str = "driverannual";

/// Apply an [`AppTheme`] immediately to libadwaita's global `StyleManager`.
pub fn apply_theme(theme: AppTheme) {
    let scheme = match theme {
        AppTheme::System => adw::ColorScheme::Default,
        AppTheme::Light => adw::ColorScheme::ForceLight,
        AppTheme::Dark => adw::ColorScheme::ForceDark,
    };
    adw::StyleManager::default().set_color_scheme(scheme);
}

fn load_logo_texture(dark_theme: bool) -> Option<gdk::Texture> {
    let bytes = if dark_theme {
        LOGO_WHITE_PNG
    } else {
        LOGO_BLACK_PNG
    };
    gdk::Texture::from_bytes(&glib::Bytes::from_static(bytes)).ok()
}

/// Build the Settings & About `adw::PreferencesPage`.
pub fn build(state: SharedState) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title("Settings")
        .icon_name("emblem-system-symbolic")
        .build();

    // =========================================================================
    // Group 1: Application Behavior & Appearance
    // =========================================================================
    let app_group = adw::PreferencesGroup::builder()
        .title("Application")
        .description("Configure tray behavior and interface appearance")
        .build();

    let (init_tray, init_theme) = {
        let s = state.borrow();
        (
            s.config.app_settings.persist_in_tray,
            s.config.app_settings.theme,
        )
    };

    // Persist in Tray SwitchRow
    let tray_row = adw::SwitchRow::builder()
        .title("Persist in System Tray")
        .subtitle("Minimize to the system tray with live battery tooltip when closing the window")
        .active(init_tray)
        .build();
    {
        let st = state.clone();
        tray_row.connect_active_notify(move |row| {
            let mut s = st.borrow_mut();
            s.config.app_settings.persist_in_tray = row.is_active();
            let _ = s.config.save_default();
        });
    }
    app_group.add(&tray_row);

    // Theme Selector ComboRow (Follow System / Light / Dark)
    let theme_labels: Vec<&str> = AppTheme::ALL.iter().map(|t| t.label()).collect();
    let theme_row = adw::ComboRow::builder()
        .title("Theme")
        .subtitle("Choose between Light, Dark, or follow the desktop color scheme")
        .model(&gtk4::StringList::new(&theme_labels))
        .selected(init_theme.index())
        .build();
    {
        let st = state.clone();
        theme_row.connect_selected_notify(move |row| {
            let chosen = AppTheme::from_index(row.selected());
            apply_theme(chosen);
            let mut s = st.borrow_mut();
            s.config.app_settings.theme = chosen;
            let _ = s.config.save_default();
        });
    }
    app_group.add(&theme_row);

    page.add(&app_group);

    // =========================================================================
    // Group 2: About & Adaptive Logo
    // =========================================================================
    let about_group = adw::PreferencesGroup::builder()
        .title("About")
        .build();

    let style_mgr = adw::StyleManager::default();

    // Adaptive header card with theme-responsive logo
    let hero_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(8)
        .margin_top(16)
        .margin_bottom(16)
        .halign(gtk4::Align::Center)
        .build();

    let logo_picture = gtk4::Picture::builder()
        .width_request(96)
        .height_request(96)
        .can_shrink(true)
        .halign(gtk4::Align::Center)
        .build();

    if let Some(tex) = load_logo_texture(style_mgr.is_dark()) {
        logo_picture.set_paintable(Some(&tex));
    }

    // Automatically swap logo between white (dark mode) and black (light mode)
    {
        let pic_weak = logo_picture.downgrade();
        style_mgr.connect_dark_notify(move |mgr| {
            if let Some(pic) = pic_weak.upgrade() {
                if let Some(tex) = load_logo_texture(mgr.is_dark()) {
                    pic.set_paintable(Some(&tex));
                }
            }
        });
    }

    let title_lbl = gtk4::Label::builder()
        .label("Attack Shark X3 Linux Software")
        .css_classes(["title-2"])
        .build();

    let version_lbl = gtk4::Label::builder()
        .label(format!("Version {}", env!("CARGO_PKG_VERSION")))
        .css_classes(["dim-label", "caption"])
        .build();

    hero_box.append(&logo_picture);
    hero_box.append(&title_lbl);
    hero_box.append(&version_lbl);
    about_group.add(&hero_box);

    // GitHub Author row
    let author_row = adw::ActionRow::builder()
        .title("Author (GitHub)")
        .subtitle(format!("@{GITHUB_USER}"))
        .build();
    let author_icon = gtk4::Image::from_icon_name("avatar-default-symbolic");
    author_row.add_prefix(&author_icon);
    about_group.add(&author_row);

    // Repository Link row
    let repo_row = adw::ActionRow::builder()
        .title("Repository")
        .subtitle(REPO_URL)
        .build();
    let repo_btn = gtk4::LinkButton::with_label(REPO_URL, "Open on GitHub");
    repo_btn.set_valign(gtk4::Align::Center);
    repo_row.add_suffix(&repo_btn);
    about_group.add(&repo_row);

    // License row
    let license_row = adw::ActionRow::builder()
        .title("License")
        .subtitle("GNU General Public License v3.0 (GPL-3.0)")
        .build();
    about_group.add(&license_row);

    // Unofficial / Independent Disclaimer
    let disclaimer_lbl = gtk4::Label::builder()
        .label(
            "Disclaimer: This is an independent, community-developed open-source project. \
             It is not affiliated with, endorsed by, or related to Attack Shark or its parent company.",
        )
        .wrap(true)
        .justify(gtk4::Justification::Center)
        .css_classes(["dim-label", "caption"])
        .margin_top(12)
        .margin_bottom(8)
        .margin_start(12)
        .margin_end(12)
        .build();
    about_group.add(&disclaimer_lbl);

    page.add(&about_group);
    page
}
