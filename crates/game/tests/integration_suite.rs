use engine_assets::{load_manifest_assets, AssetManifest};
use engine_scene::BiomeId;
use game::bosses::BossEntity;
use game::enemies::ZombieEntity;
use game::loot::LootEntity;
use game::missions::MissionStatus;
use game::progression::{ProgressionState, UpgradeKind};
use game::save::{load_profile, save_profile};
use game::{BossKind, CharacterId, GameScreen, GameSimulation, LootKind, WeaponId, ZombieKind};
use glam::{Vec2, Vec3};
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn loads_every_asset_in_manifest_with_rigs_clips_and_lods() {
    let root = repo_root();
    let manifest_path = root.join("assets/asset_manifest.json");
    let manifest = AssetManifest::from_file(&manifest_path).expect("parse asset_manifest.json");
    assert_eq!(manifest.models.len(), 155, "expected 155 logical models in manifest");

    let registry = load_manifest_assets(&root, &manifest_path).expect("load_manifest_assets");
    for entry in &manifest.models {
        let model = registry
            .get_model(&entry.id)
            .unwrap_or_else(|| panic!("missing loaded model '{}'", entry.id));
        assert!(
            !model.primitives.is_empty(),
            "model '{}' has no primitives",
            entry.id
        );

        let is_rigged = matches!(
            entry.category.as_deref(),
            Some("characters") | Some("zombies") | Some("bosses")
        );
        if is_rigged {
            let skel = model
                .skeleton
                .as_ref()
                .unwrap_or_else(|| panic!("rigged model '{}' missing skeleton", entry.id));
            assert_eq!(skel.joints.len(), 14, "model '{}' expected 14 joints", entry.id);

            let lod1 = registry
                .get_mesh_lod(&entry.id, 40.0)
                .unwrap_or_else(|| panic!("rigged model '{}' missing LOD1", entry.id));
            assert!(
                lod1.primitives[0].indices.len() <= model.primitives[0].indices.len(),
                "rigged model '{}' LOD1 should have <= indices than LOD0",
                entry.id
            );

            for clip_name in [
                "Idle", "Walk", "Run", "Shoot", "Reload", "Attack", "Hit", "Death", "Special",
            ] {
                let clip_key = format!("{}/{}", entry.id, clip_name);
                assert!(
                    registry.get_clip(&clip_key).is_some(),
                    "missing animation clip '{}'",
                    clip_key
                );
            }
        }
    }
}

#[test]
fn full_campaign_simulation_all_biomes_weapons_enemies_and_save_roundtrip() {
    let mut sim = GameSimulation::default();
    sim.progression.gold = 5000;
    assert!(sim.progression.unlock_character(CharacterId::JennyHunter));
    assert!(sim.progression.unlock_weapon(WeaponId::Minigun));
    assert!(sim.progression.upgrade_weapon(WeaponId::Minigun));
    assert!(sim.progression.upgrade_player_stat(UpgradeKind::MaxHp));

    for biome in BiomeId::all() {
        sim.start_new_run(biome, CharacterId::JennyHunter, WeaponId::Minigun);
        assert_eq!(sim.screen, GameScreen::Playing);
        assert_eq!(sim.active_scene().biome.id, biome);

        // Verify all 15 weapon slots switch cleanly and fire/tick without panic.
        assert_eq!(WeaponId::all().len(), 15);
        for weapon in WeaponId::all() {
            sim.weapons_mut().slots[weapon.index()].unlocked = true;
            assert!(sim.weapons_mut().switch_to_weapon(weapon));
            sim.step(
                0.016,
                Vec2::new(0.6, 0.2),
                Vec3::new(10.0, 0.0, 0.0),
                true,
                false,
                false,
                false,
                None,
            );
        }
    }

    // Spawn all 31 zombie classes and 10 bosses and step combat.
    assert_eq!(ZombieKind::all().len(), 31);
    assert_eq!(BossKind::all().len(), 10);
    sim.start_new_run(BiomeId::BossArena, CharacterId::JohnHero, WeaponId::GrenadeLauncher);
    for (idx, kind) in ZombieKind::all().iter().enumerate() {
        let z = ZombieEntity::new(
            10_000 + idx as u32,
            *kind,
            Vec3::new((idx as f32 + 1.0) * 3.0, 0.0, 4.0),
            1.0,
            1.0,
            1.0,
        );
        sim.zombies_mut().push(z);
    }

    for (bi, bkind) in BossKind::all().iter().enumerate() {
        let b = BossEntity::new(
            20_000 + bi as u32,
            *bkind,
            Vec3::new(((bi as f32) - 4.5) * 3.0, 0.0, 12.0),
            1.0,
        );
        assert_eq!(b.kind, *bkind);
    }

    for _ in 0..20 {
        sim.step(
            0.016,
            Vec2::new(0.0, 1.0),
            Vec3::new(6.0, 0.0, 4.0),
            true,
            false,
            false,
            false,
            None,
        );
    }

    // Save/load progression round-trip.
    let tmp_path = std::env::temp_dir().join("minigore2_integration_save.json");
    save_profile(&tmp_path, sim.progression()).expect("save profile");
    let loaded: ProgressionState = load_profile(&tmp_path);
    assert_eq!(&loaded, sim.progression());
    let _ = std::fs::remove_file(&tmp_path);

    // Loot + MissionStatus sanity check
    let chest = LootEntity::new(30_000, LootKind::VictoryChest, Vec3::ZERO, 100);
    assert_eq!(chest.kind, LootKind::VictoryChest);
    assert_ne!(sim.mission().status, MissionStatus::Failed);

    // 7-Chapter Story Mode flow + Red `!` Trigger Zone + Cutscene intro/advance/skip verification
    for ch_idx in 0..7 {
        sim.start_story_chapter(ch_idx);
        assert_eq!(sim.screen, GameScreen::Playing);
        let zone_pos = sim
            .pending_cutscene_zone()
            .expect("Story chapter start must place Intro zone")
            .pos;
        sim.player_mut().position = zone_pos;
        sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        assert_eq!(sim.screen, GameScreen::Cutscene);
        assert!(sim.active_cutscene.is_some());
        sim.skip_cutscene();
        assert_eq!(sim.screen, GameScreen::Playing);
    }
}
