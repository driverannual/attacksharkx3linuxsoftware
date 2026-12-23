use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk4::{gdk, gio, glib};
use x3_core::{ButtonAction, PhysicalButton};

use crate::i18n::Lang;
use crate::state::SharedState;

const MOUSE_WHITE_SVG: &[u8] = include_bytes!("../../../../assets/illustrations/whiteMouse.svg");
const MOUSE_BLACK_SVG: &[u8] = include_bytes!("../../../../assets/illustrations/blackMouse.svg");

fn load_mouse_texture(dark_theme: bool) -> Option<gdk::Texture> {
    let bytes = if dark_theme {
        MOUSE_WHITE_SVG
    } else {
        MOUSE_BLACK_SVG
    };
    let gbytes = glib::Bytes::from_static(bytes);
    if let Ok(tex) = gdk::Texture::from_bytes(&gbytes) {
        return Some(tex);
    }
    let stream = gio::MemoryInputStream::from_bytes(&gbytes);
    let pixbuf = gtk4::gdk_pixbuf::Pixbuf::from_stream(&stream, gio::Cancellable::NONE).ok()?;
    let format = if pixbuf.has_alpha() {
        gdk::MemoryFormat::R8g8b8a8
    } else {
        gdk::MemoryFormat::R8g8b8
    };
    let tex = gdk::MemoryTexture::new(
        pixbuf.width(),
        pixbuf.height(),
        format,
        &pixbuf.read_pixel_bytes(),
        pixbuf.rowstride() as usize,
    );
    Some(tex.upcast())
}

pub struct ButtonsPageHandles {
    pub page: gtk4::ScrolledWindow,
    refresh_cb: Rc<dyn Fn()>,
}

impl ButtonsPageHandles {
    pub fn refresh(&self) {
        (self.refresh_cb)();
    }
}

pub fn build(state: SharedState, lang: Lang) -> ButtonsPageHandles {
    let style_mgr = adw::StyleManager::default();

    let mouse_picture = gtk4::Picture::builder()
        .width_request(250)
        .height_request(475)
        .can_shrink(true)
        .content_fit(gtk4::ContentFit::Contain)
        .halign(gtk4::Align::Center)
        .valign(gtk4::Align::Center)
        .build();

    if let Some(tex) = load_mouse_texture(style_mgr.is_dark()) {
        mouse_picture.set_paintable(Some(&tex));
    }

    {
        let pic_weak = mouse_picture.downgrade();
        let sig_id = Cell::new(Some(style_mgr.connect_dark_notify(move |mgr| {
            if let Some(pic) = pic_weak.upgrade() {
                if let Some(tex) = load_mouse_texture(mgr.is_dark()) {
                    pic.set_paintable(Some(&tex));
                }
            }
        })));
        let mgr_c = style_mgr;
        mouse_picture.connect_destroy(move |_| {
            if let Some(id) = sig_id.take() {
                mgr_c.disconnect(id);
            }
        });
    }

    let mouse_v_clamp = adw::Clamp::builder()
        .orientation(gtk4::Orientation::Vertical)
        .maximum_size(475)
        .tightening_threshold(475)
        .child(&mouse_picture)
        .build();

    let mouse_h_clamp = adw::Clamp::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .maximum_size(250)
        .tightening_threshold(250)
        .child(&mouse_v_clamp)
        .build();

    let illustration_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .halign(gtk4::Align::Center)
        .valign(gtk4::Align::End)
        .hexpand(false)
        .vexpand(false)
        .width_request(280)
        .build();
    illustration_box.append(&mouse_h_clamp);

    let mapping_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .hexpand(true)
        .valign(gtk4::Align::Center)
        .build();

    let layout = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(56)
        .margin_top(28)
        .margin_bottom(32)
        .margin_start(36)
        .margin_end(36)
        .valign(gtk4::Align::Center)
        .build();
    layout.append(&illustration_box);
    layout.append(&mapping_box);

    let clamp = adw::Clamp::builder()
        .maximum_size(1040)
        .tightening_threshold(800)
        .child(&layout)
        .build();

    let page = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vscrollbar_policy(gtk4::PolicyType::Automatic)
        .hexpand(true)
        .vexpand(true)
        .child(&clamp)
        .build();

    let current_group: Rc<RefCell<Option<adw::PreferencesGroup>>> = Rc::new(RefCell::new(None));

    let refresh_cb: Rc<dyn Fn()> = {
        let holder = mapping_box.clone();
        let st = state.clone();
        let grp_cell = current_group.clone();

        Rc::new(move || {
            if let Some(old) = grp_cell.borrow_mut().take() {
                holder.remove(&old);
            }

            let btn_group = adw::PreferencesGroup::builder()
                .title(lang.button_mapping_group())
                .description(lang.button_mapping_desc())
                .build();

            let presets = ButtonAction::ui_presets();

            for &phys_btn in PhysicalButton::ALL {
                let current = st.borrow().config.active_profile().button(phys_btn).clone();

                let mut labels: Vec<String> = presets
                    .iter()
                    .map(|action| lang.button_action_label(action))
                    .collect();
                let mut actions: Vec<ButtonAction> = presets.to_vec();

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
                        labels.push(lang.button_action_label(&current));
                        actions.push(current);
                        actions.len() - 1
                    }
                };

                let label_refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
                let row = adw::ComboRow::builder()
                    .title(lang.physical_button_label(phys_btn))
                    .subtitle(lang.physical_button_hint(phys_btn))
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

            holder.append(&btn_group);
            *grp_cell.borrow_mut() = Some(btn_group);
        })
    };

    refresh_cb();
    ButtonsPageHandles { page, refresh_cb }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mouse_svg_textures_load() {
        let dark = load_mouse_texture(true).expect("whiteMouse.svg failed to load");
        let light = load_mouse_texture(false).expect("blackMouse.svg failed to load");
        assert!(dark.width() >= 350 && dark.height() >= 700);
        assert!(light.width() >= 350 && light.height() >= 700);
    }
}
