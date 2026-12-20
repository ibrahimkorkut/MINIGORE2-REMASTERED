//! Engine configuration persisted via TOML.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Graphics quality preset controlling shadows, planar/SSR reflections, RTX GI, SSAO, and DoF.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum GraphicsPreset {
    Low,
    Medium,
    High,
    Ultra,
    RtxUltra,
}

impl GraphicsPreset {
    pub const ALL: [GraphicsPreset; 5] = [
        GraphicsPreset::Low,
        GraphicsPreset::Medium,
        GraphicsPreset::High,
        GraphicsPreset::Ultra,
        GraphicsPreset::RtxUltra,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GraphicsPreset::Low => "LOW",
            GraphicsPreset::Medium => "MEDIUM",
            GraphicsPreset::High => "HIGH",
            GraphicsPreset::Ultra => "ULTRA",
            GraphicsPreset::RtxUltra => "RTX ULTRA",
        }
    }
}

/// Supported UI languages (shown in the Settings language picker, in this order).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Chinese,
    Spanish,
    #[default]
    English,
    Hindi,
    Portuguese,
    Arabic,
    German,
    Italian,
    Russian,
    Turkish,
}

impl Language {
    pub const ALL: [Language; 10] = [
        Language::Chinese,
        Language::Spanish,
        Language::English,
        Language::Hindi,
        Language::Portuguese,
        Language::Arabic,
        Language::German,
        Language::Italian,
        Language::Russian,
        Language::Turkish,
    ];

    /// ISO 639-1 code.
    pub fn code(self) -> &'static str {
        match self {
            Language::Chinese => "zh",
            Language::Spanish => "es",
            Language::English => "en",
            Language::Hindi => "hi",
            Language::Portuguese => "pt",
            Language::Arabic => "ar",
            Language::German => "de",
            Language::Italian => "it",
            Language::Russian => "ru",
            Language::Turkish => "tr",
        }
    }

    /// Language name written in that language (logical order, unshaped).
    pub fn native_name(self) -> &'static str {
        match self {
            Language::Chinese => "中文",
            Language::Spanish => "Español",
            Language::English => "English",
            Language::Hindi => "हिन्दी",
            Language::Portuguese => "Português",
            Language::Arabic => "العربية",
            Language::German => "Deutsch",
            Language::Italian => "Italiano",
            Language::Russian => "Русский",
            Language::Turkish => "Türkçe",
        }
    }

    /// True for right-to-left scripts.
    pub fn is_rtl(self) -> bool {
        matches!(self, Language::Arabic)
    }

    pub fn from_code(code: &str) -> Option<Language> {
        Language::ALL.into_iter().find(|l| l.code() == code)
    }
}

/// Persistent engine and user settings loaded from/saved to TOML.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct EngineConfig {
    pub window_width: u32,
    pub window_height: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub graphics_preset: GraphicsPreset,
    /// `0` = Off, `1` = 1024, `2` = 2048, `3` = 4096 Soft Vogel PCF.
    pub shadow_quality: u8,
    /// `0` = Off, `1` = Planar Mirror, `2` = Planar Mirror + Ray-Marched SSR.
    pub reflection_quality: u8,
    pub rtx_gi_enabled: bool,
    pub ssao_enabled: bool,
    pub clay_detail_enabled: bool,
    /// `0` = Simple, `1` = Animated Ripples, `2` = Planar Mirror + Ripples.
    pub water_quality: u8,
    pub tilt_shift_dof: bool,
    pub volumetric_atmosphere: bool,
    pub anisotropic_filtering: u8,
    pub bloom_enabled: bool,
    pub show_fps: bool,
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub difficulty_scale: f32,
    /// UI language.
    pub language: Language,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            window_width: 1280,
            window_height: 720,
            fullscreen: false,
            vsync: true,
            graphics_preset: GraphicsPreset::RtxUltra,
            shadow_quality: 3,
            reflection_quality: 2,
            rtx_gi_enabled: true,
            ssao_enabled: true,
            clay_detail_enabled: true,
            water_quality: 2,
            tilt_shift_dof: true,
            volumetric_atmosphere: true,
            anisotropic_filtering: 16,
            bloom_enabled: true,
            show_fps: true,
            master_volume: 0.8,
            sfx_volume: 1.0,
            music_volume: 0.6,
            difficulty_scale: 1.0,
            language: Language::English,
        }
    }
}

impl EngineConfig {
    /// Applies a named graphics quality preset, updating all rendering quality flags.
    pub fn apply_graphics_preset(&mut self, preset: GraphicsPreset) {
        self.graphics_preset = preset;
        match preset {
            GraphicsPreset::Low => {
                self.shadow_quality = 1;
                self.reflection_quality = 0;
                self.rtx_gi_enabled = false;
                self.ssao_enabled = false;
                self.clay_detail_enabled = false;
                self.water_quality = 0;
                self.tilt_shift_dof = false;
                self.volumetric_atmosphere = false;
                self.bloom_enabled = false;
                self.anisotropic_filtering = 1;
            }
            GraphicsPreset::Medium => {
                self.shadow_quality = 1;
                self.reflection_quality = 1;
                self.rtx_gi_enabled = false;
                self.ssao_enabled = false;
                self.clay_detail_enabled = true;
                self.water_quality = 1;
                self.tilt_shift_dof = false;
                self.volumetric_atmosphere = false;
                self.bloom_enabled = true;
                self.anisotropic_filtering = 4;
            }
            GraphicsPreset::High => {
                self.shadow_quality = 2;
                self.reflection_quality = 1;
                self.rtx_gi_enabled = false;
                self.ssao_enabled = true;
                self.clay_detail_enabled = true;
                self.water_quality = 2;
                self.tilt_shift_dof = false;
                self.volumetric_atmosphere = true;
                self.bloom_enabled = true;
                self.anisotropic_filtering = 8;
            }
            GraphicsPreset::Ultra => {
                self.shadow_quality = 3;
                self.reflection_quality = 2;
                self.rtx_gi_enabled = false;
                self.ssao_enabled = true;
                self.clay_detail_enabled = true;
                self.water_quality = 2;
                self.tilt_shift_dof = true;
                self.volumetric_atmosphere = true;
                self.bloom_enabled = true;
                self.anisotropic_filtering = 16;
            }
            GraphicsPreset::RtxUltra => {
                self.shadow_quality = 3;
                self.reflection_quality = 2;
                self.rtx_gi_enabled = true;
                self.ssao_enabled = true;
                self.clay_detail_enabled = true;
                self.water_quality = 2;
                self.tilt_shift_dof = true;
                self.volumetric_atmosphere = true;
                self.bloom_enabled = true;
                self.anisotropic_filtering = 16;
            }
        }
    }

    /// Returns the shadow map resolution in pixels for the configured `shadow_quality`.
    pub fn shadow_map_resolution(&self) -> u32 {
        match self.shadow_quality {
            0 => 512,
            1 => 1024,
            2 => 2048,
            _ => 4096,
        }
    }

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
        self.reflection_quality = self.reflection_quality.min(2);
        self.water_quality = self.water_quality.min(2);
        self.anisotropic_filtering = match self.anisotropic_filtering {
            0..=2 => 1,
            3..=6 => 4,
            7..=12 => 8,
            _ => 16,
        };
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
        cfg.apply_graphics_preset(GraphicsPreset::High);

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
        assert!(parsed.rtx_gi_enabled);
        assert_eq!(parsed.reflection_quality, 2);
    }

    #[test]
    fn language_round_trips_and_defaults_to_english() {
        assert_eq!(EngineConfig::default().language, Language::English);
        for lang in Language::ALL {
            let mut cfg = EngineConfig::default();
            cfg.language = lang;
            let back = EngineConfig::from_toml_str(&cfg.to_toml_string().unwrap()).unwrap();
            assert_eq!(back.language, lang);
            assert_eq!(Language::from_code(lang.code()), Some(lang));
        }
        let parsed = EngineConfig::from_toml_str("language = \"german\"\n").unwrap();
        assert_eq!(parsed.language, Language::German);
    }

    #[test]
    fn graphics_presets_apply_expected_flags() {
        let mut cfg = EngineConfig::default();
        cfg.apply_graphics_preset(GraphicsPreset::Low);
        assert_eq!(cfg.shadow_quality, 1);
        assert_eq!(cfg.reflection_quality, 0);
        assert!(!cfg.rtx_gi_enabled);
        assert!(!cfg.ssao_enabled);
        assert!(!cfg.bloom_enabled);

        cfg.apply_graphics_preset(GraphicsPreset::RtxUltra);
        assert_eq!(cfg.shadow_quality, 3);
        assert_eq!(cfg.reflection_quality, 2);
        assert!(cfg.rtx_gi_enabled);
        assert!(cfg.ssao_enabled);
        assert!(cfg.tilt_shift_dof);
        assert_eq!(cfg.anisotropic_filtering, 16);
    }
}
