//! Settings & About page: System tray persistence toggle, Light/Dark/System
//! theme selector, Language selector (System/EN/PT/ES/FR), theme-adaptive logo,
//! GitHub repository link, author, GPL-3.0 license, and unofficial disclaimer.

use std::rc::Rc;

use adw::prelude::*;
use gtk4::{gdk, glib};
use x3_core::{AppLanguage, AppTheme};

use crate::i18n::Lang;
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

/// Build the localized Settings & About `adw::PreferencesPage`.
pub fn build(
    state: SharedState,
    lang: Lang,
    on_language_changed: Rc<dyn Fn(Lang)>,
) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title(lang.tab_settings())
        .icon_name("emblem-system-symbolic")
        .build();

    let app_group = adw::PreferencesGroup::builder()
        .title(lang.app_settings_group())
        .description(lang.app_settings_desc())
        .build();

    let (init_tray, init_theme, init_lang) = {
        let s = state.borrow();
        (
            s.config.app_settings.persist_in_tray,
            s.config.app_settings.theme,
            s.config.app_settings.language,
        )
    };

    // Persist in System Tray SwitchRow
    let tray_row = adw::SwitchRow::builder()
        .title(lang.persist_tray_title())
        .subtitle(lang.persist_tray_sub())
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

    // Theme Selector ComboRow
    let theme_row = adw::ComboRow::builder()
        .title(lang.theme_title())
        .subtitle(lang.theme_sub())
        .model(&gtk4::StringList::new(&[
            lang.theme_system(),
            lang.theme_light(),
            lang.theme_dark(),
        ]))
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

    // Language Selector ComboRow (System / English / Português / Español / Français)
    let lang_row = adw::ComboRow::builder()
        .title(lang.language_title())
        .subtitle(lang.language_sub())
        .model(&gtk4::StringList::new(&[
            lang.theme_system(),
            "English",
            "Português",
            "Español",
            "Français",
        ]))
        .selected(init_lang.index())
        .build();
    {
        let st = state.clone();
        let cb = on_language_changed.clone();
        lang_row.connect_selected_notify(move |row| {
            let chosen = AppLanguage::from_index(row.selected());
            {
                let mut s = st.borrow_mut();
                if s.config.app_settings.language == chosen {
                    return;
                }
                s.config.app_settings.language = chosen;
                let _ = s.config.save_default();
            }
            cb(Lang::resolve(chosen));
        });
    }
    app_group.add(&lang_row);

    page.add(&app_group);

    // =========================================================================
    // Group 2: About & Adaptive Logo
    // =========================================================================
    let about_group = adw::PreferencesGroup::builder()
        .title(lang.about_group())
        .build();

    let style_mgr = adw::StyleManager::default();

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
        .label(lang.version_label(env!("CARGO_PKG_VERSION")))
        .css_classes(["dim-label", "caption"])
        .build();

    hero_box.append(&logo_picture);
    hero_box.append(&title_lbl);
    hero_box.append(&version_lbl);
    about_group.add(&hero_box);

    let author_row = adw::ActionRow::builder()
        .title(lang.author_title())
        .subtitle(format!("@{GITHUB_USER}"))
        .build();
    let author_icon = gtk4::Image::from_icon_name("avatar-default-symbolic");
    author_row.add_prefix(&author_icon);
    about_group.add(&author_row);

    let repo_row = adw::ActionRow::builder()
        .title(lang.repository_title())
        .subtitle(REPO_URL)
        .build();
    let repo_btn = gtk4::LinkButton::with_label(REPO_URL, lang.open_github());
    repo_btn.set_valign(gtk4::Align::Center);
    repo_row.add_suffix(&repo_btn);
    about_group.add(&repo_row);

    let license_row = adw::ActionRow::builder()
        .title(lang.license_title())
        .subtitle("GNU General Public License v3.0 (GPL-3.0)")
        .build();
    about_group.add(&license_row);

    let disclaimer_lbl = gtk4::Label::builder()
        .label(lang.disclaimer_text())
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
