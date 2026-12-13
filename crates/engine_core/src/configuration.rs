//! Engine configuration persisted via TOML.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Persistent engine and user settings loaded from/saved to TOML.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct EngineConfig {
    pub window_width: u32,
    pub window_height: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub shadow_quality: u8,
    pub bloom_enabled: bool,
    pub show_fps: bool,
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub difficulty_scale: f32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            window_width: 1280,
            window_height: 720,
            fullscreen: false,
            vsync: true,
            shadow_quality: 2,
            bloom_enabled: true,
            show_fps: true,
            master_volume: 0.8,
            sfx_volume: 1.0,
            music_volume: 0.6,
            difficulty_scale: 1.0,
        }
    }
}

impl EngineConfig {
    /// Parses configuration from a TOML string.
    pub fn from_toml_str(content: &str) -> anyhow::Result<Self> {
        let cfg: Self = toml::from_str(content)?;
        Ok(cfg.sanitized())
    }

    /// Serializes configuration to a pretty TOML string.
    pub fn to_toml_string(&self) -> anyhow::Result<String> {
        Ok(toml::to_string_pretty(self)?)
    }

    /// Loads configuration from `path`.
    pub fn load_from_file(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let raw = fs::read_to_string(path.as_ref())?;
        Self::from_toml_str(&raw)
    }

    /// Loads configuration from `path`, or falls back to `Default` on error.
    pub fn load_or_default(path: impl AsRef<Path>) -> Self {
        Self::load_from_file(path).unwrap_or_default()
    }

    /// Saves configuration to `path`, creating parent directories when needed.
    pub fn save_to_file(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let serialized = self.to_toml_string()?;
        fs::write(path, serialized)?;
        Ok(())
    }

    /// Clamps numeric fields to safe runtime bounds.
    pub fn sanitized(mut self) -> Self {
        self.window_width = self.window_width.max(320);
        self.window_height = self.window_height.max(240);
        self.shadow_quality = self.shadow_quality.min(3);
        self.master_volume = self.master_volume.clamp(0.0, 1.0);
        self.sfx_volume = self.sfx_volume.clamp(0.0, 1.0);
        self.music_volume = self.music_volume.clamp(0.0, 1.0);
        self.difficulty_scale = self.difficulty_scale.clamp(0.25, 5.0);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_round_trip_file() {
        let mut cfg = EngineConfig::default();
        cfg.window_width = 1920;
        cfg.window_height = 1080;
        cfg.fullscreen = true;
        cfg.bloom_enabled = false;
        cfg.show_fps = false;
        cfg.master_volume = 0.65;
        cfg.difficulty_scale = 1.75;

        let temp_path = std::env::temp_dir().join("minigore2_test_engine_config.toml");
        cfg.save_to_file(&temp_path).expect("save config");
        let loaded = EngineConfig::load_from_file(&temp_path).expect("load config");
        let _ = fs::remove_file(&temp_path);

        assert_eq!(cfg, loaded);
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let parsed = EngineConfig::from_toml_str("window_width = 1600\nshadow_quality = 99\n")
            .expect("parse partial");
        assert_eq!(parsed.window_width, 1600);
        assert_eq!(parsed.window_height, 720);
        assert_eq!(parsed.shadow_quality, 3);
        assert!(parsed.show_fps);
    }
}
