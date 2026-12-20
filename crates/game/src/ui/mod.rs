//! Authentic Minigore 2 tactile arcade UI: self-hosted display & HUD fonts,
//! custom-painted 3D-bevelled buttons, outlined display typography, open-viewport
//! hero title diorama, glossy ink-bordered HUD, tactical radar, and single-layer plaques.

use crate::challenges::ChallengeId;
use crate::i18n::{
    language_display_name, set_language, shape_wrapped_for_display, tr, tr_fmt, tr_raw,
    tr_raw_upper, tr_upper, tr_wrap,
};
use crate::progression::UpgradeKind;
use crate::roguelike::{evolution_spec, RunPassiveKind, RunTacticalKind, RunUpgradeChoice};
use crate::simulation::{biome_from_idx, character_from_idx, weapon_from_idx, GameSimulation};
use crate::story::STORY_CHAPTERS;
use crate::tr_mark;
use crate::types::{CharacterId, GameMode, GameScreen, LootKind, WeaponId};
use egui::{
    Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Pos2, Rect,
    RichText, Rounding, Sense, Shape, Stroke, Ui, Vec2 as EguiVec2,
};
use engine_core::{EngineConfig, GraphicsPreset, Language};
use engine_net::{NetMode, NetRole, NetStatus};
use engine_scene::{biome_config, BiomeId};
use std::sync::Arc;

struct UiThumbnails {
    heroes: std::collections::HashMap<CharacterId, egui::TextureHandle>,
    hero_fallback: egui::TextureHandle,
    portraits: std::collections::HashMap<&'static str, egui::TextureHandle>,
    weapons: std::collections::HashMap<WeaponId, egui::TextureHandle>,
    weapon_fallback: egui::TextureHandle,
    passive_max_hp: egui::TextureHandle,
    passive_move_speed: egui::TextureHandle,
    passive_armor: egui::TextureHandle,
    passive_magnet: egui::TextureHandle,
    stages: std::collections::HashMap<BiomeId, egui::TextureHandle>,
    stage_fallback: egui::TextureHandle,
}

fn load_thumb(ctx: &egui::Context, name: &str, bytes: &[u8]) -> egui::TextureHandle {
    let img = image::load_from_memory(bytes)
        .expect("embedded UI thumbnail PNG")
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    ctx.load_texture(name, color_img, egui::TextureOptions::LINEAR)
}

fn load_thumb_from_disk_or_fallback(
    ctx: &egui::Context,
    name: &str,
    rel_file: &str,
    fallback: &[u8],
) -> egui::TextureHandle {
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    for ancestor in cwd.ancestors() {
        let candidate = ancestor.join("assets/ui/thumbs").join(rel_file);
        if candidate.is_file() {
            if let Ok(bytes) = std::fs::read(&candidate) {
                if let Ok(img) = image::load_from_memory(&bytes) {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    return ctx.load_texture(name, color_img, egui::TextureOptions::LINEAR);
                }
            }
        }
    }
    load_thumb(ctx, name, fallback)
}

impl UiThumbnails {
    fn get(ctx: &egui::Context) -> Arc<Self> {
        let id = egui::Id::new("ui_thumbnails");
        if let Some(cached) = ctx.data(|d| d.get_temp::<Arc<Self>>(id)) {
            return cached;
        }
        let fallback_bytes = include_bytes!("../../../../assets/ui/thumbs/hero_john.png");
        let hero_fallback = load_thumb(ctx, "thumb_hero_fallback", fallback_bytes);
        let mut heroes = std::collections::HashMap::new();
        for ch in CharacterId::all() {
            let tex = load_thumb_from_disk_or_fallback(
                ctx,
                &format!("thumb_hero_{:?}", ch),
                ch.thumb_file(),
                fallback_bytes,
            );
            heroes.insert(ch, tex);
        }
        let weapon_fallback_bytes = include_bytes!("../../../../assets/ui/thumbs/weapon_pistol.png");
        let weapon_fallback = load_thumb(ctx, "thumb_wpn_fallback", weapon_fallback_bytes);
        let mut weapons = std::collections::HashMap::new();
        for w in WeaponId::all() {
            let tex = load_thumb_from_disk_or_fallback(
                ctx,
                &format!("thumb_wpn_{:?}", w),
                w.thumb_file(),
                weapon_fallback_bytes,
            );
            weapons.insert(w, tex);
        }
        let mut portraits = std::collections::HashMap::new();
        for pfile in [
            "hero_john.png",
            "hero_jenny.png",
            "hero_santa.png",
            "hero_jerry.png",
            "portrait_metusalem.png",
            "portrait_merchant.png",
            "portrait_wormwolf.png",
            "portrait_lumberjack.png",
            "portrait_frankenstein.png",
            "portrait_winter.png",
            "portrait_cossack.png",
        ] {
            let tex = load_thumb_from_disk_or_fallback(
                ctx,
                &format!("thumb_port_{}", pfile),
                pfile,
                fallback_bytes,
            );
            portraits.insert(pfile, tex);
        }
        let fb_forest: &[u8] = include_bytes!("../../../../assets/ui/thumbs/stage_forest.png");
        let fb_graveyard: &[u8] = include_bytes!("../../../../assets/ui/thumbs/stage_graveyard.png");
        let fb_snow: &[u8] = include_bytes!("../../../../assets/ui/thumbs/stage_snow.png");
        let fb_desert: &[u8] = include_bytes!("../../../../assets/ui/thumbs/stage_desert.png");
        let fb_village: &[u8] = include_bytes!("../../../../assets/ui/thumbs/stage_village.png");
        let fb_dark_forest: &[u8] = include_bytes!("../../../../assets/ui/thumbs/stage_dark_forest.png");
        let fb_boss_arena: &[u8] = include_bytes!("../../../../assets/ui/thumbs/stage_boss_arena.png");
        let stage_fallback = load_thumb(ctx, "thumb_stg_fallback", fb_forest);
        let mut stages = std::collections::HashMap::new();
        for b in BiomeId::all() {
            let (rel_file, fallback_bytes) = match b {
                BiomeId::Forest => ("stage_forest.png", fb_forest),
                BiomeId::Graveyard => ("stage_graveyard.png", fb_graveyard),
                BiomeId::SnowyWilderness => ("stage_snow.png", fb_snow),
                BiomeId::Desert => ("stage_desert.png", fb_desert),
                BiomeId::AbandonedVillage => ("stage_village.png", fb_village),
                BiomeId::DarkForest => ("stage_dark_forest.png", fb_dark_forest),
                BiomeId::BossArena => ("stage_boss_arena.png", fb_boss_arena),
                BiomeId::AutumnTimberland | BiomeId::EmeraldGlade => ("", fb_forest),
                BiomeId::PlagueMire | BiomeId::MidnightBriar => ("", fb_dark_forest),
                BiomeId::FrostbiteSummit | BiomeId::GlacialBastion => ("", fb_snow),
                BiomeId::BloodMoonCrypt | BiomeId::FrozenCatacombs => ("", fb_graveyard),
                BiomeId::RedCanyonOutpost | BiomeId::ObsidianWastes => ("", fb_desert),
                BiomeId::BurningHamlet | BiomeId::FoggyLoggingCamp => ("", fb_village),
                BiomeId::HellfireSanctum => ("", fb_boss_arena),
            };
            let fname = if rel_file.is_empty() {
                format!("stage_{}.png", b.id_str())
            } else {
                rel_file.to_string()
            };
            let tex = load_thumb_from_disk_or_fallback(
                ctx,
                &format!("thumb_stg_{:?}", b),
                &fname,
                fallback_bytes,
            );
            stages.insert(b, tex);
        }

        let thumbs = Arc::new(Self {
            heroes,
            hero_fallback,
            portraits,
            weapons,
            weapon_fallback,
            passive_max_hp: load_thumb(ctx, "thumb_pass_hp", include_bytes!("../../../../assets/ui/thumbs/passive_max_hp.png")),
            passive_move_speed: load_thumb(ctx, "thumb_pass_spd", include_bytes!("../../../../assets/ui/thumbs/passive_move_speed.png")),
            passive_armor: load_thumb(ctx, "thumb_pass_arm", include_bytes!("../../../../assets/ui/thumbs/passive_armor.png")),
            passive_magnet: load_thumb(ctx, "thumb_pass_mag", include_bytes!("../../../../assets/ui/thumbs/passive_magnet.png")),
            stages,
            stage_fallback,
        });
        ctx.data_mut(|d| d.insert_temp(id, Arc::clone(&thumbs)));
        thumbs
    }

    fn hero(&self, ch: CharacterId) -> &egui::TextureHandle {
        self.heroes.get(&ch).unwrap_or(&self.hero_fallback)
    }

    fn portrait(&self, file: &str) -> &egui::TextureHandle {
        self.portraits.get(file).unwrap_or(&self.hero_fallback)
    }

    fn weapon(&self, w: WeaponId) -> &egui::TextureHandle {
        self.weapons.get(&w).unwrap_or(&self.weapon_fallback)
    }

    fn passive(&self, kind: UpgradeKind) -> &egui::TextureHandle {
        match kind {
            UpgradeKind::MaxHp => &self.passive_max_hp,
            UpgradeKind::MoveSpeed => &self.passive_move_speed,
            UpgradeKind::Armor => &self.passive_armor,
            UpgradeKind::MagnetRadius => &self.passive_magnet,
        }
    }

    fn run_passive(&self, p: RunPassiveKind) -> &egui::TextureHandle {
        match p {
            RunPassiveKind::MaxHealth | RunPassiveKind::VampiricFangs => &self.passive_max_hp,
            RunPassiveKind::MovementSpeed
            | RunPassiveKind::AttackSpeed
            | RunPassiveKind::ReloadSpeed
            | RunPassiveKind::DashCooldown
            | RunPassiveKind::CloverLuck => &self.passive_move_speed,
            RunPassiveKind::Armor
            | RunPassiveKind::Damage
            | RunPassiveKind::CriticalChance
            | RunPassiveKind::CritDamage
            | RunPassiveKind::ProjectileSpeed
            | RunPassiveKind::ThornsAura
            | RunPassiveKind::BerserkFury => &self.passive_armor,
            RunPassiveKind::PickupRadius
            | RunPassiveKind::ProjectileCount
            | RunPassiveKind::PiercingRounds
            | RunPassiveKind::FrostbiteRounds
            | RunPassiveKind::BlastRadius
            | RunPassiveKind::ChainLightning
            | RunPassiveKind::CorpseExplosion
            | RunPassiveKind::XpAmplifier => &self.passive_magnet,
        }
    }

    fn tactical(&self, t: RunTacticalKind) -> &egui::TextureHandle {
        match t {
            RunTacticalKind::SummonDrone => &self.hero_fallback,
            RunTacticalKind::DualWieldSurge => &self.weapon_fallback,
            RunTacticalKind::BeastElixir => &self.passive_max_hp,
            RunTacticalKind::SupplyDrop => &self.passive_armor,
        }
    }

    fn stage(&self, b: BiomeId) -> &egui::TextureHandle {
        self.stages.get(&b).unwrap_or(&self.stage_fallback)
    }
}

fn draw_thumb_box(
    ui: &mut Ui,
    tex: &egui::TextureHandle,
    size: EguiVec2,
    selected: bool,
    locked: bool,
) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let rounding = Rounding::same(6.0);
    painter.rect_filled(rect, rounding, Color32::from_rgb(20, 15, 13));

    let img_rect = rect.shrink(3.0);
    let tint = if locked {
        Color32::from_rgba_unmultiplied(120, 114, 116, 185)
    } else {
        Color32::WHITE
    };
    painter.image(
        tex.id(),
        img_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        tint,
    );

    if locked {
        let band_h = (size.y * 0.25).clamp(18.0, 24.0);
        let band = Rect::from_center_size(
            rect.center(),
            EguiVec2::new(rect.width() - 4.0, band_h),
        );
        painter.rect_filled(
            band,
            Rounding::same(2.0),
            Color32::from_rgba_unmultiplied(12, 9, 10, 206),
        );
        let trim = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(200, 30, 40, 195));
        painter.line_segment([band.left_top(), band.right_top()], trim);
        painter.line_segment([band.left_bottom(), band.right_bottom()], trim);
        let fs = (band_h * 0.58).clamp(10.0, 13.0);
        draw_outlined_text(
            painter,
            band.center(),
            Align2::CENTER_CENTER,
            tr("LOCKED"),
            hud_font(fs),
            COLOR_CRIMSON,
            COLOR_INK,
            1.2,
        );
    }

    let stroke_col = if selected {
        COLOR_GOLD
    } else if locked {
        Color32::from_rgb(76, 62, 56)
    } else {
        COLOR_BORDER
    };
    painter.rect_stroke(rect, rounding, Stroke::new(1.8_f32, stroke_col));
}

const FONT_DISPLAY_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/LilitaOne-Regular.ttf");
const FONT_HUD_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/BarlowCondensed-Bold.ttf");
const FONT_NOTO_LATIN_CYR_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/NotoSans-Bold.ttf");
const FONT_NOTO_CJK_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/NotoSansSC-Bold.ttf");
const FONT_NOTO_DEVA_BYTES: &[u8] =
    include_bytes!("../../../../assets/fonts/NotoSansDevanagari-Bold.ttf");
const FONT_NOTO_ARABIC_BYTES: &[u8] =
    include_bytes!("../../../../assets/fonts/NotoSansArabic-Bold.ttf");

/// Returns all embedded font byte slices registered by [`apply_theme`] (used by glyph-coverage tests).
pub fn embedded_font_bytes() -> &'static [&'static [u8]] {
    &[
        FONT_DISPLAY_BYTES,
        FONT_HUD_BYTES,
        FONT_NOTO_LATIN_CYR_BYTES,
        FONT_NOTO_CJK_BYTES,
        FONT_NOTO_DEVA_BYTES,
        FONT_NOTO_ARABIC_BYTES,
    ]
}

/// Active tab on the Settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Graphics,
    AudioGame,
    Language,
}

fn settings_tab_id() -> egui::Id {
    egui::Id::new("settings_active_tab")
}

/// Pre-selects the tab shown when entering the Settings screen (used by CLI smoke tests).
pub fn set_initial_settings_tab(ctx: &egui::Context, tab: SettingsTab) {
    ctx.data_mut(|d| d.insert_temp(settings_tab_id(), tab));
}

/// Translatable keys for all 20 biome display names (`i18n::tests::every_language_is_complete` checks these).
/// A unit test in this module asserts exact parity with `engine_scene::BiomeId::all()`.
#[allow(dead_code)]
const BIOME_DISPLAY_KEYS: [&str; 20] = [
    tr_mark!("Whispering Forest"),
    tr_mark!("Cursed Graveyard"),
    tr_mark!("Snowy Wilderness"),
    tr_mark!("Scorched Desert"),
    tr_mark!("Abandoned Village"),
    tr_mark!("Dark Forest"),
    tr_mark!("Cossack Boss Arena"),
    tr_mark!("Autumn Timberland"),
    tr_mark!("Plague Mire"),
    tr_mark!("Frostbite Summit"),
    tr_mark!("Blood Moon Crypt"),
    tr_mark!("Red Canyon Outpost"),
    tr_mark!("Burning Hamlet"),
    tr_mark!("Emerald Glade"),
    tr_mark!("Frozen Catacombs"),
    tr_mark!("Obsidian Wastes"),
    tr_mark!("Foggy Logging Camp"),
    tr_mark!("Midnight Briar"),
    tr_mark!("Glacial Bastion"),
    tr_mark!("Hellfire Sanctum"),
];

/// Translatable keys for all graphics presets (parity-checked with `GraphicsPreset::ALL`).
#[allow(dead_code)]
const GRAPHICS_PRESET_KEYS: [&str; 5] = [
    tr_mark!("LOW"),
    tr_mark!("MEDIUM"),
    tr_mark!("HIGH"),
    tr_mark!("ULTRA"),
    tr_mark!("RTX ULTRA"),
];

// Modern Zombie Survival ("Quarantine Crimson & Ash") palette
pub const COLOR_INK: Color32 = Color32::from_rgb(10, 11, 14);
pub const COLOR_OBSIDIAN: Color32 = Color32::from_rgba_premultiplied(10, 12, 15, 232);
pub const COLOR_PLAQUE_BG: Color32 = Color32::from_rgb(17, 20, 25);
pub const COLOR_PLAQUE_ALT: Color32 = Color32::from_rgb(26, 30, 37);
pub const COLOR_GUNMETAL: Color32 = Color32::from_rgb(58, 64, 72);
pub const COLOR_BRASS: Color32 = Color32::from_rgb(223, 155, 44);
pub const COLOR_CRIMSON: Color32 = Color32::from_rgb(200, 30, 40);
pub const COLOR_CRIMSON_DARK: Color32 = Color32::from_rgb(112, 16, 24);
pub const COLOR_GOLD: Color32 = Color32::from_rgb(236, 178, 62);
pub const COLOR_IVORY: Color32 = Color32::from_rgb(236, 232, 224);
pub const COLOR_ARMOR_BLUE: Color32 = Color32::from_rgb(76, 168, 232);
pub const COLOR_CLOVER_GREEN: Color32 = Color32::from_rgb(78, 184, 104);
pub const COLOR_XP_CYAN: Color32 = Color32::from_rgb(64, 212, 235);
pub const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 232, 224);
pub const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(164, 160, 154);
pub const COLOR_BORDER: Color32 = Color32::from_rgb(58, 64, 72);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArcadeBtnStyle {
    PlayGreen,
    AmberGold,
    Crimson,
    Plaque,
    MutedLocked,
}

impl ArcadeBtnStyle {
    fn palette(self) -> (Color32, Color32, Color32, Color32) {
        // (surface_fill, border_accent, hover_fill, text_color)
        match self {
            ArcadeBtnStyle::PlayGreen => (
                Color32::from_rgba_unmultiplied(24, 62, 38, 236),
                COLOR_CLOVER_GREEN,
                Color32::from_rgba_unmultiplied(36, 86, 54, 245),
                COLOR_IVORY,
            ),
            ArcadeBtnStyle::AmberGold => (
                Color32::from_rgba_unmultiplied(54, 38, 16, 236),
                COLOR_BRASS,
                Color32::from_rgba_unmultiplied(78, 54, 22, 245),
                COLOR_IVORY,
            ),
            ArcadeBtnStyle::Crimson => (
                Color32::from_rgba_unmultiplied(154, 22, 30, 242),
                Color32::from_rgb(235, 68, 76),
                Color32::from_rgba_unmultiplied(192, 30, 40, 250),
                Color32::WHITE,
            ),
            ArcadeBtnStyle::Plaque => (
                Color32::from_rgba_unmultiplied(20, 24, 30, 232),
                COLOR_GUNMETAL,
                Color32::from_rgba_unmultiplied(34, 40, 49, 242),
                COLOR_IVORY,
            ),
            ArcadeBtnStyle::MutedLocked => (
                Color32::from_rgba_unmultiplied(18, 20, 24, 200),
                Color32::from_rgb(44, 48, 54),
                Color32::from_rgba_unmultiplied(18, 20, 24, 200),
                Color32::from_rgb(122, 120, 118),
            ),
        }
    }
}

fn display_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

fn hud_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// Per-frame telemetry displayed in the `F3` Debug Profiler window.
#[derive(Debug, Clone, Default)]
pub struct DebugHudStats {
    pub fps: f32,
    pub frame_time_ms: f32,
    pub entity_count: usize,
    pub enemy_count: usize,
    pub draw_calls: u32,
    pub triangle_count: u32,
    pub memory_mb: f64,
    pub gpu_name: String,
    pub gpu_backend: String,
}

/// High-level screen/run command requested by UI interaction.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UiCommand {
    #[default]
    None,
    StartNewRun,
    StartEndlessRun,
    ContinueRun,
    Resume,
    RestartRun,
    AbandonToMenu,
    Exit,
    HostOnlineRoom {
        player_name: String,
    },
    JoinOnlineRoom {
        room_code: String,
        player_name: String,
    },
    LeaveOnlineRoom,
    ToggleOnlineReady,
    StartOnlineMatch,
    UpdateOnlineLobbyConfig,
    ReturnToOnlineLobby,
    PickLevelUp(usize),
    RerollLevelUp,
    StartStoryChapter(usize),
    CutsceneNext,
    CutsceneSkip,
}

/// Persistent UI state for the Online Co-op P2P lobby.
#[derive(Debug, Clone)]
pub struct OnlineUiState {
    pub tab_join: bool,
    pub player_name: String,
    pub room_code_input: String,
    pub client_ready: bool,
    pub copied_feedback_timer: f32,
    pub last_error: Option<String>,
}

impl Default for OnlineUiState {
    fn default() -> Self {
        Self {
            tab_join: false,
            player_name: "Survivor".to_string(),
            room_code_input: String::new(),
            client_ready: false,
            copied_feedback_timer: 0.0,
            last_error: None,
        }
    }
}

/// Frame UI output returned by `draw_ui`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UiAction {
    pub command: UiCommand,
    pub play_click: bool,
    pub save_profile: bool,
    pub apply_settings: bool,
}

/// Installs self-hosted `Lilita One`, `Barlow Condensed Bold`, and multi-script SIL OFL Noto
/// fallback fonts covering all 10 supported UI languages, plus tactile theme colors.
pub fn apply_theme(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("lilita".to_owned(), FontData::from_static(FONT_DISPLAY_BYTES));
    fonts
        .font_data
        .insert("barlow".to_owned(), FontData::from_static(FONT_HUD_BYTES));
    fonts.font_data.insert(
        "noto_latin_cyr".to_owned(),
        FontData::from_static(FONT_NOTO_LATIN_CYR_BYTES),
    );
    fonts
        .font_data
        .insert("noto_cjk".to_owned(), FontData::from_static(FONT_NOTO_CJK_BYTES));
    fonts.font_data.insert(
        "noto_deva".to_owned(),
        FontData::from_static(FONT_NOTO_DEVA_BYTES),
    );
    fonts.font_data.insert(
        "noto_arabic".to_owned(),
        FontData::from_static(FONT_NOTO_ARABIC_BYTES),
    );

    let fallbacks = [
        "noto_latin_cyr",
        "noto_cjk",
        "noto_deva",
        "noto_arabic",
    ];
    let mut display_chain = vec!["lilita".to_owned(), "barlow".to_owned()];
    display_chain.extend(fallbacks.iter().map(|s| (*s).to_owned()));
    fonts
        .families
        .insert(FontFamily::Name("display".into()), display_chain);

    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, "barlow".to_owned());
    for (i, fb) in fallbacks.iter().enumerate() {
        prop.insert(1 + i, (*fb).to_owned());
    }

    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    for fb in fallbacks {
        mono.push(fb.to_owned());
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = EguiVec2::new(10.0, 8.0);
    style.spacing.button_padding = EguiVec2::new(14.0, 8.0);
    style.spacing.window_margin = Margin::same(16.0);

    let rounding = Rounding::same(6.0);
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = COLOR_PLAQUE_BG;
    visuals.panel_fill = COLOR_PLAQUE_BG;
    visuals.faint_bg_color = COLOR_PLAQUE_ALT;
    visuals.extreme_bg_color = Color32::from_rgb(18, 13, 12);
    visuals.window_rounding = Rounding::same(10.0);
    visuals.window_stroke = Stroke::new(2.0_f32, COLOR_BRASS);
    visuals.selection.bg_fill = COLOR_CRIMSON;
    visuals.selection.stroke = Stroke::new(1.5_f32, COLOR_GOLD);
    visuals.override_text_color = Some(COLOR_TEXT_PRIMARY);

    visuals.widgets.noninteractive.bg_fill = COLOR_PLAQUE_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.5_f32, COLOR_BORDER);
    visuals.widgets.noninteractive.rounding = rounding;

    visuals.widgets.inactive.bg_fill = COLOR_PLAQUE_ALT;
    visuals.widgets.inactive.weak_bg_fill = COLOR_PLAQUE_ALT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.5_f32, COLOR_BORDER);
    visuals.widgets.inactive.rounding = rounding;

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(74, 58, 50);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(74, 58, 50);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.8_f32, COLOR_GOLD);
    visuals.widgets.hovered.rounding = rounding;

    visuals.widgets.active.bg_fill = COLOR_CRIMSON;
    visuals.widgets.active.weak_bg_fill = COLOR_CRIMSON;
    visuals.widgets.active.bg_stroke = Stroke::new(1.8_f32, COLOR_GOLD);
    visuals.widgets.active.rounding = rounding;

    style.visuals = visuals;
    ctx.set_style(style);
}

fn plaque_frame() -> Frame {
    Frame::none()
        .fill(COLOR_OBSIDIAN)
        .stroke(Stroke::new(1.5_f32, COLOR_GUNMETAL))
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::same(18.0))
}

fn draw_plaque_inner_trim(ui: &Ui, accent: Color32) {
    let rect = ui.min_rect().expand(10.0);
    let corner = 12.0;
    let stroke = Stroke::new(1.5_f32, accent);
    let p = ui.painter();
    p.line_segment([rect.left_top(), rect.left_top() + EguiVec2::new(corner, 0.0)], stroke);
    p.line_segment([rect.left_top(), rect.left_top() + EguiVec2::new(0.0, corner)], stroke);
    p.line_segment([rect.right_bottom(), rect.right_bottom() - EguiVec2::new(corner, 0.0)], stroke);
    p.line_segment([rect.right_bottom(), rect.right_bottom() - EguiVec2::new(0.0, corner)], stroke);
}

fn chamfered_rect_points(rect: Rect, cut: f32) -> Vec<Pos2> {
    let c = cut.min(rect.width() * 0.25).min(rect.height() * 0.45);
    vec![
        Pos2::new(rect.left() + c, rect.top()),
        Pos2::new(rect.right(), rect.top()),
        Pos2::new(rect.right(), rect.bottom() - c),
        Pos2::new(rect.right() - c, rect.bottom()),
        Pos2::new(rect.left(), rect.bottom()),
        Pos2::new(rect.left(), rect.top() + c),
    ]
}

fn paint_chamfered_box(
    painter: &egui::Painter,
    rect: Rect,
    cut: f32,
    fill: Color32,
    stroke: Stroke,
) {
    let shadow_rect = rect.translate(EguiVec2::new(0.0, 3.0));
    painter.add(Shape::convex_polygon(
        chamfered_rect_points(shadow_rect, cut),
        Color32::from_rgba_unmultiplied(4, 5, 7, 175),
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        chamfered_rect_points(rect, cut),
        fill,
        stroke,
    ));
}

fn draw_outlined_text(
    painter: &egui::Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    font: FontId,
    fill: Color32,
    outline: Color32,
    outline_px: f32,
) {
    // Deep drop shadow
    painter.text(
        pos + EguiVec2::new(0.0, outline_px + 2.0),
        align,
        text,
        font.clone(),
        Color32::from_rgba_unmultiplied(10, 6, 5, 195),
    );
    // 8-direction thick ink outline
    let dirs = [
        (-1.0, 0.0),
        (1.0, 0.0),
        (0.0, -1.0),
        (0.0, 1.0),
        (-0.75, -0.75),
        (0.75, -0.75),
        (-0.75, 0.75),
        (0.75, 0.75),
    ];
    for (dx, dy) in dirs {
        painter.text(
            pos + EguiVec2::new(dx * outline_px, dy * outline_px),
            align,
            text,
            font.clone(),
            outline,
        );
    }
    painter.text(pos, align, text, font, fill);
}

fn draw_gold_coin_icon(painter: &egui::Painter, center: Pos2, r: f32) {
    painter.circle_filled(
        center + EguiVec2::new(0.0, 2.0),
        r + 1.5,
        Color32::from_rgba_unmultiplied(10, 6, 5, 170),
    );
    painter.circle_filled(center, r, COLOR_INK);
    painter.circle_filled(center, r - 2.0, COLOR_GOLD);
    painter.circle_stroke(
        center,
        r - 4.0,
        Stroke::new(1.4_f32, Color32::from_rgb(186, 122, 16)),
    );
    painter.circle_filled(
        center + EguiVec2::new(-r * 0.28, -r * 0.28),
        (r * 0.24).max(1.5),
        Color32::from_rgb(255, 246, 196),
    );
}

fn brighten(c: Color32, delta: i16) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (c.r() as i16 + delta).clamp(0, 255) as u8,
        (c.g() as i16 + delta).clamp(0, 255) as u8,
        (c.b() as i16 + delta).clamp(0, 255) as u8,
        c.a(),
    )
}

/// Scales `font_id.size` down proportionally so `text` fits within `max_width` (clamped at `min_size`).
fn fit_font_id(ui: &Ui, text: &str, mut font_id: FontId, max_width: f32, min_size: f32) -> FontId {
    if max_width <= 4.0 || text.is_empty() {
        return font_id;
    }
    let measured = ui
        .fonts(|f| f.layout_no_wrap(text.to_owned(), font_id.clone(), Color32::WHITE).size().x);
    if measured > max_width && measured > 1.0 {
        let scaled = font_id.size * (max_width / measured);
        font_id.size = scaled.clamp(min_size, font_id.size);
    }
    font_id
}

fn language_tile(
    ui: &mut Ui,
    native_name: &str,
    iso_code: &str,
    is_active: bool,
    width: f32,
    height: f32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(EguiVec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let pressed = response.is_pointer_button_down_on();
        let body_rect = rect.translate(EguiVec2::new(0.0, if pressed { 1.5 } else { 0.0 }));
        let (fill, border, name_col, badge_bg, badge_col) = if is_active {
            (
                if hovered {
                    Color32::from_rgb(38, 132, 62)
                } else {
                    Color32::from_rgb(28, 108, 48)
                },
                Color32::from_rgb(104, 232, 128),
                COLOR_IVORY,
                Color32::from_rgb(14, 52, 24),
                Color32::from_rgb(156, 250, 174),
            )
        } else {
            (
                if hovered {
                    Color32::from_rgb(40, 46, 56)
                } else {
                    Color32::from_rgb(22, 26, 33)
                },
                if hovered { COLOR_GOLD } else { COLOR_GUNMETAL },
                COLOR_IVORY,
                Color32::from_rgb(14, 17, 22),
                if hovered { COLOR_GOLD } else { COLOR_TEXT_MUTED },
            )
        };
        paint_chamfered_box(
            ui.painter(),
            body_rect,
            7.0,
            fill,
            Stroke::new(if hovered || is_active { 1.8_f32 } else { 1.2_f32 }, border),
        );

        let badge_rect = Rect::from_center_size(
            Pos2::new(body_rect.right() - 32.0, body_rect.center().y),
            EguiVec2::new(40.0, 24.0),
        );
        ui.painter().rect_filled(badge_rect, Rounding::same(4.0), badge_bg);
        ui.painter().rect_stroke(badge_rect, Rounding::same(4.0), Stroke::new(1.0_f32, border));
        ui.painter().text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            iso_code,
            hud_font(12.0),
            badge_col,
        );

        let max_name_w = (body_rect.width() - 80.0).max(40.0);
        let name_font = fit_font_id(ui, native_name, display_font(18.0), max_name_w, 12.0);
        ui.painter().text(
            Pos2::new(body_rect.left() + 18.0, body_rect.center().y),
            Align2::LEFT_CENTER,
            native_name,
            name_font,
            name_col,
        );
    }
    response.clicked()
}

fn arcade_button(ui: &mut Ui, label: &str, style: ArcadeBtnStyle, width: f32, height: f32) -> bool {
    let enabled = ui.is_enabled();
    let effective_style = if enabled {
        style
    } else {
        ArcadeBtnStyle::MutedLocked
    };
    let (fill, accent, hover_fill, text_col) = effective_style.palette();

    let (rect, response) = ui.allocate_exact_size(EguiVec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let pressed = enabled && response.is_pointer_button_down_on();
        let shift = if pressed { 1.5 } else { 0.0 };
        let body_rect = rect.translate(EguiVec2::new(0.0, shift));
        let cur_fill = if hovered { hover_fill } else { fill };
        let border_col = if hovered {
            if matches!(effective_style, ArcadeBtnStyle::Plaque) {
                COLOR_CRIMSON
            } else {
                brighten(accent, 30)
            }
        } else {
            accent
        };

        let cut = (height * 0.20).clamp(5.0, 9.0);
        paint_chamfered_box(
            ui.painter(),
            body_rect,
            cut,
            cur_fill,
            Stroke::new(if hovered { 1.8_f32 } else { 1.3_f32 }, border_col),
        );

        let font_size = (height * 0.44).clamp(13.5, 22.0);
        let fitted = fit_font_id(ui, label, display_font(font_size), (width - 14.0).max(16.0), 9.5);
        ui.painter().text(
            body_rect.center(),
            Align2::CENTER_CENTER,
            label,
            fitted,
            text_col,
        );
    }

    enabled && response.clicked()
}

fn survival_menu_button(
    ui: &mut Ui,
    title: &str,
    subtitle: &str,
    style: ArcadeBtnStyle,
    width: f32,
    height: f32,
) -> bool {
    let (fill, accent, hover_fill, text_col) = style.palette();
    let (rect, response) = ui.allocate_exact_size(EguiVec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let pressed = response.is_pointer_button_down_on();
        let body_rect = rect.translate(EguiVec2::new(if hovered { 3.0 } else { 0.0 }, if pressed { 1.5 } else { 0.0 }));
        let cur_fill = if hovered { hover_fill } else { fill };
        let border_col = if hovered {
            if matches!(style, ArcadeBtnStyle::Plaque) {
                COLOR_CRIMSON
            } else {
                brighten(accent, 28)
            }
        } else {
            accent
        };

        paint_chamfered_box(
            ui.painter(),
            body_rect,
            8.0,
            cur_fill,
            Stroke::new(if hovered { 1.8_f32 } else { 1.3_f32 }, border_col),
        );

        // Leading tactical diamond glyph
        let p = ui.painter();
        let d_cx = body_rect.left() + 18.0;
        let d_cy = body_rect.center().y;
        let d_r = 4.5;
        let diamond = vec![
            Pos2::new(d_cx, d_cy - d_r),
            Pos2::new(d_cx + d_r, d_cy),
            Pos2::new(d_cx, d_cy + d_r),
            Pos2::new(d_cx - d_r, d_cy),
        ];
        p.add(Shape::convex_polygon(diamond, border_col, Stroke::NONE));

        let title_y = if subtitle.is_empty() {
            body_rect.center().y
        } else {
            body_rect.center().y - 8.0
        };
        let max_txt_w = (width - 62.0).max(40.0);
        let title_font = fit_font_id(ui, title, display_font(20.0), max_txt_w, 11.0);
        p.text(
            Pos2::new(body_rect.left() + 34.0, title_y),
            Align2::LEFT_CENTER,
            title,
            title_font,
            text_col,
        );
        if !subtitle.is_empty() {
            let sub_font = fit_font_id(ui, subtitle, hud_font(12.5), max_txt_w, 9.5);
            p.text(
                Pos2::new(body_rect.left() + 34.0, body_rect.center().y + 10.0),
                Align2::LEFT_CENTER,
                subtitle,
                sub_font,
                if matches!(style, ArcadeBtnStyle::Crimson) {
                    Color32::from_rgb(245, 212, 212)
                } else {
                    COLOR_TEXT_MUTED
                },
            );
        }
        p.text(
            Pos2::new(body_rect.right() - 16.0, body_rect.center().y),
            Align2::RIGHT_CENTER,
            ">",
            display_font(18.0),
            if hovered { COLOR_IVORY } else { border_col },
        );
    }
    response.clicked()
}

fn survival_compact_tile(
    ui: &mut Ui,
    label: &str,
    badge: Option<&str>,
    accent: Color32,
    width: f32,
    height: f32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(EguiVec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let fill = if hovered {
            Color32::from_rgba_unmultiplied(32, 38, 46, 240)
        } else {
            Color32::from_rgba_unmultiplied(16, 19, 24, 224)
        };
        let border = if hovered { accent } else { COLOR_GUNMETAL };
        paint_chamfered_box(
            ui.painter(),
            rect,
            6.0,
            fill,
            Stroke::new(if hovered { 1.6_f32 } else { 1.1_f32 }, border),
        );

        let p = ui.painter();
        if let Some(b) = badge {
            let badge_w = ui
                .fonts(|f| f.layout_no_wrap(b.to_owned(), hud_font(12.0), accent).size().x)
                .min(width * 0.42);
            let max_lbl_w = (width - badge_w - 30.0).max(32.0);
            let lbl_font = fit_font_id(ui, label, display_font(14.5), max_lbl_w, 9.5);
            let badge_font = fit_font_id(ui, b, hud_font(12.0), width * 0.42, 9.0);
            p.text(
                Pos2::new(rect.left() + 12.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                lbl_font,
                COLOR_IVORY,
            );
            p.text(
                Pos2::new(rect.right() - 10.0, rect.center().y),
                Align2::RIGHT_CENTER,
                b,
                badge_font,
                accent,
            );
        } else {
            let lbl_font = fit_font_id(ui, label, display_font(14.5), (width - 18.0).max(32.0), 9.5);
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                lbl_font,
                COLOR_IVORY,
            );
        }
    }
    response.clicked()
}

/// Renders the active UI screen, HUD, radar minimap, and optional F3 debug profiler.
pub fn draw_ui(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    config: &mut EngineConfig,
    debug_stats: &DebugHudStats,
    show_debug: &mut bool,
    online_ui: &mut OnlineUiState,
    net_status: &NetStatus,
    cutscene_frame: Option<(egui::TextureId, [f32; 2])>,
    voice_playing: bool,
    zone_screen_pos: Option<([f32; 2], bool)>,
    menu_lightning: (f32, u32),
) -> UiAction {
    set_language(config.language);
    let mut action = UiAction::default();
    let return_screen_id = egui::Id::new("settings_return_screen");

    match sim.screen {
        GameScreen::MainMenu => {
            draw_main_menu(ctx, sim, menu_lightning, &mut action);
        }
        GameScreen::StorySelect => {
            draw_story_select(ctx, sim, &mut action);
        }
        GameScreen::Cutscene => {
            draw_cutscene_overlay(ctx, sim, &mut action, cutscene_frame, voice_playing);
        }
        GameScreen::OnlineLobby => {
            draw_online_lobby(ctx, sim, online_ui, net_status, &mut action);
        }
        GameScreen::CharacterSelect => {
            draw_character_select(ctx, sim, &mut action);
        }
        GameScreen::WeaponSelect => {
            draw_weapon_select(ctx, sim, &mut action);
        }
        GameScreen::BiomeSelect => {
            draw_biome_select(ctx, sim, &mut action);
        }
        GameScreen::Shop => {
            draw_shop(ctx, sim, &mut action);
        }
        GameScreen::Challenges => {
            draw_challenges_screen(ctx, sim, &mut action);
        }
        GameScreen::Settings => {
            let return_to = ctx
                .data(|d| d.get_temp::<GameScreen>(return_screen_id))
                .unwrap_or(GameScreen::MainMenu);
            draw_settings(ctx, sim, config, debug_stats, return_to, &mut action);
        }
        GameScreen::Credits => {
            draw_credits(ctx, sim, &mut action);
        }
        GameScreen::Playing => {
            draw_playing_hud(ctx, sim, net_status, zone_screen_pos, &mut action);
        }
        GameScreen::LevelUp => {
            draw_playing_hud(ctx, sim, net_status, None, &mut action);
            draw_level_up_modal(ctx, sim, &mut action);
        }
        GameScreen::Paused => {
            draw_playing_hud(ctx, sim, net_status, None, &mut action);
            draw_paused_modal(ctx, sim, return_screen_id, &mut action);
        }
        GameScreen::MissionVictory => {
            draw_playing_hud(ctx, sim, net_status, None, &mut action);
            draw_end_screen(ctx, sim, net_status, true, &mut action);
        }
        GameScreen::GameOver => {
            draw_playing_hud(ctx, sim, net_status, None, &mut action);
            draw_end_screen(ctx, sim, net_status, false, &mut action);
        }
    }

    if config.show_fps {
        draw_fps_counter(ctx, debug_stats);
    }

    if *show_debug {
        draw_debug_profiler(ctx, debug_stats, show_debug);
    }

    action
}

fn draw_main_menu(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    menu_lightning: (f32, u32),
    action: &mut UiAction,
) {
    let settings_return_id = egui::Id::new("settings_return_screen");
    ctx.data_mut(|d| d.insert_temp(settings_return_id, GameScreen::MainMenu));

    let screen_rect = ctx.screen_rect();
    let has_progress =
        sim.progression().total_kills > 0 || !sim.progression().completed_biomes.is_empty();

    // 0. Stormy rain streaks, lightning sky bolt/flash, and left-side smoked dark scrim
    let bg_painter = ctx.layer_painter(egui::LayerId::background());
    let (lightning_flash, strike_count) = menu_lightning;
    let t_ui = ctx.input(|i| i.time as f32);

    if lightning_flash > 0.01 {
        let bolt_alpha = lightning_flash.powf(0.85);
        bg_painter.rect_filled(
            screen_rect,
            Rounding::ZERO,
            Color32::from_rgba_unmultiplied(175, 210, 255, (36.0 * bolt_alpha) as u8),
        );

        let anchor_frac = 0.68 + ((strike_count.wrapping_mul(37) % 20) as f32) * 0.01;
        let bx0 = screen_rect.left() + screen_rect.width() * anchor_frac;
        let by0 = screen_rect.top();
        let top_h = screen_rect.height() * 0.34;
        let segs: [(f32, f32); 7] = [
            (0.0, 0.0),
            (-18.0, 0.16),
            (14.0, 0.33),
            (-26.0, 0.51),
            (10.0, 0.69),
            (-14.0, 0.85),
            (6.0, 1.0),
        ];
        let dir_flip = if strike_count % 2 == 0 { 1.0 } else { -1.0 };
        let pts: Vec<Pos2> = segs
            .iter()
            .map(|&(dx, fy)| Pos2::new(bx0 + dx * dir_flip, by0 + fy * top_h))
            .collect();
        let glow_col =
            Color32::from_rgba_unmultiplied(135, 185, 255, (110.0 * bolt_alpha) as u8);
        let halo_col =
            Color32::from_rgba_unmultiplied(205, 232, 255, (185.0 * bolt_alpha) as u8);
        let core_col =
            Color32::from_rgba_unmultiplied(255, 255, 255, (245.0 * bolt_alpha) as u8);

        for win in pts.windows(2) {
            bg_painter.line_segment([win[0], win[1]], Stroke::new(11.0_f32, glow_col));
            bg_painter.line_segment([win[0], win[1]], Stroke::new(4.5_f32, halo_col));
            bg_painter.line_segment([win[0], win[1]], Stroke::new(1.8_f32, core_col));
        }

        // Two smaller side fork branches
        let branch1 = [
            pts[2],
            pts[2] + EguiVec2::new(26.0 * dir_flip, 28.0),
            pts[2] + EguiVec2::new(44.0 * dir_flip, 62.0),
        ];
        let branch2 = [
            pts[4],
            pts[4] + EguiVec2::new(-32.0 * dir_flip, 24.0),
            pts[4] + EguiVec2::new(-48.0 * dir_flip, 52.0),
        ];
        for br in [branch1, branch2] {
            for win in br.windows(2) {
                bg_painter.line_segment([win[0], win[1]], Stroke::new(4.0_f32, glow_col));
                bg_painter.line_segment([win[0], win[1]], Stroke::new(1.3_f32, core_col));
            }
        }
    }

    let rain_alpha = (56.0 + 54.0 * lightning_flash).clamp(0.0, 255.0) as u8;
    let rain_col = Color32::from_rgba_unmultiplied(195, 222, 248, rain_alpha);
    let y_cycle = screen_rect.height() + 160.0;
    for idx in 0..105 {
        let seed_x = ((idx as f32 * 0.618_034) % 1.0) * (screen_rect.width() + 200.0) - 100.0;
        let speed = 580.0 + (idx % 6) as f32 * 75.0;
        let y0 = (((idx as f32 * 91.7) + t_ui * speed) % y_cycle) - 80.0;
        let x0 = seed_x + (y0 * 0.15);
        let len = 48.0 + (idx % 4) as f32 * 14.0;
        bg_painter.line_segment(
            [Pos2::new(x0, y0), Pos2::new(x0 - len * 0.16, y0 + len)],
            Stroke::new(if idx % 3 == 0 { 1.5_f32 } else { 1.0_f32 }, rain_col),
        );
    }

    let scrim_w = (screen_rect.width() * 0.46).clamp(380.0, 620.0);
    let slices = 32;
    for i in 0..slices {
        let t0 = i as f32 / slices as f32;
        let t1 = (i + 1) as f32 / slices as f32;
        let alpha = ((1.0 - t0).powf(1.5) * 212.0) as u8;
        let x0 = screen_rect.left() + scrim_w * t0;
        let x1 = screen_rect.left() + scrim_w * t1 + 0.5;
        bg_painter.rect_filled(
            Rect::from_min_max(Pos2::new(x0, screen_rect.top()), Pos2::new(x1, screen_rect.bottom())),
            Rounding::ZERO,
            Color32::from_rgba_unmultiplied(8, 10, 13, alpha),
        );
    }

    // 1. Left Tactical Command Column: Brand Lockup + Deploy Modes + 2x3 Loadout Grid
    egui::Area::new(egui::Id::new("menu_command_column"))
        .anchor(Align2::LEFT_TOP, EguiVec2::new(28.0, 24.0))
        .show(ctx, |ui| {
            ui.set_width(336.0);

            // Brand Title Lockup (no eyebrow above heading; bold survival typography)
            let (title_rect, _) = ui.allocate_exact_size(EguiVec2::new(336.0, 88.0), Sense::hover());
            let tp = ui.painter();
            tp.text(
                Pos2::new(title_rect.left() + 2.0, title_rect.top() + 30.0),
                Align2::LEFT_CENTER,
                "MINIGORE 2",
                display_font(54.0),
                Color32::from_rgba_unmultiplied(4, 5, 7, 210),
            );
            tp.text(
                Pos2::new(title_rect.left(), title_rect.top() + 27.0),
                Align2::LEFT_CENTER,
                "MINIGORE 2",
                display_font(54.0),
                COLOR_IVORY,
            );
            tp.line_segment(
                [
                    Pos2::new(title_rect.left(), title_rect.top() + 56.0),
                    Pos2::new(title_rect.left() + 230.0, title_rect.top() + 56.0),
                ],
                Stroke::new(2.0_f32, COLOR_CRIMSON),
            );
            tp.text(
                Pos2::new(title_rect.left() + 2.0, title_rect.top() + 73.0),
                Align2::LEFT_CENTER,
                tr("ZOMBIES REMASTERED"),
                hud_font(15.5),
                COLOR_TEXT_MUTED,
            );

            ui.add_space(10.0);

            // Primary Deploy Modes (1 dominant Crimson CTA + distinct secondary options)
            if survival_menu_button(
                ui,
                tr("CAMPAIGN"),
                tr(sim.selected_biome.display_name()),
                ArcadeBtnStyle::Crimson,
                332.0,
                56.0,
            ) {
                action.command = UiCommand::StartNewRun;
                action.play_click = true;
            }
            ui.add_space(4.0);

            if has_progress {
                if survival_menu_button(
                    ui,
                    tr("CONTINUE"),
                    tr("Resume Campaign"),
                    ArcadeBtnStyle::PlayGreen,
                    332.0,
                    50.0,
                ) {
                    action.command = UiCommand::ContinueRun;
                    action.play_click = true;
                }
                ui.add_space(4.0);
            }

            if survival_menu_button(
                ui,
                tr("STORY MODE"),
                tr("7 Chapters"),
                ArcadeBtnStyle::AmberGold,
                332.0,
                50.0,
            ) {
                sim.screen = GameScreen::StorySelect;
                action.play_click = true;
            }
            ui.add_space(4.0);

            if survival_menu_button(
                ui,
                tr("ENDLESS"),
                tr("Endless Waves"),
                ArcadeBtnStyle::Plaque,
                332.0,
                48.0,
            ) {
                action.command = UiCommand::StartEndlessRun;
                action.play_click = true;
            }
            ui.add_space(4.0);

            if survival_menu_button(
                ui,
                tr("ONLINE CO-OP"),
                tr("2-4 Players"),
                ArcadeBtnStyle::Plaque,
                332.0,
                48.0,
            ) {
                sim.screen = GameScreen::OnlineLobby;
                action.play_click = true;
            }

            ui.add_space(10.0);
            let (sep_rect, _) = ui.allocate_exact_size(EguiVec2::new(332.0, 14.0), Sense::hover());
            ui.painter().line_segment(
                [
                    Pos2::new(sep_rect.left(), sep_rect.center().y),
                    Pos2::new(sep_rect.right(), sep_rect.center().y),
                ],
                Stroke::new(1.0_f32, COLOR_GUNMETAL),
            );
            ui.add_space(4.0);

            // 2x3 Compact Tactical Armory Grid
            let tile_w = 161.0;
            let tile_h = 38.0;
            ui.horizontal(|ui| {
                if survival_compact_tile(
                    ui,
                    tr("HEROES"),
                    Some("26"),
                    Color32::from_rgb(240, 86, 94),
                    tile_w,
                    tile_h,
                ) {
                    sim.preview_character = sim.selected_character;
                    sim.preview_beast_form = false;
                    sim.screen = GameScreen::CharacterSelect;
                    action.play_click = true;
                }
                ui.add_space(6.0);
                if survival_compact_tile(ui, tr("WEAPONS"), Some("15"), COLOR_GOLD, tile_w, tile_h) {
                    sim.screen = GameScreen::WeaponSelect;
                    action.play_click = true;
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if survival_compact_tile(ui, tr("STAGES"), Some("20"), COLOR_XP_CYAN, tile_w, tile_h) {
                    sim.screen = GameScreen::BiomeSelect;
                    action.play_click = true;
                }
                ui.add_space(6.0);
                if survival_compact_tile(ui, tr("SHOP"), Some(tr("UPGRADE")), COLOR_BRASS, tile_w, tile_h) {
                    sim.screen = GameScreen::Shop;
                    action.play_click = true;
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if survival_compact_tile(ui, tr("CHALLENGES"), None, COLOR_CLOVER_GREEN, tile_w, tile_h) {
                    sim.screen = GameScreen::Challenges;
                    action.play_click = true;
                }
                ui.add_space(6.0);
                if survival_compact_tile(ui, tr("SETTINGS"), None, COLOR_IVORY, tile_w, tile_h) {
                    sim.screen = GameScreen::Settings;
                    action.play_click = true;
                }
            });
        });

    // 2. Top-Right Utility Strip: Gold Balance + Exit
    egui::Area::new(egui::Id::new("menu_top_right_strip"))
        .anchor(Align2::RIGHT_TOP, EguiVec2::new(-24.0, 22.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (coin_rect, _) =
                    ui.allocate_exact_size(EguiVec2::new(138.0, 40.0), Sense::hover());
                let p = ui.painter();
                paint_chamfered_box(
                    p,
                    coin_rect,
                    6.0,
                    COLOR_OBSIDIAN,
                    Stroke::new(1.3_f32, COLOR_GUNMETAL),
                );
                draw_gold_coin_icon(
                    p,
                    Pos2::new(coin_rect.left() + 22.0, coin_rect.center().y),
                    11.0,
                );
                p.text(
                    Pos2::new(coin_rect.left() + 42.0, coin_rect.center().y),
                    Align2::LEFT_CENTER,
                    &format!("{} G", sim.progression().gold),
                    display_font(20.0),
                    COLOR_GOLD,
                );

                ui.add_space(6.0);
                if arcade_button(ui, tr("EXIT"), ArcadeBtnStyle::Plaque, 84.0, 40.0) {
                    action.command = UiCommand::Exit;
                    action.play_click = true;
                }
            });
        });

    // 3. Bottom-Right Active Survivor Loadout Card (positioned cleanly above FPS counter)
    egui::Area::new(egui::Id::new("menu_survivor_dossier"))
        .anchor(Align2::RIGHT_BOTTOM, EguiVec2::new(-24.0, -56.0))
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(EguiVec2::new(340.0, 74.0), Sense::click());
            let hovered = resp.hovered();
            let p = ui.painter();
            paint_chamfered_box(
                p,
                rect,
                8.0,
                if hovered {
                    Color32::from_rgba_unmultiplied(24, 28, 35, 240)
                } else {
                    COLOR_OBSIDIAN
                },
                Stroke::new(
                    if hovered { 1.6_f32 } else { 1.2_f32 },
                    if hovered { COLOR_CRIMSON } else { COLOR_GUNMETAL },
                ),
            );
            let dossier_title = crate::i18n::shape_for_display(&format!(
                "{}  ·  {}",
                tr_raw_upper(sim.selected_character.display_name()),
                tr_raw_upper(sim.selected_weapon.display_name()),
            ));
            let heroes_cta = format!("{} >", tr("HEROES"));
            let cta_w = ui
                .fonts(|f| f.layout_no_wrap(heroes_cta.clone(), hud_font(12.0), COLOR_TEXT_MUTED).size().x)
                .min(110.0);
            let title_font = fit_font_id(ui, &dossier_title, display_font(17.0), rect.width() - cta_w - 36.0, 10.5);
            p.text(
                Pos2::new(rect.left() + 14.0, rect.top() + 22.0),
                Align2::LEFT_CENTER,
                &dossier_title,
                title_font,
                COLOR_IVORY,
            );
            let dossier_sub = tr_fmt(
                "{}  ·  {} KILLS  ·  WAVE {}",
                &[
                    &tr_raw(sim.selected_biome.display_name()),
                    &sim.progression().total_kills,
                    &sim.progression().highest_wave.max(1),
                ],
            );
            let sub_font = fit_font_id(ui, &dossier_sub, hud_font(13.0), rect.width() - 28.0, 9.5);
            p.text(
                Pos2::new(rect.left() + 14.0, rect.top() + 48.0),
                Align2::LEFT_CENTER,
                &dossier_sub,
                sub_font,
                COLOR_GOLD,
            );
            p.text(
                Pos2::new(rect.right() - 14.0, rect.top() + 22.0),
                Align2::RIGHT_CENTER,
                &heroes_cta,
                fit_font_id(ui, &heroes_cta, hud_font(12.0), 110.0, 9.5),
                if hovered { COLOR_CRIMSON } else { COLOR_TEXT_MUTED },
            );
            if resp.clicked() {
                sim.preview_character = sim.selected_character;
                sim.preview_beast_form = false;
                sim.screen = GameScreen::CharacterSelect;
                action.play_click = true;
            }
        });
}

fn cycle_hero(sim: &mut GameSimulation, delta: isize) {
    let all = CharacterId::all();
    let cur = all
        .iter()
        .position(|&c| c == sim.selected_character)
        .unwrap_or(0) as isize;
    let next = (cur + delta).rem_euclid(all.len() as isize) as usize;
    sim.selected_character = all[next];
}

fn cycle_weapon(sim: &mut GameSimulation, delta: isize) {
    let all = WeaponId::all();
    let cur = all
        .iter()
        .position(|&w| w == sim.selected_weapon)
        .unwrap_or(0) as isize;
    let next = (cur + delta).rem_euclid(all.len() as isize) as usize;
    sim.selected_weapon = all[next];
}

fn cycle_biome(sim: &mut GameSimulation, delta: isize) {
    let unlocked = sim.progression().unlocked_biomes();
    if unlocked.is_empty() {
        sim.selected_biome = BiomeId::Forest;
        return;
    }
    let cur = unlocked
        .iter()
        .position(|&b| b == sim.selected_biome)
        .unwrap_or(0) as isize;
    let next = (cur + delta).rem_euclid(unlocked.len() as isize) as usize;
    sim.selected_biome = unlocked[next];
}

fn draw_online_lobby(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    online_ui: &mut OnlineUiState,
    net_status: &NetStatus,
    action: &mut UiAction,
) {
    let thumbs = UiThumbnails::get(ctx);
    if !sim.progression().is_biome_unlocked(sim.selected_biome) {
        sim.selected_biome = sim.progression().highest_unlocked_biome();
    }
    egui::Area::new(egui::Id::new("online_lobby_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(720.0);
                ui.set_max_width(740.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("ONLINE CO-OP  (P2P · 2-4 PLAYERS)"))
                            .font(display_font(28.0))
                            .color(COLOR_GOLD),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let role_label = match net_status.role {
                            NetRole::Offline => tr("OFFLINE").to_string(),
                            NetRole::Host => {
                                tr_fmt("HOST · {}P", &[&net_status.lobby.players.len().max(1)])
                            }
                            NetRole::Client => tr_fmt("CLIENT · {} ms", &[&net_status.ping_ms]),
                        };
                        ui.label(
                            RichText::new(role_label)
                                .font(display_font(18.0))
                                .color(if net_status.connected {
                                    COLOR_CLOVER_GREEN
                                } else {
                                    COLOR_TEXT_MUTED
                                }),
                        );
                    });
                });
                ui.separator();

                let mut config_dirty = false;

                // Loadout selectors shared across Host / Client / Offline
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("HERO:")).color(COLOR_TEXT_MUTED));
                    draw_thumb_box(
                        ui,
                        thumbs.hero(sim.selected_character),
                        EguiVec2::splat(34.0),
                        true,
                        !sim.progression().is_character_unlocked(sim.selected_character),
                    );
                    if arcade_button(ui, "<", ArcadeBtnStyle::Plaque, 34.0, 32.0) {
                        cycle_hero(sim, -1);
                        config_dirty = true;
                        action.play_click = true;
                    }
                    ui.label(
                        RichText::new(tr_upper(sim.selected_character.display_name()))
                            .font(hud_font(17.0))
                            .color(COLOR_IVORY),
                    );
                    if arcade_button(ui, ">", ArcadeBtnStyle::Plaque, 34.0, 32.0) {
                        cycle_hero(sim, 1);
                        config_dirty = true;
                        action.play_click = true;
                    }

                    ui.add_space(14.0);
                    ui.label(RichText::new(tr("WEAPON:")).color(COLOR_TEXT_MUTED));
                    draw_thumb_box(
                        ui,
                        thumbs.weapon(sim.selected_weapon),
                        EguiVec2::splat(34.0),
                        true,
                        !sim.progression().is_weapon_unlocked(sim.selected_weapon),
                    );
                    if arcade_button(ui, "<", ArcadeBtnStyle::Plaque, 34.0, 32.0) {
                        cycle_weapon(sim, -1);
                        config_dirty = true;
                        action.play_click = true;
                    }
                    ui.label(
                        RichText::new(tr_upper(sim.selected_weapon.display_name()))
                            .font(hud_font(17.0))
                            .color(COLOR_GOLD),
                    );
                    if arcade_button(ui, ">", ArcadeBtnStyle::Plaque, 34.0, 32.0) {
                        cycle_weapon(sim, 1);
                        config_dirty = true;
                        action.play_click = true;
                    }
                });

                ui.add_space(6.0);

                if net_status.role == NetRole::Offline {
                    ui.horizontal(|ui| {
                        let host_style = if !online_ui.tab_join {
                            ArcadeBtnStyle::AmberGold
                        } else {
                            ArcadeBtnStyle::Plaque
                        };
                        let join_style = if online_ui.tab_join {
                            ArcadeBtnStyle::AmberGold
                        } else {
                            ArcadeBtnStyle::Plaque
                        };
                        if arcade_button(ui, tr("HOST ROOM"), host_style, 180.0, 38.0) {
                            online_ui.tab_join = false;
                            online_ui.last_error = None;
                            action.play_click = true;
                        }
                        if arcade_button(ui, tr("JOIN ROOM"), join_style, 180.0, 38.0) {
                            online_ui.tab_join = true;
                            online_ui.last_error = None;
                            action.play_click = true;
                        }
                    });

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr("PLAYER NAME:")).color(COLOR_TEXT_MUTED));
                        ui.add(
                            egui::TextEdit::singleline(&mut online_ui.player_name)
                                .desired_width(220.0)
                                .char_limit(18),
                        );
                    });

                    if !online_ui.tab_join {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tr("MODE:")).color(COLOR_TEXT_MUTED));
                            let camp_style = if sim.game_mode == GameMode::Campaign {
                                ArcadeBtnStyle::PlayGreen
                            } else {
                                ArcadeBtnStyle::Plaque
                            };
                            let endl_style = if sim.game_mode == GameMode::Endless {
                                ArcadeBtnStyle::Crimson
                            } else {
                                ArcadeBtnStyle::Plaque
                            };
                            if arcade_button(ui, tr("CAMPAIGN"), camp_style, 130.0, 34.0) {
                                sim.game_mode = GameMode::Campaign;
                                action.play_click = true;
                            }
                            if arcade_button(ui, tr("ENDLESS"), endl_style, 130.0, 34.0) {
                                sim.game_mode = GameMode::Endless;
                                action.play_click = true;
                            }

                            ui.add_space(12.0);
                            ui.label(RichText::new(tr("STAGE:")).color(COLOR_TEXT_MUTED));
                            if arcade_button(ui, "<", ArcadeBtnStyle::Plaque, 34.0, 34.0) {
                                cycle_biome(sim, -1);
                                action.play_click = true;
                            }
                            ui.label(
                                RichText::new(tr_upper(sim.selected_biome.display_name()))
                                    .font(hud_font(16.0))
                                    .color(COLOR_IVORY),
                            );
                            if arcade_button(ui, ">", ArcadeBtnStyle::Plaque, 34.0, 34.0) {
                                cycle_biome(sim, 1);
                                action.play_click = true;
                            }
                        });

                        ui.add_space(10.0);
                        if arcade_button(ui, tr("CREATE P2P ROOM"), ArcadeBtnStyle::PlayGreen, 260.0, 44.0)
                        {
                            let clean_name = if online_ui.player_name.trim().is_empty() {
                                "Host".to_string()
                            } else {
                                online_ui.player_name.trim().to_string()
                            };
                            online_ui.last_error = None;
                            action.command = UiCommand::HostOnlineRoom {
                                player_name: clean_name,
                            };
                            action.play_click = true;
                        }
                    } else {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("ROOM CODE:")).color(COLOR_TEXT_MUTED),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut online_ui.room_code_input)
                                    .desired_width(240.0)
                                    .font(egui::FontId::monospace(18.0))
                                    .hint_text(tr("5-char code (e.g. K7M9P)")),
                            );
                        });
                        ui.add_space(10.0);
                        if arcade_button(ui, tr("JOIN ROOM"), ArcadeBtnStyle::PlayGreen, 220.0, 44.0) {
                            let clean_name = if online_ui.player_name.trim().is_empty() {
                                "Survivor".to_string()
                            } else {
                                online_ui.player_name.trim().to_string()
                            };
                            online_ui.last_error = None;
                            action.command = UiCommand::JoinOnlineRoom {
                                room_code: online_ui.room_code_input.trim().to_string(),
                                player_name: clean_name,
                            };
                            action.play_click = true;
                        }
                    }
                } else {
                    // Connected Lobby (Host or Client)
                    let mut code_display = net_status.room_code.clone();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr("ROOM CODE:")).color(COLOR_GOLD));
                        ui.add(
                            egui::TextEdit::singleline(&mut code_display)
                                .desired_width(170.0)
                                .font(egui::FontId::monospace(20.0))
                                .interactive(true),
                        );
                        let copy_label = if online_ui.copied_feedback_timer > 0.0 {
                            tr("COPIED!")
                        } else {
                            tr("COPY CODE")
                        };
                        let copy_style = if online_ui.copied_feedback_timer > 0.0 {
                            ArcadeBtnStyle::PlayGreen
                        } else {
                            ArcadeBtnStyle::AmberGold
                        };
                        if arcade_button(ui, copy_label, copy_style, 130.0, 34.0)
                            && !net_status.room_code.is_empty()
                        {
                            ui.output_mut(|o| o.copied_text = net_status.room_code.clone());
                            online_ui.copied_feedback_timer = 2.0;
                            action.play_click = true;
                        }
                    });

                    ui.add_space(6.0);
                    if net_status.role == NetRole::Host {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tr("MODE:")).color(COLOR_TEXT_MUTED));
                            let camp_style = if sim.game_mode == GameMode::Campaign {
                                ArcadeBtnStyle::PlayGreen
                            } else {
                                ArcadeBtnStyle::Plaque
                            };
                            let endl_style = if sim.game_mode == GameMode::Endless {
                                ArcadeBtnStyle::Crimson
                            } else {
                                ArcadeBtnStyle::Plaque
                            };
                            if arcade_button(ui, tr("CAMPAIGN"), camp_style, 128.0, 34.0) {
                                sim.game_mode = GameMode::Campaign;
                                config_dirty = true;
                                action.play_click = true;
                            }
                            if arcade_button(ui, tr("ENDLESS"), endl_style, 128.0, 34.0) {
                                sim.game_mode = GameMode::Endless;
                                config_dirty = true;
                                action.play_click = true;
                            }
                            ui.add_space(12.0);
                            ui.label(RichText::new(tr("STAGE:")).color(COLOR_TEXT_MUTED));
                            if arcade_button(ui, "<", ArcadeBtnStyle::Plaque, 34.0, 34.0) {
                                cycle_biome(sim, -1);
                                config_dirty = true;
                                action.play_click = true;
                            }
                            ui.label(
                                RichText::new(tr_upper(sim.selected_biome.display_name()))
                                    .font(hud_font(16.0))
                                    .color(COLOR_IVORY),
                            );
                            if arcade_button(ui, ">", ArcadeBtnStyle::Plaque, 34.0, 34.0) {
                                cycle_biome(sim, 1);
                                config_dirty = true;
                                action.play_click = true;
                            }
                        });
                    } else {
                        let mode_str = match net_status.lobby.mode {
                            NetMode::Campaign => tr_raw("CAMPAIGN"),
                            NetMode::Endless => tr_raw("ENDLESS"),
                        };
                        let stage_str = biome_from_idx(net_status.lobby.biome_idx)
                            .map(|b| tr_raw(b.display_name()))
                            .unwrap_or_else(|| tr_raw("Whispering Forest"));
                        ui.label(
                            RichText::new(tr_fmt("HOST SETTINGS: {}  ·  {}", &[&mode_str, &stage_str]))
                                .font(hud_font(16.0))
                                .color(COLOR_IVORY),
                        );
                    }

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr("SQUAD (2-4 PLAYERS)"))
                            .font(hud_font(13.0))
                            .color(COLOR_TEXT_MUTED),
                    );

                    Frame::none()
                        .fill(COLOR_PLAQUE_ALT)
                        .stroke(Stroke::new(1.5_f32, COLOR_BORDER))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.set_min_width(680.0);
                            for slot_idx in 0..4 {
                                if let Some(lp) = net_status.lobby.players.get(slot_idx) {
                                    let hero_name = character_from_idx(lp.hero_idx)
                                        .map(|c| tr_raw(c.display_name()))
                                        .unwrap_or_else(|| tr_raw("John Gore"));
                                    let wpn_name = weapon_from_idx(lp.weapon_idx)
                                        .map(|w| tr_raw(w.display_name()))
                                        .unwrap_or_else(|| tr_raw("Dual Pistol"));
                                    let tag = if lp.peer_id == 0 {
                                        tr("HOST").to_string()
                                    } else if lp.ready {
                                        tr_fmt("READY · {} ms", &[&lp.ping_ms])
                                    } else {
                                        tr_fmt("WAITING · {} ms", &[&lp.ping_ms])
                                    };
                                    let tag_col = if lp.peer_id == 0 || lp.ready {
                                        COLOR_CLOVER_GREEN
                                    } else {
                                        COLOR_GOLD
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(crate::i18n::shape_for_display(&format!(
                                                "P{}  {}  —  {}  ·  {}",
                                                slot_idx + 1,
                                                lp.name,
                                                hero_name,
                                                wpn_name
                                            )))
                                            .color(COLOR_IVORY),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(RichText::new(tag).color(tag_col));
                                            },
                                        );
                                    });
                                } else {
                                    ui.label(
                                        RichText::new(tr_fmt(
                                            "P{}  —  Open Co-op Slot (share room code)",
                                            &[&(slot_idx + 1)],
                                        ))
                                        .color(COLOR_TEXT_MUTED),
                                    );
                                }
                            }
                        });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if net_status.role == NetRole::Host {
                            if arcade_button(
                                ui,
                                tr("START CO-OP"),
                                ArcadeBtnStyle::PlayGreen,
                                200.0,
                                44.0,
                            ) {
                                action.command = UiCommand::StartOnlineMatch;
                                action.play_click = true;
                            }
                        } else {
                            let label = if online_ui.client_ready {
                                tr("UNREADY")
                            } else {
                                tr("READY UP")
                            };
                            let st = if online_ui.client_ready {
                                ArcadeBtnStyle::AmberGold
                            } else {
                                ArcadeBtnStyle::PlayGreen
                            };
                            if arcade_button(ui, label, st, 190.0, 44.0) {
                                action.command = UiCommand::ToggleOnlineReady;
                                action.play_click = true;
                            }
                        }
                        if arcade_button(ui, tr("LEAVE ROOM"), ArcadeBtnStyle::Crimson, 160.0, 44.0) {
                            action.command = UiCommand::LeaveOnlineRoom;
                            action.play_click = true;
                        }
                    });
                }

                if config_dirty && net_status.role != NetRole::Offline && matches!(action.command, UiCommand::None) {
                    action.command = UiCommand::UpdateOnlineLobbyConfig;
                }

                ui.add_space(6.0);
                ui.label(RichText::new(&net_status.status_text).color(COLOR_TEXT_MUTED));
                if let Some(err) = online_ui.last_error.as_ref().or(net_status.error.as_ref()) {
                    ui.label(RichText::new(tr_fmt("Error: {}", &[err])).color(COLOR_CRIMSON));
                }

                ui.add_space(8.0);
                if arcade_button(ui, tr("BACK TO MENU"), ArcadeBtnStyle::Plaque, 180.0, 38.0) {
                    if net_status.role != NetRole::Offline {
                        action.command = UiCommand::AbandonToMenu;
                    } else {
                        sim.screen = GameScreen::MainMenu;
                    }
                    action.play_click = true;
                }

                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_screen_header(ui: &mut Ui, title: &str, gold: u32) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .font(display_font(30.0))
                .color(COLOR_GOLD),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(tr_fmt("{} GOLD", &[&gold]))
                    .font(display_font(20.0))
                    .color(COLOR_GOLD),
            );
        });
    });
    ui.separator();
}

fn draw_character_select(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let thumbs = UiThumbnails::get(ctx);
    let screen_rect = ctx.screen_rect();
    let drawer_w = 456.0_f32.min((screen_rect.width() * 0.44).max(360.0));
    let left_stage_w = (screen_rect.width() - drawer_w - 48.0).max(340.0);
    let focused = sim.preview_character;
    let unlocked = sim.progression().is_character_unlocked(focused);
    let equipped = unlocked && sim.selected_character == focused;
    let ac = focused.ability_color();
    let ab_color = Color32::from_rgb(
        (ac[0] * 255.0) as u8,
        (ac[1] * 255.0) as u8,
        (ac[2] * 255.0) as u8,
    );

    // 1. Open Left 3D Turntable Interactive Drag Area (rotates character 360 deg on drag)
    let drag_h = (screen_rect.height() - 255.0).max(200.0);
    egui::Area::new(egui::Id::new("hero_turntable_drag_stage"))
        .order(egui::Order::Background)
        .fixed_pos(Pos2::new(0.0, 56.0))
        .show(ctx, |ui| {
            let (_, resp) = ui.allocate_exact_size(EguiVec2::new(left_stage_w + 24.0, drag_h), Sense::drag());
            if resp.dragged() {
                sim.hero_turntable_auto_spin = false;
                sim.hero_turntable_yaw =
                    (sim.hero_turntable_yaw + resp.drag_delta().x * 0.012).rem_euclid(std::f32::consts::TAU);
            }
        });

    // 2. Top-Left Turntable Controls (Auto-Spin + Beast Form Toggle)
    egui::Area::new(egui::Id::new("hero_turntable_controls"))
        .anchor(Align2::LEFT_TOP, EguiVec2::new(22.0, 18.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let spin_label = if sim.hero_turntable_auto_spin {
                    tr("SPIN: AUTO")
                } else {
                    tr("SPIN: MANUAL")
                };
                if arcade_button(
                    ui,
                    spin_label,
                    if sim.hero_turntable_auto_spin {
                        ArcadeBtnStyle::PlayGreen
                    } else {
                        ArcadeBtnStyle::Plaque
                    },
                    128.0,
                    34.0,
                ) {
                    sim.hero_turntable_auto_spin = !sim.hero_turntable_auto_spin;
                    action.play_click = true;
                }

                ui.add_space(6.0);
                let form_label = if sim.preview_beast_form {
                    tr("FORM: BEAST")
                } else {
                    tr("FORM: HERO")
                };
                if arcade_button(
                    ui,
                    form_label,
                    if sim.preview_beast_form {
                        ArcadeBtnStyle::Crimson
                    } else {
                        ArcadeBtnStyle::AmberGold
                    },
                    128.0,
                    34.0,
                ) {
                    sim.preview_beast_form = !sim.preview_beast_form;
                    action.play_click = true;
                }
            });
        });

    // 3. Bottom-Left Tactical Survivor Dossier Card
    egui::Area::new(egui::Id::new("hero_dossier_bottom_left"))
        .anchor(Align2::LEFT_BOTTOM, EguiVec2::new(22.0, -20.0))
        .show(ctx, |ui| {
            let card_w = left_stage_w.clamp(380.0, 560.0);
            let outer_stroke_col = if equipped {
                COLOR_CLOVER_GREEN
            } else if unlocked {
                COLOR_BRASS
            } else {
                COLOR_GUNMETAL
            };
            Frame::none()
                .fill(Color32::from_rgba_unmultiplied(12, 14, 19, 240))
                .stroke(Stroke::new(1.5_f32, outer_stroke_col))
                .rounding(Rounding::same(8.0))
                .inner_margin(Margin::symmetric(16.0, 14.0))
                .show(ui, |ui| {
                    ui.set_width(card_w - 32.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(tr_upper(focused.display_name()))
                                .font(display_font(25.0))
                                .color(COLOR_IVORY),
                        );
                        ui.add_space(8.0);
                        let (status_txt, status_col, pill_bg) = if equipped {
                            (tr("EQUIPPED"), COLOR_CLOVER_GREEN, Color32::from_rgb(20, 44, 28))
                        } else if unlocked {
                            (tr("OWNED"), COLOR_GOLD, Color32::from_rgb(44, 34, 18))
                        } else {
                            (tr("LOCKED"), COLOR_CRIMSON, Color32::from_rgb(42, 18, 22))
                        };
                        Frame::none()
                            .fill(pill_bg)
                            .stroke(Stroke::new(1.0_f32, status_col))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(Margin::symmetric(7.0, 2.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(status_txt)
                                        .font(hud_font(11.5))
                                        .color(status_col),
                                );
                            });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if unlocked {
                                let label = if equipped { tr("EQUIPPED") } else { tr("SELECT HERO") };
                                let st = if equipped {
                                    ArcadeBtnStyle::PlayGreen
                                } else {
                                    ArcadeBtnStyle::Crimson
                                };
                                if arcade_button(ui, label, st, 144.0, 36.0) {
                                    sim.selected_character = focused;
                                    action.play_click = true;
                                }
                            } else {
                                let cost = focused.unlock_cost();
                                let can_afford = sim.progression().gold >= cost;
                                ui.add_enabled_ui(can_afford, |ui| {
                                    if arcade_button(
                                        ui,
                                        &tr_fmt("UNLOCK {}G", &[&cost]),
                                        ArcadeBtnStyle::AmberGold,
                                        144.0,
                                        36.0,
                                    ) && sim.progression_mut().unlock_character(focused)
                                    {
                                        sim.selected_character = focused;
                                        action.play_click = true;
                                        action.save_profile = true;
                                    }
                                });
                            }
                        });
                    });

                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(crate::i18n::shape_wrapped_for_display(tr_raw(focused.description()), 58))
                            .size(12.5)
                            .color(Color32::from_rgb(188, 184, 176)),
                    );
                    ui.add_space(8.0);

                    // 3-Column Equal Stat Gauges
                    let col_w = ((card_w - 48.0) / 3.0).max(96.0);
                    ui.columns(3, |cols| {
                        let stats_spec = [
                            (
                                tr("HP"),
                                format!("{:.0}", focused.base_hp()),
                                focused.base_hp() / 160.0,
                                COLOR_CLOVER_GREEN,
                            ),
                            (
                                tr("SPEED"),
                                format!("{:.1}", focused.base_speed()),
                                focused.base_speed() / 9.0,
                                Color32::from_rgb(88, 172, 232),
                            ),
                            (
                                tr("DAMAGE"),
                                format!("{:.0}%", focused.damage_mult() * 100.0),
                                focused.damage_mult() / 1.4,
                                COLOR_CRIMSON,
                            ),
                        ];
                        for (ci, (lbl, val, frac, fill)) in stats_spec.into_iter().enumerate() {
                            let cui = &mut cols[ci];
                            cui.horizontal(|ui| {
                                ui.label(RichText::new(lbl).font(hud_font(11.5)).color(COLOR_TEXT_MUTED));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(val).font(hud_font(13.0)).color(COLOR_IVORY));
                                });
                            });
                            let (bar_r, _) = cui.allocate_exact_size(EguiVec2::new(col_w - 8.0, 6.0), Sense::hover());
                            cui.painter().rect_filled(bar_r, Rounding::same(2.0), Color32::from_rgb(26, 30, 37));
                            let fw = (bar_r.width() * frac.clamp(0.06, 1.0)).max(5.0);
                            cui.painter().rect_filled(
                                Rect::from_min_size(bar_r.min, EguiVec2::new(fw, bar_r.height())),
                                Rounding::same(2.0),
                                fill,
                            );
                        }
                    });

                    ui.add_space(8.0);
                    // Stacked Ability Plates
                    Frame::none()
                        .fill(COLOR_PLAQUE_ALT)
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(46, 52, 62)))
                        .rounding(Rounding::same(5.0))
                        .inner_margin(Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 54.0);
                            ui.horizontal(|ui| {
                                Frame::none()
                                    .fill(Color32::from_rgb(52, 38, 16))
                                    .stroke(Stroke::new(1.0_f32, COLOR_BRASS))
                                    .rounding(Rounding::same(3.0))
                                    .inner_margin(Margin::symmetric(5.0, 1.0))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(tr("PASSIVE")).font(hud_font(10.5)).color(COLOR_GOLD));
                                    });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(tr_upper(focused.passive_title()))
                                        .font(hud_font(13.0))
                                        .color(COLOR_IVORY),
                                );
                            });
                            ui.label(
                                RichText::new(crate::i18n::shape_wrapped_for_display(tr_raw(focused.passive_desc()), 58))
                                    .size(12.0)
                                    .color(COLOR_TEXT_MUTED),
                            );
                        });

                    ui.add_space(5.0);
                    Frame::none()
                        .fill(COLOR_PLAQUE_ALT)
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(46, 52, 62)))
                        .rounding(Rounding::same(5.0))
                        .inner_margin(Margin::symmetric(10.0, 6.0))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 54.0);
                            ui.horizontal(|ui| {
                                Frame::none()
                                    .fill(Color32::from_rgb(28, 34, 44))
                                    .stroke(Stroke::new(1.0_f32, ab_color))
                                    .rounding(Rounding::same(3.0))
                                    .inner_margin(Margin::symmetric(6.0, 1.0))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new("F").font(hud_font(11.0)).color(ab_color));
                                    });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(tr_upper(focused.ability_name()))
                                        .font(hud_font(13.0))
                                        .color(COLOR_IVORY),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(tr_fmt("{}s CD", &[&format!("{:.0}", focused.ability_cooldown())]))
                                            .font(hud_font(11.5))
                                            .color(COLOR_GOLD),
                                    );
                                });
                            });
                            ui.label(
                                RichText::new(crate::i18n::shape_wrapped_for_display(tr_raw(focused.ability_desc()), 58))
                                    .size(12.0)
                                    .color(COLOR_TEXT_MUTED),
                            );
                        });
                });
        });

    // 4. Right Roster Drawer (3-column grid with large 96x96 portraits)
    egui::Area::new(egui::Id::new("char_select_area"))
        .anchor(Align2::RIGHT_CENTER, EguiVec2::new(-20.0, 0.0))
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_width(drawer_w - 36.0);
                let scroll_h = (screen_rect.height() - 175.0).max(320.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("SURVIVORS (26)"))
                            .font(display_font(26.0))
                            .color(COLOR_IVORY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} G", sim.progression().gold))
                                .font(display_font(20.0))
                                .color(COLOR_GOLD),
                        );
                    });
                });
                ui.separator();

                let all = CharacterId::all();
                egui::ScrollArea::vertical()
                    .id_salt("hero_roster_scroll")
                    .max_height(scroll_h)
                    .show(ui, |ui| {
                        for row in all.chunks(3) {
                            ui.columns(3, |cols| {
                                for (col_idx, &ch) in row.iter().enumerate() {
                                    let ui = &mut cols[col_idx];
                                    let ch_unlocked = sim.progression().is_character_unlocked(ch);
                                    let ch_equipped = ch_unlocked && sim.selected_character == ch;
                                    let is_focused = focused == ch;
                                    let c_ab = ch.ability_color();
                                    let accent = Color32::from_rgb(
                                        (c_ab[0] * 255.0) as u8,
                                        (c_ab[1] * 255.0) as u8,
                                        (c_ab[2] * 255.0) as u8,
                                    );

                                    let bg = if ch_equipped {
                                        Color32::from_rgb(24, 46, 32)
                                    } else if is_focused {
                                        Color32::from_rgb(44, 24, 28)
                                    } else {
                                        COLOR_PLAQUE_ALT
                                    };
                                    let stroke = if ch_equipped {
                                        Stroke::new(2.0_f32, COLOR_CLOVER_GREEN)
                                    } else if is_focused {
                                        Stroke::new(2.0_f32, COLOR_CRIMSON)
                                    } else {
                                        Stroke::new(1.2_f32, COLOR_GUNMETAL)
                                    };

                                    let resp = Frame::none()
                                        .fill(bg)
                                        .stroke(stroke)
                                        .rounding(Rounding::same(6.0))
                                        .inner_margin(Margin::symmetric(6.0, 6.0))
                                        .show(ui, |ui| {
                                            ui.vertical_centered(|ui| {
                                                draw_thumb_box(
                                                    ui,
                                                    thumbs.hero(ch),
                                                    EguiVec2::splat(96.0),
                                                    ch_equipped || is_focused,
                                                    !ch_unlocked,
                                                );
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(tr(ch.short_name()))
                                                        .font(fit_font_id(ui, tr(ch.short_name()), display_font(14.5), 112.0, 9.5))
                                                        .color(if is_focused || ch_equipped {
                                                            COLOR_IVORY
                                                        } else {
                                                            COLOR_TEXT_PRIMARY
                                                        }),
                                                );
                                                if ch_equipped {
                                                    ui.label(
                                                        RichText::new(tr("EQUIPPED"))
                                                            .size(10.5)
                                                            .color(COLOR_CLOVER_GREEN),
                                                    );
                                                } else if ch_unlocked {
                                                    ui.label(
                                                        RichText::new(tr(ch.ability_name()))
                                                            .size(10.5)
                                                            .color(accent),
                                                    );
                                                } else {
                                                    ui.label(
                                                        RichText::new(format!("{} G", ch.unlock_cost()))
                                                            .size(10.5)
                                                            .color(COLOR_GOLD),
                                                    );
                                                }
                                            });
                                        })
                                        .response
                                        .interact(Sense::click());

                                    if resp.clicked() {
                                        sim.preview_character = ch;
                                        if ch_unlocked {
                                            sim.selected_character = ch;
                                        }
                                        action.play_click = true;
                                    }
                                }
                            });
                            ui.add_space(6.0);
                        }
                    });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::Plaque, 150.0, 38.0) {
                        sim.screen = GameScreen::MainMenu;
                        action.play_click = true;
                    }
                    if arcade_button(ui, tr("CREDITS & CONTROLS"), ArcadeBtnStyle::Plaque, 210.0, 38.0) {
                        sim.screen = GameScreen::Credits;
                        action.play_click = true;
                    }
                });
                draw_plaque_inner_trim(ui, COLOR_CRIMSON);
            });
        });
}

fn draw_weapon_select(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let thumbs = UiThumbnails::get(ctx);
    egui::Area::new(egui::Id::new("weapon_select_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(780.0);
                ui.set_max_width(820.0);
                draw_screen_header(ui, tr("STARTING WEAPON"), sim.progression().gold);

                let weapons = WeaponId::all();
                egui::ScrollArea::vertical()
                    .id_salt("weapon_select_scroll")
                    .max_height(430.0)
                    .show(ui, |ui| {
                        for (row_idx, chunk) in weapons.chunks(3).enumerate() {
                            if row_idx > 0 {
                                ui.add_space(10.0);
                            }
                            ui.columns(3, |cols| {
                                for (col_idx, &w) in chunk.iter().enumerate() {
                                    let ui = &mut cols[col_idx];
                                    let unlocked = sim.progression().is_weapon_unlocked(w);
                                    let selected = sim.selected_weapon == w;
                                    let lvl = sim.progression().weapon_level(w);
                                    let base = w.base_stats();

                                    let bg = if selected {
                                        Color32::from_rgb(56, 36, 26)
                                    } else {
                                        COLOR_PLAQUE_ALT
                                    };
                                    let stroke = Stroke::new(
                                        2.0_f32,
                                        if selected { COLOR_GOLD } else { COLOR_BORDER },
                                    );

                                    Frame::none()
                                        .fill(bg)
                                        .stroke(stroke)
                                        .rounding(Rounding::same(8.0))
                                        .inner_margin(Margin::same(10.0))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_min_height(142.0);
                                                ui.horizontal(|ui| {
                                                    draw_thumb_box(
                                                        ui,
                                                        thumbs.weapon(w),
                                                        EguiVec2::splat(66.0),
                                                        selected,
                                                        !unlocked,
                                                    );
                                                    ui.add_space(4.0);
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            RichText::new(tr_upper(w.display_name()))
                                                                .font(display_font(15.0))
                                                                .color(COLOR_GOLD),
                                                        );
                                                        ui.label(
                                                            RichText::new(tr_fmt("LV.{} · DMG {}x{}", &[&lvl, &format!("{:.0}", base.damage), &base.pellets]))
                                                                .size(12.5)
                                                                .color(COLOR_IVORY),
                                                        );
                                                        ui.label(
                                                            RichText::new(tr_fmt(
                                                                "MAG {} · {}s · {}m",
                                                                &[
                                                                    &base.mag_size,
                                                                    &format!("{:.2}", base.fire_interval),
                                                                    &format!("{:.0}", base.range),
                                                                ],
                                                            ))
                                                            .size(12.0)
                                                            .color(COLOR_TEXT_MUTED),
                                                        );
                                                    });
                                                });
                                                ui.add_space(10.0);
                                                let btn_w = ui.available_width().clamp(120.0, 224.0);
                                                if unlocked {
                                                    let label = if selected { tr("EQUIPPED") } else { tr("SELECT") };
                                                    let style = if selected {
                                                        ArcadeBtnStyle::PlayGreen
                                                    } else {
                                                        ArcadeBtnStyle::Plaque
                                                    };
                                                    if arcade_button(ui, label, style, btn_w, 36.0) {
                                                        sim.selected_weapon = w;
                                                        action.play_click = true;
                                                    }
                                                } else {
                                                    let cost = w.unlock_cost();
                                                    let can_afford = sim.progression().gold >= cost;
                                                    ui.add_enabled_ui(can_afford, |ui| {
                                                        if arcade_button(
                                                            ui,
                                                            &tr_fmt("UNLOCK {}G", &[&cost]),
                                                            ArcadeBtnStyle::AmberGold,
                                                            btn_w,
                                                            36.0,
                                                        ) && sim.progression_mut().unlock_weapon(w)
                                                        {
                                                            sim.selected_weapon = w;
                                                            action.play_click = true;
                                                            action.save_profile = true;
                                                        }
                                                    });
                                                }
                                            });
                                        });
                                }
                            });
                        }
                    });

                ui.add_space(12.0);
                if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::Plaque, 160.0, 40.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_biome_select(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let thumbs = UiThumbnails::get(ctx);
    if !sim.progression().is_biome_unlocked(sim.selected_biome) {
        sim.selected_biome = sim.progression().highest_unlocked_biome();
    }
    let all_biomes = BiomeId::all();

    egui::Area::new(egui::Id::new("biome_select_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(740.0);
                ui.set_max_width(780.0);
                draw_screen_header(ui, tr("SELECT STAGE (20)"), sim.progression().gold);

                egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                    for (stage_idx, &b) in all_biomes.iter().enumerate() {
                        let cfg = biome_config(b);
                        let unlocked = sim.progression().is_biome_unlocked(b);
                        let completed = sim.progression().completed_biomes.contains(&b);
                        let selected = sim.selected_biome == b && unlocked;
                        let bg = if selected {
                            Color32::from_rgb(56, 36, 26)
                        } else if !unlocked {
                            Color32::from_rgb(28, 23, 22)
                        } else {
                            COLOR_PLAQUE_ALT
                        };
                        let stroke = Stroke::new(
                            1.8_f32,
                            if selected { COLOR_GOLD } else { COLOR_BORDER },
                        );
                        Frame::none()
                            .fill(bg)
                            .stroke(stroke)
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(12.0, 9.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    draw_thumb_box(
                                        ui,
                                        thumbs.stage(b),
                                        EguiVec2::new(104.0, 60.0),
                                        selected,
                                        !unlocked,
                                    );
                                    ui.add_space(6.0);
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(tr_fmt(
                                                    "STAGE {} · {}",
                                                    &[&(stage_idx + 1), &tr_raw_upper(b.display_name())],
                                                ))
                                                .font(display_font(18.0))
                                                .color(if unlocked {
                                                    COLOR_GOLD
                                                } else {
                                                    COLOR_TEXT_MUTED
                                                }),
                                            );
                                            if completed {
                                                ui.label(
                                                    RichText::new(tr("[CLEARED]"))
                                                        .font(hud_font(14.0))
                                                        .color(COLOR_CLOVER_GREEN),
                                                );
                                            } else if !unlocked {
                                                ui.label(
                                                    RichText::new(tr("[LOCKED]"))
                                                        .font(hud_font(14.0))
                                                        .color(COLOR_CRIMSON),
                                                );
                                            }
                                        });
                                        if unlocked {
                                            ui.label(
                                                RichText::new(tr_fmt(
                                                    "Waves: {}  |  Target Kills: {}  |  Arena: {}m",
                                                    &[
                                                        &cfg.mission_waves,
                                                        &cfg.mission_target_kills,
                                                        &format!("{:.0}", cfg.arena_radius * 2.0),
                                                    ],
                                                ))
                                                .size(13.0)
                                                .color(COLOR_TEXT_MUTED),
                                            );
                                        } else {
                                            let prev_name = tr_raw(all_biomes[stage_idx - 1].display_name());
                                            ui.label(
                                                RichText::new(tr_fmt(
                                                    "Clear Stage {} ({}) to unlock",
                                                    &[&stage_idx, &prev_name],
                                                ))
                                                .size(13.0)
                                                .color(COLOR_TEXT_MUTED),
                                            );
                                        }
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if unlocked {
                                            if arcade_button(ui, tr("PLAY"), ArcadeBtnStyle::PlayGreen, 98.0, 36.0) {
                                                sim.selected_biome = b;
                                                action.command = UiCommand::StartNewRun;
                                                action.play_click = true;
                                            }
                                            let sel_label = if selected { tr("ACTIVE") } else { tr("SELECT") };
                                            let sel_style = if selected {
                                                ArcadeBtnStyle::AmberGold
                                            } else {
                                                ArcadeBtnStyle::Plaque
                                            };
                                            if arcade_button(ui, sel_label, sel_style, 98.0, 36.0) {
                                                sim.selected_biome = b;
                                                action.play_click = true;
                                            }
                                        } else {
                                            ui.add_enabled_ui(false, |ui| {
                                                arcade_button(
                                                    ui,
                                                    tr("LOCKED"),
                                                    ArcadeBtnStyle::MutedLocked,
                                                    136.0,
                                                    36.0,
                                                );
                                            });
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                });

                ui.add_space(10.0);
                if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::Plaque, 160.0, 40.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_shop(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let thumbs = UiThumbnails::get(ctx);
    egui::Area::new(egui::Id::new("shop_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(780.0);
                ui.set_max_width(820.0);
                draw_screen_header(ui, tr("ARMORY & UPGRADES"), sim.progression().gold);

                egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                    ui.label(
                        RichText::new(tr("HERO PASSIVES (LV. 0-5)"))
                            .font(display_font(18.0))
                            .color(COLOR_GOLD),
                    );
                    ui.columns(2, |cols| {
                        for (i, kind) in UpgradeKind::all().into_iter().enumerate() {
                            let ui = &mut cols[i % 2];
                            let lvl = sim.progression().player_upgrade_level(kind);
                            let cost = sim.progression().player_upgrade_cost(kind);
                            Frame::none()
                                .fill(COLOR_PLAQUE_ALT)
                                .stroke(Stroke::new(1.5_f32, COLOR_BORDER))
                                .rounding(Rounding::same(8.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        draw_thumb_box(
                                            ui,
                                            thumbs.passive(kind),
                                            EguiVec2::splat(48.0),
                                            lvl == 5,
                                            false,
                                        );
                                        ui.add_space(4.0);
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(tr(kind.display_name())).strong());
                                            ui.label(
                                                RichText::new(tr_fmt("Level {} / 5", &[&lvl]))
                                                    .size(13.0)
                                                    .color(COLOR_TEXT_MUTED),
                                            );
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if let Some(c) = cost {
                                                    let ok = sim.progression().gold >= c;
                                                    ui.add_enabled_ui(ok, |ui| {
                                                        if arcade_button(
                                                            ui,
                                                            &tr_fmt("UP {}G", &[&c]),
                                                            ArcadeBtnStyle::AmberGold,
                                                            116.0,
                                                            34.0,
                                                        ) && sim.progression_mut().upgrade_player_stat(kind)
                                                        {
                                                            action.play_click = true;
                                                            action.save_profile = true;
                                                        }
                                                    });
                                                } else {
                                                    ui.label(
                                                        RichText::new(tr("MAXED"))
                                                            .font(display_font(16.0))
                                                            .color(COLOR_CLOVER_GREEN),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(tr("WEAPON UPGRADES (LV. 1-5)"))
                            .font(display_font(18.0))
                            .color(COLOR_GOLD),
                    );
                    ui.columns(2, |cols| {
                        for (i, w) in WeaponId::all().into_iter().enumerate() {
                            let ui = &mut cols[i % 2];
                            let unlocked = sim.progression().is_weapon_unlocked(w);
                            let lvl = sim.progression().weapon_level(w);
                            Frame::none()
                                .fill(COLOR_PLAQUE_ALT)
                                .stroke(Stroke::new(1.5_f32, COLOR_BORDER))
                                .rounding(Rounding::same(8.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        draw_thumb_box(
                                            ui,
                                            thumbs.weapon(w),
                                            EguiVec2::splat(48.0),
                                            unlocked && lvl == 5,
                                            !unlocked,
                                        );
                                        ui.add_space(4.0);
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(tr(w.display_name())).strong());
                                            let sub = if unlocked {
                                                tr_fmt("Level {} / 5", &[&lvl])
                                            } else {
                                                tr("Locked").to_string()
                                            };
                                            ui.label(RichText::new(sub).size(13.0).color(COLOR_TEXT_MUTED));
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if !unlocked {
                                                    let cost = w.unlock_cost();
                                                    let ok = sim.progression().gold >= cost;
                                                    ui.add_enabled_ui(ok, |ui| {
                                                        if arcade_button(
                                                            ui,
                                                            &tr_fmt("BUY {}G", &[&cost]),
                                                            ArcadeBtnStyle::PlayGreen,
                                                            116.0,
                                                            34.0,
                                                        ) && sim.progression_mut().unlock_weapon(w)
                                                        {
                                                            action.play_click = true;
                                                            action.save_profile = true;
                                                        }
                                                    });
                                                } else if let Some(cost) = sim.progression().weapon_upgrade_cost(w) {
                                                    let ok = sim.progression().gold >= cost;
                                                    ui.add_enabled_ui(ok, |ui| {
                                                        if arcade_button(
                                                            ui,
                                                            &tr_fmt("UP {}G", &[&cost]),
                                                            ArcadeBtnStyle::AmberGold,
                                                            116.0,
                                                            34.0,
                                                        ) && sim.progression_mut().upgrade_weapon(w)
                                                        {
                                                            action.play_click = true;
                                                            action.save_profile = true;
                                                        }
                                                    });
                                                } else {
                                                    ui.label(
                                                        RichText::new(tr("MAXED"))
                                                            .font(display_font(16.0))
                                                            .color(COLOR_CLOVER_GREEN),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });
                });

                ui.add_space(10.0);
                if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::Plaque, 160.0, 40.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_settings(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    config: &mut EngineConfig,
    debug_stats: &DebugHudStats,
    return_to: GameScreen,
    action: &mut UiAction,
) {
    let tab_id = settings_tab_id();
    let mut active_tab = ctx
        .data(|d| d.get_temp::<SettingsTab>(tab_id))
        .unwrap_or(SettingsTab::Graphics);

    egui::Area::new(egui::Id::new("settings_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(700.0);
                ui.set_max_width(720.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("SETTINGS"))
                            .font(display_font(28.0))
                            .color(COLOR_GOLD),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let gpu_label = if debug_stats.gpu_name.is_empty() {
                            format!("{} FPS", debug_stats.fps.round() as u32)
                        } else {
                            format!(
                                "{} • {} • {} FPS",
                                debug_stats.gpu_name,
                                debug_stats.gpu_backend,
                                debug_stats.fps.round() as u32
                            )
                        };
                        ui.label(
                            RichText::new(gpu_label)
                                .font(hud_font(14.0))
                                .color(Color32::from_rgb(172, 224, 198)),
                        );
                    });
                });
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    let tab_style = |cur: SettingsTab, t: SettingsTab| {
                        if cur == t {
                            ArcadeBtnStyle::AmberGold
                        } else {
                            ArcadeBtnStyle::Plaque
                        }
                    };
                    if arcade_button(ui, tr("GRAPHICS & RTX"), tab_style(active_tab, SettingsTab::Graphics), 218.0, 36.0) {
                        active_tab = SettingsTab::Graphics;
                        ctx.data_mut(|d| d.insert_temp(tab_id, active_tab));
                        action.play_click = true;
                    }
                    ui.add_space(6.0);
                    if arcade_button(ui, tr("AUDIO & GAME"), tab_style(active_tab, SettingsTab::AudioGame), 218.0, 36.0) {
                        active_tab = SettingsTab::AudioGame;
                        ctx.data_mut(|d| d.insert_temp(tab_id, active_tab));
                        action.play_click = true;
                    }
                    ui.add_space(6.0);
                    if arcade_button(ui, tr("LANGUAGE"), tab_style(active_tab, SettingsTab::Language), 218.0, 36.0) {
                        active_tab = SettingsTab::Language;
                        ctx.data_mut(|d| d.insert_temp(tab_id, active_tab));
                        action.play_click = true;
                    }
                });
                ui.separator();

                let mut changed = false;

                match active_tab {
                    SettingsTab::Graphics => {
                        ui.label(
                            RichText::new(tr("QUALITY PRESETS"))
                                .font(hud_font(15.0))
                                .color(COLOR_GOLD),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            for preset in GraphicsPreset::ALL {
                                let is_active = config.graphics_preset == preset;
                                let style = if is_active {
                                    if preset == GraphicsPreset::RtxUltra {
                                        ArcadeBtnStyle::PlayGreen
                                    } else {
                                        ArcadeBtnStyle::AmberGold
                                    }
                                } else {
                                    ArcadeBtnStyle::Plaque
                                };
                                if arcade_button(ui, tr(preset.label()), style, 130.0, 34.0) {
                                    config.apply_graphics_preset(preset);
                                    changed = true;
                                    action.play_click = true;
                                }
                            }
                        });
                        ui.add_space(8.0);

                        let toggle_row = |ui: &mut Ui, label: &str, val: &mut bool, ch: &mut bool, clk: &mut bool| {
                            ui.allocate_ui_with_layout(
                                EguiVec2::new(326.0, 30.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_min_width(326.0);
                                    let lbl_font = fit_font_id(ui, label, hud_font(15.0), 188.0, 10.5);
                                    ui.label(RichText::new(label).font(lbl_font).color(COLOR_IVORY));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let txt = if *val { tr("ON") } else { tr("OFF") };
                                        let st = if *val { ArcadeBtnStyle::PlayGreen } else { ArcadeBtnStyle::Crimson };
                                        if arcade_button(ui, txt, st, 126.0, 30.0) {
                                            *val = !*val;
                                            *ch = true;
                                            *clk = true;
                                        }
                                    });
                                },
                            );
                        };

                        egui::Grid::new("gfx_rtx_grid")
                            .num_columns(2)
                            .spacing([20.0, 7.0])
                            .show(ui, |ui| {
                                ui.allocate_ui_with_layout(
                                    EguiVec2::new(326.0, 30.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_min_width(326.0);
                                        let s_lbl = tr("Shadow Quality");
                                        ui.label(
                                            RichText::new(s_lbl)
                                                .font(fit_font_id(ui, s_lbl, hud_font(15.0), 188.0, 10.5))
                                                .color(COLOR_IVORY),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let label = match config.shadow_quality {
                                                0 => tr("OFF"),
                                                1 => tr("LOW 1K"),
                                                2 => tr("HIGH 2K"),
                                                _ => tr("4K SOFT"),
                                            };
                                            let st = if config.shadow_quality == 0 {
                                                ArcadeBtnStyle::Crimson
                                            } else {
                                                ArcadeBtnStyle::AmberGold
                                            };
                                            if arcade_button(ui, label, st, 126.0, 30.0) {
                                                config.shadow_quality = (config.shadow_quality + 1) % 4;
                                                changed = true;
                                                action.play_click = true;
                                            }
                                        });
                                    },
                                );
                                ui.allocate_ui_with_layout(
                                    EguiVec2::new(326.0, 30.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_min_width(326.0);
                                        let r_lbl = tr("Reflections");
                                        ui.label(
                                            RichText::new(r_lbl)
                                                .font(fit_font_id(ui, r_lbl, hud_font(15.0), 188.0, 10.5))
                                                .color(COLOR_IVORY),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let label = match config.reflection_quality {
                                                0 => tr("OFF"),
                                                1 => tr("PLANAR"),
                                                _ => tr("RTX SSR"),
                                            };
                                            let st = match config.reflection_quality {
                                                0 => ArcadeBtnStyle::Crimson,
                                                1 => ArcadeBtnStyle::AmberGold,
                                                _ => ArcadeBtnStyle::PlayGreen,
                                            };
                                            if arcade_button(ui, label, st, 126.0, 30.0) {
                                                config.reflection_quality = (config.reflection_quality + 1) % 3;
                                                changed = true;
                                                action.play_click = true;
                                            }
                                        });
                                    },
                                );
                                ui.end_row();

                                toggle_row(ui, tr("RTX GI Light Bounce"), &mut config.rtx_gi_enabled, &mut changed, &mut action.play_click);
                                toggle_row(ui, tr("Clay Crevice SSAO"), &mut config.ssao_enabled, &mut changed, &mut action.play_click);
                                ui.end_row();

                                toggle_row(ui, tr("Clay PBR & Normals"), &mut config.clay_detail_enabled, &mut changed, &mut action.play_click);
                                ui.allocate_ui_with_layout(
                                    EguiVec2::new(326.0, 30.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_min_width(326.0);
                                        let w_lbl = tr("Water & Puddles");
                                        ui.label(
                                            RichText::new(w_lbl)
                                                .font(fit_font_id(ui, w_lbl, hud_font(15.0), 188.0, 10.5))
                                                .color(COLOR_IVORY),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let label = match config.water_quality {
                                                0 => tr("SIMPLE"),
                                                1 => tr("RIPPLES"),
                                                _ => tr("MIRROR"),
                                            };
                                            let st = if config.water_quality >= 2 {
                                                ArcadeBtnStyle::PlayGreen
                                            } else {
                                                ArcadeBtnStyle::AmberGold
                                            };
                                            if arcade_button(ui, label, st, 126.0, 30.0) {
                                                config.water_quality = (config.water_quality + 1) % 3;
                                                changed = true;
                                                action.play_click = true;
                                            }
                                        });
                                    },
                                );
                                ui.end_row();

                                toggle_row(ui, tr("Diorama Tilt-Shift DoF"), &mut config.tilt_shift_dof, &mut changed, &mut action.play_click);
                                toggle_row(ui, tr("Volumetric Mist"), &mut config.volumetric_atmosphere, &mut changed, &mut action.play_click);
                                ui.end_row();

                                toggle_row(ui, tr("HDR Bloom"), &mut config.bloom_enabled, &mut changed, &mut action.play_click);
                                ui.allocate_ui_with_layout(
                                    EguiVec2::new(326.0, 30.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_min_width(326.0);
                                        let a_lbl = tr("Anisotropic Filter");
                                        ui.label(
                                            RichText::new(a_lbl)
                                                .font(fit_font_id(ui, a_lbl, hud_font(15.0), 188.0, 10.5))
                                                .color(COLOR_IVORY),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let label = format!("{}x", config.anisotropic_filtering);
                                            if arcade_button(ui, &label, ArcadeBtnStyle::AmberGold, 126.0, 30.0) {
                                                config.anisotropic_filtering = match config.anisotropic_filtering {
                                                    1 => 4,
                                                    4 => 8,
                                                    8 => 16,
                                                    _ => 1,
                                                };
                                                changed = true;
                                                action.play_click = true;
                                            }
                                        });
                                    },
                                );
                                ui.end_row();
                            });
                    }
                    SettingsTab::AudioGame => {
                        ui.horizontal(|ui| {
                            ui.label(tr("Master Volume"));
                            changed |= ui.add(egui::Slider::new(&mut config.master_volume, 0.0..=1.0)).changed();
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr("SFX Volume"));
                            changed |= ui.add(egui::Slider::new(&mut config.sfx_volume, 0.0..=1.0)).changed();
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr("Music Volume"));
                            changed |= ui.add(egui::Slider::new(&mut config.music_volume, 0.0..=1.0)).changed();
                        });
                        ui.add_space(6.0);
                        changed |= ui
                            .checkbox(&mut config.vsync, tr("Vertical Sync (VSync - applies on restart)"))
                            .changed();
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(tr("Show FPS Counter"));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let fps_label = if config.show_fps { tr("ON") } else { tr("OFF") };
                                let fps_style = if config.show_fps {
                                    ArcadeBtnStyle::PlayGreen
                                } else {
                                    ArcadeBtnStyle::Crimson
                                };
                                if arcade_button(ui, fps_label, fps_style, 114.0, 32.0) {
                                    config.show_fps = !config.show_fps;
                                    changed = true;
                                    action.play_click = true;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(tr("Difficulty Scale"));
                            changed |= ui
                                .add(egui::Slider::new(&mut config.difficulty_scale, 0.5..=2.5).step_by(0.1))
                                .changed();
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(tr("Language"));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if arcade_button(
                                    ui,
                                    language_display_name(config.language),
                                    ArcadeBtnStyle::AmberGold,
                                    180.0,
                                    32.0,
                                ) {
                                    active_tab = SettingsTab::Language;
                                    ctx.data_mut(|d| d.insert_temp(tab_id, active_tab));
                                    action.play_click = true;
                                }
                            });
                        });
                    }
                    SettingsTab::Language => {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("SELECT LANGUAGE"))
                                    .font(hud_font(16.0))
                                    .color(COLOR_GOLD),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(language_display_name(config.language))
                                        .font(display_font(16.0))
                                        .color(COLOR_CLOVER_GREEN),
                                );
                            });
                        });
                        ui.label(
                            RichText::new(tr_wrap(
                                "Changes apply immediately across menus, HUD, story, and upgrades.",
                                78,
                            ))
                            .size(13.0)
                            .color(COLOR_TEXT_MUTED),
                        );
                        ui.add_space(8.0);

                        egui::Grid::new("language_picker_grid")
                            .num_columns(2)
                            .spacing([14.0, 9.0])
                            .show(ui, |ui| {
                                for pair in Language::ALL.chunks(2) {
                                    for &lang in pair {
                                        let is_active = config.language == lang;
                                        let code = lang.code().to_ascii_uppercase();
                                        if language_tile(
                                            ui,
                                            language_display_name(lang),
                                            &code,
                                            is_active,
                                            328.0,
                                            44.0,
                                        ) {
                                            config.language = lang;
                                            set_language(lang);
                                            changed = true;
                                            action.play_click = true;
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    }
                }

                if changed {
                    action.apply_settings = true;
                }

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::PlayGreen, 160.0, 40.0) {
                        sim.screen = return_to;
                        action.play_click = true;
                        action.apply_settings = true;
                    }
                    if arcade_button(ui, tr("CONTROLS"), ArcadeBtnStyle::Plaque, 160.0, 40.0) {
                        sim.screen = GameScreen::Credits;
                        action.play_click = true;
                    }
                });
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_credits(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    egui::Area::new(egui::Id::new("credits_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(520.0);
                ui.label(
                    RichText::new(tr("CREDITS & CONTROLS"))
                        .font(display_font(28.0))
                        .color(COLOR_GOLD),
                );
                ui.separator();
                ui.label(
                    RichText::new("Minigore 2: Zombies Remastered")
                        .font(display_font(18.0))
                        .color(COLOR_IVORY),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr("CONTROLS"))
                        .font(display_font(18.0))
                        .color(COLOR_GOLD),
                );
                ui.label(tr("WASD / Arrows: Move   |   Mouse / Right Stick: Aim"));
                ui.label(tr("Left Click / RT: Fire   |   R: Reload   |   Shift: Dash"));
                ui.label(tr("F: Hero Signature Skill   |   Q / Space: Clover Beast Rage (at 3 Clovers)"));
                ui.label(tr("1-6 / Mouse Wheel: Switch Weapon   |   Ctrl+Wheel: Zoom"));
                ui.label(tr("Esc: Pause   |   F3: Debug Profiler"));
                ui.add_space(12.0);
                if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::Plaque, 160.0, 40.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_atmosphere_overlay(ctx: &egui::Context, sim: &GameSimulation) {
    let biome = sim.active_scene().biome.id;
    let is_night = matches!(
        biome,
        BiomeId::DarkForest
            | BiomeId::Graveyard
            | BiomeId::PlagueMire
            | BiomeId::BloodMoonCrypt
            | BiomeId::FrozenCatacombs
            | BiomeId::MidnightBriar
    );
    let has_rain = is_night || matches!(biome, BiomeId::Forest | BiomeId::FoggyLoggingCamp);
    if !has_rain {
        return;
    }

    let rect = ctx.screen_rect();
    let t = ctx.input(|i| i.time as f32);
    let painter = ctx.layer_painter(egui::LayerId::background());

    // Slanted cinematic rain streaks behind HUD
    let count = if is_night { 90 } else { 36 };
    let alpha = if is_night { 64 } else { 32 };
    let streak_col = Color32::from_rgba_unmultiplied(195, 222, 245, alpha);
    for idx in 0..count {
        let seed_x = ((idx as f32 * 0.618_034) % 1.0) * (rect.width() + 180.0) - 90.0;
        let speed = 520.0 + (idx % 5) as f32 * 70.0;
        let y_cycle = rect.height() + 140.0;
        let y0 = (((idx as f32 * 97.3) + t * speed) % y_cycle) - 70.0;
        let x0 = seed_x + (y0 * 0.14);
        let len = if is_night { 46.0 + (idx % 4) as f32 * 14.0 } else { 34.0 };
        painter.line_segment(
            [Pos2::new(x0, y0), Pos2::new(x0 - len * 0.16, y0 + len)],
            Stroke::new(if idx % 3 == 0 { 1.4_f32 } else { 1.0_f32 }, streak_col),
        );
    }

    // Foreground framing silhouettes in night biomes (dead branches bottom-right + dark lower rim fence)
    if is_night {
        let sil = Color32::from_rgba_unmultiplied(10, 11, 13, 215);
        let w = rect.width();
        let h = rect.height();
        // Bottom fence rail + posts silhouette framing bottom-left
        painter.line_segment(
            [Pos2::new(0.0, h - 22.0), Pos2::new(w * 0.28, h - 4.0)],
            Stroke::new(3.5_f32, sil),
        );
        for px in [0.04, 0.11, 0.19] {
            let x = w * px;
            let y_top = h - 54.0 + px * 50.0;
            painter.line_segment([Pos2::new(x, h), Pos2::new(x, y_top)], Stroke::new(5.5_f32, sil));
        }
        // Dead tree trunk & gnarled branches framing right-bottom corner
        let trunk_base = Pos2::new(w - 92.0, h + 6.0);
        let fork = Pos2::new(w - 102.0, h - 135.0);
        painter.line_segment([trunk_base, fork], Stroke::new(14.0_f32, sil));
        painter.line_segment([fork, Pos2::new(w - 168.0, h - 228.0)], Stroke::new(7.5_f32, sil));
        painter.line_segment(
            [Pos2::new(w - 136.0, h - 184.0), Pos2::new(w - 188.0, h - 196.0)],
            Stroke::new(4.2_f32, sil),
        );
        painter.line_segment([fork, Pos2::new(w - 42.0, h - 236.0)], Stroke::new(6.8_f32, sil));
        painter.line_segment(
            [Pos2::new(w - 70.0, h - 188.0), Pos2::new(w - 20.0, h - 210.0)],
            Stroke::new(4.0_f32, sil),
        );
    }
}

fn draw_playing_hud(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    net_status: &NetStatus,
    zone_screen_pos: Option<([f32; 2], bool)>,
    action: &mut UiAction,
) {
    draw_atmosphere_overlay(ctx, sim);
    if sim.screen == GameScreen::Playing {
        draw_story_zone_marker(ctx, sim, zone_screen_pos);
    }
    let player = sim.player();
    let mission = sim.mission();
    let combo = sim.combo();

    // 1. Top-Left: Floating Hero Name + Glossy Ink-Bordered HP/Armor/Clover Bars + Gold Coin
    egui::Area::new(egui::Id::new("hud_top_left"))
        .anchor(Align2::LEFT_TOP, EguiVec2::new(16.0, 14.0))
        .show(ctx, |ui| {
            ui.set_width(248.0);
            ui.horizontal(|ui| {
                let (h_rect, _) =
                    ui.allocate_exact_size(EguiVec2::new(240.0, 26.0), Sense::hover());
                let title = if player.is_raging() {
                    tr_fmt("{}  ·  BEAST RAGE!", &[&tr_raw_upper(player.character.display_name())])
                } else {
                    tr_upper(player.character.display_name())
                };
                draw_outlined_text(
                    ui.painter(),
                    Pos2::new(h_rect.left() + 2.0, h_rect.center().y),
                    Align2::LEFT_CENTER,
                    &title,
                    display_font(20.0),
                    if player.is_raging() { COLOR_GOLD } else { COLOR_IVORY },
                    COLOR_INK,
                    2.0,
                );
            });

            let hp_frac = if player.max_hp > 0.0 {
                (player.hp / player.max_hp).clamp(0.0, 1.0)
            } else {
                0.0
            };
            draw_hud_bar(
                ui,
                hp_frac,
                COLOR_CRIMSON,
                &tr_fmt("HP  {} / {}", &[&format!("{:.0}", player.hp), &format!("{:.0}", player.max_hp)]),
            );

            if player.max_armor > 0.0 {
                let armor_frac = (player.armor / player.max_armor).clamp(0.0, 1.0);
                draw_hud_bar(
                    ui,
                    armor_frac,
                    COLOR_ARMOR_BLUE,
                    &tr_fmt("ARMOR  {} / {}", &[&format!("{:.0}", player.armor), &format!("{:.0}", player.max_armor)]),
                );
            }

            if player.is_raging() {
                let rage_frac = (player.rage_active_timer / 10.0).clamp(0.0, 1.0);
                draw_hud_bar(
                    ui,
                    rage_frac,
                    COLOR_GOLD,
                    &tr_fmt("RAGE  {}s", &[&format!("{:.1}", player.rage_active_timer)]),
                );
            } else {
                let clover_frac = (player.clovers as f32 / 3.0).clamp(0.0, 1.0);
                let label = if player.clovers >= 3 {
                    tr("CLOVER RAGE READY [Q]").to_string()
                } else {
                    tr_fmt("CLOVERS  {}/3", &[&player.clovers])
                };
                draw_hud_bar(ui, clover_frac, COLOR_CLOVER_GREEN, &label);
            }

            // [F] Signature Hero Ability Cooldown / Active Bar
            let ab_max_cd = player.character.ability_cooldown().max(1.0);
            let ac = player.character.ability_color();
            let ab_color = Color32::from_rgb(
                (ac[0] * 255.0) as u8,
                (ac[1] * 255.0) as u8,
                (ac[2] * 255.0) as u8,
            );
            let (ab_frac, ab_text) = if player.ability_active_timer > 0.0 {
                (
                    1.0,
                    tr_fmt(
                        "{} ACTIVE {}s",
                        &[
                            &tr_raw_upper(player.character.ability_name()),
                            &format!("{:.1}", player.ability_active_timer),
                        ],
                    ),
                )
            } else if player.ability_cooldown <= 0.0 {
                (
                    1.0,
                    tr_fmt("[F] {} READY", &[&tr_raw_upper(player.character.ability_name())]),
                )
            } else {
                let frac = (1.0 - player.ability_cooldown / ab_max_cd).clamp(0.0, 1.0);
                (
                    frac,
                    crate::i18n::shape_for_display(&format!(
                        "[F] {} ({:.1}s)",
                        tr_raw_upper(player.character.ability_name()),
                        player.ability_cooldown
                    )),
                )
            };
            draw_hud_bar(ui, ab_frac, ab_color, &ab_text);

            // Gold coin + combo row (no dark box)
            let (g_rect, _) = ui.allocate_exact_size(EguiVec2::new(240.0, 28.0), Sense::hover());
            let p = ui.painter();
            draw_gold_coin_icon(
                p,
                Pos2::new(g_rect.left() + 12.0, g_rect.center().y),
                10.0,
            );
            draw_outlined_text(
                p,
                Pos2::new(g_rect.left() + 28.0, g_rect.center().y),
                Align2::LEFT_CENTER,
                &format!("{}", sim.progression().gold),
                display_font(20.0),
                COLOR_GOLD,
                COLOR_INK,
                1.8,
            );
            if combo.count > 0 {
                draw_outlined_text(
                    p,
                    Pos2::new(g_rect.right() - 2.0, g_rect.center().y),
                    Align2::RIGHT_CENTER,
                    &tr_fmt("x{}  ({} COMBO)", &[&format!("{:.2}", combo.multiplier()), &combo.count]),
                    display_font(17.0),
                    COLOR_CRIMSON,
                    COLOR_INK,
                    1.6,
                );
            }

            if !sim.coop_peers.is_empty() {
                ui.add_space(4.0);
                for peer in &sim.coop_peers {
                    if !peer.connected {
                        continue;
                    }
                    if peer.player.is_downed() {
                        draw_hud_bar(
                            ui,
                            peer.player.revive_progress.clamp(0.0, 1.0),
                            COLOR_CRIMSON,
                            &tr_fmt(
                                "{}  DOWNED {}s [E]",
                                &[
                                    &peer.name.to_uppercase(),
                                    &format!("{:.0}", peer.player.downed_timer.max(0.0)),
                                ],
                            ),
                        );
                    } else if !peer.player.is_alive() {
                        draw_hud_bar(
                            ui,
                            0.0,
                            Color32::from_rgb(90, 82, 82),
                            &tr_fmt("{}  FALLEN", &[&peer.name.to_uppercase()]),
                        );
                    } else {
                        let frac = if peer.player.max_hp > 0.0 {
                            (peer.player.hp / peer.player.max_hp).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        draw_hud_bar(
                            ui,
                            frac,
                            COLOR_ARMOR_BLUE,
                            &format!("{}  {:.0} HP", peer.name.to_uppercase(), peer.player.hp),
                        );
                    }
                }
            }

            // Compact Active Build Strip (run passives + evolved weapons)
            let passive_tags: Vec<String> = RunPassiveKind::all()
                .into_iter()
                .filter_map(|p| {
                    let lvl = sim.run_build.passive_level(p);
                    if lvl > 0 {
                        Some(format!("{}+{}", p.short_code(), lvl))
                    } else {
                        None
                    }
                })
                .collect();
            let evolved_names: Vec<&'static str> = WeaponId::all()
                .into_iter()
                .filter(|&w| sim.run_build.is_evolved(w))
                .map(|w| evolution_spec(w).evolved_name)
                .collect();
            if !passive_tags.is_empty() || !evolved_names.is_empty() {
                ui.add_space(4.0);
                if !passive_tags.is_empty() {
                    let line = passive_tags.join(" · ");
                    let (b_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(240.0, 18.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        Pos2::new(b_rect.left() + 2.0, b_rect.center().y),
                        Align2::LEFT_CENTER,
                        &line,
                        hud_font(12.5),
                        COLOR_XP_CYAN,
                        COLOR_INK,
                        1.2,
                    );
                }
                for ev in evolved_names {
                    let (e_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(240.0, 18.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        Pos2::new(e_rect.left() + 2.0, e_rect.center().y),
                        Align2::LEFT_CENTER,
                        &format!("★ {}", tr_upper(ev)),
                        hud_font(13.0),
                        COLOR_GOLD,
                        COLOR_INK,
                        1.3,
                    );
                }
            }
        });

    // 2. Top-Center: Floating Wave Banner & Objective + Boss HP Bar
    egui::Area::new(egui::Id::new("hud_top_center"))
        .anchor(Align2::CENTER_TOP, EguiVec2::new(0.0, 12.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (w_rect, _) =
                    ui.allocate_exact_size(EguiVec2::new(400.0, 52.0), Sense::hover());
                let p = ui.painter();
                let wave_title = if sim.game_mode == GameMode::Endless {
                    tr_fmt(
                        "{}  ·  ENDLESS WAVE {}",
                        &[&tr_raw_upper(mission.biome.display_name()), &mission.current_wave.max(1)],
                    )
                } else {
                    tr_fmt(
                        "{}  ·  WAVE {}/{}",
                        &[
                            &tr_raw_upper(mission.biome.display_name()),
                            &mission.current_wave.min(mission.target_waves),
                            &mission.target_waves,
                        ],
                    )
                };
                draw_outlined_text(
                    p,
                    Pos2::new(w_rect.center().x, w_rect.top() + 14.0),
                    Align2::CENTER_CENTER,
                    &wave_title,
                    display_font(18.0),
                    COLOR_GOLD,
                    COLOR_INK,
                    1.8,
                );
                draw_outlined_text(
                    p,
                    Pos2::new(w_rect.center().x, w_rect.top() + 36.0),
                    Align2::CENTER_CENTER,
                    &mission.objective_text(),
                    hud_font(16.0),
                    COLOR_IVORY,
                    COLOR_INK,
                    1.6,
                );

                ui.allocate_ui(EguiVec2::new(340.0, 20.0), |ui| {
                    draw_hud_bar(
                        ui,
                        mission.progress_fraction(),
                        Color32::from_rgb(220, 146, 36),
                        &tr_fmt("SCORE  {}", &[&mission.score]),
                    );
                });

                ui.add_space(3.0);
                ui.allocate_ui(EguiVec2::new(340.0, 20.0), |ui| {
                    draw_hud_bar(
                        ui,
                        sim.run_build.xp_fraction(),
                        COLOR_XP_CYAN,
                        &tr_fmt(
                            "LV. {}  ·  XP {} / {}",
                            &[&sim.run_build.level, &sim.run_build.xp, &sim.run_build.xp_to_next],
                        ),
                    );
                });

                if let Some((ref toast_title, _)) = sim.challenge_tracker.recent_toast {
                    ui.add_space(4.0);
                    let (t_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(400.0, 22.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        t_rect.center(),
                        Align2::CENTER_CENTER,
                        toast_title,
                        display_font(16.0),
                        COLOR_GOLD,
                        COLOR_INK,
                        1.6,
                    );
                }

                if sim.screen == GameScreen::Playing && !sim.run_build.active_choices.is_empty() {
                    ui.add_space(4.0);
                    let choices = sim.run_build.active_choices.clone();
                    let (h_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(420.0, 20.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        h_rect.center(),
                        Align2::CENTER_CENTER,
                        tr("LEVEL UP READY! PICK [1] [2] [3]"),
                        hud_font(14.0),
                        COLOR_XP_CYAN,
                        COLOR_INK,
                        1.4,
                    );
                    ui.horizontal(|ui| {
                        for (idx, ch) in choices.iter().enumerate().take(3) {
                            let label = match ch {
                                RunUpgradeChoice::EvolveWeapon(w) => {
                                    crate::i18n::shape_for_display(&format!(
                                        "[{}] ★ {}",
                                        idx + 1,
                                        tr_raw(evolution_spec(*w).evolved_name)
                                    ))
                                }
                                RunUpgradeChoice::UpgradeWeapon(w) => {
                                    crate::i18n::shape_for_display(&format!(
                                        "[{}] {} +1",
                                        idx + 1,
                                        tr_raw(w.display_name())
                                    ))
                                }
                                RunUpgradeChoice::Passive(p) => {
                                    format!("[{}] {}", idx + 1, p.short_code())
                                }
                                RunUpgradeChoice::Tactical(t) => {
                                    format!("[{}] {}", idx + 1, t.short_code())
                                }
                            };
                            let st = if matches!(ch, RunUpgradeChoice::EvolveWeapon(_)) {
                                ArcadeBtnStyle::AmberGold
                            } else {
                                ArcadeBtnStyle::PlayGreen
                            };
                            if arcade_button(ui, &label, st, 134.0, 28.0) {
                                action.command = UiCommand::PickLevelUp(idx);
                                action.play_click = true;
                            }
                        }
                    });
                }

                for boss in sim.bosses() {
                    if !boss.is_alive() {
                        continue;
                    }
                    ui.add_space(6.0);
                    let (b_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(400.0, 24.0), Sense::hover());
                    let label = if boss.enraged {
                        tr_fmt("{}  ·  ENRAGED!", &[&tr_raw_upper(boss.kind.display_name())])
                    } else {
                        tr_upper(boss.kind.display_name())
                    };
                    draw_outlined_text(
                        ui.painter(),
                        b_rect.center(),
                        Align2::CENTER_CENTER,
                        &label,
                        display_font(18.0),
                        COLOR_CRIMSON,
                        COLOR_INK,
                        1.8,
                    );
                    ui.allocate_ui(EguiVec2::new(400.0, 20.0), |ui| {
                        draw_hud_bar(
                            ui,
                            boss.hp_fraction(),
                            COLOR_CRIMSON,
                            &format!("{:.0} / {:.0}", boss.hp, boss.max_hp),
                        );
                    });
                }

                if sim.screen == GameScreen::Playing {
                    if let Some(zone) = sim.pending_cutscene_zone() {
                        ui.add_space(6.0);
                        let p = sim.player().position;
                        let dist_m = glam::Vec2::new(zone.pos.x - p.x, zone.pos.z - p.z)
                            .length()
                            .round() as u32;
                        let pulse = 0.5 + 0.5 * ((ctx.input(|i| i.time) as f32) * 5.0).sin();
                        let border_col = Color32::from_rgb(
                            235,
                            (45.0 + 55.0 * pulse) as u8,
                            (45.0 + 40.0 * pulse) as u8,
                        );
                        egui::Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(36, 10, 12, 220))
                            .stroke(Stroke::new(1.8_f32, border_col))
                            .rounding(Rounding::same(5.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 5.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_rect, _) = ui.allocate_exact_size(
                                        EguiVec2::splat(18.0),
                                        Sense::hover(),
                                    );
                                    let dp = ui.painter();
                                    dp.circle_filled(dot_rect.center(), 9.0, COLOR_CRIMSON);
                                    dp.circle_stroke(
                                        dot_rect.center(),
                                        9.0,
                                        Stroke::new(1.2_f32, Color32::WHITE),
                                    );
                                    dp.text(
                                        dot_rect.center(),
                                        Align2::CENTER_CENTER,
                                        "!",
                                        display_font(13.0),
                                        Color32::WHITE,
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(tr_fmt(
                                            "{}  ·  ENTER RED ZONE ({}m)",
                                            &[&tr_raw(zone.prompt_label()), &dist_m],
                                        ))
                                        .font(hud_font(13.5))
                                        .color(COLOR_IVORY),
                                    );
                                });
                            });
                    }
                }
            });
        });

    // 3. Top-Right: Tactical Radar Minimap + Co-op P2P Ping Badge
    egui::Area::new(egui::Id::new("hud_top_right"))
        .anchor(Align2::RIGHT_TOP, EguiVec2::new(-14.0, 14.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                draw_tactical_radar(ui, sim);
                if net_status.role != NetRole::Offline {
                    ui.add_space(4.0);
                    let p_label = if net_status.role == NetRole::Host {
                        tr_fmt("HOST  ·  {}P CO-OP", &[&(1 + sim.coop_peers.len())])
                    } else {
                        tr_fmt("CO-OP  ·  PING {} ms", &[&net_status.ping_ms])
                    };
                    let (p_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(148.0, 22.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        p_rect.center(),
                        Align2::CENTER_CENTER,
                        &p_label,
                        hud_font(13.0),
                        COLOR_CLOVER_GREEN,
                        COLOR_INK,
                        1.4,
                    );
                }
            });
        });

    // 4. Bottom-Center: Downed / Revive Prompt + Weapon & Ammo Readout + Arcade Hotbar
    let player_downed = sim.player().is_downed();
    let player_downed_timer = sim.player().downed_timer;
    let player_revive_prog = sim.player().revive_progress;
    let nearby_revive = sim.nearby_revive_target.clone();
    egui::Area::new(egui::Id::new("hud_bottom_center"))
        .anchor(Align2::CENTER_BOTTOM, EguiVec2::new(0.0, -14.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                if player_downed {
                    let (d_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(420.0, 26.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        d_rect.center(),
                        Align2::CENTER_CENTER,
                        &tr_fmt(
                            "DOWNED  ·  BLEEDOUT {}s  —  WAIT FOR TEAMMATE",
                            &[&format!("{:.0}", player_downed_timer.max(0.0))],
                        ),
                        display_font(18.0),
                        COLOR_CRIMSON,
                        COLOR_INK,
                        1.8,
                    );
                    if player_revive_prog > 0.01 {
                        ui.allocate_ui(EguiVec2::new(260.0, 18.0), |ui| {
                            draw_hud_bar(
                                ui,
                                player_revive_prog,
                                COLOR_CLOVER_GREEN,
                                tr("BEING REVIVED..."),
                            );
                        });
                    }
                    ui.add_space(4.0);
                } else if let Some((_, ref peer_name, prog)) = nearby_revive {
                    let (r_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(420.0, 24.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        r_rect.center(),
                        Align2::CENTER_CENTER,
                        &tr_fmt("HOLD [E] TO REVIVE {}", &[&peer_name.to_uppercase()]),
                        display_font(18.0),
                        COLOR_CLOVER_GREEN,
                        COLOR_INK,
                        1.8,
                    );
                    ui.allocate_ui(EguiVec2::new(260.0, 18.0), |ui| {
                        draw_hud_bar(ui, prog, COLOR_CLOVER_GREEN, tr("REVIVING..."));
                    });
                    ui.add_space(4.0);
                }

                if sim.merchant_nearby() {
                    let (m_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(540.0, 24.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        m_rect.center(),
                        Align2::CENTER_CENTER,
                        tr("[E] MERCHANT SUPPLY (100G)  ·  +45 HP · +50% AMMO · GUARDIAN DEMON"),
                        display_font(15.5),
                        COLOR_GOLD,
                        COLOR_INK,
                        1.6,
                    );
                }

                if sim.player().dual_wield_timer > 0.0 || !sim.companions().is_empty() {
                    let mut badges = Vec::new();
                    if sim.player().dual_wield_timer > 0.0 {
                        badges.push(tr_fmt("DUAL-WIELD OVERDRIVE {}s", &[&format!("{:.1}", sim.player().dual_wield_timer)]));
                    }
                    if let Some(first_comp) = sim.companions().first() {
                        badges.push(crate::i18n::shape_for_display(&format!(
                            "{} x{} ({:.0}s)",
                            tr_raw_upper(first_comp.kind.display_name()),
                            sim.companions().len(),
                            first_comp.ttl
                        )));
                    }
                    let (b_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(480.0, 20.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        b_rect.center(),
                        Align2::CENTER_CENTER,
                        &badges.join("   ·   "),
                        hud_font(13.5),
                        COLOR_XP_CYAN,
                        COLOR_INK,
                        1.4,
                    );
                }

                if sim.player().is_raging() {
                    let (a_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(460.0, 26.0), Sense::hover());
                    draw_outlined_text(
                        ui.painter(),
                        a_rect.center(),
                        Align2::CENTER_CENTER,
                        tr("BEAST CLAWS  ·  MELEE"),
                        display_font(20.0),
                        COLOR_CRIMSON,
                        COLOR_INK,
                        1.8,
                    );
                    ui.add_space(4.0);
                    ui.allocate_ui(EguiVec2::new(320.0, 22.0), |ui| {
                        draw_hud_bar(
                            ui,
                            (sim.player().rage_active_timer / 10.0).clamp(0.0, 1.0),
                            COLOR_CRIMSON,
                            &tr_fmt("SAVAGE CLAWS ACTIVE  ·  {}s", &[&format!("{:.1}", sim.player().rage_active_timer)]),
                        );
                    });
                } else {
                    let active = sim.weapons().active_slot().clone();
                    let stats = active.effective_stats();

                    let ammo_text = if stats.is_melee {
                        tr_raw("MELEE").to_string()
                    } else if stats.infinite_reserve {
                        format!("{} / ∞", active.mag_ammo)
                    } else {
                        format!("{} / {}", active.mag_ammo, active.reserve_ammo)
                    };
                    let (a_rect, _) =
                        ui.allocate_exact_size(EguiVec2::new(460.0, 26.0), Sense::hover());
                    let is_evolved = sim.run_build.is_evolved(active.id);
                    let run_lvl = sim.run_build.weapon_run_level(active.id);
                    let wpn_label = if is_evolved {
                        tr_fmt(
                            "★ {}  EVOLVED   ·   {}",
                            &[
                                &tr_raw_upper(sim.run_build.weapon_display_name(active.id)),
                                &ammo_text,
                            ],
                        )
                    } else {
                        crate::i18n::shape_for_display(&format!(
                            "{}  LV.{}+{}   ·   {}",
                            tr_raw_upper(sim.run_build.weapon_display_name(active.id)),
                            active.level,
                            run_lvl,
                            ammo_text
                        ))
                    };
                    draw_outlined_text(
                        ui.painter(),
                        a_rect.center(),
                        Align2::CENTER_CENTER,
                        &wpn_label,
                        display_font(19.0),
                        if active.mag_ammo == 0 && !stats.is_melee {
                            COLOR_CRIMSON
                        } else if is_evolved {
                            COLOR_XP_CYAN
                        } else {
                            COLOR_GOLD
                        },
                        COLOR_INK,
                        1.8,
                    );

                    if active.is_reloading() {
                        let frac = (1.0 - (active.reload_timer / stats.reload_time.max(0.05)))
                            .clamp(0.0, 1.0);
                        ui.allocate_ui(EguiVec2::new(260.0, 18.0), |ui| {
                            draw_hud_bar(ui, frac, COLOR_GOLD, tr("RELOADING..."));
                        });
                    }

                    ui.add_space(4.0);
                    let all_weapons = WeaponId::all();
                    for row in all_weapons.chunks(8) {
                        ui.horizontal(|ui| {
                            for &w in row {
                                let idx = w.index();
                                let slot = &sim.weapons().slots[idx];
                                let is_active = sim.weapons().active_index == idx;
                                let btn_label = if idx < 9 {
                                    crate::i18n::shape_for_display(&format!("{} {}", idx + 1, tr_raw(w.short_label())))
                                } else if idx == 9 {
                                    crate::i18n::shape_for_display(&format!("0 {}", tr_raw(w.short_label())))
                                } else {
                                    tr(w.short_label()).to_string()
                                };
                                let btn_style = if !slot.unlocked {
                                    ArcadeBtnStyle::MutedLocked
                                } else if is_active {
                                    ArcadeBtnStyle::Crimson
                                } else {
                                    ArcadeBtnStyle::Plaque
                                };
                                ui.add_enabled_ui(slot.unlocked, |ui| {
                                    if arcade_button(ui, &btn_label, btn_style, 72.0, 26.0)
                                        && sim.weapons_mut().switch_to(idx)
                                    {
                                        action.play_click = true;
                                    }
                                });
                            }
                        });
                    }
                }
            });
        });
}

fn draw_hud_bar(ui: &mut Ui, fraction: f32, fill: Color32, text: &str) {
    let desired = EguiVec2::new(ui.available_width().max(180.0), 20.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(
        rect.translate(EguiVec2::new(0.0, 2.0)),
        Rounding::same(5.0),
        Color32::from_rgba_unmultiplied(10, 6, 5, 175),
    );
    painter.rect_filled(rect, Rounding::same(5.0), Color32::from_rgb(24, 18, 17));
    let frac = fraction.clamp(0.0, 1.0);
    if frac > 0.005 {
        let fill_rect = Rect::from_min_size(
            rect.min + EguiVec2::new(1.5, 1.5),
            EguiVec2::new((rect.width() - 3.0) * frac, rect.height() - 3.0),
        );
        painter.rect_filled(fill_rect, Rounding::same(4.0), fill);
        let gloss = Rect::from_min_max(
            fill_rect.min + EguiVec2::new(2.0, 1.0),
            Pos2::new(fill_rect.max.x - 2.0, (fill_rect.min.y + 5.0).min(fill_rect.max.y)),
        );
        painter.rect_filled(
            gloss,
            Rounding::same(2.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 65),
        );
    }
    painter.rect_stroke(rect, Rounding::same(5.0), Stroke::new(2.0_f32, COLOR_INK));
    let bar_font = fit_font_id(ui, text, hud_font(13.0), (rect.width() - 12.0).max(40.0), 9.0);
    draw_outlined_text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        bar_font,
        Color32::WHITE,
        COLOR_INK,
        1.2,
    );
}

fn draw_tactical_radar(ui: &mut Ui, sim: &GameSimulation) {
    let size = 148.0;
    let (rect, _) = ui.allocate_exact_size(EguiVec2::splat(size), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let radius = size * 0.46;

    painter.circle_filled(
        center + EguiVec2::new(0.0, 2.0),
        radius + 4.0,
        Color32::from_rgba_unmultiplied(10, 6, 5, 185),
    );
    painter.circle_filled(center, radius + 2.0, Color32::from_rgb(22, 18, 18));
    painter.circle_stroke(center, radius + 2.0, Stroke::new(2.5_f32, COLOR_INK));
    painter.circle_stroke(center, radius - 0.5, Stroke::new(1.2_f32, COLOR_BRASS));
    painter.circle_stroke(
        center,
        radius * 0.5,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(180, 150, 90, 70)),
    );
    painter.line_segment(
        [Pos2::new(center.x - radius, center.y), Pos2::new(center.x + radius, center.y)],
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(180, 150, 90, 55)),
    );
    painter.line_segment(
        [Pos2::new(center.x, center.y - radius), Pos2::new(center.x, center.y + radius)],
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(180, 150, 90, 55)),
    );

    let ext = sim.active_scene().biome.arena_half_extents;
    let max_ext = ext.x.max(ext.y).max(10.0);
    let to_radar = |world_pos: glam::Vec3| -> Pos2 {
        let nx = (world_pos.x / max_ext).clamp(-1.0, 1.0);
        let nz = (world_pos.z / max_ext).clamp(-1.0, 1.0);
        Pos2::new(center.x + nx * radius * 0.85, center.y + nz * radius * 0.85)
    };

    for loot in sim.loots() {
        let col = match loot.kind {
            LootKind::Coin | LootKind::VictoryChest | LootKind::MegaLoot => COLOR_GOLD,
            LootKind::Medkit | LootKind::Clover => COLOR_CLOVER_GREEN,
            LootKind::AmmoCrate => COLOR_ARMOR_BLUE,
            LootKind::XpGem => COLOR_XP_CYAN,
            LootKind::SoulBox => Color32::from_rgb(190, 95, 255),
        };
        let r = match loot.kind {
            LootKind::VictoryChest => 4.0,
            LootKind::MegaLoot => 3.5,
            LootKind::SoulBox => 3.2,
            _ => 2.2,
        };
        painter.circle_filled(to_radar(loot.pos), r, col);
    }

    for z in sim.zombies() {
        if z.is_alive() {
            painter.circle_filled(to_radar(z.pos), 2.5, COLOR_CRIMSON);
        }
    }

    for b in sim.bosses() {
        if b.is_alive() {
            let p = to_radar(b.pos);
            painter.circle_filled(p, 4.5, Color32::from_rgb(255, 56, 212));
            painter.circle_stroke(p, 6.5, Stroke::new(1.2_f32, Color32::WHITE));
        }
    }

    if let Some(zone) = sim.pending_cutscene_zone() {
        let zp = to_radar(zone.pos);
        let pulse = 0.5 + 0.5 * (zone.pulse_time * 5.0).sin();
        painter.circle_stroke(
            zp,
            8.5 + 2.8 * pulse,
            Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(255, 70, 70, 200)),
        );
        painter.circle_filled(zp, 6.2, COLOR_CRIMSON);
        painter.circle_stroke(zp, 6.2, Stroke::new(1.2_f32, Color32::WHITE));
        painter.text(
            zp,
            Align2::CENTER_CENTER,
            "!",
            display_font(10.5),
            Color32::WHITE,
        );
    }

    for peer in &sim.coop_peers {
        if !peer.connected || !peer.player.is_alive() {
            continue;
        }
        let cp = to_radar(peer.player.position);
        let col = if peer.player.is_downed() {
            COLOR_CRIMSON
        } else {
            COLOR_ARMOR_BLUE
        };
        painter.circle_filled(cp, 4.0, col);
        painter.circle_stroke(cp, 5.2, Stroke::new(1.2_f32, Color32::WHITE));
    }

    let player = sim.player();
    let pp = to_radar(player.position);
    let fwd = player.aim_direction();
    let dir2 = EguiVec2::new(fwd.x, fwd.z).normalized();
    let perp = EguiVec2::new(-dir2.y, dir2.x);
    let tip = pp + dir2 * 6.5;
    let left = pp - dir2 * 4.0 + perp * 4.0;
    let right = pp - dir2 * 4.0 - perp * 4.0;
    painter.add(Shape::convex_polygon(
        vec![tip, left, right],
        Color32::WHITE,
        Stroke::new(1.2_f32, COLOR_GOLD),
    ));
}

fn draw_story_zone_marker(
    ctx: &egui::Context,
    sim: &GameSimulation,
    zone_screen_pos: Option<([f32; 2], bool)>,
) {
    let Some(zone) = sim.pending_cutscene_zone() else {
        return;
    };
    let Some(([px_x, px_y], in_front)) = zone_screen_pos else {
        return;
    };
    let ppp = ctx.pixels_per_point().max(0.5);
    let logical_pos = Pos2::new(px_x / ppp, px_y / ppp);
    let screen_rect = ctx.screen_rect();
    let safe_rect = screen_rect.shrink(48.0);
    let on_screen_rect = screen_rect.shrink(14.0);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("story_zone_marker"),
    ));
    let p = sim.player().position;
    let dist_m = glam::Vec2::new(zone.pos.x - p.x, zone.pos.z - p.z)
        .length()
        .round() as u32;
    let pulse = 0.5 + 0.5 * ((ctx.input(|i| i.time) as f32) * 5.0).sin();

    if in_front && on_screen_rect.contains(logical_pos) {
        let hud_band_min_x = screen_rect.center().x - 245.0;
        let hud_band_max_x = screen_rect.center().x + 245.0;
        let mut marker_pos = logical_pos;
        if marker_pos.x > hud_band_min_x && marker_pos.x < hud_band_max_x && marker_pos.y < 204.0 {
            marker_pos.y = 204.0;
        }
        painter.circle_stroke(
            marker_pos,
            22.0 + 4.5 * pulse,
            Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(255, 65, 55, 210)),
        );
        painter.circle_filled(marker_pos, 17.5, Color32::from_rgb(212, 24, 34));
        painter.circle_stroke(marker_pos, 17.5, Stroke::new(2.0_f32, Color32::WHITE));
        draw_outlined_text(
            &painter,
            marker_pos + EguiVec2::new(0.0, 0.5),
            Align2::CENTER_CENTER,
            "!",
            display_font(22.0),
            Color32::WHITE,
            COLOR_INK,
            1.6,
        );
        let pill_center = marker_pos + EguiVec2::new(0.0, 29.0);
        let pill_rect = Rect::from_center_size(pill_center, EguiVec2::new(156.0, 20.0));
        painter.rect_filled(
            pill_rect,
            Rounding::same(4.0),
            Color32::from_rgba_unmultiplied(28, 8, 10, 225),
        );
        painter.rect_stroke(
            pill_rect,
            Rounding::same(4.0),
            Stroke::new(1.2_f32, COLOR_CRIMSON),
        );
        painter.text(
            pill_center,
            Align2::CENTER_CENTER,
            crate::i18n::shape_for_display(&format!("{} · {}m", tr_raw(zone.prompt_label()), dist_m)),
            hud_font(11.5),
            COLOR_IVORY,
        );
    } else {
        let center = screen_rect.center();
        let mut dir = logical_pos - center;
        if dir.length_sq() < 1e-4 {
            dir = EguiVec2::new(0.0, -1.0);
        } else {
            dir = dir.normalized();
        }
        let half_w = (safe_rect.width() * 0.5).max(16.0);
        let half_h = (safe_rect.height() * 0.5).max(16.0);
        let tx = if dir.x.abs() > 1e-4 {
            half_w / dir.x.abs()
        } else {
            f32::INFINITY
        };
        let ty = if dir.y.abs() > 1e-4 {
            half_h / dir.y.abs()
        } else {
            f32::INFINITY
        };
        let t = tx.min(ty);
        let edge_pos = center + dir * t;

        let perp = EguiVec2::new(-dir.y, dir.x);
        let tip = edge_pos + dir * 22.0;
        let base_l = edge_pos + dir * 6.0 + perp * 9.0;
        let base_r = edge_pos + dir * 6.0 - perp * 9.0;
        painter.add(Shape::convex_polygon(
            vec![tip, base_l, base_r],
            COLOR_CRIMSON,
            Stroke::new(1.5_f32, Color32::WHITE),
        ));

        let badge_pos = edge_pos - dir * 8.0;
        painter.circle_filled(badge_pos, 15.0, Color32::from_rgb(208, 28, 36));
        painter.circle_stroke(badge_pos, 15.0, Stroke::new(1.8_f32, Color32::WHITE));
        painter.text(
            badge_pos,
            Align2::CENTER_CENTER,
            "!",
            display_font(18.0),
            Color32::WHITE,
        );
        draw_outlined_text(
            &painter,
            badge_pos + EguiVec2::new(0.0, 22.0),
            Align2::CENTER_CENTER,
            &format!("{dist_m}m"),
            hud_font(12.0),
            COLOR_IVORY,
            COLOR_INK,
            1.4,
        );
    }
}

fn draw_paused_modal(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    settings_return_id: egui::Id,
    action: &mut UiAction,
) {
    egui::Area::new(egui::Id::new("paused_backdrop"))
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            let screen_rect = ctx.screen_rect();
            ui.painter().rect_filled(
                screen_rect,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(10, 8, 8, 165),
            );
        });

    egui::Area::new(egui::Id::new("paused_modal"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(300.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(tr("PAUSED"))
                            .font(display_font(34.0))
                            .color(COLOR_GOLD),
                    );
                    ui.add_space(10.0);
                    if arcade_button(ui, tr("RESUME"), ArcadeBtnStyle::PlayGreen, 240.0, 44.0) {
                        action.command = UiCommand::Resume;
                        action.play_click = true;
                    }
                    if arcade_button(ui, tr("RESTART RUN"), ArcadeBtnStyle::AmberGold, 240.0, 42.0) {
                        action.command = UiCommand::RestartRun;
                        action.play_click = true;
                    }
                    if arcade_button(ui, tr("SETTINGS"), ArcadeBtnStyle::Plaque, 240.0, 42.0) {
                        ctx.data_mut(|d| d.insert_temp(settings_return_id, GameScreen::Paused));
                        sim.screen = GameScreen::Settings;
                        action.play_click = true;
                    }
                    if arcade_button(ui, tr("MAIN MENU"), ArcadeBtnStyle::Crimson, 240.0, 42.0) {
                        action.command = UiCommand::AbandonToMenu;
                        action.play_click = true;
                    }
                });
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_end_screen(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    net_status: &NetStatus,
    victory: bool,
    action: &mut UiAction,
) {
    let m = sim.mission();
    let biome = m.biome;
    let is_endless = sim.game_mode == GameMode::Endless;
    let kills = m.current_kills;
    let current_wave = m.current_wave;
    let target_waves = m.target_waves;
    let score = m.score;
    let gold_earned = m.gold_earned;
    let mins = (m.elapsed_seconds as u32) / 60;
    let secs = (m.elapsed_seconds as u32) % 60;
    let best_combo = sim.combo().best_combo;

    egui::Area::new(egui::Id::new("end_screen_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(420.0);
                ui.vertical_centered(|ui| {
                    let title = if victory {
                        tr("MISSION VICTORY!")
                    } else if is_endless {
                        tr("ENDLESS RUN ENDED")
                    } else {
                        tr("GAME OVER")
                    };
                    let color = if victory { COLOR_GOLD } else { COLOR_CRIMSON };
                    ui.label(RichText::new(title).font(display_font(36.0)).color(color));
                    ui.label(
                        RichText::new(crate::i18n::shape_for_display(&format!(
                            "{}  ·  {}",
                            tr_raw(biome.display_name()),
                            if is_endless { tr_raw("Endless") } else { tr_raw("Campaign") }
                        )))
                        .color(COLOR_TEXT_MUTED),
                    );
                    ui.separator();

                    let wave_str = if is_endless {
                        tr_fmt("Wave: {} (Endless)", &[&current_wave])
                    } else {
                        tr_fmt("Wave: {}/{}", &[&current_wave, &target_waves])
                    };
                    ui.label(tr_fmt("Kills: {}   |   {}", &[&kills, &wave_str]));
                    ui.label(tr_fmt("Score: {}   |   Best Combo: {}x", &[&score, &best_combo]));
                    ui.label(
                        RichText::new(tr_fmt(
                            "Gold Earned: +{}   |   Time: {}:{}",
                            &[&gold_earned, &format!("{mins:02}"), &format!("{secs:02}")],
                        ))
                        .color(COLOR_GOLD),
                    );
                    ui.label(
                        RichText::new(tr_fmt(
                            "Run Level: LV.{}   |   Evolved Weapons: {}",
                            &[&sim.run_build.level, &sim.run_build.evolved_count()],
                        ))
                        .color(COLOR_XP_CYAN),
                    );

                    ui.add_space(12.0);
                    if net_status.role != NetRole::Offline {
                        if net_status.role == NetRole::Host {
                            if arcade_button(
                                ui,
                                tr("RETURN TO LOBBY"),
                                ArcadeBtnStyle::PlayGreen,
                                280.0,
                                44.0,
                            ) {
                                action.command = UiCommand::ReturnToOnlineLobby;
                                action.play_click = true;
                            }
                        } else if arcade_button(
                            ui,
                            tr("LEAVE ROOM"),
                            ArcadeBtnStyle::Crimson,
                            280.0,
                            44.0,
                        ) {
                            action.command = UiCommand::LeaveOnlineRoom;
                            action.play_click = true;
                        }
                    } else {
                        if victory {
                            let all = BiomeId::all();
                            let next_biome = all
                                .iter()
                                .position(|b| *b == biome)
                                .and_then(|i| all.get(i + 1).copied());
                            if let Some(next) = next_biome {
                                if arcade_button(
                                    ui,
                                    &tr_fmt("NEXT: {}", &[&tr_raw_upper(next.display_name())]),
                                    ArcadeBtnStyle::PlayGreen,
                                    280.0,
                                    44.0,
                                ) {
                                    sim.selected_biome = next;
                                    action.command = UiCommand::StartNewRun;
                                    action.play_click = true;
                                }
                            }
                        }
                        let retry_style = if victory {
                            ArcadeBtnStyle::AmberGold
                        } else {
                            ArcadeBtnStyle::PlayGreen
                        };
                        if arcade_button(ui, tr("RETRY STAGE"), retry_style, 280.0, 42.0) {
                            action.command = UiCommand::RestartRun;
                            action.play_click = true;
                        }
                        if arcade_button(ui, tr("UPGRADES SHOP"), ArcadeBtnStyle::AmberGold, 280.0, 42.0) {
                            sim.screen = GameScreen::Shop;
                            action.play_click = true;
                        }
                    }
                    if arcade_button(ui, tr("MAIN MENU"), ArcadeBtnStyle::Plaque, 280.0, 42.0) {
                        action.command = UiCommand::AbandonToMenu;
                        action.play_click = true;
                    }
                });
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_fps_counter(ctx: &egui::Context, stats: &DebugHudStats) {
    egui::Area::new(egui::Id::new("hud_fps_counter"))
        .anchor(Align2::RIGHT_BOTTOM, EguiVec2::new(-16.0, -14.0))
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(EguiVec2::new(98.0, 32.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(
                rect,
                Rounding::same(7.0),
                Color32::from_rgba_unmultiplied(24, 18, 16, 225),
            );
            p.rect_stroke(rect, Rounding::same(7.0), Stroke::new(2.2_f32, COLOR_INK));
            let col = if stats.fps >= 55.0 {
                COLOR_CLOVER_GREEN
            } else if stats.fps >= 30.0 {
                COLOR_GOLD
            } else {
                COLOR_CRIMSON
            };
            draw_outlined_text(
                p,
                rect.center(),
                Align2::CENTER_CENTER,
                &format!("{:.0} FPS", stats.fps),
                display_font(16.0),
                col,
                COLOR_INK,
                1.6,
            );
        });
}

fn draw_debug_profiler(ctx: &egui::Context, stats: &DebugHudStats, show_debug: &mut bool) {
    egui::Window::new(tr("F3 Debug Profiler"))
        .open(show_debug)
        .anchor(Align2::LEFT_BOTTOM, EguiVec2::new(14.0, -14.0))
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(format!(
                "FPS: {:.1}  ({:.2} ms)",
                stats.fps, stats.frame_time_ms
            ));
            ui.label(tr_fmt(
                "Entities: {}  |  Enemies: {}",
                &[&stats.entity_count, &stats.enemy_count],
            ));
            ui.label(tr_fmt(
                "Draw Calls: {}  |  Triangles: {}",
                &[&stats.draw_calls, &stats.triangle_count],
            ));
            ui.label(tr_fmt(
                "Process Memory: {} MB",
                &[&format!("{:.1}", stats.memory_mb)],
            ));
            ui.label(format!("GPU: {} ({})", stats.gpu_name, stats.gpu_backend));
        });
}

fn draw_level_up_modal(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let thumbs = UiThumbnails::get(ctx);
    let choices = sim.run_build.active_choices.clone();
    let run_lvl = sim.run_build.level;

    egui::Area::new(egui::Id::new("levelup_backdrop"))
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            let screen_rect = ctx.screen_rect();
            ui.painter().rect_filled(
                screen_rect,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(8, 10, 14, 178),
            );
        });

    egui::Area::new(egui::Id::new("levelup_modal"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_width(780.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(tr_fmt("LEVEL {}  —  CHOOSE YOUR UPGRADE", &[&run_lvl]))
                            .font(display_font(30.0))
                            .color(COLOR_GOLD),
                    );
                    ui.label(
                        RichText::new(tr("[1] [2] [3] or Click"))
                            .size(13.5)
                            .color(COLOR_TEXT_MUTED),
                    );
                    ui.add_space(12.0);

                    if choices.is_empty() {
                        if arcade_button(ui, tr("CONTINUE"), ArcadeBtnStyle::PlayGreen, 200.0, 42.0) {
                            sim.screen = GameScreen::Playing;
                            action.play_click = true;
                        }
                    } else {
                        ui.horizontal(|ui| {
                            for (idx, choice) in choices.iter().enumerate().take(3) {
                                let is_evo = matches!(choice, RunUpgradeChoice::EvolveWeapon(_));
                                let border_col = if is_evo {
                                    COLOR_GOLD
                                } else {
                                    COLOR_BORDER
                                };
                                let fill_col = if is_evo {
                                    Color32::from_rgb(48, 36, 22)
                                } else {
                                    COLOR_PLAQUE_ALT
                                };
                                Frame::none()
                                    .fill(fill_col)
                                    .stroke(Stroke::new(2.0_f32, border_col))
                                    .rounding(Rounding::same(8.0))
                                    .inner_margin(Margin::same(12.0))
                                    .show(ui, |ui| {
                                        ui.set_width(226.0);
                                        ui.set_min_height(282.0);
                                        ui.vertical_centered(|ui| {
                                            ui.label(
                                                RichText::new(tr(choice.category_tag()))
                                                    .font(hud_font(14.0))
                                                    .color(if is_evo {
                                                        COLOR_GOLD
                                                    } else {
                                                        COLOR_XP_CYAN
                                                    }),
                                            );
                                            ui.add_space(6.0);

                                            let (tex, desc, rank_line) = match *choice {
                                                RunUpgradeChoice::EvolveWeapon(w) => {
                                                    let spec = evolution_spec(w);
                                                    (
                                                        thumbs.weapon(w),
                                                        tr_wrap(spec.effect_summary, 30),
                                                        tr_fmt(
                                                            "Catalyst: {} MAX",
                                                            &[&tr_raw(spec.catalyst.display_name())],
                                                        ),
                                                    )
                                                }
                                                RunUpgradeChoice::UpgradeWeapon(w) => {
                                                    let cur = sim.run_build.weapon_run_level(w);
                                                    let spec = evolution_spec(w);
                                                    (
                                                        thumbs.weapon(w),
                                                        crate::i18n::tr_fmt_wrap(
                                                            "+14% damage & +7% fire rate. Evolves with {} at Rank 3.",
                                                            &[&tr_raw(spec.catalyst.display_name())],
                                                            30,
                                                        ),
                                                        tr_fmt("Rank {} -> {}", &[&cur, &(cur + 1).min(5)]),
                                                    )
                                                }
                                                RunUpgradeChoice::Passive(p) => {
                                                    let cur = sim.run_build.passive_level(p);
                                                    (
                                                        thumbs.run_passive(p),
                                                        tr_wrap(p.description(), 30),
                                                        tr_fmt("Rank {} -> {} / {}", &[&cur, &(cur + 1), &p.max_level()]),
                                                    )
                                                }
                                                RunUpgradeChoice::Tactical(t) => (
                                                    thumbs.tactical(t),
                                                    tr_wrap(t.description(), 30),
                                                    tr("Instant Tactical Supply").to_string(),
                                                ),
                                            };

                                            draw_thumb_box(
                                                ui,
                                                tex,
                                                EguiVec2::new(76.0, 76.0),
                                                is_evo,
                                                false,
                                            );
                                            ui.add_space(8.0);
                                            ui.label(
                                                RichText::new(choice.title())
                                                    .font(display_font(17.0))
                                                    .color(COLOR_IVORY),
                                            );
                                            ui.label(
                                                RichText::new(rank_line)
                                                    .font(hud_font(13.0))
                                                    .color(COLOR_GOLD),
                                            );
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(desc)
                                                    .size(13.0)
                                                    .color(COLOR_TEXT_MUTED),
                                            );
                                            ui.add_space(10.0);

                                            let btn_label = if is_evo {
                                                tr_fmt("[{}] EVOLVE!", &[&(idx + 1)])
                                            } else {
                                                tr_fmt("[{}] SELECT", &[&(idx + 1)])
                                            };
                                            let btn_style = if is_evo {
                                                ArcadeBtnStyle::AmberGold
                                            } else {
                                                ArcadeBtnStyle::PlayGreen
                                            };
                                            if arcade_button(ui, &btn_label, btn_style, 196.0, 38.0)
                                            {
                                                action.command = UiCommand::PickLevelUp(idx);
                                                action.play_click = true;
                                            }
                                        });
                                    });
                            }
                        });
                        if sim.run_build.rerolls_left > 0 {
                            ui.add_space(10.0);
                            if arcade_button(
                                ui,
                                &tr_fmt("[R] REROLL ({})", &[&sim.run_build.rerolls_left]),
                                ArcadeBtnStyle::Plaque,
                                180.0,
                                34.0,
                            ) {
                                action.command = UiCommand::RerollLevelUp;
                                action.play_click = true;
                            }
                        }
                    }
                });
                draw_plaque_inner_trim(ui, COLOR_GOLD);
            });
        });
}

fn draw_challenges_screen(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let all = ChallengeId::all();
    let done_count = all
        .iter()
        .filter(|id| sim.progression().completed_challenges.contains(id))
        .count();

    egui::Area::new(egui::Id::new("challenges_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(640.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr("CHALLENGES"))
                            .font(display_font(28.0))
                            .color(COLOR_GOLD),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(tr_fmt("{} / {} CLEARED", &[&done_count, &all.len()]))
                                .font(display_font(18.0))
                                .color(COLOR_CLOVER_GREEN),
                        );
                    });
                });
                ui.separator();

                egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                    for id in all {
                        let done = sim.progression().completed_challenges.contains(&id);
                        Frame::none()
                            .fill(COLOR_PLAQUE_ALT)
                            .stroke(Stroke::new(
                                1.5_f32,
                                if done { COLOR_CLOVER_GREEN } else { COLOR_BORDER },
                            ))
                            .rounding(Rounding::same(6.0))
                            .inner_margin(Margin::same(10.0))
                            .show(ui, |ui| {
                                ui.set_width(600.0);
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(tr(id.title()))
                                                .font(display_font(18.0))
                                                .color(if done {
                                                    COLOR_GOLD
                                                } else {
                                                    COLOR_IVORY
                                                }),
                                        );
                                        ui.label(
                                            RichText::new(tr_wrap(id.description(), 56))
                                                .size(13.5)
                                                .color(COLOR_TEXT_MUTED),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if done {
                                                ui.label(
                                                    RichText::new(tr("[COMPLETED]"))
                                                        .font(hud_font(15.0))
                                                        .color(COLOR_CLOVER_GREEN),
                                                );
                                            } else {
                                                ui.label(
                                                    RichText::new(tr("[IN PROGRESS]"))
                                                        .font(hud_font(15.0))
                                                        .color(COLOR_TEXT_MUTED),
                                                );
                                            }
                                            ui.add_space(8.0);
                                            ui.label(
                                                RichText::new(format!("+{}G", id.reward_gold()))
                                                    .font(display_font(16.0))
                                                    .color(COLOR_GOLD),
                                            );
                                        },
                                    );
                                });
                            });
                        ui.add_space(4.0);
                    }
                });

                ui.add_space(10.0);
                if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::Plaque, 160.0, 40.0) {
                    sim.screen = GameScreen::MainMenu;
                    action.play_click = true;
                }
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}


fn draw_story_select(ctx: &egui::Context, sim: &mut GameSimulation, action: &mut UiAction) {
    let thumbs = UiThumbnails::get(ctx);
    let next_idx = sim.progression().next_story_chapter_idx();
    egui::Area::new(egui::Id::new("story_select_area"))
        .anchor(Align2::CENTER_CENTER, EguiVec2::ZERO)
        .show(ctx, |ui| {
            plaque_frame().show(ui, |ui| {
                ui.set_min_width(820.0);
                ui.set_max_width(860.0);
                draw_screen_header(ui, tr("STORY MODE"), sim.progression().gold);

                ui.label(
                    RichText::new(tr("Rescue Jenny from Metusalem."))
                        .size(14.0)
                        .color(COLOR_IVORY),
                );
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .id_salt("story_chapters_scroll")
                    .max_height(430.0)
                    .show(ui, |ui| {
                        for ch in STORY_CHAPTERS.iter() {
                            let cleared = sim
                                .progression()
                                .story_completed_chapters
                                .contains(&ch.biome);
                            let unlocked = sim.progression().is_story_chapter_unlocked(ch.index)
                                || sim.progression().is_biome_unlocked(ch.biome);
                            let is_next = ch.index == next_idx;
                            let bg = if is_next {
                                Color32::from_rgb(56, 36, 26)
                            } else {
                                COLOR_PLAQUE_ALT
                            };
                            let stroke = Stroke::new(
                                2.0_f32,
                                if is_next { COLOR_GOLD } else { COLOR_BORDER },
                            );

                            Frame::none()
                                .fill(bg)
                                .stroke(stroke)
                                .rounding(Rounding::same(8.0))
                                .inner_margin(Margin::symmetric(12.0, 9.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        draw_thumb_box(
                                            ui,
                                            thumbs.stage(ch.biome),
                                            EguiVec2::new(104.0, 60.0),
                                            is_next,
                                            !unlocked,
                                        );
                                        ui.add_space(8.0);
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(tr(ch.title))
                                                        .font(display_font(17.5))
                                                        .color(COLOR_GOLD),
                                                );
                                                if cleared {
                                                    ui.label(
                                                        RichText::new(tr("[CLEARED]"))
                                                            .font(hud_font(13.5))
                                                            .color(COLOR_CLOVER_GREEN),
                                                    );
                                                } else if !unlocked {
                                                    ui.label(
                                                        RichText::new(tr("[LOCKED]"))
                                                            .font(hud_font(13.5))
                                                            .color(COLOR_CRIMSON),
                                                    );
                                                }
                                            });
                                            ui.label(
                                                RichText::new(tr_fmt(
                                                    "{}  ·  BOSS: {}",
                                                    &[
                                                        &tr_raw_upper(ch.subtitle),
                                                        &tr_raw_upper(ch.boss.display_name()),
                                                    ],
                                                ))
                                                .size(12.5)
                                                .color(COLOR_XP_CYAN),
                                            );
                                            ui.label(
                                                RichText::new(tr_wrap(ch.summary, 68))
                                                    .size(12.5)
                                                    .color(COLOR_TEXT_MUTED),
                                            );
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if unlocked {
                                                    if arcade_button(
                                                        ui,
                                                        tr("PLAY CHAPTER"),
                                                        ArcadeBtnStyle::PlayGreen,
                                                        148.0,
                                                        38.0,
                                                    ) {
                                                        action.command =
                                                            UiCommand::StartStoryChapter(ch.index);
                                                        action.play_click = true;
                                                    }
                                                } else {
                                                    ui.add_enabled_ui(false, |ui| {
                                                        arcade_button(
                                                            ui,
                                                            tr("LOCKED"),
                                                            ArcadeBtnStyle::MutedLocked,
                                                            130.0,
                                                            38.0,
                                                        );
                                                    });
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(5.0);
                        }
                    });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if arcade_button(ui, tr("BACK"), ArcadeBtnStyle::Plaque, 160.0, 40.0) {
                        sim.screen = GameScreen::MainMenu;
                        action.play_click = true;
                    }
                    if arcade_button(
                        ui,
                        tr("CONTINUE STORY"),
                        ArcadeBtnStyle::AmberGold,
                        210.0,
                        40.0,
                    ) {
                        action.command = UiCommand::StartStoryChapter(next_idx);
                        action.play_click = true;
                    }
                });
                draw_plaque_inner_trim(ui, COLOR_BRASS);
            });
        });
}

fn draw_cutscene_overlay(
    ctx: &egui::Context,
    sim: &mut GameSimulation,
    action: &mut UiAction,
    cutscene_frame: Option<(egui::TextureId, [f32; 2])>,
    voice_playing: bool,
) {
    let Some(ref cs) = sim.active_cutscene else {
        return;
    };
    let thumbs = UiThumbnails::get(ctx);
    let ch = cs.current_chapter();
    let lines = cs.current_lines();
    let line = cs.current_line();
    let revealed = cs.revealed_text();
    let screen_rect = ctx.screen_rect();
    let bar_col = Color32::from_rgba_unmultiplied(8, 6, 6, 245);

    if let Some((tex_id, [vw, vh])) = cutscene_frame {
        let vp_rect = Rect::from_min_max(
            Pos2::new(0.0, 72.0),
            Pos2::new(screen_rect.width(), (screen_rect.height() - 168.0).max(73.0)),
        );
        egui::Area::new(egui::Id::new("cutscene_blender_vfx_viewport"))
            .order(egui::Order::Background)
            .fixed_pos(vp_rect.min)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(vp_rect.size(), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, Rounding::ZERO, Color32::BLACK);

                // Aspect-preserving cover UV calculation so 2.67:1 Cycles render fills edge-to-edge
                let dst_aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
                let src_aspect = (vw / vh.max(1.0)).max(0.01);
                let uv = if src_aspect > dst_aspect {
                    let keep_u = (dst_aspect / src_aspect).clamp(0.1, 1.0);
                    let pad_u = 0.5 * (1.0 - keep_u);
                    Rect::from_min_max(Pos2::new(pad_u, 0.0), Pos2::new(1.0 - pad_u, 1.0))
                } else {
                    let keep_v = (src_aspect / dst_aspect).clamp(0.1, 1.0);
                    let pad_v = 0.5 * (1.0 - keep_v);
                    Rect::from_min_max(Pos2::new(0.0, pad_v), Pos2::new(1.0, 1.0 - pad_v))
                };
                p.image(tex_id, rect, uv, Color32::WHITE);

                // Subtle top/bottom cinema edge feathering
                let feather = Color32::from_rgba_unmultiplied(0, 0, 0, 90);
                p.rect_filled(
                    Rect::from_min_max(rect.min, Pos2::new(rect.max.x, (rect.min.y + 18.0).min(rect.max.y))),
                    Rounding::ZERO,
                    feather,
                );
                p.rect_filled(
                    Rect::from_min_max(Pos2::new(rect.min.x, (rect.max.y - 18.0).max(rect.min.y)), rect.max),
                    Rounding::ZERO,
                    feather,
                );
            });
    }

    // Top Cinema Letterbox Black Bar
    egui::Area::new(egui::Id::new("cutscene_top_letterbox"))
        .fixed_pos(Pos2::ZERO)
        .show(ctx, |ui| {
            let (rect, _) =
                ui.allocate_exact_size(EguiVec2::new(screen_rect.width(), 72.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, Rounding::ZERO, bar_col);
            draw_outlined_text(
                p,
                Pos2::new(rect.left() + 26.0, rect.center().y),
                Align2::LEFT_CENTER,
                &crate::i18n::shape_for_display(&format!(
                    "{}  ·  {}",
                    tr_raw(ch.title),
                    tr_raw_upper(ch.subtitle)
                )),
                display_font(20.0),
                COLOR_GOLD,
                COLOR_INK,
                1.8,
            );
            if cutscene_frame.is_some() {
                let badge_rect = Rect::from_center_size(
                    Pos2::new(rect.right() - 285.0, rect.center().y),
                    EguiVec2::new(186.0, 26.0),
                );
                p.rect_filled(badge_rect, Rounding::same(6.0), Color32::from_rgba_unmultiplied(32, 22, 16, 235));
                p.rect_stroke(badge_rect, Rounding::same(6.0), Stroke::new(1.2_f32, COLOR_GOLD));
                p.text(
                    badge_rect.center(),
                    Align2::CENTER_CENTER,
                    tr("BLENDER CYCLES 3D VFX"),
                    hud_font(12.0),
                    COLOR_GOLD,
                );
            }
            draw_outlined_text(
                p,
                Pos2::new(rect.right() - 26.0, rect.center().y),
                Align2::RIGHT_CENTER,
                &crate::i18n::shape_for_display(&format!(
                    "{}  ({}/{})",
                    tr_raw(cs.beat.badge_label()),
                    cs.line_index + 1,
                    lines.len()
                )),
                hud_font(16.0),
                COLOR_XP_CYAN,
                COLOR_INK,
                1.5,
            );
        });

    // Bottom Cinema Letterbox Bar + Framed Portrait Dialogue Box
    egui::Area::new(egui::Id::new("cutscene_bottom_letterbox"))
        .anchor(Align2::CENTER_BOTTOM, EguiVec2::ZERO)
        .show(ctx, |ui| {
            let (bar_rect, _) =
                ui.allocate_exact_size(EguiVec2::new(screen_rect.width(), 168.0), Sense::hover());
            ui.painter().rect_filled(bar_rect, Rounding::ZERO, bar_col);

            let box_rect = Rect::from_center_size(
                bar_rect.center(),
                EguiVec2::new((screen_rect.width() - 80.0).min(980.0), 144.0),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(box_rect), |ui| {
                Frame::none()
                    .fill(COLOR_PLAQUE_BG)
                    .stroke(Stroke::new(2.2_f32, COLOR_BRASS))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            draw_thumb_box(
                                ui,
                                thumbs.portrait(line.portrait_file),
                                EguiVec2::splat(112.0),
                                true,
                                false,
                            );
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.set_min_width((box_rect.width() - 330.0).max(260.0));
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(tr(line.speaker_name))
                                            .font(display_font(21.0))
                                            .color(COLOR_GOLD),
                                    );
                                    ui.add_space(10.0);
                                    let (status_label, status_col) = if voice_playing {
                                        (tr("LIVE · SPEAKING"), COLOR_CLOVER_GREEN)
                                    } else {
                                        (tr("READY · NEXT TURN"), COLOR_XP_CYAN)
                                    };
                                    ui.label(
                                        RichText::new(status_label)
                                            .font(hud_font(12.0))
                                            .color(status_col),
                                    );
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(shape_wrapped_for_display(&revealed, 64))
                                        .size(18.0)
                                        .color(COLOR_TEXT_PRIMARY),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Max),
                                |ui| {
                                    ui.vertical(|ui| {
                                        if arcade_button(
                                            ui,
                                            tr("[SPACE] NEXT"),
                                            ArcadeBtnStyle::PlayGreen,
                                            158.0,
                                            44.0,
                                        ) {
                                            action.command = UiCommand::CutsceneNext;
                                            action.play_click = true;
                                        }
                                        ui.add_space(8.0);
                                        if arcade_button(
                                            ui,
                                            tr("[ESC] SKIP"),
                                            ArcadeBtnStyle::Plaque,
                                            158.0,
                                            38.0,
                                        ) {
                                            action.command = UiCommand::CutsceneSkip;
                                            action.play_click = true;
                                        }
                                    });
                                },
                            );
                        });
                    });
            });
        });
}

#[cfg(test)]
mod i18n_parity_tests {
    use super::*;

    #[test]
    fn biome_display_keys_match_engine_scene() {
        let actual: Vec<&'static str> = BiomeId::all().iter().map(|b| b.display_name()).collect();
        assert_eq!(actual, BIOME_DISPLAY_KEYS.to_vec());
    }

    #[test]
    fn graphics_preset_keys_match_engine_core() {
        let actual: Vec<&'static str> = GraphicsPreset::ALL.iter().map(|p| p.label()).collect();
        assert_eq!(actual, GRAPHICS_PRESET_KEYS.to_vec());
    }
}
