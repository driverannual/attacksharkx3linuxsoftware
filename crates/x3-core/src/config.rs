//! Local JSON configuration persistence (`~/.config/attack-shark-x3/config.json`).
//!
//! Because the Attack Shark X3 firmware is write-only for configuration (the
//! official software never reads settings back with `GetFeature`), local
//! persistence is the source of truth for profiles and macros.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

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
}
