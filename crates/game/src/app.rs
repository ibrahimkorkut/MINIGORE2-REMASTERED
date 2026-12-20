//! Master `GameApp` integration uniting simulation, 3D PBR rendering, skeletal animation,
//! spatial audio, VFX, egui HUD/menus, save persistence, and CLI smoke/benchmark hooks.

use crate::save::{load_profile, save_profile};
use crate::simulation::{biome_from_idx, biome_to_idx, character_to_idx, GameSimulation};
use crate::story::cinematic_player::{cinematic_clip_path, CutsceneVideoPlayer};
use crate::story::StoryBeat;
use crate::types::{
    AudioTrigger, BossKind, CharacterId, GameMode, GameScreen, VoiceEvent, VoicePack, WeaponId,
    ZombieKind,
};
use crate::ui::{apply_theme, draw_ui, DebugHudStats, OnlineUiState, SettingsTab, UiAction, UiCommand};
use crate::vfx::{
    build_vfx_cube_model, build_vfx_decal_model_with_tex, build_vfx_glow_model,
    build_vfx_muzzle_model, build_vfx_projectile_model, build_vfx_red_cube_model,
    build_vfx_red_ring_model, build_vfx_reticle_model, VfxSystem, MESH_VFX_CUBE, MESH_VFX_GLOW,
    MESH_VFX_MUZZLE, MESH_VFX_PROJECTILE, MESH_VFX_RED_CUBE, MESH_VFX_RED_RING, MESH_VFX_RETICLE,
};
use engine_animation::{compute_skin_matrices, AnimationPlayer, MAX_JOINTS};
use engine_assets::{load_manifest_assets, AssetManifest, AssetRegistry};
use engine_audio::AudioManager;
use engine_core::{EngineConfig, EngineContext, GameApp, InputState};
use engine_net::{NetEvent, NetMode, NetPlayerInput, NetRole, NetSession, NetStatus};
use engine_renderer::{InstanceRaw, RenderStats, RenderSubmission, Renderer, TopDownCamera};
use engine_scene::{is_sphere_visible, BiomeId};
use glam::{Mat4, Quat, Vec3};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use sysinfo::{Pid, ProcessesToUpdate, System};
use winit::event::{MouseButton, WindowEvent};
use winit::keyboard::KeyCode;
use winit::window::Window;

pub const CONFIG_PATH: &str = "minigore2_config.toml";
pub const SAVE_PATH: &str = "minigore2_save.json";
pub const MANIFEST_PATH: &str = "assets/asset_manifest.json";
pub const AUDIO_MANIFEST_PATH: &str = "assets/audio/audio_manifest.json";

#[derive(Debug, Clone, serde::Deserialize)]
pub struct AudioManifestEntry {
    pub id: String,
    pub path: String,
    pub kind: String,
}

/// All 19 WAV sound IDs stored under `assets/audio/<id>.wav`.
pub const ALL_AUDIO_IDS: [&str; 19] = [
    "pistol_fire",
    "shotgun_fire",
    "rifle_fire",
    "minigun_fire",
    "grenade_fire",
    "chainsaw_loop",
    "reload",
    "explosion",
    "zombie_groan",
    "zombie_hit",
    "zombie_death",
    "player_hit",
    "coin_pickup",
    "medkit_pickup",
    "rage_activate",
    "boss_roar",
    "ui_click",
    "bgm_combat",
    "bgm_menu",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MusicTrack {
    Menu,
    SunnyLake,
    FrozenPlains,
    Graveyard,
    NightForest,
}

#[derive(Debug, Clone)]
struct MenuStormState {
    next_strike_in: f32,
    flash: f32,
    silhouette_vis: f32,
    strike_elapsed: Option<f32>,
    strike_count: u32,
    forced_flash: Option<f32>,
}

impl MenuStormState {
    const STRIKE_DURATION: f32 = 1.35;
    const INTERVALS: [f32; 5] = [2.4, 4.4, 3.3, 5.2, 3.9];

    fn new() -> Self {
        Self {
            next_strike_in: 2.2,
            flash: 0.0,
            silhouette_vis: 0.0,
            strike_elapsed: None,
            strike_count: 0,
            forced_flash: None,
        }
    }

    #[inline]
    fn intensity(&self) -> f32 {
        self.forced_flash.unwrap_or(self.flash).clamp(0.0, 1.0)
    }

    #[inline]
    fn silhouette_visibility(&self) -> f32 {
        self.forced_flash.unwrap_or(self.silhouette_vis).clamp(0.0, 1.0)
    }

    #[cfg(test)]
    #[inline]
    fn shows_silhouettes(&self) -> bool {
        self.silhouette_visibility() > 0.01
    }

    /// Advances the storm lightning clock; returns `true` on the frame a new strike begins.
    fn update(&mut self, dt: f32) -> bool {
        let dt = dt.max(0.0);
        let mut started = false;
        if let Some(t) = self.strike_elapsed.as_mut() {
            *t += dt;
            if *t >= Self::STRIKE_DURATION {
                self.strike_elapsed = None;
                self.flash = 0.0;
            } else {
                let x = *t;
                // Smooth double-flicker lightning envelope: eased rise -> dip -> re-strike -> long tail.
                self.flash = if x < 0.09 {
                    let u = (x / 0.09).clamp(0.0, 1.0);
                    u * u * (3.0 - 2.0 * u)
                } else if x < 0.19 {
                    let u = ((x - 0.09) / 0.10).clamp(0.0, 1.0);
                    1.0 - (u * u * (3.0 - 2.0 * u)) * 0.72
                } else if x < 0.28 {
                    let u = ((x - 0.19) / 0.09).clamp(0.0, 1.0);
                    0.28 + (u * u * (3.0 - 2.0 * u)) * 0.66
                } else {
                    let u = ((x - 0.28) / (Self::STRIKE_DURATION - 0.28)).clamp(0.0, 1.0);
                    0.94 * (1.0 - u).powi(2)
                };
            }
        } else {
            self.flash = 0.0;
            self.next_strike_in -= dt;
            if self.next_strike_in <= 0.0 {
                self.strike_elapsed = Some(0.0);
                self.flash = 0.0;
                self.strike_count = self.strike_count.wrapping_add(1);
                let idx = (self.strike_count as usize) % Self::INTERVALS.len();
                self.next_strike_in = Self::INTERVALS[idx];
                started = true;
            }
        }

        let target_vis = self.flash.powf(0.60);
        let rate = if target_vis >= self.silhouette_vis { 7.5 } else { 1.35 };
        self.silhouette_vis += (target_vis - self.silhouette_vis) * (1.0 - (-dt * rate).exp());
        if self.silhouette_vis < 0.004 && self.flash <= 0.004 {
            self.silhouette_vis = 0.0;
        }
        started
    }
}

#[inline]
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[derive(Debug, Default, Clone, Copy)]
struct PendingFixedInput {
    reload: bool,
    dash: bool,
    rage: bool,
    ability: bool,
    weapon_switch: Option<usize>,
    scroll_steps: i32,
}

/// Top-level `GameApp` driving Minigore 2: Zombies Remastered.
pub struct MinigoreApp {
    pub sim: GameSimulation,
    assets: AssetRegistry,
    audio: AudioManager,
    renderer: Option<Renderer>,
    camera: TopDownCamera,
    vfx: VfxSystem,

    player_anim: AnimationPlayer,
    menu_monster_anim: AnimationPlayer,
    zombie_anims: HashMap<u32, AnimationPlayer>,
    boss_anims: HashMap<u32, AnimationPlayer>,
    menu_storm: MenuStormState,

    show_debug: bool,
    debug_stats: DebugHudStats,
    sysinfo_system: System,
    sysinfo_pid: Option<Pid>,
    memory_refresh_timer: f32,

    active_music: Option<MusicTrack>,
    prev_screen: GameScreen,
    last_render_stats: RenderStats,

    smoke_test_start_playing: bool,
    initial_screen: Option<GameScreen>,
    smoke_biome: Option<BiomeId>,
    smoke_hero: Option<CharacterId>,
    smoke_near_fence: bool,
    smoke_trigger_ability: bool,
    smoke_rage: bool,
    smoke_showcase_v16: bool,
    smoke_story_chapter: Option<usize>,
    smoke_story_beat: Option<StoryBeat>,
    smoke_story_finale: bool,
    smoke_story_zone: bool,
    smoke_menu_lightning: bool,
    smoke_settings_tab: Option<SettingsTab>,
    cutscene_video: Option<CutsceneVideoPlayer>,
    cutscene_video_key: Option<(usize, StoryBeat)>,
    smoke_test_frames: Option<u32>,
    screenshot_path: Option<std::path::PathBuf>,
    last_aim_world: Vec3,
    vox_cooldown: f32,
    vox_counter: usize,
    total_fps_samples: f64,
    total_fps_frames: u64,
    pending_fixed_input: PendingFixedInput,
    fixed_consumed_this_frame: bool,

    net: Option<NetSession>,
    net_status_cache: NetStatus,
    online_ui: OnlineUiState,
    peer_anims: HashMap<u8, AnimationPlayer>,
    snapshot_accum: f32,
    input_seq: u32,
}

impl Default for MinigoreApp {
    fn default() -> Self {
        Self::new(false, None)
    }
}

fn resolve_workspace_root() -> std::path::PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    for ancestor in cwd.ancestors() {
        if ancestor.join(MANIFEST_PATH).exists() {
            return ancestor.to_path_buf();
        }
    }
    cwd
}

impl MinigoreApp {
    pub fn new(smoke_test_start_playing: bool, smoke_test_frames: Option<u32>) -> Self {
        Self::with_screenshot_and_biome(smoke_test_start_playing, None, None, smoke_test_frames, None)
    }

    pub fn with_screenshot(
        smoke_test_start_playing: bool,
        initial_screen: Option<GameScreen>,
        smoke_test_frames: Option<u32>,
        screenshot_path: Option<std::path::PathBuf>,
    ) -> Self {
        Self::with_screenshot_and_biome(
            smoke_test_start_playing,
            initial_screen,
            None,
            smoke_test_frames,
            screenshot_path,
        )
    }

    pub fn with_screenshot_and_biome(
        smoke_test_start_playing: bool,
        initial_screen: Option<GameScreen>,
        smoke_biome: Option<BiomeId>,
        smoke_test_frames: Option<u32>,
        screenshot_path: Option<std::path::PathBuf>,
    ) -> Self {
        let profile = load_profile(Path::new(SAVE_PATH));
        let sim = GameSimulation::new(profile);
        let sysinfo_pid = sysinfo::get_current_pid().ok();
        let mut sysinfo_system = System::new();
        if let Some(pid) = sysinfo_pid {
            sysinfo_system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
        }

        Self {
            sim,
            assets: AssetRegistry::new(),
            audio: AudioManager::new(),
            renderer: None,
            camera: TopDownCamera::new(Vec3::ZERO),
            vfx: VfxSystem::new(),
            player_anim: AnimationPlayer::new("Idle"),
            menu_monster_anim: AnimationPlayer::new("Idle"),
            zombie_anims: HashMap::with_capacity(256),
            boss_anims: HashMap::with_capacity(4),
            menu_storm: MenuStormState::new(),
            show_debug: false,
            debug_stats: DebugHudStats::default(),
            sysinfo_system,
            sysinfo_pid,
            memory_refresh_timer: 0.0,
            active_music: None,
            prev_screen: GameScreen::MainMenu,
            last_render_stats: RenderStats::default(),
            smoke_test_start_playing,
            initial_screen,
            smoke_biome,
            smoke_hero: None,
            smoke_near_fence: false,
            smoke_trigger_ability: false,
            smoke_rage: false,
            smoke_showcase_v16: false,
            smoke_story_chapter: None,
            smoke_story_beat: None,
            smoke_story_finale: false,
            smoke_story_zone: false,
            smoke_menu_lightning: false,
            smoke_settings_tab: None,
            cutscene_video: None,
            cutscene_video_key: None,
            smoke_test_frames,
            screenshot_path,
            last_aim_world: Vec3::new(0.0, 0.0, 5.0),
            vox_cooldown: 0.0,
            vox_counter: 0,
            total_fps_samples: 0.0,
            total_fps_frames: 0,
            pending_fixed_input: PendingFixedInput::default(),
            fixed_consumed_this_frame: false,
            net: None,
            net_status_cache: NetStatus::default(),
            online_ui: OnlineUiState::default(),
            peer_anims: HashMap::with_capacity(4),
            snapshot_accum: 0.0,
            input_seq: 0,
        }
    }

    pub fn with_smoke_hero(mut self, hero: Option<CharacterId>) -> Self {
        self.smoke_hero = hero;
        self
    }

    pub fn with_smoke_near_fence(mut self, near_fence: bool) -> Self {
        self.smoke_near_fence = near_fence;
        self
    }

    pub fn with_smoke_trigger_ability(mut self, trigger: bool) -> Self {
        self.smoke_trigger_ability = trigger;
        self
    }

    pub fn with_smoke_rage(mut self, rage: bool) -> Self {
        self.smoke_rage = rage;
        self
    }

    pub fn with_smoke_showcase_v16(mut self, enabled: bool) -> Self {
        self.smoke_showcase_v16 = enabled;
        self
    }

    pub fn with_smoke_story_chapter(mut self, chapter: Option<usize>) -> Self {
        self.smoke_story_chapter = chapter;
        self
    }

    pub fn with_smoke_story_beat(mut self, beat: Option<StoryBeat>) -> Self {
        self.smoke_story_beat = beat;
        self
    }

    pub fn with_smoke_story_finale(mut self, finale: bool) -> Self {
        self.smoke_story_finale = finale;
        self
    }

    pub fn with_smoke_story_zone(mut self, enabled: bool) -> Self {
        self.smoke_story_zone = enabled;
        self
    }

    pub fn with_smoke_menu_lightning(mut self, enabled: bool) -> Self {
        self.smoke_menu_lightning = enabled;
        self
    }

    pub fn with_smoke_settings_tab(mut self, tab: Option<SettingsTab>) -> Self {
        self.smoke_settings_tab = tab;
        self
    }

    fn sync_cutscene_video(&mut self) {
        if self.sim.screen != GameScreen::Cutscene {
            self.cutscene_video = None;
            self.cutscene_video_key = None;
            return;
        }
        let Some(ref cs) = self.sim.active_cutscene else {
            self.cutscene_video = None;
            self.cutscene_video_key = None;
            return;
        };
        let key = (cs.chapter_idx, cs.beat);
        if self.cutscene_video_key != Some(key) {
            self.cutscene_video_key = Some(key);
            let rel = cinematic_clip_path(cs.chapter_idx, cs.beat);
            let full = resolve_workspace_root().join(&rel);
            let path = if full.is_file() { full } else { rel };
            match CutsceneVideoPlayer::open_optional(&path, cs.camera_time) {
                Ok(player) => self.cutscene_video = player,
                Err(err) => {
                    tracing::warn!("Failed to open cinematic {}: {err}", path.display());
                    self.cutscene_video = None;
                }
            }
        }
    }

    fn load_and_upload_assets(&mut self, renderer: Option<&mut Renderer>) -> anyhow::Result<()> {
        let root = resolve_workspace_root();
        let manifest_full = root.join(MANIFEST_PATH);
        self.assets = load_manifest_assets(&root, &manifest_full)?;
        let manifest = AssetManifest::from_file(&manifest_full)?;

        if let Some(renderer) = renderer {
            for entry in &manifest.models {
                if let Some(lod0) = self.assets.get_model(&entry.id) {
                    renderer.upload_model(&entry.id, lod0);
                }
                if entry.lod1.is_some() {
                    if let Some(lod1) = self
                        .assets
                        .get_mesh_lod(&entry.id, self.assets.lod_switch_distance + 10.0)
                    {
                        renderer.upload_model(&format!("{}_lod1", entry.id), lod1);
                    }
                }
            }

            // Procedural & textured VFX meshes
            renderer.upload_model(MESH_VFX_CUBE, &build_vfx_cube_model());
            renderer.upload_model(crate::vfx::MESH_VFX_DECAL, &build_vfx_decal_model_with_tex(&root));
            renderer.upload_model(MESH_VFX_MUZZLE, &build_vfx_muzzle_model(&root));
            renderer.upload_model(MESH_VFX_GLOW, &build_vfx_glow_model(&root));
            renderer.upload_model(MESH_VFX_PROJECTILE, &build_vfx_projectile_model());
            renderer.upload_model(MESH_VFX_RETICLE, &build_vfx_reticle_model());
            renderer.upload_model(MESH_VFX_RED_RING, &build_vfx_red_ring_model());
            renderer.upload_model(MESH_VFX_RED_CUBE, &build_vfx_red_cube_model());
        }

        Ok(())
    }

    fn load_audio(&mut self, config: &EngineConfig) {
        let root = resolve_workspace_root();
        for id in ALL_AUDIO_IDS {
            let path = root.join(format!("assets/audio/{id}.wav"));
            if let Err(err) = self.audio.load_sound(id, &path) {
                tracing::warn!("Failed to load audio {}: {err}", path.display());
            }
        }
        let manifest_path = root.join(AUDIO_MANIFEST_PATH);
        if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
            if let Ok(entries) = serde_json::from_str::<Vec<AudioManifestEntry>>(&raw) {
                for entry in entries {
                    let full = root.join(&entry.path);
                    if let Err(err) = self.audio.load_sound(&entry.id, &full) {
                        tracing::warn!("Failed to load OGG {}: {err}", full.display());
                    }
                }
            }
        }
        self.audio
            .set_volumes(config.master_volume, config.sfx_volume, config.music_volume);
    }

    fn sync_music(&mut self) {
        let desired = match self.sim.screen {
            GameScreen::Playing
            | GameScreen::Paused
            | GameScreen::LevelUp
            | GameScreen::Cutscene => match self.sim.active_scene().biome.id {
                BiomeId::SnowyWilderness
                | BiomeId::FrostbiteSummit
                | BiomeId::FrozenCatacombs
                | BiomeId::GlacialBastion => MusicTrack::FrozenPlains,
                BiomeId::Graveyard
                | BiomeId::BossArena
                | BiomeId::BloodMoonCrypt
                | BiomeId::ObsidianWastes
                | BiomeId::HellfireSanctum => MusicTrack::Graveyard,
                BiomeId::DarkForest | BiomeId::PlagueMire | BiomeId::MidnightBriar => {
                    MusicTrack::NightForest
                }
                BiomeId::Forest
                | BiomeId::Desert
                | BiomeId::AbandonedVillage
                | BiomeId::AutumnTimberland
                | BiomeId::RedCanyonOutpost
                | BiomeId::BurningHamlet
                | BiomeId::EmeraldGlade
                | BiomeId::FoggyLoggingCamp => MusicTrack::SunnyLake,
            },
            _ => MusicTrack::Menu,
        };
        if self.active_music != Some(desired) {
            self.active_music = Some(desired);
            let (ogg_id, wav_fallback) = match desired {
                MusicTrack::Menu => ("music_menu", "bgm_menu"),
                MusicTrack::SunnyLake => ("music_sunny_lake", "bgm_combat"),
                MusicTrack::FrozenPlains => ("music_frozen_plains", "bgm_combat"),
                MusicTrack::Graveyard => ("music_graveyard", "bgm_combat"),
                MusicTrack::NightForest => ("music_night_forest", "bgm_combat"),
            };
            let track_id = if self.audio.has_sound(ogg_id) {
                ogg_id
            } else {
                wav_fallback
            };
            self.audio.play_music(track_id, 0.72);
        }
        self.audio
            .set_music_duck(self.sim.screen == GameScreen::Cutscene);
    }

    fn select_vox_id(&mut self, pack: VoicePack, event: VoiceEvent) -> &'static str {
        let pool: &[&'static str] = match pack {
            VoicePack::JohnGore => match event {
                VoiceEvent::Start => &["vox_john_start_1", "vox_john_start_2", "vox_john_start_3"],
                VoiceEvent::KillStreak => &[
                    "vox_john_kill_1",
                    "vox_john_kill_2",
                    "vox_john_kill_3",
                    "vox_john_kill_4",
                    "vox_john_kill_5",
                    "vox_john_kill_6",
                ],
                VoiceEvent::Beast => &["vox_john_beast_1", "vox_john_beast_2", "vox_john_beast_3"],
                VoiceEvent::Boss => &["vox_john_boss_1", "vox_john_boss_2", "vox_john_boss_3"],
                VoiceEvent::Hit => &["vox_john_hit_1", "vox_john_hit_2", "vox_john_hit_3"],
                VoiceEvent::Death => &["vox_john_death_1"],
            },
            VoicePack::Santa => match event {
                VoiceEvent::Start => &["vox_santa_start_1", "vox_santa_start_2"],
                VoiceEvent::KillStreak => &["vox_santa_kill_1", "vox_santa_kill_2", "vox_santa_kill_3"],
                VoiceEvent::Beast => &["vox_santa_beast_1", "vox_santa_beast_2", "vox_santa_beast_3"],
                VoiceEvent::Boss => &["vox_santa_boss_1"],
                VoiceEvent::Hit => &["vox_santa_hit_1", "vox_santa_hit_2"],
                VoiceEvent::Death => &["vox_santa_death_1"],
            },
            VoicePack::JerryGore => match event {
                VoiceEvent::Start => &["vox_jerry_start_1", "vox_jerry_start_2"],
                VoiceEvent::KillStreak => &["vox_jerry_kill_1", "vox_jerry_kill_2", "vox_jerry_kill_3"],
                VoiceEvent::Beast => &["vox_jerry_beast_1", "vox_jerry_beast_2"],
                VoiceEvent::Boss => &["vox_jerry_boss_1", "vox_jerry_boss_2"],
                VoiceEvent::Hit => &["vox_jerry_hit_1", "vox_jerry_hit_2"],
                VoiceEvent::Death => &["vox_jerry_death_1"],
            },
            VoicePack::EasterBunny => match event {
                VoiceEvent::Start => &["vox_bunny_start_1"],
                VoiceEvent::KillStreak => &["vox_bunny_kill_1"],
                VoiceEvent::Beast => &["vox_bunny_beast_1"],
                VoiceEvent::Boss => &["vox_bunny_boss_1"],
                VoiceEvent::Hit | VoiceEvent::Death => &["vox_bunny_hit_1"],
            },
            VoicePack::EnviroBear => &[
                "vox_bear_roar_1",
                "vox_bear_roar_2",
                "vox_bear_roar_3",
            ],
        };
        let pick = pool[self.vox_counter % pool.len()];
        self.vox_counter = self.vox_counter.wrapping_add(1);
        pick
    }

    fn dispatch_audio_triggers(&mut self, triggers: Vec<AudioTrigger>) {
        let listener = self.sim.player().position;
        for trig in triggers {
            match trig {
                AudioTrigger::WeaponFire(w) => {
                    let preferred = match w {
                        WeaponId::Pistol => "pistol_fire",
                        WeaponId::Shotgun => "shotgun_fire",
                        WeaponId::SuperShotgun => "sfx_super_shotgun",
                        WeaponId::AssaultRifle => "rifle_fire",
                        WeaponId::Minigun => "minigun_fire",
                        WeaponId::GrenadeLauncher => "grenade_fire",
                        WeaponId::SheepLauncher => "sfx_sheep_launch_1",
                        WeaponId::PenguinPistol => "sfx_penguin_chirp",
                        WeaponId::BombToss => "sfx_bomb_fuse",
                        WeaponId::Chainsaw => "chainsaw_loop",
                        WeaponId::Axe | WeaponId::AxeSilver => "sfx_axe_1",
                        WeaponId::Hammer => "sfx_hammer_1",
                        WeaponId::Sabre | WeaponId::Sword => "sfx_sword_1",
                    };
                    let id = if self.audio.has_sound(preferred) {
                        preferred
                    } else if w.is_melee() {
                        "chainsaw_loop"
                    } else {
                        "pistol_fire"
                    };
                    self.audio.play_sfx(id, 0.85);
                }
                AudioTrigger::Reload => self.audio.play_sfx("reload", 0.8),
                AudioTrigger::Explosion(pos) => {
                    self.audio.play_sfx_3d("explosion", pos, listener, 45.0);
                }
                AudioTrigger::ZombieGroan(pos) => {
                    self.audio.play_sfx_3d("zombie_groan", pos, listener, 28.0);
                }
                AudioTrigger::ZombieHit(pos) => {
                    self.audio.play_sfx_3d("zombie_hit", pos, listener, 26.0);
                }
                AudioTrigger::ZombieDeath(pos) => {
                    self.audio.play_sfx_3d("zombie_death", pos, listener, 32.0);
                }
                AudioTrigger::PlayerHit => self.audio.play_sfx("player_hit", 0.9),
                AudioTrigger::CoinPickup => self.audio.play_sfx("coin_pickup", 0.75),
                AudioTrigger::MedkitPickup => self.audio.play_sfx("medkit_pickup", 0.85),
                AudioTrigger::RageActivate => {
                    self.audio.play_sfx("rage_activate", 1.0);
                    if self.audio.has_sound("sfx_beast_roar") {
                        self.audio.play_sfx("sfx_beast_roar", 0.9);
                    }
                }
                AudioTrigger::BossRoar(pos) => {
                    if self.sim.screen == GameScreen::Cutscene {
                        continue;
                    }
                    self.audio.play_sfx_3d("boss_roar", pos, listener, 55.0);
                    if self
                        .sim
                        .bosses()
                        .iter()
                        .any(|b| b.kind == BossKind::Metusalem)
                        && self.audio.has_sound("sfx_metusalem_voice")
                    {
                        self.audio.enqueue_voice("sfx_metusalem_voice", 0.90);
                    }
                }
                AudioTrigger::UiClick => self.audio.play_sfx("ui_click", 0.7),
                AudioTrigger::HeroAbility => {
                    let id = if self.audio.has_sound("sfx_hero_ability") {
                        "sfx_hero_ability"
                    } else {
                        "rage_activate"
                    };
                    self.audio.play_sfx(id, 0.92);
                }
                AudioTrigger::ExtraSfx(id) => {
                    if self.audio.has_sound(id) {
                        self.audio.play_sfx(id, 0.90);
                    }
                }
                AudioTrigger::CutsceneVoice(id) => {
                    self.audio.play_voice(id, 1.05);
                }
                AudioTrigger::StopCutsceneVoice => {
                    self.audio.stop_voice();
                }
                AudioTrigger::VoiceLine(pack, ev) => {
                    if self.sim.screen == GameScreen::Cutscene {
                        continue;
                    }
                    let priority = matches!(
                        ev,
                        VoiceEvent::Beast | VoiceEvent::Boss | VoiceEvent::Death
                    );
                    if priority {
                        let id = self.select_vox_id(pack, ev);
                        if self.audio.has_sound(id) {
                            self.audio.enqueue_voice(id, 0.95);
                            self.vox_cooldown = 2.4;
                        }
                    } else if self.vox_cooldown <= 0.0 && !self.audio.is_voice_playing() {
                        let id = self.select_vox_id(pack, ev);
                        if self.audio.has_sound(id) {
                            self.audio.enqueue_voice(id, 0.95);
                            self.vox_cooldown = 4.2;
                        }
                    }
                }
            }
        }
    }

    fn start_run_and_reset_visuals(&mut self, biome: BiomeId) {
        self.start_run_with_mode_and_reset_visuals(biome, self.sim.game_mode);
    }

    fn start_run_with_mode_and_reset_visuals(&mut self, biome: BiomeId, mode: GameMode) {
        let ch = self.sim.selected_character;
        let w = self.sim.selected_weapon;
        self.sim.start_new_run_with_mode(biome, ch, w, mode);
        self.reset_run_visuals();
    }

    fn reset_run_visuals(&mut self) {
        self.vfx.clear();
        self.zombie_anims.clear();
        self.boss_anims.clear();
        self.peer_anims.clear();
        self.player_anim = AnimationPlayer::new("Idle");
        self.restore_gameplay_camera();
    }

    fn restore_gameplay_camera(&mut self) {
        let p = self.sim.player().position;
        self.camera.target = p;
        self.camera.desired_target = p;
        self.camera.distance = 11.2;
        self.camera.pitch_deg = 42.0;
        self.camera.yaw_deg = 0.0;
        self.camera.trauma = 0.0;
    }

    fn to_net_mode(mode: GameMode) -> NetMode {
        match mode {
            GameMode::Campaign | GameMode::Story => NetMode::Campaign,
            GameMode::Endless => NetMode::Endless,
        }
    }

    fn from_net_mode(mode: NetMode) -> GameMode {
        match mode {
            NetMode::Campaign => GameMode::Campaign,
            NetMode::Endless => GameMode::Endless,
        }
    }

    fn shutdown_net_session(&mut self) {
        if let Some(mut net) = self.net.take() {
            net.shutdown();
        }
        self.net_status_cache = NetStatus::default();
        self.online_ui.client_ready = false;
        self.sim.is_net_client = false;
        self.sim.coop_peers.clear();
        self.peer_anims.clear();
        self.snapshot_accum = 0.0;
    }

    fn handle_ui_action(&mut self, action: UiAction, ctx: &mut EngineContext) {
        if action.play_click {
            self.audio.play_sfx("ui_click", 0.7);
        }
        if action.apply_settings {
            ctx.config = ctx.config.clone().sanitized();
            crate::i18n::set_language(ctx.config.language);
            self.audio.set_volumes(
                ctx.config.master_volume,
                ctx.config.sfx_volume,
                ctx.config.music_volume,
            );
            if let Some(renderer) = &mut self.renderer {
                renderer.apply_graphics_config(&ctx.config);
            }
            let _ = ctx.config.save_to_file(CONFIG_PATH);
        }
        if action.save_profile {
            let _ = save_profile(Path::new(SAVE_PATH), self.sim.progression());
        }

        match action.command {
            UiCommand::None => {}
            UiCommand::StartNewRun => {
                self.shutdown_net_session();
                let mut biome = self.sim.selected_biome;
                if !self.sim.progression().is_biome_unlocked(biome) {
                    biome = self.sim.progression().highest_unlocked_biome();
                    self.sim.selected_biome = biome;
                }
                self.start_run_with_mode_and_reset_visuals(biome, GameMode::Campaign);
            }
            UiCommand::StartEndlessRun => {
                self.shutdown_net_session();
                let mut biome = self.sim.selected_biome;
                if !self.sim.progression().is_biome_unlocked(biome) {
                    biome = self.sim.progression().highest_unlocked_biome();
                    self.sim.selected_biome = biome;
                }
                self.start_run_with_mode_and_reset_visuals(biome, GameMode::Endless);
            }
            UiCommand::ContinueRun => {
                self.shutdown_net_session();
                let next = BiomeId::all()
                    .into_iter()
                    .find(|&b| {
                        self.sim.progression().is_biome_unlocked(b)
                            && !self.sim.progression().completed_biomes.contains(&b)
                    })
                    .unwrap_or_else(|| self.sim.progression().highest_unlocked_biome());
                self.sim.selected_biome = next;
                self.start_run_with_mode_and_reset_visuals(next, GameMode::Campaign);
            }
            UiCommand::Resume => {
                self.sim.screen = GameScreen::Playing;
            }
            UiCommand::RestartRun => {
                let biome = self.sim.mission().biome;
                self.start_run_and_reset_visuals(biome);
            }
            UiCommand::AbandonToMenu => {
                let _ = save_profile(Path::new(SAVE_PATH), self.sim.progression());
                self.shutdown_net_session();
                self.vfx.clear();
                self.zombie_anims.clear();
                self.boss_anims.clear();
                self.sim.clear_run_entities();
                self.sim.screen = GameScreen::MainMenu;
            }
            UiCommand::Exit => {
                self.shutdown_net_session();
                ctx.request_exit();
            }
            UiCommand::HostOnlineRoom { player_name } => {
                self.shutdown_net_session();
                let hero_idx = character_to_idx(self.sim.selected_character);
                let weapon_idx = self.sim.selected_weapon.index() as u8;
                let biome_idx = biome_to_idx(self.sim.selected_biome);
                let mode = Self::to_net_mode(self.sim.game_mode);
                match NetSession::host(player_name, hero_idx, weapon_idx, biome_idx, mode) {
                    Ok(session) => {
                        self.net_status_cache = session.status();
                        self.net = Some(session);
                        self.online_ui.last_error = None;
                    }
                    Err(err) => {
                        self.online_ui.last_error = Some(err.to_string());
                    }
                }
            }
            UiCommand::JoinOnlineRoom {
                room_code,
                player_name,
            } => {
                self.shutdown_net_session();
                let hero_idx = character_to_idx(self.sim.selected_character);
                let weapon_idx = self.sim.selected_weapon.index() as u8;
                match NetSession::join(&room_code, player_name, hero_idx, weapon_idx) {
                    Ok(session) => {
                        self.net_status_cache = session.status();
                        self.net = Some(session);
                        self.online_ui.last_error = None;
                    }
                    Err(err) => {
                        self.online_ui.last_error = Some(err.to_string());
                    }
                }
            }
            UiCommand::LeaveOnlineRoom => {
                self.shutdown_net_session();
                self.vfx.clear();
                self.zombie_anims.clear();
                self.boss_anims.clear();
                self.sim.clear_run_entities();
                self.sim.screen = GameScreen::OnlineLobby;
            }
            UiCommand::ToggleOnlineReady => {
                if let Some(net) = &self.net {
                    self.online_ui.client_ready = !self.online_ui.client_ready;
                    let hero_idx = character_to_idx(self.sim.selected_character);
                    let weapon_idx = self.sim.selected_weapon.index() as u8;
                    net.set_client_ready(hero_idx, weapon_idx, self.online_ui.client_ready);
                    self.net_status_cache = net.status();
                }
            }
            UiCommand::UpdateOnlineLobbyConfig => {
                if let Some(net) = &self.net {
                    let hero_idx = character_to_idx(self.sim.selected_character);
                    let weapon_idx = self.sim.selected_weapon.index() as u8;
                    let st = net.status();
                    if st.role == NetRole::Host {
                        net.update_host_lobby(
                            hero_idx,
                            weapon_idx,
                            biome_to_idx(self.sim.selected_biome),
                            Self::to_net_mode(self.sim.game_mode),
                        );
                    } else if st.role == NetRole::Client {
                        net.set_client_ready(hero_idx, weapon_idx, self.online_ui.client_ready);
                    }
                    self.net_status_cache = net.status();
                }
            }
            UiCommand::StartOnlineMatch => {
                let host_lobby = self
                    .net
                    .as_ref()
                    .map(|net| net.status())
                    .filter(|st| st.role == NetRole::Host)
                    .map(|st| st.lobby);
                if let Some(lobby) = host_lobby {
                    let biome = self.sim.selected_biome;
                    let mode = self.sim.game_mode;
                    self.sim.start_coop_host_run(biome, mode, &lobby);
                    self.reset_run_visuals();
                    if let Some(net) = &self.net {
                        net.start_match(biome_to_idx(biome), Self::to_net_mode(mode));
                        self.net_status_cache = net.status();
                    }
                }
            }
            UiCommand::ReturnToOnlineLobby => {
                if let Some(net) = &self.net {
                    if net.status().role == NetRole::Host {
                        net.return_to_lobby();
                    }
                    self.net_status_cache = net.status();
                }
                self.vfx.clear();
                self.zombie_anims.clear();
                self.boss_anims.clear();
                self.peer_anims.clear();
                self.sim.clear_run_entities();
                self.sim.screen = GameScreen::OnlineLobby;
            }
            UiCommand::PickLevelUp(idx) => {
                if self.sim.choose_level_up(idx) {
                    self.audio.play_sfx("ui_click", 0.75);
                }
            }
            UiCommand::RerollLevelUp => {
                if self.sim.reroll_level_up() {
                    self.audio.play_sfx("ui_click", 0.75);
                }
            }
            UiCommand::StartStoryChapter(idx) => {
                self.shutdown_net_session();
                self.sim.start_story_chapter(idx);
                self.reset_run_visuals();
                let audio = self.sim.drain_audio();
                self.dispatch_audio_triggers(audio);
            }
            UiCommand::CutsceneNext => {
                self.sim.advance_cutscene();
                if self.sim.screen == GameScreen::Playing {
                    self.restore_gameplay_camera();
                }
                let audio = self.sim.drain_audio();
                self.dispatch_audio_triggers(audio);
            }
            UiCommand::CutsceneSkip => {
                self.sim.skip_cutscene();
                if self.sim.screen == GameScreen::Playing {
                    self.restore_gameplay_camera();
                }
                let audio = self.sim.drain_audio();
                self.dispatch_audio_triggers(audio);
            }
        }
    }

    fn poll_net_events(&mut self) {
        let (events, status) = match &mut self.net {
            Some(net) => (net.poll_events(), net.status()),
            None => return,
        };
        self.net_status_cache = status.clone();

        for ev in events {
            match ev {
                NetEvent::Welcome { peer_id, .. } => {
                    self.sim.local_peer_id = peer_id;
                    self.online_ui.last_error = None;
                }
                NetEvent::LobbyChanged(lobby) => {
                    if status.role == NetRole::Client {
                        if let Some(b) = biome_from_idx(lobby.biome_idx) {
                            self.sim.selected_biome = b;
                        }
                        self.sim.game_mode = Self::from_net_mode(lobby.mode);
                    }
                }
                NetEvent::PeerJoined(_) => {
                    self.audio.play_sfx("ui_click", 0.65);
                }
                NetEvent::PeerLeft(peer_id) => {
                    self.sim.remove_coop_peer(peer_id);
                    self.peer_anims.remove(&peer_id);
                }
                NetEvent::MatchStarted { biome_idx, mode } => {
                    if status.role == NetRole::Client {
                        let biome = biome_from_idx(biome_idx).unwrap_or(BiomeId::Forest);
                        let gm = Self::from_net_mode(mode);
                        let ch = self.sim.selected_character;
                        let wp = self.sim.selected_weapon;
                        self.sim
                            .start_coop_client_run(biome, gm, status.local_peer_id, ch, wp);
                        self.reset_run_visuals();
                    }
                }
                NetEvent::RemoteInput { peer_id, input } => {
                    self.sim.set_coop_peer_input(peer_id, input);
                }
                NetEvent::SnapshotReceived(snap) => {
                    if status.role == NetRole::Client {
                        self.sim.apply_net_snapshot(&snap, status.local_peer_id);
                        let audio_events = self.sim.drain_audio();
                        self.dispatch_audio_triggers(audio_events);
                        let vfx_events = self.sim.drain_vfx();
                        self.vfx.consume_events(&vfx_events);
                    }
                }
                NetEvent::ReturnedToLobby => {
                    self.vfx.clear();
                    self.zombie_anims.clear();
                    self.boss_anims.clear();
                    self.peer_anims.clear();
                    self.sim.clear_run_entities();
                    self.sim.screen = GameScreen::OnlineLobby;
                }
                NetEvent::Error(msg) => {
                    self.online_ui.last_error = Some(msg);
                }
            }
        }
    }

    fn update_animations(&mut self, dt: f32) {
        let player = self.sim.player();
        if player.is_dead() {
            self.player_anim.play_with_loop("Death", 0.08, false);
            self.player_anim.update(dt * 1.6);
        } else {
            let player_loop = player.is_alive() && !player.is_downed() && player.anim_clip != "Hit";
            self.player_anim
                .play_with_loop(player.anim_clip, 0.12, player_loop);
            self.player_anim.update(dt);
        }

        let mut active_peer_ids = HashSet::with_capacity(self.sim.coop_peers.len());
        for peer in &self.sim.coop_peers {
            active_peer_ids.insert(peer.peer_id);
            let anim = self
                .peer_anims
                .entry(peer.peer_id)
                .or_insert_with(|| AnimationPlayer::new(peer.player.anim_clip));
            if peer.player.is_dead() {
                anim.play_with_loop("Death", 0.08, false);
                anim.update(dt * 1.6);
            } else {
                let looping =
                    peer.player.is_alive() && !peer.player.is_downed() && peer.player.anim_clip != "Hit";
                anim.play_with_loop(peer.player.anim_clip, 0.12, looping);
                anim.update(dt);
            }
        }
        self.peer_anims.retain(|id, _| active_peer_ids.contains(id));

        let mut active_z_ids = HashSet::with_capacity(self.sim.zombies().len());
        for z in self.sim.zombies() {
            active_z_ids.insert(z.id);
            let anim = self
                .zombie_anims
                .entry(z.id)
                .or_insert_with(|| AnimationPlayer::new(z.anim_clip));
            let looping = z.is_alive() && z.anim_clip != "Hit";
            anim.play_with_loop(z.anim_clip, 0.14, looping);
            anim.update(dt);
        }
        self.zombie_anims.retain(|id, _| active_z_ids.contains(id));

        let mut active_b_ids = HashSet::with_capacity(self.sim.bosses().len());
        for b in self.sim.bosses() {
            active_b_ids.insert(b.id);
            let anim = self
                .boss_anims
                .entry(b.id)
                .or_insert_with(|| AnimationPlayer::new(b.anim_clip));
            let looping = b.is_alive() && b.anim_clip != "Attack";
            anim.play_with_loop(b.anim_clip, 0.16, looping);
            anim.update(dt);
        }
        self.boss_anims.retain(|id, _| active_b_ids.contains(id));
    }

    fn update_debug_stats(&mut self, ctx: &EngineContext) {
        self.memory_refresh_timer += ctx.time.unscaled_dt;
        if self.memory_refresh_timer >= 0.5 || self.debug_stats.memory_mb == 0.0 {
            self.memory_refresh_timer = 0.0;
            if let Some(pid) = self.sysinfo_pid {
                self.sysinfo_system
                    .refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                if let Some(proc_info) = self.sysinfo_system.process(pid) {
                    self.debug_stats.memory_mb = proc_info.memory() as f64 / (1024.0 * 1024.0);
                }
            }
        }

        if ctx.time.fps > 0.0 {
            self.total_fps_samples += f64::from(ctx.time.fps);
            self.total_fps_frames += 1;
        }

        let alive_z = self.sim.zombies().iter().filter(|z| z.is_alive()).count();
        let alive_b = self.sim.bosses().iter().filter(|b| b.is_alive()).count();
        let entity_count = 1
            + self.sim.coop_peers.len()
            + self.sim.zombies().len()
            + self.sim.bosses().len()
            + self.sim.projectiles().len()
            + self.sim.barrels().len()
            + self.sim.loots().len()
            + self.vfx.particle_count();

        self.debug_stats.fps = ctx.time.fps;
        self.debug_stats.frame_time_ms = ctx.time.frame_time_ms;
        self.debug_stats.entity_count = entity_count;
        self.debug_stats.enemy_count = alive_z + alive_b;
        self.debug_stats.draw_calls = self.last_render_stats.draw_calls;
        self.debug_stats.triangle_count = self.last_render_stats.triangle_count;
        if let Some(r) = &self.renderer {
            let (name, backend) = r.gpu_info();
            self.debug_stats.gpu_name = name.to_string();
            self.debug_stats.gpu_backend = backend.to_string();
        }
    }

    fn latch_gameplay_inputs(&mut self, input: &InputState) {
        if self.sim.screen != GameScreen::Playing {
            self.pending_fixed_input = PendingFixedInput::default();
            return;
        }
        if input.is_key_just_pressed(KeyCode::KeyR) || input.is_key_pressed(KeyCode::KeyR) {
            self.pending_fixed_input.reload = true;
        }
        if input.is_key_just_pressed(KeyCode::ShiftLeft) || input.is_key_just_pressed(KeyCode::Space) {
            self.pending_fixed_input.dash = true;
        }
        if input.is_key_just_pressed(KeyCode::KeyQ) || input.is_key_just_pressed(KeyCode::Space) {
            self.pending_fixed_input.rage = true;
        }
        if input.is_key_just_pressed(KeyCode::KeyF) {
            self.pending_fixed_input.ability = true;
        }
        let digit_keys = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
            KeyCode::Digit0,
        ];
        for (idx, key) in digit_keys.into_iter().enumerate() {
            if input.is_key_just_pressed(key) {
                self.pending_fixed_input.weapon_switch = Some(idx);
            }
        }
        let ctrl_held =
            input.is_key_pressed(KeyCode::ControlLeft) || input.is_key_pressed(KeyCode::ControlRight);
        if !ctrl_held {
            let scroll_y = input.scroll_delta().y;
            if scroll_y > 0.1 {
                self.pending_fixed_input.scroll_steps -= 1;
            } else if scroll_y < -0.1 {
                self.pending_fixed_input.scroll_steps += 1;
            }
        }
    }

    fn evaluate_skin_palette(&self, mesh_id: &str, anim: &AnimationPlayer) -> [[f32; 16]; MAX_JOINTS] {
        if let Some(model) = self.assets.get_model(mesh_id) {
            if let Some(skeleton) = &model.skeleton {
                let pose = anim.evaluate(skeleton, |clip| {
                    self.assets.get_clip(&format!("{mesh_id}/{clip}"))
                });
                return compute_skin_matrices(skeleton, &pose);
            }
        }
        [Mat4::IDENTITY.to_cols_array(); MAX_JOINTS]
    }
}

impl GameApp for MinigoreApp {
    fn on_init(&mut self, ctx: &mut EngineContext) -> anyhow::Result<()> {
        crate::i18n::set_language(ctx.config.language);
        if let Some(window) = ctx.window().cloned() {
            let mut renderer = Renderer::from_engine_config(window, &ctx.config)?;
            apply_theme(renderer.egui_context());
            if let Some(tab) = self.smoke_settings_tab {
                crate::ui::set_initial_settings_tab(renderer.egui_context(), tab);
            }
            self.load_and_upload_assets(Some(&mut renderer))?;
            let (gpu_name, gpu_backend) = renderer.gpu_info();
            self.debug_stats.gpu_name = gpu_name.to_string();
            self.debug_stats.gpu_backend = gpu_backend.to_string();
            self.renderer = Some(renderer);
        } else {
            self.load_and_upload_assets(None)?;
        }

        self.load_audio(&ctx.config);

        if let Some(biome) = self.smoke_biome {
            self.sim.selected_biome = biome;
        }
        if let Some(hero) = self.smoke_hero {
            self.sim.selected_character = hero;
            self.sim.preview_character = hero;
        }
        if self.smoke_test_start_playing {
            let biome = self.smoke_biome.unwrap_or(BiomeId::Forest);
            self.start_run_and_reset_visuals(biome);
            self.sim.spawn_benchmark_swarm(12);
            self.sim.spawn_visual_showcase_fx();
            if self.smoke_near_fence {
                self.sim.place_player_near_fence_for_showcase();
                let target = self.sim.player().position + Vec3::new(0.0, 0.0, -3.5);
                self.camera.target = target;
                self.camera.desired_target = target;
                self.camera.distance = 13.5;
                self.camera.pitch_deg = 36.0;
            }
            if self.smoke_trigger_ability {
                let mut ability_out = crate::combat::CombatStepOutput::default();
                self.sim.activate_hero_ability(&mut ability_out);
            }
            if self.smoke_rage {
                self.sim.player_mut().clovers = 3;
                self.sim.player_mut().try_activate_rage();
            }
            if self.smoke_showcase_v16 {
                self.sim.spawn_visual_showcase_v16();
                let target = self.sim.player().position + Vec3::new(0.0, 0.0, -1.2);
                self.camera.target = target;
                self.camera.desired_target = target;
                self.camera.distance = 11.0;
                self.camera.pitch_deg = 38.0;
            }
            if self.smoke_story_zone {
                let ch = self.smoke_story_chapter.unwrap_or(1);
                let beat = self.smoke_story_beat.unwrap_or(StoryBeat::BossIntro);
                self.sim.setup_story_zone_showcase(ch, beat);
                self.reset_run_visuals();
            }
            if self.initial_screen == Some(GameScreen::LevelUp) {
                self.sim.setup_levelup_showcase();
            }
            if self.initial_screen == Some(GameScreen::GameOver) {
                self.sim.setup_gameover_showcase();
                self.player_anim.play_with_loop("Death", 0.0, false);
                self.player_anim.update(2.5);
                let death_focus = self.sim.player().position + Vec3::new(3.05, 0.0, 0.15);
                self.camera.target = death_focus;
                self.camera.desired_target = death_focus;
                self.camera.distance = 9.4;
                self.camera.pitch_deg = 46.0;
            }
            let vfx_ev = self.sim.drain_vfx();
            self.vfx.consume_events(&vfx_ev);
        } else if let Some(screen) = self.initial_screen {
            if screen == GameScreen::Cutscene {
                let ch = self.smoke_story_chapter.unwrap_or(0);
                let beat = if let Some(b) = self.smoke_story_beat {
                    b
                } else if self.smoke_story_finale {
                    StoryBeat::Victory
                } else {
                    StoryBeat::Intro
                };
                self.sim.open_story_cutscene(ch, beat);
                if let Some(ref mut cs) = self.sim.active_cutscene {
                    cs.char_progress = 999.0;
                    cs.camera_time = 1.6;
                }
                self.sync_cutscene_video();
                let audio = self.sim.drain_audio();
                self.dispatch_audio_triggers(audio);
            } else {
                self.sim.screen = screen;
            }
        }

        if self.smoke_menu_lightning {
            self.menu_storm.forced_flash = Some(0.95);
            self.menu_storm.strike_count = 1;
        }

        self.sync_music();
        self.prev_screen = self.sim.screen;
        Ok(())
    }

    fn on_fixed_update(&mut self, ctx: &mut EngineContext) {
        if self.sim.screen != GameScreen::Playing {
            self.pending_fixed_input = PendingFixedInput::default();
            return;
        }

        if !self.fixed_consumed_this_frame {
            self.latch_gameplay_inputs(&ctx.input);
            self.fixed_consumed_this_frame = true;
        }
        let pending = std::mem::take(&mut self.pending_fixed_input);
        if pending.scroll_steps != 0 {
            self.sim.scroll_weapon(pending.scroll_steps);
        }

        let dt = ctx.time.fixed_dt;
        let (w, h) = ctx.surface_size();
        let aspect = w as f32 / h.max(1) as f32;
        let ndc = ctx.input.cursor_ndc();
        let aim_world = self
            .camera
            .screen_to_ground_plane(ndc.x, ndc.y, aspect, 0.0)
            .unwrap_or_else(|| {
                self.sim.player().position + self.sim.player().aim_direction() * 8.0
            });
        self.last_aim_world = aim_world;

        self.sim.step_from_input_with_latched_ability(
            dt,
            &ctx.input,
            aim_world,
            pending.reload,
            pending.dash,
            pending.rage,
            pending.ability,
            pending.weapon_switch,
        );

        if let Some(net) = &self.net {
            let role = self.net_status_cache.role;
            if role == NetRole::Client {
                let raw_move = ctx.input.movement_axis();
                let effective_aim = if let Some(stick) = ctx.input.gamepad_aim_axis() {
                    self.sim.player().position + Vec3::new(stick.x, 0.0, -stick.y) * 8.0
                } else {
                    aim_world
                };
                let fire_held = ctx.input.is_mouse_pressed(MouseButton::Left)
                    || ctx.input.gamepad.right_trigger > 0.25;
                self.input_seq = self.input_seq.wrapping_add(1);
                net.send_input(NetPlayerInput {
                    seq: self.input_seq,
                    move_axis: [raw_move.x, -raw_move.y],
                    aim_world: effective_aim.to_array(),
                    fire_held,
                    dash_pressed: pending.dash,
                    rage_pressed: pending.rage,
                    reload_pressed: pending.reload,
                    revive_held: ctx.input.is_key_pressed(KeyCode::KeyE),
                    weapon_idx: self.sim.weapons().active_weapon().index() as u8,
                });
            } else if role == NetRole::Host {
                self.snapshot_accum += dt;
                if self.snapshot_accum >= 1.0 / 30.0 {
                    self.snapshot_accum = 0.0;
                    let pings: Vec<(u8, u32)> = self
                        .net_status_cache
                        .lobby
                        .players
                        .iter()
                        .map(|p| (p.peer_id, p.ping_ms))
                        .collect();
                    let snap = self.sim.build_net_snapshot(&pings);
                    net.send_snapshot(snap);
                }
            }
        }

        let audio_events = self.sim.drain_audio();
        self.dispatch_audio_triggers(audio_events);

        let vfx_events = self.sim.drain_vfx();
        self.vfx.consume_events(&vfx_events);
        self.vfx
            .update(dt, self.sim.active_scene().biome.id, self.sim.player().position);

        let sim_trauma = self.sim.screen_shake_trauma();
        if sim_trauma > self.camera.trauma {
            self.camera.trauma = sim_trauma;
        }
        self.camera
            .follow(self.sim.player().position, self.sim.player().aim_direction(), dt);
    }

    fn on_update(&mut self, ctx: &mut EngineContext) {
        self.audio.update();
        self.vox_cooldown = (self.vox_cooldown - ctx.time.dt).max(0.0);
        self.online_ui.copied_feedback_timer =
            (self.online_ui.copied_feedback_timer - ctx.time.dt).max(0.0);
        self.poll_net_events();

        if ctx.input.is_key_just_pressed(KeyCode::F3) {
            self.show_debug = !self.show_debug;
        }

        if ctx.input.is_key_just_pressed(KeyCode::Escape) {
            match self.sim.screen {
                GameScreen::Playing => {
                    self.sim.screen = GameScreen::Paused;
                    self.audio.play_sfx("ui_click", 0.7);
                }
                GameScreen::Paused => {
                    self.sim.screen = GameScreen::Playing;
                    self.audio.play_sfx("ui_click", 0.7);
                }
                _ => {}
            }
        }

        // Ctrl + MouseWheel zooms top-down camera.
        let ctrl_held = ctx.input.is_key_pressed(KeyCode::ControlLeft)
            || ctx.input.is_key_pressed(KeyCode::ControlRight);
        if ctrl_held {
            let scroll_y = ctx.input.scroll_delta().y;
            if scroll_y.abs() > 0.01 {
                self.camera.zoom(-scroll_y * 1.5);
            }
        }

        if self.sim.screen == GameScreen::LevelUp
            || (self.sim.screen == GameScreen::Playing && !self.sim.run_build.active_choices.is_empty())
        {
            let pick = if ctx.input.is_key_just_pressed(KeyCode::Digit1) {
                Some(0)
            } else if ctx.input.is_key_just_pressed(KeyCode::Digit2) {
                Some(1)
            } else if ctx.input.is_key_just_pressed(KeyCode::Digit3) {
                Some(2)
            } else {
                None
            };
            if let Some(idx) = pick {
                if self.sim.choose_level_up(idx) {
                    self.audio.play_sfx("ui_click", 0.75);
                }
            } else if ctx.input.is_key_just_pressed(KeyCode::KeyR) && self.sim.reroll_level_up() {
                self.audio.play_sfx("ui_click", 0.75);
            }
        }

        if self.sim.screen == GameScreen::Playing {
            if !self.fixed_consumed_this_frame {
                self.latch_gameplay_inputs(&ctx.input);
            }
            self.update_animations(ctx.time.dt);
        } else if self.sim.screen == GameScreen::Cutscene {
            self.pending_fixed_input = PendingFixedInput::default();
            if ctx.input.is_key_just_pressed(KeyCode::Space)
                || ctx.input.is_key_just_pressed(KeyCode::Enter)
            {
                self.sim.advance_cutscene();
                if self.sim.screen == GameScreen::Playing {
                    self.restore_gameplay_camera();
                }
            } else if ctx.input.is_key_just_pressed(KeyCode::Escape) {
                self.sim.skip_cutscene();
                if self.sim.screen == GameScreen::Playing {
                    self.restore_gameplay_camera();
                }
            }
            if self.sim.screen == GameScreen::Cutscene {
                let voice_playing = self.audio.is_voice_playing();
                let mut auto_next_vox = None;
                if let Some(ref mut cs) = self.sim.active_cutscene {
                    if let Some(crate::story::CutsceneStepResult::AdvancedLine(Some(vox))) =
                        cs.tick_with_voice(ctx.time.dt, voice_playing)
                    {
                        auto_next_vox = Some(vox);
                    }
                    let line = cs.current_line();
                    self.camera.target = line.camera_target;
                    self.camera.desired_target = line.camera_target;
                    self.camera.distance = line.camera_distance;
                    self.camera.pitch_deg = line.camera_pitch_deg;
                    self.camera.yaw_deg = 12.0 + (cs.camera_time * 0.45).sin() * 14.0;
                }
                if let Some(vox) = auto_next_vox {
                    self.audio.play_voice(vox, 1.05);
                }
                let audio = self.sim.drain_audio();
                self.dispatch_audio_triggers(audio);
                self.player_anim.play("Idle", 0.1);
                self.player_anim.update(ctx.time.dt);
                self.vfx.update(
                    ctx.time.dt,
                    self.sim.active_scene().biome.id,
                    Vec3::ZERO,
                );
            }
        } else if self.sim.screen == GameScreen::GameOver {
            self.pending_fixed_input = PendingFixedInput::default();
            self.sim.tick_game_over(ctx.time.dt);
            self.update_animations(ctx.time.dt);
            let vfx_events = self.sim.drain_vfx();
            self.vfx.consume_events(&vfx_events);
            self.vfx.update(
                ctx.time.dt,
                self.sim.active_scene().biome.id,
                self.sim.player().position,
            );
            self.camera.update_shake(ctx.time.dt);
            let death_focus = self.sim.player().position + Vec3::new(3.05, 0.0, 0.15);
            let alpha = 1.0 - (-3.5 * ctx.time.dt.max(0.0)).exp();
            self.camera.desired_target = death_focus;
            self.camera.target = self.camera.target.lerp(death_focus, alpha);
            self.camera.distance += (9.4 - self.camera.distance) * alpha;
            self.camera.pitch_deg += (46.0 - self.camera.pitch_deg) * alpha;
        } else {
            self.pending_fixed_input = PendingFixedInput::default();
        }
        if matches!(
            self.sim.screen,
            GameScreen::MainMenu
                | GameScreen::StorySelect
                | GameScreen::OnlineLobby
                | GameScreen::CharacterSelect
                | GameScreen::WeaponSelect
                | GameScreen::BiomeSelect
                | GameScreen::Shop
                | GameScreen::Challenges
        ) {
            self.sim.preview_biome(self.sim.selected_biome);
            self.player_anim.play("Idle", 0.1);
            self.player_anim.update(ctx.time.dt);
            if self.sim.screen == GameScreen::MainMenu {
                if self.menu_storm.update(ctx.time.dt) {
                    self.audio.play_sfx("sfx_thunder", 0.55);
                }
                self.menu_monster_anim.play("Idle", 0.1);
                self.menu_monster_anim.update(ctx.time.dt * 0.65);
                self.vfx.update_menu_storm(
                    ctx.time.dt,
                    Vec3::ZERO,
                    self.menu_storm.intensity(),
                );
            } else {
                self.vfx.update(
                    ctx.time.dt,
                    self.sim.active_scene().biome.id,
                    Vec3::ZERO,
                );
            }
            if self.sim.screen == GameScreen::CharacterSelect {
                if self.sim.hero_turntable_auto_spin {
                    self.sim.hero_turntable_yaw =
                        (self.sim.hero_turntable_yaw + ctx.time.dt * 0.85).rem_euclid(std::f32::consts::TAU);
                }
                // Heroic 3D turntable framing centered in the open left stage (above dossier, left of roster drawer)
                if self.sim.preview_beast_form {
                    self.camera.target = Vec3::new(0.75, 0.85, 0.0);
                    self.camera.distance = 5.45;
                    self.camera.pitch_deg = 12.0;
                } else {
                    self.camera.target = Vec3::new(0.65, 0.55, 0.0);
                    self.camera.distance = 4.35;
                    self.camera.pitch_deg = 12.0;
                }
                self.camera.desired_target = self.camera.target;
                self.camera.yaw_deg = 0.0;
            } else if self.sim.screen == GameScreen::MainMenu {
                // Asymmetrical Zombie Survival framing: hero stands clear on the right-center stage
                self.camera.target = Vec3::new(-0.95, 0.90, 0.0);
                self.camera.desired_target = self.camera.target;
                self.camera.distance = 4.9;
                self.camera.pitch_deg = 14.0;
                self.camera.yaw_deg = 10.0 + ((ctx.time.elapsed as f32) * 0.35).sin() * 8.0;
            } else {
                self.camera.target = Vec3::new(0.0, 0.92, 0.0);
                self.camera.desired_target = self.camera.target;
                self.camera.distance = 5.4;
                self.camera.pitch_deg = 16.0;
                self.camera.yaw_deg = 10.0 + ((ctx.time.elapsed as f32) * 0.4).sin() * 10.0;
            }
        }

        if self.prev_screen != self.sim.screen {
            if self.prev_screen == GameScreen::Cutscene && self.sim.screen != GameScreen::Cutscene {
                self.audio.stop_voice();
            }
            if self.sim.screen == GameScreen::CharacterSelect
                && self.prev_screen != GameScreen::CharacterSelect
            {
                self.sim.preview_character = self.sim.selected_character;
                self.sim.preview_beast_form = false;
            }
            if self.sim.screen == GameScreen::Playing
                && !matches!(self.prev_screen, GameScreen::Paused | GameScreen::LevelUp)
            {
                self.restore_gameplay_camera();
            }
            if matches!(
                self.sim.screen,
                GameScreen::MissionVictory | GameScreen::GameOver
            ) {
                let _ = save_profile(Path::new(SAVE_PATH), self.sim.progression());
            }
            self.prev_screen = self.sim.screen;
        }

        if self.smoke_menu_lightning {
            self.menu_storm.forced_flash = Some(0.95);
            self.menu_storm.strike_count = 1;
        }

        self.sync_music();
        self.update_debug_stats(ctx);
        self.fixed_consumed_this_frame = false;
    }

    fn on_render_ui(&mut self, ctx: &mut EngineContext) {
        let Some(mut renderer) = self.renderer.take() else {
            return;
        };

        let (w, h) = ctx.surface_size();
        let aspect = w as f32 / h.max(1) as f32;
        let frustum = self.camera.frustum_planes(aspect);
        let cam_pos = self.camera.position();

        let mut biome_cfg = self.sim.active_scene().biome.clone();
        if self.sim.screen == GameScreen::MainMenu {
            let flash = self.menu_storm.intensity();
            let moon_dir = Vec3::new(0.28, -0.78, -0.46).normalize();
            let bolt_dir = Vec3::new(0.18, -0.52, 0.84).normalize();
            biome_cfg.sky_color = lerp3([0.014, 0.024, 0.052], [0.42, 0.56, 0.78], flash);
            biome_cfg.fog_color = lerp3([0.012, 0.020, 0.044], [0.28, 0.40, 0.62], flash);
            biome_cfg.fog_density = 0.024 + (0.014 - 0.024) * flash;
            biome_cfg.sun_direction = moon_dir.lerp(bolt_dir, flash).normalize();
            biome_cfg.sun_color = lerp3([0.36, 0.50, 0.78], [0.78, 0.88, 1.0], flash);
            biome_cfg.sun_intensity = 0.28 + 1.35 * flash;
            biome_cfg.ambient_color = lerp3([0.024, 0.036, 0.066], [0.12, 0.16, 0.26], flash);
            biome_cfg.color_grading.tint = [0.97, 0.99, 1.03];
            biome_cfg.color_grading.contrast = 1.02;
            biome_cfg.color_grading.saturation = 0.96 + 0.08 * flash;
        }
        let mut static_instances: Vec<(&'static str, InstanceRaw)> = Vec::with_capacity(512);
        let mut skinned_entries: Vec<(&'static str, InstanceRaw, [[f32; 16]; MAX_JOINTS])> =
            Vec::with_capacity(128);

        // 1. Biome ground mesh
        if let Some(ground_id) = static_mesh_id(&biome_cfg.ground_mesh_id) {
            static_instances.push((ground_id, InstanceRaw::from_matrix(Mat4::IDENTITY)));
        }

        // 2. Scattered props (frustum-culled)
        for prop in &self.sim.active_scene().props {
            let cull_r = 4.5 * prop.scale.max_element();
            if is_sphere_visible(&frustum, prop.position + Vec3::Y * 1.5, cull_r) {
                if let Some(mesh_id) = static_mesh_id(&prop.mesh_id) {
                    let model = Mat4::from_scale_rotation_translation(
                        prop.scale,
                        Quat::from_rotation_y(prop.rotation_y),
                        prop.position,
                    );
                    static_instances.push((mesh_id, InstanceRaw::from_matrix(model)));
                }
            }
        }

        // 3. Explosive barrels
        for barrel in self.sim.barrels() {
            if !barrel.exploded && is_sphere_visible(&frustum, barrel.pos + Vec3::Y * 0.6, 1.2) {
                let model = Mat4::from_translation(barrel.pos);
                static_instances.push(("prop_explosive_barrel", InstanceRaw::from_matrix(model)));
            }
        }

        // 4. World loot pickups (spinning & bobbing) + glowing radial ground pools
        for loot in self.sim.loots() {
            if !is_sphere_visible(&frustum, loot.pos + Vec3::Y * 0.4, 1.6) {
                continue;
            }
            let pulse = 0.95 + 0.14 * (loot.bob_phase * 2.2).sin();
            let aura_tint = match loot.kind {
                crate::types::LootKind::Medkit | crate::types::LootKind::Clover => [0.20, 0.95, 0.30, 0.85],
                crate::types::LootKind::Coin
                | crate::types::LootKind::VictoryChest
                | crate::types::LootKind::MegaLoot => [0.95, 0.72, 0.18, 0.90],
                crate::types::LootKind::AmmoCrate => [0.22, 0.72, 0.98, 0.85],
                crate::types::LootKind::XpGem => [0.16, 0.85, 1.0, 0.90],
                crate::types::LootKind::SoulBox => [0.72, 0.28, 1.0, 0.92],
            };
            let aura_mat = Mat4::from_translation(Vec3::new(loot.pos.x, 0.032, loot.pos.z))
                * Mat4::from_scale(Vec3::splat(pulse));
            static_instances.push((MESH_VFX_GLOW, InstanceRaw::new(aura_mat, aura_tint, 0.45)));

            let bob_y = 0.28 + 0.14 * loot.bob_phase.sin();
            let (model, tint, flash) = if loot.kind == crate::types::LootKind::XpGem {
                let gem_mat = Mat4::from_translation(Vec3::new(loot.pos.x, bob_y + 0.08, loot.pos.z))
                    * Mat4::from_rotation_y(loot.bob_phase * 2.1)
                    * Mat4::from_rotation_x(0.78)
                    * Mat4::from_rotation_z(0.78)
                    * Mat4::from_scale(Vec3::splat(0.24));
                (gem_mat, [0.18, 0.94, 1.0, 1.0], 0.95)
            } else {
                let m = Mat4::from_translation(Vec3::new(loot.pos.x, bob_y, loot.pos.z))
                    * Mat4::from_rotation_y(loot.bob_phase * 1.35);
                let f = match loot.kind {
                    crate::types::LootKind::VictoryChest
                    | crate::types::LootKind::MegaLoot
                    | crate::types::LootKind::SoulBox => 0.58,
                    crate::types::LootKind::Clover => 0.45,
                    crate::types::LootKind::Coin => 0.30,
                    _ => 0.18,
                };
                (m, [1.0, 1.0, 1.0, 1.0], f)
            };
            static_instances.push((
                loot.kind.mesh_id(),
                InstanceRaw::new(model, tint, flash),
            ));
        }

        // 4b. Merchant Camp outpost inside active arena
        if matches!(
            self.sim.screen,
            GameScreen::Playing | GameScreen::LevelUp | GameScreen::Paused
        ) {
            let camp = self.sim.merchant_camp_pos();
            if is_sphere_visible(&frustum, camp + Vec3::Y * 1.2, 6.0) {
                let store_mat = Mat4::from_translation(camp) * Mat4::from_rotation_y(0.42);
                static_instances.push(("prop_merchant_store", InstanceRaw::from_matrix(store_mat)));
                let wagon_mat = Mat4::from_translation(camp + Vec3::new(-2.8, 0.0, 1.5))
                    * Mat4::from_rotation_y(0.65);
                static_instances.push(("prop_merchant_wagon", InstanceRaw::from_matrix(wagon_mat)));
                let merch_mat = Mat4::from_translation(camp + Vec3::new(1.5, 0.0, 1.4))
                    * Mat4::from_rotation_y(0.55);
                static_instances.push(("prop_merchant_idle", InstanceRaw::from_matrix(merch_mat)));
            }
        }

        // 5. Active projectiles
        for proj in self.sim.projectiles() {
            if !proj.alive || !is_sphere_visible(&frustum, proj.pos, 0.8) {
                continue;
            }
            let dir = proj.vel.normalize_or(Vec3::Z);
            let yaw = dir.x.atan2(dir.z);
            let (mesh_id, scale, flash) = match proj.kind {
                crate::combat::ProjectileKind::Bullet => {
                    (MESH_VFX_PROJECTILE, Vec3::new(0.11, 0.11, 0.44), 1.8)
                }
                crate::combat::ProjectileKind::Grenade => {
                    (MESH_VFX_CUBE, Vec3::splat(0.28), 0.9)
                }
                crate::combat::ProjectileKind::Sheep => {
                    ("weapon_sheep_proj", Vec3::splat(0.85), 0.15)
                }
                crate::combat::ProjectileKind::Bomb => {
                    ("weapon_bomb", Vec3::splat(0.75), 0.4)
                }
                crate::combat::ProjectileKind::ToxicSpit => {
                    (MESH_VFX_PROJECTILE, Vec3::new(0.22, 0.22, 0.34), 1.5)
                }
                crate::combat::ProjectileKind::AcidOrb => {
                    (MESH_VFX_PROJECTILE, Vec3::new(0.32, 0.32, 0.46), 1.8)
                }
            };
            let model = Mat4::from_scale_rotation_translation(
                scale,
                Quat::from_rotation_y(yaw),
                proj.pos,
            );
            let tint = [proj.color[0], proj.color[1], proj.color[2], 1.0];
            static_instances.push((mesh_id, InstanceRaw::new(model, tint, flash)));
        }

        // 6. Trigger fresh muzzle flash right on smoke screenshot frame if requested
        if let (Some(target_frames), Some(_)) = (self.smoke_test_frames, &self.screenshot_path) {
            if ctx.time.frame_count + 1 >= u64::from(target_frames) && self.sim.screen == GameScreen::Playing {
                let player = self.sim.player();
                let fwd = player.aim_direction();
                let muzzle = player.position + Vec3::Y * 0.58 + fwd * 0.85;
                self.vfx.consume_events(&[crate::types::VfxEvent::MuzzleFlash {
                    pos: muzzle,
                    dir: fwd,
                    color: [1.0, 0.72, 0.22],
                }]);
            }
        }

        // VFX decals, particles, weather motes
        self.vfx.collect_instances(&mut static_instances);

        // 6b. Story Mode Red `!` Cutscene Trigger Zone (crimson ground rings + bobbing 3D `!`)
        if matches!(
            self.sim.screen,
            GameScreen::Playing | GameScreen::Paused | GameScreen::LevelUp
        ) {
            if let Some(zone) = self.sim.pending_cutscene_zone() {
                let t = ctx.time.elapsed as f32;
                let pulse = 0.5 + 0.5 * (t * 4.5).sin();

                let outer_ring = Mat4::from_translation(zone.pos + Vec3::Y * 0.055)
                    * Mat4::from_rotation_y(t * 0.85)
                    * Mat4::from_scale(Vec3::splat(zone.radius / 0.52));
                static_instances.push((
                    MESH_VFX_RED_RING,
                    InstanceRaw::new(outer_ring, [1.0, 0.06, 0.06, 1.0], 0.0),
                ));

                let inner_ring = Mat4::from_translation(zone.pos + Vec3::Y * 0.06)
                    * Mat4::from_rotation_y(-t * 1.35)
                    * Mat4::from_scale(Vec3::splat(
                        (zone.radius * 0.68 / 0.52) * (0.94 + 0.08 * pulse),
                    ));
                static_instances.push((
                    MESH_VFX_RED_RING,
                    InstanceRaw::new(inner_ring, [1.0, 0.14, 0.10, 1.0], 0.0),
                ));

                let core_ring = Mat4::from_translation(zone.pos + Vec3::Y * 0.065)
                    * Mat4::from_rotation_y(t * 1.8)
                    * Mat4::from_scale(Vec3::splat(
                        (zone.radius * 0.34 / 0.52) * (0.90 + 0.14 * pulse),
                    ));
                static_instances.push((
                    MESH_VFX_RED_RING,
                    InstanceRaw::new(core_ring, [1.0, 0.04, 0.04, 1.0], 0.0),
                ));

                let bob = 1.25 + 0.22 * (t * 4.2).sin();
                let spin = t * 1.5;
                let dot_mat = Mat4::from_translation(zone.pos + Vec3::Y * bob)
                    * Mat4::from_rotation_y(spin)
                    * Mat4::from_scale(Vec3::splat(0.28));
                static_instances.push((
                    MESH_VFX_RED_CUBE,
                    InstanceRaw::new(dot_mat, [1.0, 0.06, 0.06, 1.0], 0.0),
                ));
                let stem_mat = Mat4::from_translation(zone.pos + Vec3::Y * (bob + 0.72))
                    * Mat4::from_rotation_y(spin)
                    * Mat4::from_scale(Vec3::new(0.26, 0.90, 0.26));
                static_instances.push((
                    MESH_VFX_RED_CUBE,
                    InstanceRaw::new(stem_mat, [1.0, 0.05, 0.05, 1.0], 0.0),
                ));
            }
        }

        // 7. Cutscene stage actors OR standard gameplay Hero + Zombies + Bosses
        if self.sim.screen == GameScreen::Cutscene {
            if let Some(cs) = &self.sim.active_cutscene {
                let mut cutscene_idle = AnimationPlayer::new("Idle");
                cutscene_idle.update(cs.camera_time);
                for actor in cs.stage_actors(self.sim.selected_character) {
                    let mat = Mat4::from_translation(actor.pos)
                        * Mat4::from_rotation_y(actor.yaw)
                        * Mat4::from_scale(Vec3::splat(actor.scale));
                    let inst = InstanceRaw::from_matrix(mat);
                    if actor.is_skinned {
                        let pal = self.evaluate_skin_palette(actor.mesh_id, &cutscene_idle);
                        skinned_entries.push((actor.mesh_id, inst, pal));
                    } else {
                        static_instances.push((actor.mesh_id, inst));
                    }
                }
            }
        } else {
        // 7. Hero character (skinned) + equipped weapon mesh + aim reticle + co-op teammates
        {
            let player = self.sim.player();
            let in_menu_showcase = !matches!(
                self.sim.screen,
                GameScreen::Playing
                    | GameScreen::LevelUp
                    | GameScreen::Paused
                    | GameScreen::MissionVictory
                    | GameScreen::GameOver
            );
            let in_hero_turntable = self.sim.screen == GameScreen::CharacterSelect;
            let is_beast = if in_hero_turntable {
                self.sim.preview_beast_form
            } else {
                !in_menu_showcase && player.is_raging()
            };
            let showcase_char = if in_hero_turntable {
                self.sim.preview_character
            } else {
                self.sim.selected_character
            };
            let hero_mesh = if in_menu_showcase {
                if is_beast {
                    showcase_char.beast_mesh_id()
                } else {
                    showcase_char.mesh_id()
                }
            } else if is_beast {
                player.character.beast_mesh_id()
            } else {
                player.character.mesh_id()
            };
            let hero_yaw = if in_hero_turntable {
                self.sim.hero_turntable_yaw
            } else if in_menu_showcase {
                0.18
            } else {
                player.yaw
            };
            let p_scale = if in_hero_turntable {
                if is_beast { 1.0 } else { 1.22 }
            } else if in_menu_showcase {
                1.0
            } else if is_beast {
                // *Beast GLBs are natively tall (~2.35m); add a subtle pulse scale rather than 1.35x double-scaling.
                1.06 + 0.04 * ((ctx.time.elapsed as f32) * 8.0).sin().abs()
            } else {
                player.model_scale()
            };
            let p_pos = if in_menu_showcase { Vec3::ZERO } else { player.position };
            let p_mat = compute_hero_render_transform(
                p_pos,
                hero_yaw,
                p_scale,
                !in_menu_showcase && player.is_downed(),
                !in_menu_showcase && player.is_dead(),
                player.death_fall_progress(),
            );
            let p_tint = if !in_menu_showcase && player.is_dead() {
                [0.76, 0.66, 0.66, 1.0]
            } else if !in_menu_showcase && player.is_downed() {
                [1.35, 0.35, 0.25, 1.0]
            } else if is_beast {
                [1.22, 0.88, 0.82, 1.0]
            } else if in_menu_showcase {
                [1.04, 1.03, 1.01, 1.0]
            } else {
                [1.0, 1.0, 1.0, 1.0]
            };
            let p_flash = if in_menu_showcase {
                0.0
            } else if player.is_dead() {
                (player.hit_flash * 2.5).min(0.6)
            } else if player.is_downed() {
                0.35 + 0.35 * ((ctx.time.elapsed as f32) * 5.0).sin().abs()
            } else if is_beast {
                (player.hit_flash * 4.0).max(0.18)
            } else {
                (player.hit_flash * 4.0).min(1.8)
            };
            let palette = self.evaluate_skin_palette(hero_mesh, &self.player_anim);
            skinned_entries.push((hero_mesh, InstanceRaw::new(p_mat, p_tint, p_flash), palette));

            if in_hero_turntable {
                let ab = showcase_char.ability_color();
                let pulse = 1.65 + 0.10 * ((ctx.time.elapsed as f32) * 3.5).sin();
                let ped_mat = Mat4::from_translation(Vec3::new(0.0, 0.035, 0.0))
                    * Mat4::from_scale(Vec3::splat(pulse));
                static_instances.push((
                    MESH_VFX_GLOW,
                    InstanceRaw::new(ped_mat, [ab[0], ab[1], ab[2], 0.90], 0.72),
                ));
            }

            if !in_menu_showcase && is_beast {
                let pulse = 2.05 + 0.22 * ((ctx.time.elapsed as f32) * 7.5).sin();
                let aura_mat = Mat4::from_translation(Vec3::new(p_pos.x, 0.04, p_pos.z))
                    * Mat4::from_scale(Vec3::splat(pulse));
                static_instances.push((
                    MESH_VFX_GLOW,
                    InstanceRaw::new(aura_mat, [1.0, 0.35, 0.12, 0.92], 0.85),
                ));
            }

            if !in_menu_showcase && player.is_downed() {
                let pulse = 1.45 + 0.35 * ((ctx.time.elapsed as f32) * 5.5).sin();
                let beacon_mat = Mat4::from_translation(Vec3::new(p_pos.x, 0.04, p_pos.z))
                    * Mat4::from_scale(Vec3::splat(pulse));
                static_instances.push((
                    MESH_VFX_GLOW,
                    InstanceRaw::new(beacon_mat, [1.0, 0.25, 0.12, 0.92], 0.9),
                ));
            }

            // Equipped weapon attached to player's forward combat hand (hidden when downed or beast preview)
            let aim_fwd = if in_menu_showcase {
                Vec3::new(hero_yaw.sin(), 0.0, hero_yaw.cos())
            } else {
                player.aim_direction()
            };
            let right = Vec3::new(aim_fwd.z, 0.0, -aim_fwd.x);
            let weapon_id = if in_menu_showcase {
                self.sim.selected_weapon
            } else {
                self.sim.weapons().active_weapon()
            };
            if (in_menu_showcase && !(in_hero_turntable && is_beast))
                || (!in_menu_showcase && player.is_standing() && !is_beast)
            {
                let (fwd_off, right_off, w_scale) = if weapon_id == WeaponId::Chainsaw {
                    (0.54 * p_scale, 0.24 * p_scale, p_scale * 1.18)
                } else {
                    (0.46 * p_scale, 0.38 * p_scale, p_scale * 1.1)
                };
                let weapon_pos = p_pos
                    + Vec3::Y * (0.48 * p_scale)
                    + aim_fwd * fwd_off
                    + right * right_off;
                let w_mat = Mat4::from_translation(weapon_pos)
                    * Mat4::from_rotation_y(hero_yaw)
                    * Mat4::from_scale(Vec3::splat(w_scale));
                let active_slot = self.sim.weapons().active_slot();
                let dw_active = !in_menu_showcase
                    && (self.sim.run_build.is_evolved(weapon_id)
                        || active_slot.level >= 5
                        || player.dual_wield_timer > 0.0);
                let weapon_mesh = if dw_active {
                    weapon_id.dw_mesh_id().unwrap_or_else(|| weapon_id.mesh_id())
                } else {
                    weapon_id.mesh_id()
                };
                static_instances.push((weapon_mesh, InstanceRaw::from_matrix(w_mat)));
            } else if !in_menu_showcase && player.is_dead() {
                let fall = player.death_fall_progress();
                let drop_pos = p_pos
                    + Vec3::Y * (0.48 * p_scale * (1.0 - fall) + 0.08 * fall)
                    + aim_fwd * (0.28 * p_scale)
                    + right * ((0.38 + 0.42 * fall) * p_scale);
                let w_mat = Mat4::from_translation(drop_pos)
                    * Mat4::from_rotation_y(hero_yaw + 0.65 * fall)
                    * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2 * fall)
                    * Mat4::from_scale(Vec3::splat(p_scale * 1.05));
                let active_slot = self.sim.weapons().active_slot();
                let dw_active = self.sim.run_build.is_evolved(weapon_id)
                    || active_slot.level >= 5
                    || player.dual_wield_timer > 0.0;
                let weapon_mesh = if dw_active {
                    weapon_id.dw_mesh_id().unwrap_or_else(|| weapon_id.mesh_id())
                } else {
                    weapon_id.mesh_id()
                };
                static_instances.push((weapon_mesh, InstanceRaw::from_matrix(w_mat)));
            }

            // Active orbiting allied companions
            if !in_menu_showcase {
                for comp in self.sim.companions() {
                    let bob = 0.32 + 0.14 * ((ctx.time.elapsed as f32) * 4.5 + comp.orbit_angle).sin();
                    let c_mat = Mat4::from_translation(comp.pos + Vec3::Y * bob)
                        * Mat4::from_rotation_y(comp.yaw)
                        * Mat4::from_scale(Vec3::splat(0.92));
                    static_instances.push((
                        comp.kind.mesh_id(),
                        InstanceRaw::new(c_mat, [1.0, 1.0, 1.0, 1.0], 0.16),
                    ));
                }
            }

            if self.sim.screen == GameScreen::Playing && player.is_standing() {
                let r_pulse = 1.0 + 0.08 * ((ctx.time.elapsed as f32) * 7.0).sin();
                let r_mat = Mat4::from_translation(Vec3::new(
                    self.last_aim_world.x,
                    0.045,
                    self.last_aim_world.z,
                )) * Mat4::from_scale(Vec3::splat(r_pulse));
                static_instances.push((
                    MESH_VFX_RETICLE,
                    InstanceRaw::new(r_mat, [1.0, 0.88, 0.25, 1.0], 0.5),
                ));
            }

            // Remote co-op teammates (skinned character + weapon, downed beacon, or dead on ground)
            if !in_menu_showcase {
                for peer in &self.sim.coop_peers {
                    if !peer.connected {
                        continue;
                    }
                    let pp = &peer.player;
                    let c_beast = pp.is_raging();
                    let c_mesh = if c_beast {
                        pp.character.beast_mesh_id()
                    } else {
                        pp.character.mesh_id()
                    };
                    let c_scale = if c_beast { 1.06 } else { pp.model_scale() };
                    let c_pos = pp.position;
                    let c_mat = compute_hero_render_transform(
                        c_pos,
                        pp.yaw,
                        c_scale,
                        pp.is_downed(),
                        pp.is_dead(),
                        pp.death_fall_progress(),
                    );
                    let c_tint = if pp.is_dead() {
                        [0.74, 0.68, 0.72, 1.0]
                    } else if pp.is_downed() {
                        [1.35, 0.35, 0.25, 1.0]
                    } else if pp.is_raging() {
                        [1.35, 0.72, 0.62, 1.0]
                    } else {
                        [0.92, 1.05, 1.15, 1.0]
                    };
                    let c_flash = if pp.is_dead() {
                        (pp.hit_flash * 2.5).min(0.6)
                    } else if pp.is_downed() {
                        0.35 + 0.35 * ((ctx.time.elapsed as f32) * 5.0).sin().abs()
                    } else {
                        (pp.hit_flash * 4.0).min(1.8)
                    };
                    let anim = self
                        .peer_anims
                        .get(&peer.peer_id)
                        .unwrap_or(&self.player_anim);
                    let pal = self.evaluate_skin_palette(c_mesh, anim);
                    skinned_entries.push((c_mesh, InstanceRaw::new(c_mat, c_tint, c_flash), pal));

                    if pp.is_downed() {
                        let pulse = 1.45 + 0.35 * ((ctx.time.elapsed as f32) * 5.5).sin();
                        let beacon_mat = Mat4::from_translation(Vec3::new(c_pos.x, 0.04, c_pos.z))
                            * Mat4::from_scale(Vec3::splat(pulse));
                        static_instances.push((
                            MESH_VFX_GLOW,
                            InstanceRaw::new(beacon_mat, [1.0, 0.25, 0.12, 0.92], 0.9),
                        ));
                    } else if pp.is_standing() && !c_beast {
                        let pfwd = pp.aim_direction();
                        let pright = Vec3::new(pfwd.z, 0.0, -pfwd.x);
                        let wid = peer.weapons.active_weapon();
                        let dw_peer = peer.weapons.active_slot().level >= 5 || pp.dual_wield_timer > 0.0;
                        let (fo, ro, ws) = if wid == WeaponId::Chainsaw {
                            (0.54 * c_scale, 0.24 * c_scale, c_scale * 1.18)
                        } else {
                            (0.46 * c_scale, 0.38 * c_scale, c_scale * 1.1)
                        };
                        let wpos = c_pos + Vec3::Y * (0.48 * c_scale) + pfwd * fo + pright * ro;
                        let wmat = Mat4::from_translation(wpos)
                            * Mat4::from_rotation_y(pp.yaw)
                            * Mat4::from_scale(Vec3::splat(ws));
                        let wmesh = if dw_peer {
                            wid.dw_mesh_id().unwrap_or_else(|| wid.mesh_id())
                        } else {
                            wid.mesh_id()
                        };
                        static_instances.push((wmesh, InstanceRaw::from_matrix(wmat)));
                    }
                }
            }
        }

        // 8. Zombies: <28m LOD0 skinned, 28..42m LOD1 skinned, >=42m LOD1 static batched
        for z in self.sim.zombies() {
            let z_scale = z.kind.scale();
            if !is_sphere_visible(&frustum, z.pos + Vec3::Y, 1.6 * z_scale) {
                continue;
            }
            let dist = z.pos.distance(cam_pos);
            let mut model = Mat4::from_translation(z.pos)
                * Mat4::from_rotation_y(z.yaw)
                * Mat4::from_scale(Vec3::splat(z_scale));
            if !z.is_alive() {
                // Smooth collapse visual during death timer
                let collapse = (1.0 - (z.death_timer / 0.75).clamp(0.0, 1.0)) * 1.4;
                model = Mat4::from_translation(z.pos)
                    * Mat4::from_rotation_y(z.yaw)
                    * Mat4::from_rotation_x(collapse)
                    * Mat4::from_scale(Vec3::splat(z_scale));
            }
            let em = z.emissive_tint();
            let tint = if em[0] > 0.0 {
                [1.3, 0.78, 0.45, 1.0]
            } else {
                [1.0, 1.0, 1.0, 1.0]
            };
            let flash = if em[0] > 0.0 {
                (z.hit_flash * 5.0).max(0.35)
            } else {
                (z.hit_flash * 5.0).min(1.6)
            };
            let inst = InstanceRaw::new(model, tint, flash);

            if dist < 28.0 {
                let mesh_id = z.kind.mesh_id();
                let palette = self
                    .zombie_anims
                    .get(&z.id)
                    .map(|anim| self.evaluate_skin_palette(mesh_id, anim))
                    .unwrap_or_else(|| [Mat4::IDENTITY.to_cols_array(); MAX_JOINTS]);
                skinned_entries.push((mesh_id, inst, palette));
            } else if dist < 42.0 {
                let lod1_id = z.kind.lod1_mesh_id();
                let palette = self
                    .zombie_anims
                    .get(&z.id)
                    .map(|anim| self.evaluate_skin_palette(z.kind.mesh_id(), anim))
                    .unwrap_or_else(|| [Mat4::IDENTITY.to_cols_array(); MAX_JOINTS]);
                skinned_entries.push((lod1_id, inst, palette));
            } else {
                static_instances.push((z.kind.lod1_mesh_id(), inst));
            }
        }

        // 9. Bosses (LOD0 skinned, LOD1 beyond 36m)
        for b in self.sim.bosses() {
            if !is_sphere_visible(&frustum, b.pos + Vec3::Y * 1.5, 2.8) {
                continue;
            }
            let dist = b.pos.distance(cam_pos);
            let scale = if b.enraged { 1.15 } else { 1.0 };
            let model = Mat4::from_translation(b.pos)
                * Mat4::from_rotation_y(b.yaw)
                * Mat4::from_scale(Vec3::splat(scale));
            let tint = if b.enraged {
                [1.35, 0.55, 0.45, 1.0]
            } else {
                [1.0, 1.0, 1.0, 1.0]
            };
            let flash = (b.hit_flash * 5.0).min(1.6);
            let inst = InstanceRaw::new(model, tint, flash);
            let mesh_id = if dist < 36.0 {
                b.kind.mesh_id()
            } else {
                b.kind.lod1_mesh_id()
            };
            let palette = self
                .boss_anims
                .get(&b.id)
                .map(|anim| self.evaluate_skin_palette(b.kind.mesh_id(), anim))
                .unwrap_or_else(|| [Mat4::IDENTITY.to_cols_array(); MAX_JOINTS]);
            skinned_entries.push((mesh_id, inst, palette));

            if b.kind == BossKind::Wormwolf {
                for (si, seg_pos) in b.trail.iter().skip(1).take(4).enumerate() {
                    let prev_pt = b.trail.get(si).copied().unwrap_or(b.pos);
                    let d = Vec3::new(prev_pt.x - seg_pos.x, 0.0, prev_pt.z - seg_pos.z);
                    let syaw = if d.length_squared() > 1e-4 {
                        d.x.atan2(d.z)
                    } else {
                        b.yaw
                    };
                    let seg_scale = scale * (0.94 - (si as f32) * 0.07);
                    let seg_mat = Mat4::from_translation(*seg_pos)
                        * Mat4::from_rotation_y(syaw)
                        * Mat4::from_scale(Vec3::splat(seg_scale));
                    static_instances.push((
                        "boss_wormwolf_body",
                        InstanceRaw::new(seg_mat, tint, flash * 0.6),
                    ));
                }
            }

            if b.is_alive() && b.state == crate::bosses::BossState::Telegraphing {
                let pulse = 1.0 + 0.18 * ((ctx.time.elapsed as f32) * 12.0).sin().abs();
                let (ring_pos, ring_scale, ring_tint) =
                    if b.active_ability == crate::bosses::BossAbility::LeapShockwave {
                        (b.leap_target, 3.6 * pulse, [1.0, 0.16, 0.08, 0.92])
                    } else {
                        (b.pos, 2.8 * pulse, [1.0, 0.58, 0.10, 0.90])
                    };
                let ring_mat = Mat4::from_translation(Vec3::new(ring_pos.x, 0.05, ring_pos.z))
                    * Mat4::from_scale(Vec3::splat(ring_scale));
                static_instances.push((MESH_VFX_GLOW, InstanceRaw::new(ring_mat, ring_tint, 0.95)));
            }
        }

        // 10. Main Menu Storm: lurking monster silhouettes emerging smoothly from night mist
        let sil_vis = self.menu_storm.silhouette_visibility();
        if self.sim.screen == GameScreen::MainMenu && sil_vis > 0.01 {
            let lurkers: [(&'static str, Vec3, f32, f32); 7] = [
                (BossKind::FrankensteinMonstrosity.mesh_id(), Vec3::new(-2.4, 0.0, -9.4), 0.25, 1.02),
                (BossKind::LumberjackTitan.mesh_id(), Vec3::new(3.6, 0.0, -10.2), -0.28, 1.02),
                (ZombieKind::GrimReaper.mesh_id(), Vec3::new(-0.3, 0.0, -7.6), 0.10, 1.08),
                (ZombieKind::ZombieMoose.mesh_id(), Vec3::new(2.2, 0.0, -7.0), -0.35, 1.02),
                (ZombieKind::Giant.mesh_id(), Vec3::new(-4.5, 0.0, -8.2), 0.42, 1.02),
                (ZombieKind::PorkGuard.mesh_id(), Vec3::new(4.6, 0.0, -7.4), -0.52, 0.98),
                (ZombieKind::BunnyBeast.mesh_id(), Vec3::new(1.1, 0.0, -11.2), -0.10, 1.08),
            ];
            let t = ctx.time.elapsed as f32;
            let flash = self.menu_storm.intensity();
            let z_shift = (1.0 - sil_vis) * 2.2;
            for (idx, (mesh_id, pos, yaw, scale)) in lurkers.into_iter().enumerate() {
                let sway_yaw = yaw + (t * 0.7 + idx as f32).sin() * 0.08;
                let mat = Mat4::from_translation(pos + Vec3::new(0.0, 0.0, -z_shift))
                    * Mat4::from_rotation_y(sway_yaw)
                    * Mat4::from_scale(Vec3::splat(scale));
                let inst = InstanceRaw::new(mat, [0.032, 0.042, 0.068, sil_vis], 0.10 * flash * sil_vis);
                let pal = self.evaluate_skin_palette(mesh_id, &self.menu_monster_anim);
                skinned_entries.push((mesh_id, inst, pal));
            }
        }
        }

        let skinned_draws: Vec<(&str, InstanceRaw, &[[f32; 16]; MAX_JOINTS])> = skinned_entries
            .iter()
            .map(|(id, inst, pal)| (*id, *inst, pal))
            .collect();

        let mut point_lights = if self.sim.screen == GameScreen::MainMenu {
            let flash = self.menu_storm.intensity();
            let mut lights = Vec::with_capacity(4);
            // Tightly scoped 3-point RTX hero studio rig so hero face/body pop without washing out dark field.
            lights.push(engine_renderer::PointLightGpu::new(
                Vec3::new(0.85, 1.55, 1.65),
                4.0,
                [1.0, 0.95, 0.90],
                3.8 + 0.3 * flash,
            ));
            lights.push(engine_renderer::PointLightGpu::new(
                Vec3::new(-1.05, 1.30, 1.55),
                3.6,
                [0.86, 0.93, 1.0],
                2.1,
            ));
            lights.push(engine_renderer::PointLightGpu::new(
                Vec3::new(-0.35, 2.10, -1.25),
                3.8,
                [0.68, 0.86, 1.0],
                3.4 + 1.6 * flash,
            ));
            if flash > 0.01 {
                let bolt_xs = [-2.0_f32, 2.2, 0.4, 3.6];
                let bolt_x = bolt_xs[(self.menu_storm.strike_count as usize) % bolt_xs.len()];
                lights.push(engine_renderer::PointLightGpu::new(
                    Vec3::new(bolt_x, 6.0, -14.0),
                    32.0,
                    [0.68, 0.84, 1.0],
                    18.0 * flash,
                ));
            }
            lights
        } else {
            self.vfx.collect_point_lights_with_loots(
                self.sim.player(),
                self.sim.active_scene(),
                self.sim.loots(),
            )
        };
        if matches!(
            self.sim.screen,
            GameScreen::Playing | GameScreen::Paused | GameScreen::LevelUp
        ) {
            if let Some(zone) = self.sim.pending_cutscene_zone() {
                if point_lights.len() < engine_renderer::MAX_POINT_LIGHTS {
                    let pulse = 0.5 + 0.5 * ((ctx.time.elapsed as f32) * 4.5).sin();
                    point_lights.push(engine_renderer::PointLightGpu::new(
                        zone.pos + Vec3::Y * 1.5,
                        9.0,
                        [1.0, 0.14, 0.10],
                        4.8 + 1.2 * pulse,
                    ));
                }
            }
        }

        self.sync_cutscene_video();

        let zone_screen_pos = if self.sim.screen == GameScreen::Playing {
            self.sim
                .pending_cutscene_zone()
                .and_then(|z| self.camera.world_to_screen(z.pos + Vec3::Y * 1.25, [w as f32, h as f32]))
        } else {
            None
        };
        let menu_lightning = if self.sim.screen == GameScreen::MainMenu {
            (self.menu_storm.intensity(), self.menu_storm.strike_count)
        } else {
            (0.0, 0)
        };

        let submission = RenderSubmission {
            camera: &self.camera,
            biome: &biome_cfg,
            static_instances: &static_instances,
            skinned_draws: &skinned_draws,
            point_lights: &point_lights,
        };

        renderer.set_time_sec(ctx.time.elapsed as f32);
        if let (Some(target_frames), Some(ref shot_path)) =
            (self.smoke_test_frames, &self.screenshot_path)
        {
            if ctx.time.frame_count >= u64::from(target_frames) {
                renderer.request_screenshot(shot_path);
            }
        }

        let mut pending_ui_action = UiAction::default();
        let sim_ref = &mut self.sim;
        let dbg_ref = &self.debug_stats;
        let show_dbg_ref = &mut self.show_debug;
        let online_ui_ref = &mut self.online_ui;
        let net_status_ref = &self.net_status_cache;
        let cutscene_video_ref = &mut self.cutscene_video;
        let voice_playing_now = self.audio.is_voice_playing();

        let render_res = renderer.render_frame(&submission, |egui_ctx| {
            let cutscene_frame = if sim_ref.screen == GameScreen::Cutscene {
                if let (Some(player), Some(cs)) = (cutscene_video_ref.as_mut(), sim_ref.active_cutscene.as_ref()) {
                    player.update(egui_ctx, cs.camera_time)
                } else {
                    None
                }
            } else {
                None
            };
            pending_ui_action = draw_ui(
                egui_ctx,
                sim_ref,
                &mut ctx.config,
                dbg_ref,
                show_dbg_ref,
                online_ui_ref,
                net_status_ref,
                cutscene_frame,
                voice_playing_now,
                zone_screen_pos,
                menu_lightning,
            );
        });

        self.renderer = Some(renderer);

        match render_res {
            Ok(stats) => {
                self.last_render_stats = stats;
            }
            Err(err) => {
                tracing::error!("Render frame failed: {err}");
            }
        }

        self.handle_ui_action(pending_ui_action, ctx);
    }

    fn on_window_event(
        &mut self,
        _ctx: &mut EngineContext,
        _window: &Window,
        event: &WindowEvent,
    ) -> bool {
        if let Some(renderer) = &mut self.renderer {
            return renderer.handle_window_event(event);
        }
        false
    }

    fn on_resize(&mut self, _ctx: &mut EngineContext, width: u32, height: u32) {
        if let Some(renderer) = &mut self.renderer {
            renderer.resize(width, height);
        }
    }

    fn on_shutdown(&mut self, ctx: &mut EngineContext) {
        self.audio.stop_music();
        let _ = save_profile(Path::new(SAVE_PATH), self.sim.progression());
        let _ = ctx.config.save_to_file(CONFIG_PATH);

        if let Some(expected_frames) = self.smoke_test_frames {
            let avg_fps = if self.total_fps_frames > 0 {
                self.total_fps_samples / self.total_fps_frames as f64
            } else {
                f64::from(ctx.time.fps)
            };
            println!(
                "SMOKE_TEST_PASSED gpu=\"{}\" backend=\"{}\" target_frames={} frames_rendered={} avg_fps={:.1} draw_calls={} triangles={}",
                self.last_render_stats.gpu_name,
                self.last_render_stats.gpu_backend,
                expected_frames,
                ctx.time.frame_count,
                avg_fps,
                self.last_render_stats.draw_calls,
                self.last_render_stats.triangle_count,
            );
        }
    }
}

/// Computes the world-space model transform for a hero, tilting dead heroes flat onto the ground.
pub(crate) fn compute_hero_render_transform(
    pos: Vec3,
    yaw: f32,
    scale: f32,
    is_downed: bool,
    is_dead: bool,
    death_fall_progress: f32,
) -> Mat4 {
    if is_dead {
        let fall = death_fall_progress.clamp(0.0, 1.0);
        Mat4::from_translation(pos + Vec3::Y * (0.18 * scale * fall))
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_rotation_x(-0.68 * fall)
            * Mat4::from_rotation_z(0.12 * fall)
            * Mat4::from_scale(Vec3::splat(scale))
    } else if is_downed {
        Mat4::from_translation(pos + Vec3::Y * 0.14)
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_rotation_x(1.25)
            * Mat4::from_scale(Vec3::splat(scale))
    } else {
        Mat4::from_translation(pos)
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_scale(Vec3::splat(scale))
    }
}

fn static_mesh_id(id: &str) -> Option<&'static str> {
    match id {
        "prop_pine_tree" => Some("prop_pine_tree"),
        "prop_dead_tree" => Some("prop_dead_tree"),
        "prop_rock_cluster" => Some("prop_rock_cluster"),
        "prop_gravestone" => Some("prop_gravestone"),
        "prop_wooden_fence" => Some("prop_wooden_fence"),
        "prop_explosive_barrel" => Some("prop_explosive_barrel"),
        "prop_crate" => Some("prop_crate"),
        "prop_cabin" => Some("prop_cabin"),
        "prop_cactus" => Some("prop_cactus"),
        "prop_lantern_post" => Some("prop_lantern_post"),
        "prop_merchant_store" => Some("prop_merchant_store"),
        "prop_merchant_wagon" => Some("prop_merchant_wagon"),
        "prop_merchant_idle" => Some("prop_merchant_idle"),
        "story_metusalem_jenny" => Some("story_metusalem_jenny"),
        "story_merchant_capture" => Some("story_merchant_capture"),
        "story_merchant_landing" => Some("story_merchant_landing"),
        "story_merchant_takeoff" => Some("story_merchant_takeoff"),
        "story_helicopter" => Some("story_helicopter"),
        "story_pit_monster" => Some("story_pit_monster"),
        "env_forest" => Some("env_forest"),
        "env_graveyard" => Some("env_graveyard"),
        "env_snowy_wilderness" => Some("env_snowy_wilderness"),
        "env_desert" => Some("env_desert"),
        "env_abandoned_village" => Some("env_abandoned_village"),
        "env_dark_forest" => Some("env_dark_forest"),
        "env_boss_arena" => Some("env_boss_arena"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::run_headless_frames;

    #[test]
    fn headless_smoke_frames_run_without_panic() {
        let mut app = MinigoreApp::new(true, Some(5));
        let frames = run_headless_frames(&mut app, EngineConfig::default(), 5, 1.0 / 60.0)
            .expect("headless run should succeed");
        assert_eq!(frames, 5);
        assert_eq!(app.sim.screen, GameScreen::Playing);
        assert!(app.sim.zombies().len() >= 12);
    }

    #[test]
    fn high_fps_reload_keypress_is_not_dropped_between_fixed_steps() {
        let mut app = MinigoreApp::new(true, None);
        let mut ctx = EngineContext::new_headless(EngineConfig::default());
        app.on_init(&mut ctx).expect("init");

        // Spend ammo so weapon is eligible to reload.
        app.sim.weapons_mut().active_slot_mut().mag_ammo = 3;

        // Simulate a 1.3ms (~770 FPS) frame where fixed update does not run.
        ctx.time.advance(0.0013);
        assert!(!ctx.time.consume_fixed_step());
        ctx.input.inject_key_event(KeyCode::KeyR, winit::event::ElementState::Pressed);
        app.on_update(&mut ctx);
        ctx.input.begin_frame();
        ctx.input.inject_key_event(KeyCode::KeyR, winit::event::ElementState::Released);

        // Advance ~770 FPS frames until a fixed step finally ticks (~13 frames).
        for _ in 0..16 {
            ctx.time.advance(0.0013);
            while ctx.time.consume_fixed_step() {
                app.on_fixed_update(&mut ctx);
            }
            app.on_update(&mut ctx);
            ctx.input.begin_frame();
        }

        assert!(
            app.sim.weapons().active_slot().is_reloading(),
            "KeyR pressed between 60Hz fixed ticks must still trigger reload at high FPS"
        );
    }

    #[test]
    fn story_mode_cutscene_exit_restores_top_down_gameplay_camera() {
        let mut app = MinigoreApp::new(false, None);
        let mut ctx = EngineContext::new_headless(EngineConfig::default());
        app.on_init(&mut ctx).expect("init");

        app.sim.start_story_chapter(0);
        assert_eq!(app.sim.screen, GameScreen::Playing);
        let zone_pos = app
            .sim
            .pending_cutscene_zone()
            .expect("Story chapter should place an Intro trigger zone")
            .pos;
        app.sim.player_mut().position = zone_pos;
        ctx.time.advance(1.0 / 60.0);
        while ctx.time.consume_fixed_step() {
            app.on_fixed_update(&mut ctx);
        }
        app.on_update(&mut ctx);
        assert_eq!(app.sim.screen, GameScreen::Cutscene);
        assert!(
            app.camera.pitch_deg < 25.0,
            "cutscene should temporarily use low cinematic pitch, got {}",
            app.camera.pitch_deg
        );

        app.sim.skip_cutscene();
        app.on_update(&mut ctx);
        assert_eq!(app.sim.screen, GameScreen::Playing);
        assert!((app.camera.pitch_deg - 42.0).abs() < 0.01);
        assert!((app.camera.distance - 11.2).abs() < 0.01);
        assert!(app.camera.yaw_deg.abs() < 0.01);
    }

    #[test]
    fn dead_hero_render_transform_tilts_flat_onto_ground() {
        let upright = compute_hero_render_transform(Vec3::ZERO, 0.0, 1.0, false, false, 0.0);
        let dead = compute_hero_render_transform(Vec3::ZERO, 0.0, 1.0, false, true, 1.0);

        let up_upright = upright.transform_vector3(Vec3::Y);
        let up_dead = dead.transform_vector3(Vec3::Y);
        assert!(up_upright.y > 0.99);
        assert!(
            up_dead.y < 0.80 && up_dead.z < -0.55,
            "dead outer transform must tilt backward (-Z / ~39deg) to combine with Death clip (-50deg): {up_dead:?}"
        );
        assert!(
            (dead.w_axis.y - 0.18).abs() < 1e-4,
            "dead hero root should lift slightly above ground plane to prevent head clipping: {}",
            dead.w_axis.y
        );
    }

    #[test]
    fn gameover_screen_ticks_death_collapse_and_death_animation() {
        let mut app = MinigoreApp::new(true, None);
        let mut ctx = EngineContext::new_headless(EngineConfig::default());
        app.on_init(&mut ctx).expect("init");

        app.sim.player_mut().armor = 0.0;
        app.sim.player_mut().invuln_timer = 0.0;
        app.sim.player_mut().take_damage(9999.0);
        ctx.time.advance(1.0 / 60.0);
        while ctx.time.consume_fixed_step() {
            app.on_fixed_update(&mut ctx);
        }
        app.on_update(&mut ctx);
        assert_eq!(app.sim.screen, GameScreen::GameOver);

        for _ in 0..45 {
            ctx.time.advance(1.0 / 60.0);
            app.on_update(&mut ctx);
        }

        assert!(
            (app.sim.player().death_fall_progress() - 1.0).abs() < 1e-3,
            "GameOver updates must drive death collapse to 1.0, got {}",
            app.sim.player().death_fall_progress()
        );
        assert_eq!(app.player_anim.current_clip, "Death");
        assert!(!app.player_anim.looping);
        assert!(
            app.player_anim.current_time >= 0.8,
            "Death clip must advance during GameOver, got {}",
            app.player_anim.current_time
        );
    }

    #[test]
    fn menu_storm_lightning_triggers_double_flicker_and_decays_to_zero() {
        let mut storm = MenuStormState::new();
        assert_eq!(storm.intensity(), 0.0);
        assert!(!storm.shows_silhouettes(), "calm moonlit night must hide monster silhouettes");

        let mut saw_trigger = false;
        let mut saw_silhouettes = false;
        let mut peak = 0.0_f32;
        let mut prev_vis = 0.0_f32;
        let mut max_vis_jump = 0.0_f32;
        for _ in 0..50 {
            if storm.update(0.05) {
                saw_trigger = true;
            }
            let vis = storm.silhouette_visibility();
            max_vis_jump = max_vis_jump.max((vis - prev_vis).abs());
            prev_vis = vis;
            if storm.shows_silhouettes() {
                saw_silhouettes = true;
            }
            peak = peak.max(storm.intensity());
        }
        assert!(saw_trigger, "storm must trigger initial lightning strike within 2.5s");
        assert!(saw_silhouettes, "lightning strike must reveal monster silhouettes");
        assert!(peak > 0.80, "lightning strike must reach bright peak, got {peak}");
        assert!(max_vis_jump < 0.40, "silhouette emergence must be smooth, max jump was {max_vis_jump}");

        // Silhouettes linger smoothly past the initial flash decay before fading to 0.
        for _ in 0..35 {
            let _ = storm.update(0.05);
        }
        assert!(
            storm.intensity() < 0.01,
            "lightning flash must decay cleanly back to dark night, got {}",
            storm.intensity()
        );
        for _ in 0..45 {
            let _ = storm.update(0.05);
        }
        assert!(
            !storm.shows_silhouettes(),
            "monster silhouettes must fade smoothly to zero after lightning, got {}",
            storm.silhouette_visibility()
        );
    }
}
