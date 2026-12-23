use std::cell::Cell;
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

use adw::prelude::*;
use gtk4::{gdk, gio, glib};
use x3_core::{AppConfig, AppLanguage, AppTheme};

use crate::i18n::Lang;
use crate::state::SharedState;

const LOGO_WHITE_PNG: &[u8] = include_bytes!("../../../../assets/icons/iconWhite_256px.png");
const LOGO_BLACK_PNG: &[u8] = include_bytes!("../../../../assets/icons/iconBlack_256px.png");

const REPO_URL: &str = "https://github.com/driverannual/attacksharkx3linuxsoftware";
const GITHUB_USER: &str = "driverannual";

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

fn make_json_file_dialog(title: &str, filter_label: &str) -> gtk4::FileDialog {
    let dialog = gtk4::FileDialog::builder()
        .title(title)
        .modal(true)
        .build();

    let json_filter = gtk4::FileFilter::new();
    json_filter.set_name(Some(filter_label));
    json_filter.add_suffix("json");
    json_filter.add_mime_type("application/json");

    let filters = gio::ListStore::new::<gtk4::FileFilter>();
    filters.append(&json_filter);
    dialog.set_filters(Some(&filters));
    dialog.set_default_filter(Some(&json_filter));
    dialog
}

pub fn build(
    state: SharedState,
    lang: Lang,
    window: adw::ApplicationWindow,
    on_rebuild_ui: Rc<dyn Fn(Lang)>,
    on_toast: Rc<dyn Fn(String)>,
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

    let autostart_row = adw::SwitchRow::builder()
        .title(lang.autostart_title())
        .subtitle(lang.autostart_sub())
        .active(crate::autostart::is_enabled())
        .build();
    {
        let toast_fn = on_toast.clone();
        autostart_row.connect_active_notify(move |row| {
            if let Err(err) = crate::autostart::set_enabled(row.is_active()) {
                toast_fn(err.to_string());
            }
        });
    }
    app_group.add(&autostart_row);

    let tray_row = adw::SwitchRow::builder()
        .title(lang.persist_tray_title())
        .subtitle(lang.persist_tray_sub())
        .active(init_tray)
        .build();
    {
        let st = state.clone();
        tray_row.connect_active_notify(move |row| {
            let active = row.is_active();
            let mut s = st.borrow_mut();
            s.config.app_settings.persist_in_tray = active;
            let _ = s.config.save_default();
            drop(s);
            if active {
                crate::tray_daemon::ensure_running(Some(adw::StyleManager::default().is_dark()));
            } else {
                crate::tray_daemon::request_quit();
            }
        });
    }
    app_group.add(&tray_row);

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
            drop(s);
            crate::tray_daemon::notify_sync(Some(adw::StyleManager::default().is_dark()));
        });
    }
    app_group.add(&theme_row);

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
        let cb = on_rebuild_ui.clone();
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

    let backup_group = adw::PreferencesGroup::builder()
        .title(lang.backup_group())
        .description(lang.backup_desc())
        .build();

    let export_row = adw::ActionRow::builder()
        .title(lang.export_config_title())
        .subtitle(lang.export_config_sub())
        .build();
    export_row.add_prefix(&gtk4::Image::from_icon_name("document-save-symbolic"));

    let export_btn = gtk4::Button::builder()
        .label(lang.export_btn())
        .valign(gtk4::Align::Center)
        .build();
    export_row.add_suffix(&export_btn);
    backup_group.add(&export_row);

    {
        let st = state.clone();
        let win = window.clone();
        let toast_fn = on_toast.clone();
        export_btn.connect_clicked(move |_| {
            let dialog = make_json_file_dialog(lang.dialog_export_title(), lang.json_filter_name());
            dialog.set_initial_name(Some("attack-shark-x3-backup.json"));

            let st_save = st.clone();
            let toast_save = toast_fn.clone();
            dialog.save(Some(&win), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(mut path) = file.path() {
                        if path.extension().is_none() {
                            path.set_extension("json");
                        }
                        match st_save.borrow().config.save_to(&path) {
                            Ok(()) => toast_save(lang.toast_exported().to_string()),
                            Err(err) => {
                                toast_save(format!("{} {err}", lang.toast_export_failed()));
                            }
                        }
                    }
                }
            });
        });
    }

    let import_row = adw::ActionRow::builder()
        .title(lang.import_config_title())
        .subtitle(lang.import_config_sub())
        .build();
    import_row.add_prefix(&gtk4::Image::from_icon_name("document-open-symbolic"));

    let import_btn = gtk4::Button::builder()
        .label(lang.import_btn())
        .valign(gtk4::Align::Center)
        .build();
    import_row.add_suffix(&import_btn);
    backup_group.add(&import_row);

    {
        let st = state.clone();
        let win = window;
        let rebuild_cb = on_rebuild_ui;
        let toast_fn = on_toast;
        import_btn.connect_clicked(move |_| {
            let dialog = make_json_file_dialog(lang.dialog_import_title(), lang.json_filter_name());

            let st_open = st.clone();
            let rebuild_open = rebuild_cb.clone();
            let toast_open = toast_fn.clone();
            dialog.open(Some(&win), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        match AppConfig::load_from(&path) {
                            Ok(imported) => {
                                for profile in &imported.profiles {
                                    if let Err(err) = profile.validate() {
                                        toast_open(format!("{} {err}", lang.toast_import_failed()));
                                        return;
                                    }
                                }
                                let new_theme = imported.app_settings.theme;
                                let new_lang = Lang::resolve(imported.app_settings.language);
                                let new_persist = imported.app_settings.persist_in_tray;
                                apply_theme(new_theme);
                                let (profile, macros_vec, dev_arc) = {
                                    let mut s = st_open.borrow_mut();
                                    s.config = imported;
                                    let _ = s.config.save_default();
                                    s.mark_applied();
                                    (
                                        s.config.active_profile().clone(),
                                        s.config.macros.clone(),
                                        Arc::clone(&s.device),
                                    )
                                };
                                if new_persist {
                                    crate::tray_daemon::ensure_running(Some(
                                        adw::StyleManager::default().is_dark(),
                                    ));
                                } else {
                                    crate::tray_daemon::request_quit();
                                }
                                rebuild_open(new_lang);

                                let (tx, rx) = mpsc::channel::<Result<(), String>>();
                                thread::spawn(move || {
                                    let guard = dev_arc.lock().unwrap();
                                    let outcome = match guard.as_ref() {
                                        Some(dev) => dev
                                            .apply_profile(&profile, &macros_vec, true)
                                            .map_err(|e| e.to_string()),
                                        None => Err(new_lang.toast_no_device_saved_local().into()),
                                    };
                                    let _ = tx.send(outcome);
                                });

                                let st_done = st_open.clone();
                                let toast_done = toast_open.clone();
                                glib::timeout_add_local(Duration::from_millis(50), move || {
                                    match rx.try_recv() {
                                        Ok(Ok(())) => {
                                            st_done.borrow_mut().mark_applied();
                                            toast_done(new_lang.toast_imported().to_string());
                                            glib::ControlFlow::Break
                                        }
                                        Ok(Err(err)) => {
                                            toast_done(err);
                                            glib::ControlFlow::Break
                                        }
                                        Err(mpsc::TryRecvError::Empty) => {
                                            glib::ControlFlow::Continue
                                        }
                                        Err(mpsc::TryRecvError::Disconnected) => {
                                            glib::ControlFlow::Break
                                        }
                                    }
                                });
                            }
                            Err(err) => {
                                toast_open(format!("{} {err}", lang.toast_import_failed()));
                            }
                        }
                    }
                }
            });
        });
    }

    page.add(&backup_group);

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
        let sig_id = Cell::new(Some(style_mgr.connect_dark_notify(move |mgr| {
            if let Some(pic) = pic_weak.upgrade() {
                if let Some(tex) = load_logo_texture(mgr.is_dark()) {
                    pic.set_paintable(Some(&tex));
                }
            }
        })));
        let mgr_c = style_mgr;
        logo_picture.connect_destroy(move |_| {
            if let Some(id) = sig_id.take() {
                mgr_c.disconnect(id);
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
