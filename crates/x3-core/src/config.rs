use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::button::{default_button_slots, ButtonAction, PhysicalButton};
use crate::error::Result;
use crate::profile::{MacroDefinition, MouseProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppTheme {
    #[default]
    System,
    Light,
    Dark,
}

impl AppTheme {
    pub const ALL: &'static [AppTheme] = &[AppTheme::System, AppTheme::Light, AppTheme::Dark];

    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "Follow System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }

    pub const fn index(self) -> u32 {
        match self {
            Self::System => 0,
            Self::Light => 1,
            Self::Dark => 2,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            1 => Self::Light,
            2 => Self::Dark,
            _ => Self::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppLanguage {
    #[default]
    System,
    En,
    Pt,
    Es,
    Fr,
}

impl AppLanguage {
    pub const ALL: &'static [AppLanguage] = &[
        AppLanguage::System,
        AppLanguage::En,
        AppLanguage::Pt,
        AppLanguage::Es,
        AppLanguage::Fr,
    ];

    pub const fn index(self) -> u32 {
        match self {
            Self::System => 0,
            Self::En => 1,
            Self::Pt => 2,
            Self::Es => 3,
            Self::Fr => 4,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            1 => Self::En,
            2 => Self::Pt,
            3 => Self::Es,
            4 => Self::Fr,
            _ => Self::System,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_true")]
    pub persist_in_tray: bool,
    #[serde(default)]
    pub theme: AppTheme,
    #[serde(default)]
    pub language: AppLanguage,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            persist_in_tray: true,
            theme: AppTheme::System,
            language: AppLanguage::System,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_profile_index: usize,
    pub profiles: Vec<MouseProfile>,
    pub macros: Vec<MacroDefinition>,
    #[serde(default)]
    pub app_settings: AppSettings,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_profile_index: 0,
            profiles: vec![MouseProfile::default()],
            macros: Vec::new(),
            app_settings: AppSettings::default(),
        }
    }
}

impl AppConfig {
    pub fn default_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("attack-shark-x3").join("config.json")
    }

    pub fn load_default() -> Result<Self> {
        Self::load_from(&Self::default_path())
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)?;
        let mut cfg: AppConfig = serde_json::from_str(&raw)?;
        if cfg.profiles.is_empty() {
            cfg.profiles.push(MouseProfile::default());
        }
        if cfg.active_profile_index >= cfg.profiles.len() {
            cfg.active_profile_index = 0;
        }
        for m in &mut cfg.macros {
            m.ensure_timeline_from_legacy();
        }
        cfg.sync_macros_with_active_profile();
        Ok(cfg)
    }

    pub fn save_default(&self) -> Result<()> {
        self.save_to(&Self::default_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn active_profile(&self) -> &MouseProfile {
        &self.profiles[self.active_profile_index.min(self.profiles.len() - 1)]
    }

    pub fn active_profile_mut(&mut self) -> &mut MouseProfile {
        let idx = self.active_profile_index.min(self.profiles.len() - 1);
        &mut self.profiles[idx]
    }

    pub fn sync_macros_with_active_profile(&mut self) {
        let active_buttons = self.active_profile().buttons.clone();
        for m in &mut self.macros {
            let mut found_trigger = None;
            for &phys in PhysicalButton::ALL {
                if let ButtonAction::Macro { macro_name } = &active_buttons[phys.slot_index()] {
                    if macro_name == &m.name {
                        found_trigger = Some(phys);
                        break;
                    }
                }
            }
            if let Some(trig) = found_trigger {
                m.enabled = true;
                m.trigger_button = trig;
            } else {
                m.enabled = false;
            }
        }
    }

    pub fn create_profile(&mut self, name: impl Into<String>) -> Option<usize> {
        let clean = name.into().trim().to_string();
        if clean.is_empty() || self.profiles.iter().any(|p| p.name.eq_ignore_ascii_case(&clean)) {
            return None;
        }
        let mut profile = MouseProfile::default();
        profile.name = clean;
        self.profiles.push(profile);
        Some(self.profiles.len() - 1)
    }

    pub fn select_profile(&mut self, idx: usize) -> bool {
        if idx >= self.profiles.len() {
            return false;
        }
        self.active_profile_index = idx;
        self.sync_macros_with_active_profile();
        true
    }

    pub fn rename_profile(&mut self, idx: usize, new_name: impl Into<String>) -> bool {
        let clean = new_name.into().trim().to_string();
        if clean.is_empty() || idx >= self.profiles.len() {
            return false;
        }
        if self
            .profiles
            .iter()
            .enumerate()
            .any(|(i, p)| i != idx && p.name.eq_ignore_ascii_case(&clean))
        {
            return false;
        }
        self.profiles[idx].name = clean;
        true
    }

    pub fn duplicate_profile(&mut self, idx: usize, copy_word: &str) -> Option<usize> {
        let orig = self.profiles.get(idx)?.clone();
        let mut candidate = format!("{} ({copy_word})", orig.name);
        let mut n = 2usize;
        while self
            .profiles
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&candidate))
        {
            candidate = format!("{} ({copy_word} {n})", orig.name);
            n += 1;
        }
        let mut copy = orig;
        copy.name = candidate;
        let insert_idx = idx + 1;
        self.profiles.insert(insert_idx, copy);
        if self.active_profile_index >= insert_idx {
            self.active_profile_index += 1;
        }
        Some(insert_idx)
    }

    pub fn delete_profile(&mut self, idx: usize) -> bool {
        if self.profiles.len() <= 1 || idx >= self.profiles.len() {
            return false;
        }
        self.profiles.remove(idx);
        if self.active_profile_index >= self.profiles.len() {
            self.active_profile_index = self.profiles.len() - 1;
        } else if idx < self.active_profile_index {
            self.active_profile_index -= 1;
        }
        self.sync_macros_with_active_profile();
        true
    }

    pub fn find_macro(&self, name: &str) -> Option<&MacroDefinition> {
        self.macros.iter().find(|m| m.name == name)
    }

    fn unbind_macro_in_active_profile(&mut self, macro_name: &str) {
        let defaults = default_button_slots();
        let profile = self.active_profile_mut();
        for (slot_idx, slot) in profile.buttons.iter_mut().enumerate() {
            if let ButtonAction::Macro { macro_name: ref n } = slot {
                if n == macro_name {
                    *slot = defaults[slot_idx].clone();
                }
            }
        }
    }

    fn unbind_macro_everywhere(&mut self, macro_name: &str) {
        let defaults = default_button_slots();
        for profile in &mut self.profiles {
            for (slot_idx, slot) in profile.buttons.iter_mut().enumerate() {
                if let ButtonAction::Macro { macro_name: ref n } = slot {
                    if n == macro_name {
                        *slot = defaults[slot_idx].clone();
                    }
                }
            }
        }
    }

    pub fn set_macro_enabled(&mut self, idx: usize, enabled: bool) {
        let Some((name, trigger)) = self
            .macros
            .get(idx)
            .map(|m| (m.name.clone(), m.trigger_button))
        else {
            return;
        };

        if enabled {
            for (j, other) in self.macros.iter_mut().enumerate() {
                if j != idx && other.enabled && other.trigger_button == trigger {
                    other.enabled = false;
                }
            }
            self.macros[idx].enabled = true;
            self.active_profile_mut()
                .set_button(trigger, ButtonAction::Macro { macro_name: name });
        } else {
            self.macros[idx].enabled = false;
            self.unbind_macro_in_active_profile(&name);
        }
    }

    pub fn set_macro_trigger(&mut self, idx: usize, new_trigger: PhysicalButton) {
        let Some((name, old_trigger, enabled)) = self
            .macros
            .get(idx)
            .map(|m| (m.name.clone(), m.trigger_button, m.enabled))
        else {
            return;
        };
        if old_trigger == new_trigger {
            return;
        }

        self.macros[idx].trigger_button = new_trigger;

        if self.active_profile().button(old_trigger)
            == &(ButtonAction::Macro {
                macro_name: name.clone(),
            })
        {
            let defaults = default_button_slots();
            let slot_idx = old_trigger.slot_index();
            self.active_profile_mut()
                .set_button(old_trigger, defaults[slot_idx].clone());
        }

        if enabled {
            for (j, other) in self.macros.iter_mut().enumerate() {
                if j != idx && other.enabled && other.trigger_button == new_trigger {
                    other.enabled = false;
                }
            }
            self.active_profile_mut().set_button(
                new_trigger,
                ButtonAction::Macro { macro_name: name },
            );
        }
    }

    pub fn delete_macro(&mut self, idx: usize) {
        if idx < self.macros.len() {
            let removed = self.macros.remove(idx);
            self.unbind_macro_everywhere(&removed.name);
        }
    }

    pub fn duplicate_macro(&mut self, idx: usize, copy_word: &str) -> Option<usize> {
        let orig = self.macros.get(idx)?.clone();
        let mut candidate = format!("{} ({copy_word})", orig.name);
        let mut n = 2usize;
        while self.macros.iter().any(|m| m.name == candidate) {
            candidate = format!("{} ({copy_word} {n})", orig.name);
            n += 1;
        }
        let mut copy = orig;
        copy.name = candidate;
        copy.enabled = false;
        let insert_idx = idx + 1;
        self.macros.insert(insert_idx, copy);
        Some(insert_idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_macro_enable_disable_and_trigger_sync() {
        let mut cfg = AppConfig::default();
        cfg.macros.push(MacroDefinition::new("M1"));
        cfg.macros.push(MacroDefinition::new("M2"));

        cfg.set_macro_enabled(0, true);
        assert!(cfg.macros[0].enabled);
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideForward),
            &ButtonAction::Macro {
                macro_name: "M1".into()
            }
        );

        cfg.set_macro_enabled(1, true);
        assert!(!cfg.macros[0].enabled);
        assert!(cfg.macros[1].enabled);
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideForward),
            &ButtonAction::Macro {
                macro_name: "M2".into()
            }
        );

        cfg.set_macro_trigger(1, PhysicalButton::SideBackward);
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideForward),
            &ButtonAction::Forward
        );
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideBackward),
            &ButtonAction::Macro {
                macro_name: "M2".into()
            }
        );

        cfg.set_macro_enabled(1, false);
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideBackward),
            &ButtonAction::Backward
        );

        cfg.set_macro_enabled(0, true);
        let dup_idx = cfg.duplicate_macro(0, "Copy").unwrap();
        assert_eq!(dup_idx, 1);
        assert_eq!(cfg.macros[1].name, "M1 (Copy)");
        assert!(!cfg.macros[1].enabled);
        let dup2_idx = cfg.duplicate_macro(0, "Copy").unwrap();
        assert_eq!(cfg.macros[dup2_idx].name, "M1 (Copy 2)");
    }

    #[test]
    fn test_profile_crud_and_single_json_roundtrip() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.profiles.len(), 1);
        assert!(!cfg.delete_profile(0));

        let fps_idx = cfg.create_profile("FPS").unwrap();
        assert_eq!(fps_idx, 1);
        assert!(cfg.create_profile("fps").is_none());
        assert!(cfg.create_profile("   ").is_none());

        assert!(cfg.select_profile(fps_idx));
        cfg.active_profile_mut().dpi_stages[0].dpi = 1600;
        assert!(cfg.rename_profile(fps_idx, "CS2"));
        assert_eq!(cfg.active_profile().name, "CS2");

        let dup_idx = cfg.duplicate_profile(fps_idx, "Copy").unwrap();
        assert_eq!(cfg.profiles[dup_idx].name, "CS2 (Copy)");
        assert_eq!(cfg.profiles[dup_idx].dpi_stages[0].dpi, 1600);

        let serialized = serde_json::to_string_pretty(&cfg).unwrap();
        let restored: AppConfig = serde_json::from_str(&serialized).unwrap();
        assert_eq!(restored.profiles.len(), 3);
        assert_eq!(restored.active_profile_index, 1);
        assert_eq!(restored.active_profile().name, "CS2");
        assert_eq!(restored.profiles[2].dpi_stages[0].dpi, 1600);

        assert!(cfg.delete_profile(dup_idx));
        assert_eq!(cfg.profiles.len(), 2);
    }
}
