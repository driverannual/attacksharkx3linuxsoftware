//! Local JSON configuration persistence (`~/.config/attack-shark-x3/config.json`).
//!
//! Because the Attack Shark X3 firmware is write-only for configuration (the
//! official software never reads settings back with `GetFeature`), local
//! persistence is the source of truth for profiles and macros.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::button::{default_button_slots, ButtonAction, PhysicalButton};
use crate::error::Result;
use crate::profile::{MacroDefinition, MouseProfile};

/// Application UI theme preference.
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

/// Application UI language preference.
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

/// Desktop application behavior & appearance settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    /// Keep the application running in the system tray when the window is closed.
    #[serde(default = "default_true")]
    pub persist_in_tray: bool,
    /// Color scheme preference (Follow System, Light, or Dark).
    #[serde(default)]
    pub theme: AppTheme,
    /// UI language preference (Follow System, English, Português, Español, Français).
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

/// Root configuration stored on disk.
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
    /// Default XDG config path: `$XDG_CONFIG_HOME/attack-shark-x3/config.json`
    /// or `~/.config/attack-shark-x3/config.json`.
    pub fn default_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("attack-shark-x3").join("config.json")
    }

    /// Load config from disk, returning [`AppConfig::default()`] if it does not exist yet.
    pub fn load_default() -> Result<Self> {
        Self::load_from(&Self::default_path())
    }

    /// Load config from a specific path.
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
        Ok(cfg)
    }

    /// Save config to the default XDG path.
    pub fn save_default(&self) -> Result<()> {
        self.save_to(&Self::default_path())
    }

    /// Atomically write config JSON to a specific path.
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

    pub fn find_macro(&self, name: &str) -> Option<&MacroDefinition> {
        self.macros.iter().find(|m| m.name == name)
    }

    /// Restore any button slots in the active profile currently bound to `macro_name`
    /// back to their Attack Shark X3 factory defaults.
    fn unbind_macro_name(&mut self, macro_name: &str) {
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

    /// Enable or disable a macro and keep the active profile's button binding in sync.
    pub fn set_macro_enabled(&mut self, idx: usize, enabled: bool) {
        let Some((name, trigger)) = self
            .macros
            .get(idx)
            .map(|m| (m.name.clone(), m.trigger_button))
        else {
            return;
        };

        if enabled {
            // Turn off any other enabled macro sharing the same trigger button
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
            self.unbind_macro_name(&name);
        }
    }

    /// Change a macro's mandatory top trigger button and keep the active profile synced.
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

        // Restore old trigger button if it was bound to this macro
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

    /// Delete a macro and restore any physical button bound to it back to factory default.
    pub fn delete_macro(&mut self, idx: usize) {
        if idx < self.macros.len() {
            let removed = self.macros.remove(idx);
            self.unbind_macro_name(&removed.name);
        }
    }

    /// Duplicate a macro with a unique name right after `idx` (starts disabled so it
    /// does not overwrite the original macro's active trigger button binding).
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

        // Enable M1 -> binds SideForward (default trigger)
        cfg.set_macro_enabled(0, true);
        assert!(cfg.macros[0].enabled);
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideForward),
            &ButtonAction::Macro {
                macro_name: "M1".into()
            }
        );

        // Enable M2 on same trigger -> automatically disables M1
        cfg.set_macro_enabled(1, true);
        assert!(!cfg.macros[0].enabled);
        assert!(cfg.macros[1].enabled);
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideForward),
            &ButtonAction::Macro {
                macro_name: "M2".into()
            }
        );

        // Move M2 trigger to SideBackward -> SideForward returns to default Forward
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

        // Disable M2 -> SideBackward returns to default Backward
        cfg.set_macro_enabled(1, false);
        assert_eq!(
            cfg.active_profile().button(PhysicalButton::SideBackward),
            &ButtonAction::Backward
        );

        // Duplicate M1 -> creates disabled copy right after index 0
        cfg.set_macro_enabled(0, true);
        let dup_idx = cfg.duplicate_macro(0, "Copy").unwrap();
        assert_eq!(dup_idx, 1);
        assert_eq!(cfg.macros[1].name, "M1 (Copy)");
        assert!(!cfg.macros[1].enabled);
        // Second duplicate gets numbered name
        let dup2_idx = cfg.duplicate_macro(0, "Copy").unwrap();
        assert_eq!(cfg.macros[dup2_idx].name, "M1 (Copy 2)");
    }
}
