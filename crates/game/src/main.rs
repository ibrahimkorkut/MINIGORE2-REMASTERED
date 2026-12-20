//! Binary entrypoint for Minigore 2: Zombies Remastered and CLI verification tools.

use anyhow::{bail, Context};
use engine_assets::{load_manifest_assets, load_texture, AssetManifest};
use engine_audio::AudioManager;
use engine_core::{init_logging, run_app, AppRunnerConfig, EngineConfig, GraphicsPreset, Language};
use engine_scene::BiomeId;
use game::app::{AudioManifestEntry, ALL_AUDIO_IDS, AUDIO_MANIFEST_PATH, CONFIG_PATH, MANIFEST_PATH};
use game::progression::ProgressionState;
use game::story::cinematic_player::{cinematic_clip_path, validate_mgcv_file};
use game::story::{lines_for_chapter_beat, StoryBeat};
use game::ui::SettingsTab;
use game::{CharacterId, GameScreen, GameSimulation, MinigoreApp, WeaponId};
use glam::{Vec2, Vec3};
use std::fs;
use std::path::Path;
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    init_logging();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(first) = args.first() {
        match first.as_str() {
            "--validate-assets" => {
                return validate_all_assets();
            }
            "--benchmark-swarm" => {
                let count: usize = args
                    .get(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(250);
                return run_benchmark_swarm(count);
            }
            "--smoke-test-frames" => {
                let frames: u32 = args
                    .get(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(60);
                let mut screenshot_path: Option<std::path::PathBuf> = None;
                let mut start_playing = true;
                let mut initial_screen: Option<GameScreen> = None;
                let mut smoke_biome: Option<BiomeId> = None;
                let mut smoke_hero: Option<CharacterId> = None;
                let mut smoke_preset: Option<GraphicsPreset> = None;
                let mut smoke_near_fence = false;
                let mut smoke_trigger_ability = false;
                let mut smoke_rage = false;
                let mut smoke_showcase_v16 = false;
                let mut smoke_story_chapter: Option<usize> = None;
                let mut smoke_story_beat: Option<StoryBeat> = None;
                let mut smoke_story_finale = false;
                let mut smoke_story_zone = false;
                let mut smoke_menu_lightning = false;
                let mut smoke_lang: Option<Language> = None;
                let mut smoke_settings_tab: Option<SettingsTab> = None;
                let mut i = 2;
                while i < args.len() {
                    match args[i].as_str() {
                        "--screenshot" => {
                            if let Some(p) = args.get(i + 1) {
                                screenshot_path = Some(std::path::PathBuf::from(p));
                            }
                            i += 2;
                        }
                        "--menu" => {
                            start_playing = false;
                            initial_screen = Some(GameScreen::MainMenu);
                            i += 1;
                        }
                        "--screen" => {
                            if let Some(s) = args.get(i + 1) {
                                match s.as_str() {
                                    "menu" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::MainMenu);
                                    }
                                    "weapons" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::WeaponSelect);
                                    }
                                    "heroes" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::CharacterSelect);
                                    }
                                    "stages" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::BiomeSelect);
                                    }
                                    "shop" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::Shop);
                                    }
                                    "settings" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::Settings);
                                    }
                                    "online" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::OnlineLobby);
                                    }
                                    "combat" => {
                                        start_playing = true;
                                        initial_screen = Some(GameScreen::Playing);
                                    }
                                    "levelup" => {
                                        start_playing = true;
                                        initial_screen = Some(GameScreen::LevelUp);
                                    }
                                    "gameover" | "game_over" => {
                                        start_playing = true;
                                        initial_screen = Some(GameScreen::GameOver);
                                    }
                                    "challenges" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::Challenges);
                                    }
                                    "story" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::StorySelect);
                                    }
                                    "cutscene" => {
                                        start_playing = false;
                                        initial_screen = Some(GameScreen::Cutscene);
                                    }
                                    "story_zone" => {
                                        start_playing = true;
                                        initial_screen = Some(GameScreen::Playing);
                                        smoke_story_zone = true;
                                    }
                                    other => {
                                        bail!("Unknown --screen value: {other}");
                                    }
                                }
                            }
                            i += 2;
                        }
                        "--biome" => {
                            if let Some(b) = args.get(i + 1) {
                                let parsed = BiomeId::from_id_str(b.as_str())
                                    .ok_or_else(|| anyhow::anyhow!("Unknown --biome value: {b}"))?;
                                smoke_biome = Some(parsed);
                            }
                            i += 2;
                        }
                        "--hero" => {
                            if let Some(h) = args.get(i + 1) {
                                smoke_hero = Some(match h.as_str() {
                                    "john" => CharacterId::JohnHero,
                                    "jenny" => CharacterId::JennyHunter,
                                    "warden" => CharacterId::RangerWarden,
                                    "ninja" => CharacterId::NinjaShadow,
                                    "knight" => CharacterId::KnightPaladin,
                                    "santa" => CharacterId::SantaClaus,
                                    "gangster" => CharacterId::GangsterGore,
                                    "zombie" => CharacterId::ZombieGore,
                                    "scarecrow" => CharacterId::ScarecrowHex,
                                    "penguin" => CharacterId::EmperorPenguin,
                                    "grandpa" => CharacterId::Grandpa,
                                    "grandma" => CharacterId::Grandma,
                                    "jerry" => CharacterId::JerryGore,
                                    "kid" => CharacterId::KidGore,
                                    "hookchamp" => CharacterId::HookChamp,
                                    "sensei" => CharacterId::SenseiEvan,
                                    "envirobear" => CharacterId::EnviroBear,
                                    "easterbunny" => CharacterId::EasterBunny,
                                    "flylord" => CharacterId::FlyLord,
                                    "furry" => CharacterId::FriendlyFurry,
                                    "undeadjenny" => CharacterId::UndeadJenny,
                                    "zombieville" => CharacterId::Zombieville,
                                    "whitegangster" => CharacterId::WhiteGangsterGore,
                                    "xmasgore" => CharacterId::XmasGore,
                                    "evanhsu" => CharacterId::EvanHsu,
                                    "minipenguin" => CharacterId::MiniPenguin,
                                    other => bail!("Unknown --hero value: {other}"),
                                });
                            }
                            i += 2;
                        }
                        "--graphics-preset" => {
                            if let Some(p) = args.get(i + 1) {
                                smoke_preset = Some(match p.as_str() {
                                    "low" => GraphicsPreset::Low,
                                    "medium" => GraphicsPreset::Medium,
                                    "high" => GraphicsPreset::High,
                                    "ultra" => GraphicsPreset::Ultra,
                                    "rtx" | "rtx_ultra" => GraphicsPreset::RtxUltra,
                                    other => bail!("Unknown --graphics-preset value: {other}"),
                                });
                            }
                            i += 2;
                        }
                        "--smoke-near-fence" => {
                            smoke_near_fence = true;
                            i += 1;
                        }
                        "--smoke-trigger-ability" => {
                            smoke_trigger_ability = true;
                            i += 1;
                        }
                        "--smoke-rage" => {
                            smoke_rage = true;
                            i += 1;
                        }
                        "--smoke-showcase-v16" => {
                            smoke_showcase_v16 = true;
                            i += 1;
                        }
                        "--story-chapter" | "--smoke-story-chapter" => {
                            if let Some(ch_s) = args.get(i + 1) {
                                let parsed: usize = ch_s.parse().unwrap_or(1);
                                // Support both 1-based (--story-chapter) and 0-based (--smoke-story-chapter)
                                smoke_story_chapter = Some(if args[i] == "--smoke-story-chapter" {
                                    parsed
                                } else {
                                    parsed.saturating_sub(1)
                                });
                            }
                            i += 2;
                        }
                        "--smoke-story-beat" | "--story-beat" => {
                            if let Some(b_s) = args.get(i + 1) {
                                smoke_story_beat = Some(match b_s.as_str() {
                                    "intro" => StoryBeat::Intro,
                                    "boss" => StoryBeat::BossIntro,
                                    "victory" => StoryBeat::Victory,
                                    other => bail!("Unknown story beat value: {other}"),
                                });
                            }
                            i += 2;
                        }
                        "--story-finale" | "--smoke-story-finale" => {
                            smoke_story_finale = true;
                            i += 1;
                        }
                        "--smoke-menu-lightning" => {
                            smoke_menu_lightning = true;
                            i += 1;
                        }
                        "--lang" => {
                            if let Some(l) = args.get(i + 1) {
                                let parsed = Language::from_code(l.as_str()).or_else(|| {
                                    match l.to_ascii_lowercase().as_str() {
                                        "chinese" | "zh-cn" => Some(Language::Chinese),
                                        "spanish" => Some(Language::Spanish),
                                        "english" => Some(Language::English),
                                        "hindi" => Some(Language::Hindi),
                                        "portuguese" => Some(Language::Portuguese),
                                        "arabic" => Some(Language::Arabic),
                                        "german" => Some(Language::German),
                                        "italian" => Some(Language::Italian),
                                        "russian" => Some(Language::Russian),
                                        "turkish" => Some(Language::Turkish),
                                        _ => None,
                                    }
                                });
                                let lang = parsed.ok_or_else(|| {
                                    anyhow::anyhow!("Unknown --lang value: {l} (expected zh, es, en, hi, pt, ar, de, it, ru, tr)")
                                })?;
                                smoke_lang = Some(lang);
                            }
                            i += 2;
                        }
                        "--settings-tab" => {
                            if let Some(t) = args.get(i + 1) {
                                smoke_settings_tab = Some(match t.to_ascii_lowercase().as_str() {
                                    "graphics" | "gfx" => SettingsTab::Graphics,
                                    "audio" | "game" => SettingsTab::AudioGame,
                                    "language" | "lang" => SettingsTab::Language,
                                    other => bail!("Unknown --settings-tab value: {other}"),
                                });
                            }
                            i += 2;
                        }
                        _ => i += 1,
                    }
                }
                return run_windowed_game(
                    Some(frames),
                    start_playing,
                    initial_screen,
                    smoke_biome,
                    smoke_hero,
                    smoke_preset,
                    smoke_near_fence,
                    smoke_trigger_ability,
                    smoke_rage,
                    smoke_showcase_v16,
                    smoke_story_chapter,
                    smoke_story_beat,
                    smoke_story_finale,
                    smoke_story_zone,
                    smoke_menu_lightning,
                    smoke_lang,
                    smoke_settings_tab,
                    screenshot_path,
                );
            }
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            other => {
                bail!("Unknown argument: {other}\nUse --help for supported options.");
            }
        }
    }

    run_windowed_game(None, false, None, None, None, None, false, false, false, false, None, None, false, false, false, None, None, None)
}

fn print_usage() {
    println!("Minigore 2: Zombies Remastered");
    println!("Usage:");
    println!("  minigore2_remastered                    Launch full playable game");
    println!("  minigore2_remastered --validate-assets  Validate all GLBs, LODs, clips, textures, WAVs, MGCVs");
    println!("  minigore2_remastered --benchmark-swarm N  Run 300-tick N-zombie simulation benchmark");
    println!("  minigore2_remastered --smoke-test-frames N [--menu] [--screen NAME] [--biome NAME] [--hero NAME] [--graphics-preset NAME] [--lang CODE] [--settings-tab graphics|audio|language] [--smoke-near-fence] [--smoke-trigger-ability] [--smoke-rage] [--smoke-showcase-v16] [--story-chapter N] [--smoke-story-beat intro|boss|victory] [--story-finale] [--screenshot PATH]  Render N live wgpu frames and exit");
}

#[allow(clippy::too_many_arguments)]
fn run_windowed_game(
    smoke_test_frames: Option<u32>,
    start_playing: bool,
    initial_screen: Option<GameScreen>,
    smoke_biome: Option<BiomeId>,
    smoke_hero: Option<CharacterId>,
    smoke_preset: Option<GraphicsPreset>,
    smoke_near_fence: bool,
    smoke_trigger_ability: bool,
    smoke_rage: bool,
    smoke_showcase_v16: bool,
    smoke_story_chapter: Option<usize>,
    smoke_story_beat: Option<StoryBeat>,
    smoke_story_finale: bool,
    smoke_story_zone: bool,
    smoke_menu_lightning: bool,
    smoke_lang: Option<Language>,
    smoke_settings_tab: Option<SettingsTab>,
    screenshot_path: Option<std::path::PathBuf>,
) -> anyhow::Result<()> {
    let mut config = EngineConfig::load_or_default(CONFIG_PATH).sanitized();
    if let Some(preset) = smoke_preset {
        config.apply_graphics_preset(preset);
    }
    if let Some(lang) = smoke_lang {
        config.language = lang;
    }
    game::i18n::set_language(config.language);
    let runner_cfg = AppRunnerConfig {
        title: "Minigore 2: Zombies Remastered".to_string(),
        smoke_test_frames,
    };
    let app = MinigoreApp::with_screenshot_and_biome(
        start_playing,
        initial_screen,
        smoke_biome,
        smoke_test_frames,
        screenshot_path,
    )
    .with_smoke_hero(smoke_hero)
    .with_smoke_near_fence(smoke_near_fence)
    .with_smoke_trigger_ability(smoke_trigger_ability)
    .with_smoke_rage(smoke_rage)
    .with_smoke_showcase_v16(smoke_showcase_v16)
    .with_smoke_story_chapter(smoke_story_chapter)
    .with_smoke_story_beat(smoke_story_beat)
    .with_smoke_story_finale(smoke_story_finale)
    .with_smoke_story_zone(smoke_story_zone)
    .with_smoke_menu_lightning(smoke_menu_lightning)
    .with_smoke_settings_tab(smoke_settings_tab);
    run_app(app, config, runner_cfg)
}

fn validate_all_assets() -> anyhow::Result<()> {
    let manifest_path = Path::new(MANIFEST_PATH);
    if !manifest_path.exists() {
        bail!("Asset manifest not found at {}", manifest_path.display());
    }

    let manifest = AssetManifest::from_file(manifest_path)
        .context("Failed to parse asset_manifest.json")?;
    let registry = load_manifest_assets(".", manifest_path)
        .context("Failed to load manifest assets")?;

    let mut missing = Vec::new();
    let mut lod0_count = 0usize;
    let mut lod1_count = 0usize;
    let mut clip_count = 0usize;

    let rigged_clips = [
        "Idle", "Walk", "Run", "Shoot", "Reload", "Attack", "Hit", "Death", "Special",
    ];

    for entry in &manifest.models {
        let Some(lod0) = registry.get_model(&entry.id) else {
            missing.push(format!("model LOD0: {}", entry.id));
            continue;
        };
        if lod0.primitives.is_empty() {
            missing.push(format!("model LOD0 empty primitives: {}", entry.id));
        }
        lod0_count += 1;

        if entry.lod1.is_some() {
            match registry.get_mesh_lod(&entry.id, registry.lod_switch_distance + 10.0) {
                Some(lod1) if !std::ptr::eq(lod0, lod1) && !lod1.primitives.is_empty() => {
                    lod1_count += 1;
                }
                _ => {
                    missing.push(format!("model LOD1: {}", entry.id));
                }
            }
        }

        if lod0.skeleton.is_some() {
            for clip_name in rigged_clips {
                let key = format!("{}/{clip_name}", entry.id);
                if registry.get_clip(&key).is_some() {
                    clip_count += 1;
                } else {
                    missing.push(format!("animation clip: {key}"));
                }
            }
        }
    }

    // Validate all PNG textures in assets/textures/
    let tex_dir = Path::new("assets/textures");
    let mut tex_files = Vec::new();
    for entry in fs::read_dir(tex_dir).context("Failed to read assets/textures")? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("png") {
            tex_files.push(path);
        }
    }
    tex_files.sort();
    let mut tex_loaded = 0usize;
    for tex_path in &tex_files {
        match load_texture(tex_path) {
            Ok(tex) if tex.width > 0 && tex.height > 0 => {
                tex_loaded += 1;
            }
            Ok(_) => missing.push(format!("zero-sized texture: {}", tex_path.display())),
            Err(err) => missing.push(format!("texture {}: {err}", tex_path.display())),
        }
    }

    // Validate all 19 WAVs + audio_manifest.json OGGs in assets/audio/
    let mut audio = AudioManager::new_headless();
    let mut audio_loaded = 0usize;
    for id in ALL_AUDIO_IDS {
        let path = Path::new("assets/audio").join(format!("{id}.wav"));
        match audio.load_sound(id, &path) {
            Ok(()) if audio.has_sound(id) => {
                audio_loaded += 1;
            }
            Ok(()) => missing.push(format!("audio not cached: {}", path.display())),
            Err(err) => missing.push(format!("audio {}: {err}", path.display())),
        }
    }

    let mut ogg_loaded = 0usize;
    let mut ogg_expected = 0usize;
    let audio_manifest_path = Path::new(AUDIO_MANIFEST_PATH);
    if audio_manifest_path.exists() {
        let raw = fs::read_to_string(audio_manifest_path)
            .context("Failed to read assets/audio/audio_manifest.json")?;
        let entries: Vec<AudioManifestEntry> = serde_json::from_str(&raw)
            .context("Failed to parse assets/audio/audio_manifest.json")?;
        ogg_expected = entries.len();
        for entry in &entries {
            let p = Path::new(&entry.path);
            match audio.load_sound(&entry.id, p) {
                Ok(()) if audio.has_sound(&entry.id) => {
                    ogg_loaded += 1;
                }
                Ok(()) => missing.push(format!("ogg not cached: {}", p.display())),
                Err(err) => missing.push(format!("ogg {}: {err}", p.display())),
            }
        }
    } else {
        missing.push(format!("missing audio manifest: {}", audio_manifest_path.display()));
    }

    let mut dlg_loaded = 0usize;
    let mut dlg_expected = 0usize;
    for ch in 0..7usize {
        for beat in [StoryBeat::Intro, StoryBeat::BossIntro, StoryBeat::Victory] {
            for line in lines_for_chapter_beat(ch, beat) {
                dlg_expected += 1;
                match line.vox_id {
                    Some(id) if audio.has_sound(id) => dlg_loaded += 1,
                    Some(id) => missing.push(format!("missing story dialogue voice: {id}")),
                    None => missing.push(format!("missing vox_id on {} line", line.speaker_name)),
                }
            }
        }
    }

    let mut mgcv_loaded = 0usize;
    for ch in 0..7usize {
        for beat in [StoryBeat::Intro, StoryBeat::BossIntro, StoryBeat::Victory] {
            let p = cinematic_clip_path(ch, beat);
            match validate_mgcv_file(&p) {
                Ok(_) => mgcv_loaded += 1,
                Err(err) => missing.push(format!("cinematic {}: {err}", p.display())),
            }
        }
    }

    let expected_lod0 = manifest.models.len().max(58);
    let expected_lod1 = manifest.models.iter().filter(|m| m.lod1.is_some()).count().max(30);
    println!("=== ASSET VALIDATION SUMMARY ===");
    println!("Models (LOD0):   {lod0_count}/{} loaded", manifest.models.len());
    println!("Models (LOD1):   {lod1_count}/{expected_lod1} loaded");
    println!("Animation clips: {clip_count} verified");
    println!("Textures (.png): {tex_loaded}/{} loaded", tex_files.len());
    println!("Audio (.wav):    {audio_loaded}/{} loaded", ALL_AUDIO_IDS.len());
    println!("Audio (.ogg):    {ogg_loaded}/{ogg_expected} loaded");
    println!("Dialogue voices (.ogg): {dlg_loaded}/{dlg_expected} verified");
    println!("Cinematics (.mgcv): {mgcv_loaded}/21 verified");

    if lod0_count != expected_lod0 {
        missing.push(format!("expected {expected_lod0} LOD0 models, got {lod0_count}"));
    }
    if lod1_count != expected_lod1 {
        missing.push(format!("expected {expected_lod1} LOD1 models, got {lod1_count}"));
    }
    if tex_loaded < 33 {
        missing.push(format!("expected at least 33 PNG textures, got {tex_loaded}"));
    }
    if audio_loaded != 19 {
        missing.push(format!("expected 19 WAV files, got {audio_loaded}"));
    }
    if ogg_expected == 0 || ogg_loaded != ogg_expected {
        missing.push(format!("expected {ogg_expected} OGG files, got {ogg_loaded}"));
    }

    if !missing.is_empty() {
        for err in &missing {
            eprintln!("MISSING/INVALID: {err}");
        }
        bail!("Asset validation failed with {} issue(s)", missing.len());
    }

    println!("VALIDATION_PASSED: All {lod0_count} models, {lod1_count} LOD1 variants, animations, {tex_loaded} textures, 19 WAVs, and {ogg_loaded} OGGs loaded cleanly.");
    Ok(())
}

fn run_benchmark_swarm(count: usize) -> anyhow::Result<()> {
    let mut sim = GameSimulation::new(ProgressionState::default());
    sim.start_new_run(BiomeId::Desert, CharacterId::JennyHunter, WeaponId::Minigun);
    sim.spawn_benchmark_swarm(count);

    // Warm-up tick
    sim.step(
        1.0 / 60.0,
        Vec2::new(1.0, 0.0),
        Vec3::new(12.0, 0.0, 0.0),
        true,
        false,
        false,
        false,
        None,
    );

    const TICKS: u32 = 300;
    let mut total_ms = 0.0f64;
    let mut max_tick_ms = 0.0f64;

    for t in 0..TICKS {
        let angle = (t as f32) * 0.08;
        let move_axis = Vec2::new(angle.cos(), angle.sin());
        let aim_world = Vec3::new(angle.cos() * 14.0, 0.0, angle.sin() * 14.0);

        let t0 = Instant::now();
        sim.step(1.0 / 60.0, move_axis, aim_world, true, false, false, false, None);
        let tick_ms = t0.elapsed().as_secs_f64() * 1000.0;
        total_ms += tick_ms;
        if tick_ms > max_tick_ms {
            max_tick_ms = tick_ms;
        }
    }

    let avg_tick_ms = total_ms / f64::from(TICKS);
    let projected_fps = if avg_tick_ms > 0.0 {
        1000.0 / avg_tick_ms
    } else {
        9999.0
    };

    println!(
        "BENCHMARK_SWARM count={count} ticks={TICKS} avg_tick_ms={avg_tick_ms:.4} max_tick_ms={max_tick_ms:.4} projected_fps={projected_fps:.1} alive_zombies={}",
        sim.zombies().iter().filter(|z| z.is_alive()).count()
    );

    assert!(
        avg_tick_ms < 16.6,
        "Swarm benchmark failed: avg_tick_ms={avg_tick_ms:.4} >= 16.6"
    );

    Ok(())
}
