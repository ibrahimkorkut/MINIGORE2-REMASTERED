//! Top-level gameplay simulation orchestrating physics, player, weapons, swarm AI, bosses, combat, loot, and missions.

use crate::bosses::BossEntity;
use crate::combat::{
    resolve_explosion_chain, resolve_melee_cleave, step_projectiles, BarrelEntity,
    CombatStepOutput, ComboTracker, Projectile, ProjectileKind, ProjectileOwner,
};
use crate::enemies::{step_zombie_swarm, SwarmScratch, WaveDirector, ZombieEntity};
use crate::loot::{spawn_zombie_loot, step_loots, LootEntity};
use crate::missions::{MissionState, MissionStatus};
use crate::player::PlayerState;
use crate::progression::ProgressionState;
use crate::types::{
    AudioTrigger, CharacterId, GameScreen, LootKind, VfxEvent, WeaponId, ZombieKind,
};
use crate::weapons::WeaponInventory;
use engine_core::InputState;
use engine_physics::{PhysicsWorld, SpatialGrid};
use engine_scene::{BiomeId, LoadedScene, SceneManager};
use glam::{Vec2, Vec3};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// Master gameplay state container and fixed-timestep simulation driver.
pub struct GameSimulation {
    pub screen: GameScreen,
    pub selected_character: CharacterId,
    pub selected_weapon: WeaponId,
    pub selected_biome: BiomeId,
    pub progression: ProgressionState,

    physics: PhysicsWorld,
    spatial_grid: SpatialGrid,
    swarm_scratch: SwarmScratch,
    scene_manager: SceneManager,

    player: PlayerState,
    weapons: WeaponInventory,
    zombies: Vec<ZombieEntity>,
    bosses: Vec<BossEntity>,
    projectiles: Vec<Projectile>,
    barrels: Vec<BarrelEntity>,
    loots: Vec<LootEntity>,

    wave_director: WaveDirector,
    mission: MissionState,
    combo: ComboTracker,

    pending_audio: Vec<AudioTrigger>,
    pending_vfx: Vec<VfxEvent>,
    screen_shake_trauma: f32,

    tick_index: u64,
    next_entity_id: u32,
    rng: StdRng,
}

impl Default for GameSimulation {
    fn default() -> Self {
        Self::new(ProgressionState::default())
    }
}

impl GameSimulation {
    pub fn new(progression: ProgressionState) -> Self {
        let biome = BiomeId::Forest;
        let scene_manager = SceneManager::new(biome);
        let player = PlayerState::new(
            CharacterId::JohnHero,
            progression.bonus_max_hp(),
            progression.bonus_move_speed(),
            progression.bonus_max_armor(),
        );
        let weapons = WeaponInventory::from_progression(
            &progression.unlocked_weapons,
            &progression.weapon_levels,
        );
        let mission = MissionState::for_biome(biome);
        let wave_director = WaveDirector::new(biome, mission.target_waves);

        let mut sim = Self {
            screen: GameScreen::MainMenu,
            selected_character: CharacterId::JohnHero,
            selected_weapon: WeaponId::Pistol,
            selected_biome: biome,
            progression,
            physics: PhysicsWorld::default(),
            spatial_grid: SpatialGrid::new(2.5),
            swarm_scratch: SwarmScratch::default(),
            scene_manager,
            player,
            weapons,
            zombies: Vec::with_capacity(300),
            bosses: Vec::with_capacity(4),
            projectiles: Vec::with_capacity(256),
            barrels: Vec::with_capacity(16),
            loots: Vec::with_capacity(128),
            wave_director,
            mission,
            combo: ComboTracker::default(),
            pending_audio: Vec::new(),
            pending_vfx: Vec::new(),
            screen_shake_trauma: 0.0,
            tick_index: 0,
            next_entity_id: 1,
            rng: StdRng::seed_from_u64(0x4D49_4E49_474F_5245),
        };
        sim.rebuild_world_physics_and_barrels();
        sim
    }

    /// Initializes a fresh arena run for the chosen biome, hero, and starting weapon.
    pub fn start_new_run(
        &mut self,
        biome: BiomeId,
        character: CharacterId,
        starting_weapon: WeaponId,
    ) {
        self.selected_biome = biome;
        self.selected_character = character;
        self.selected_weapon = starting_weapon;

        self.scene_manager.load_biome(biome);
        self.player = PlayerState::new(
            character,
            self.progression.bonus_max_hp(),
            self.progression.bonus_move_speed(),
            self.progression.bonus_max_armor(),
        );
        self.weapons = WeaponInventory::from_progression(
            &self.progression.unlocked_weapons,
            &self.progression.weapon_levels,
        );
        self.weapons.switch_to_weapon(starting_weapon);

        self.zombies.clear();
        self.bosses.clear();
        self.projectiles.clear();
        self.loots.clear();
        self.combo = ComboTracker::default();
        self.pending_audio.clear();
        self.pending_vfx.clear();
        self.screen_shake_trauma = 0.0;
        self.tick_index = 0;

        self.mission = MissionState::for_biome(biome);
        self.wave_director = WaveDirector::new(biome, self.mission.target_waves);
        self.rebuild_world_physics_and_barrels();

        self.screen = GameScreen::Playing;
    }

    fn rebuild_world_physics_and_barrels(&mut self) {
        let mut physics = PhysicsWorld::default();
        let half_ext = self.scene_manager.active_scene.biome.arena_half_extents;
        physics.add_arena_bounds(half_ext, 5.0, 1.5, 0);

        for (idx, prop) in self.scene_manager.active_scene.props.iter().enumerate() {
            if let Some(radius) = prop.collider_radius {
                physics.add_static_cylinder(
                    Vec3::new(prop.position.x, 1.2, prop.position.z),
                    1.2,
                    radius,
                    1000 + idx as u64,
                );
            }
        }
        self.physics = physics;

        // Scatter 12 explosive barrels around the arena outside the immediate center.
        self.barrels.clear();
        let max_x = (half_ext.x - 5.0).max(8.0);
        let max_z = (half_ext.y - 5.0).max(8.0);
        for _ in 0..12 {
            for _attempt in 0..16 {
                let x = self.rng.gen_range(-max_x..=max_x);
                let z = self.rng.gen_range(-max_z..=max_z);
                let pos = Vec3::new(x, 0.0, z);
                if pos.length() < 6.5 {
                    continue;
                }
                let near_prop = self.scene_manager.active_scene.props.iter().any(|p| {
                    let r = p.collider_radius.unwrap_or(0.6) + 1.4;
                    Vec2::new(p.position.x, p.position.z).distance(Vec2::new(x, z)) < r
                });
                let near_barrel = self
                    .barrels
                    .iter()
                    .any(|b| b.pos.distance(pos) < 3.0);
                if !near_prop && !near_barrel {
                    let id = self.alloc_id();
                    self.barrels.push(BarrelEntity::new(id, pos));
                    break;
                }
            }
        }
    }

    #[inline]
    fn alloc_id(&mut self) -> u32 {
        let id = self.next_entity_id;
        self.next_entity_id = self.next_entity_id.wrapping_add(1).max(1);
        id
    }

    /// Cycles active weapon via mouse scroll wheel.
    pub fn scroll_weapon(&mut self, delta: i32) {
        if self.weapons.cycle(delta) {
            self.pending_audio.push(AudioTrigger::UiClick);
        }
    }

    /// Convenience step adapter for `engine_core::InputState`.
    pub fn step_from_input(&mut self, dt: f32, input: &InputState, aim_world: Vec3) {
        let reload_pressed = input.is_key_just_pressed(KeyCode::KeyR);
        let dash_pressed = input.is_key_just_pressed(KeyCode::ShiftLeft)
            || input.is_key_just_pressed(KeyCode::Space);
        let rage_pressed = input.is_key_just_pressed(KeyCode::KeyQ)
            || input.is_key_just_pressed(KeyCode::Space);

        let weapon_switch = if input.is_key_just_pressed(KeyCode::Digit1) {
            Some(0)
        } else if input.is_key_just_pressed(KeyCode::Digit2) {
            Some(1)
        } else if input.is_key_just_pressed(KeyCode::Digit3) {
            Some(2)
        } else if input.is_key_just_pressed(KeyCode::Digit4) {
            Some(3)
        } else if input.is_key_just_pressed(KeyCode::Digit5) {
            Some(4)
        } else if input.is_key_just_pressed(KeyCode::Digit6) {
            Some(5)
        } else {
            None
        };

        let scroll_y = input.scroll_delta().y;
        if scroll_y > 0.1 {
            self.scroll_weapon(-1);
        } else if scroll_y < -0.1 {
            self.scroll_weapon(1);
        }

        self.step_from_input_with_latched(
            dt,
            input,
            aim_world,
            reload_pressed,
            dash_pressed,
            rage_pressed,
            weapon_switch,
        );
    }

    /// Fixed-timestep input adapter using pre-latched edge triggers so high-FPS render
    /// frames never drop `R`, `Shift`, `Q`/`Space`, or `1-6` key presses between ticks.
    #[allow(clippy::too_many_arguments)]
    pub fn step_from_input_with_latched(
        &mut self,
        dt: f32,
        input: &InputState,
        aim_world: Vec3,
        reload_pressed: bool,
        dash_pressed: bool,
        rage_pressed: bool,
        weapon_switch: Option<usize>,
    ) {
        let raw_move = input.movement_axis();
        let move_axis = Vec2::new(raw_move.x, -raw_move.y);

        let fire_held = input.is_mouse_pressed(MouseButton::Left)
            || input.gamepad.right_trigger > 0.25;

        if let Some(stick) = input.gamepad_aim_axis() {
            let stick_target = self.player.position + Vec3::new(stick.x, 0.0, -stick.y) * 8.0;
            self.step(
                dt,
                move_axis,
                stick_target,
                fire_held,
                reload_pressed,
                dash_pressed,
                rage_pressed,
                weapon_switch,
            );
        } else {
            self.step(
                dt,
                move_axis,
                aim_world,
                fire_held,
                reload_pressed,
                dash_pressed,
                rage_pressed,
                weapon_switch,
            );
        }
    }

    /// Advances the entire gameplay simulation by `dt` seconds.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt: f32,
        move_axis: Vec2,
        aim_world: Vec3,
        fire_held: bool,
        reload_pressed: bool,
        dash_pressed: bool,
        rage_pressed: bool,
        weapon_switch: Option<usize>,
    ) {
        let dt = dt.clamp(0.0, 0.1);
        if dt <= 0.0 {
            return;
        }

        self.tick_index += 1;
        self.screen_shake_trauma = (self.screen_shake_trauma - dt * 1.4).max(0.0);
        self.combo.tick(dt);

        if self.screen == GameScreen::Playing && self.player.is_alive() {
            self.mission.elapsed_seconds += dt;
        }

        // Weapon switching & reload.
        if let Some(idx) = weapon_switch {
            if self.weapons.switch_to(idx) {
                self.pending_audio.push(AudioTrigger::UiClick);
            }
        }
        if reload_pressed && self.weapons.start_reload() {
            self.pending_audio.push(AudioTrigger::Reload);
        }

        let completed_reload = self.weapons.tick(dt, fire_held);
        if completed_reload {
            self.pending_audio.push(AudioTrigger::UiClick);
        }

        // Player movement, dash, rage, aim.
        let is_reloading = self.weapons.active_slot().is_reloading();
        let player_events = self.player.update(
            dt,
            move_axis,
            aim_world,
            fire_held && self.player.is_alive(),
            is_reloading,
            dash_pressed,
            rage_pressed,
            &self.physics,
        );
        self.pending_audio.extend(player_events.audio);
        if player_events.triggered_rage {
            self.screen_shake_trauma = (self.screen_shake_trauma + 0.4).min(1.0);
        }

        // Weapon firing (auto-reloads when pulling the trigger on an empty magazine).
        let mut combat_out = CombatStepOutput::default();
        if fire_held && self.player.is_alive() {
            let need_auto_reload = {
                let slot = self.weapons.active_slot();
                !slot.effective_stats().is_melee && !slot.is_reloading() && slot.mag_ammo == 0
            };
            if need_auto_reload && self.weapons.start_reload() {
                self.pending_audio.push(AudioTrigger::Reload);
            }
            let is_melee = self.weapons.active_slot().effective_stats().is_melee;
            let aim_dir = self.player.aim_direction();
            let scale = self.player.model_scale();
            let muzzle = if is_melee {
                self.player.position + Vec3::Y * (0.52 * scale)
            } else {
                self.player.position + Vec3::Y * 1.05 + aim_dir * 0.75
            };
            if let Some(fire_res) = self.weapons.try_fire(
                muzzle,
                aim_dir,
                self.player.damage_multiplier(),
                self.player.fire_rate_multiplier(),
                self.player.character.crit_bonus(),
                &mut self.rng,
            ) {
                self.pending_audio.push(fire_res.audio);
                self.pending_vfx.extend(fire_res.vfx);
                self.screen_shake_trauma = (self.screen_shake_trauma + fire_res.trauma).min(1.0);

                for shot in fire_res.shots {
                    let id = self.alloc_id();
                    let ttl = (shot.range / shot.speed.max(1.0)).max(0.25);
                    let vel = if shot.is_grenade {
                        Vec3::new(
                            shot.direction.x * shot.speed,
                            5.2,
                            shot.direction.z * shot.speed,
                        )
                    } else {
                        shot.direction * shot.speed
                    };
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: if shot.is_grenade {
                            ProjectileKind::Grenade
                        } else {
                            ProjectileKind::Bullet
                        },
                        pos: shot.origin,
                        prev_pos: shot.origin,
                        vel,
                        radius: if shot.is_grenade { 0.25 } else { 0.14 },
                        damage: shot.damage,
                        knockback: shot.knockback,
                        is_crit: shot.is_crit,
                        is_explosive: shot.is_grenade,
                        explosion_radius: shot.explosion_radius,
                        ttl,
                        color: shot.color,
                        gravity: if shot.is_grenade { 14.5 } else { 0.0 },
                        alive: true,
                    });
                }

                if let Some(mut cleave) = fire_res.melee {
                    cleave.range *= scale;
                    cleave.blade_half_width *= scale;
                    resolve_melee_cleave(
                        &cleave,
                        &mut self.zombies,
                        &mut self.bosses,
                        &mut self.barrels,
                        &mut self.player,
                        &mut combat_out,
                    );
                }
            }
        }

        // Projectiles & hit resolution.
        let arena_ext = self.scene_manager.active_scene.biome.arena_half_extents;
        let proj_out = step_projectiles(
            &mut self.projectiles,
            &mut self.zombies,
            &mut self.bosses,
            &mut self.barrels,
            &mut self.player,
            arena_ext,
            dt,
        );
        combat_out.kills.extend(proj_out.kills);
        combat_out.audio.extend(proj_out.audio);
        combat_out.vfx.extend(proj_out.vfx);
        combat_out.trauma = (combat_out.trauma + proj_out.trauma).min(1.0);

        // Swarm AI (Distance-tiered + SpatialGrid O(1)).
        let swarm_out = step_zombie_swarm(
            &mut self.zombies,
            &mut self.spatial_grid,
            &mut self.swarm_scratch,
            self.player.position,
            self.player.radius,
            self.player.is_alive(),
            arena_ext,
            self.tick_index,
            dt,
        );
        if swarm_out.player_melee_damage > 0.0 {
            let dealt = self.player.take_damage(swarm_out.player_melee_damage);
            if dealt > 0.0 {
                self.pending_audio.push(AudioTrigger::PlayerHit);
                self.screen_shake_trauma = (self.screen_shake_trauma + 0.25).min(1.0);
            }
        }
        for spit in swarm_out.spit_spawns {
            let id = self.alloc_id();
            self.projectiles.push(Projectile {
                id,
                owner: ProjectileOwner::Enemy,
                kind: ProjectileKind::ToxicSpit,
                pos: spit.origin,
                prev_pos: spit.origin,
                vel: spit.direction * 14.0,
                radius: 0.22,
                damage: spit.damage,
                knockback: 0.0,
                is_crit: false,
                is_explosive: false,
                explosion_radius: 0.0,
                ttl: 2.2,
                color: [0.4, 1.0, 0.2],
                gravity: 0.0,
                alive: true,
            });
        }
        for exp in swarm_out.explosions {
            resolve_explosion_chain(
                exp.pos,
                exp.radius,
                exp.damage,
                true,
                &mut self.zombies,
                &mut self.bosses,
                &mut self.barrels,
                &mut self.player,
                &mut combat_out,
            );
        }

        // Boss AI updates.
        let mut boss_minions = Vec::new();
        let mut boss_orbs = Vec::new();
        for boss in &mut self.bosses {
            let b_out = boss.update(
                dt,
                self.player.position,
                self.player.is_alive(),
                arena_ext,
                &mut self.rng,
            );
            if b_out.player_damage > 0.0 {
                let dealt = self.player.take_damage(b_out.player_damage);
                if dealt > 0.0 {
                    self.pending_audio.push(AudioTrigger::PlayerHit);
                }
            }
            if let Some((center, radius, dmg)) = b_out.shockwave_aoe {
                let p_dist = Vec2::new(self.player.position.x - center.x, self.player.position.z - center.z).length();
                if p_dist <= radius + self.player.radius {
                    let dealt = self.player.take_damage(dmg);
                    if dealt > 0.0 {
                        self.pending_audio.push(AudioTrigger::PlayerHit);
                    }
                }
            }
            boss_orbs.extend(b_out.orb_spawns);
            boss_minions.extend(b_out.minion_spawns);
            self.pending_audio.extend(b_out.audio);
            self.pending_vfx.extend(b_out.vfx);
            self.screen_shake_trauma = (self.screen_shake_trauma + b_out.trauma).min(1.0);
        }

        for orb in boss_orbs {
            let id = self.alloc_id();
            self.projectiles.push(Projectile {
                id,
                owner: ProjectileOwner::Enemy,
                kind: ProjectileKind::AcidOrb,
                pos: orb.origin,
                prev_pos: orb.origin,
                vel: orb.direction * orb.speed,
                radius: 0.28,
                damage: orb.damage,
                knockback: 0.0,
                is_crit: false,
                is_explosive: false,
                explosion_radius: 0.0,
                ttl: 2.8,
                color: [0.35, 1.0, 0.28],
                gravity: 0.0,
                alive: true,
            });
        }

        for minion in boss_minions {
            let id = self.alloc_id();
            self.zombies.push(ZombieEntity::new(id, minion.kind, minion.pos, 1.0, 1.0, 1.0));
        }

        // Process kills, score, combo, loot drops, and mission VictoryChest.
        self.pending_audio.extend(combat_out.audio);
        self.pending_vfx.extend(combat_out.vfx);
        self.screen_shake_trauma = (self.screen_shake_trauma + combat_out.trauma).min(1.0);

        for kill in combat_out.kills {
            self.combo.register_kill();
            let mult = self.combo.multiplier();

            if let Some(zi) = kill.zombie_index {
                let kind = self.zombies[zi].kind;
                self.mission.current_kills += 1;
                self.progression.total_kills += 1;
                self.mission.score += ((kind.score_value() as f32) * mult).round() as u64;

                let is_big = matches!(
                    kind,
                    ZombieKind::Elite
                        | ZombieKind::Giant
                        | ZombieKind::BunnyBeast
                        | ZombieKind::GrimReaper
                );
                let mut next_id = self.next_entity_id;
                spawn_zombie_loot(
                    &mut next_id,
                    kill.pos,
                    kind.gold_value(),
                    is_big,
                    &mut self.rng,
                    &mut self.loots,
                );
                self.next_entity_id = next_id;
            }

            if let Some(bi) = kill.boss_index {
                let bkind = self.bosses[bi].kind;
                self.mission.current_kills += 1;
                self.progression.total_kills += 1;
                self.mission.score += ((bkind.score_value() as f32) * mult).round() as u64;

                let chest_id = self.alloc_id();
                if self.mission.on_boss_defeated() {
                    self.loots.push(LootEntity::new(
                        chest_id,
                        LootKind::VictoryChest,
                        kill.pos,
                        bkind.gold_value(),
                    ));
                } else {
                    self.loots.push(LootEntity::new(
                        chest_id,
                        LootKind::Coin,
                        kill.pos,
                        bkind.gold_value(),
                    ));
                }
            }
        }

        // Clean up finished dead bodies & exploded barrels.
        self.zombies.retain(|z| z.is_alive() || z.death_timer > 0.0);
        self.barrels.retain(|b| !b.exploded);

        // Loot magnetic pull & pickup effects.
        let loot_out = step_loots(
            &mut self.loots,
            &mut self.player,
            &mut self.weapons,
            self.progression.effective_magnet_radius(),
            dt,
        );
        self.pending_audio.extend(loot_out.audio);
        if loot_out.gold_gained > 0 {
            self.mission.gold_earned += loot_out.gold_gained;
            self.progression.gold += loot_out.gold_gained;
        }
        if loot_out.rage_activated {
            self.screen_shake_trauma = (self.screen_shake_trauma + 0.4).min(1.0);
        }
        if loot_out.victory_chest_collected {
            self.mission.on_victory_chest_collected();
            self.progression.mark_biome_completed(self.mission.biome);
            self.screen = GameScreen::MissionVictory;
        }

        // WaveDirector spawning.
        if self.player.is_alive()
            && !matches!(
                self.mission.status,
                MissionStatus::ChestSpawned | MissionStatus::Completed | MissionStatus::Failed
            )
        {
            let alive_z = self.zombies.iter().filter(|z| z.is_alive()).count();
            let alive_b = self.bosses.iter().filter(|b| b.is_alive()).count();
            let batch = self.wave_director.update(
                dt,
                alive_z,
                alive_b,
                &self.scene_manager.active_scene.spawn_portals,
                &mut self.rng,
            );
            if let Some(new_wave) = batch.wave_started {
                self.mission.current_wave = new_wave;
                if new_wave > self.progression.highest_wave {
                    self.progression.highest_wave = new_wave;
                }
            }
            for (kind, pos, hp_s, spd_s, dmg_s) in batch.zombies {
                let id = self.alloc_id();
                self.zombies.push(ZombieEntity::new(id, kind, pos, hp_s, spd_s, dmg_s));
            }
            if let Some((bkind, bpos)) = batch.spawn_boss {
                let id = self.alloc_id();
                let scale = 1.0 + (self.wave_director.wave_number.saturating_sub(1) as f32) * 0.1;
                self.bosses.push(BossEntity::new(id, bkind, bpos, scale));
                self.mission.on_boss_spawned();
                self.pending_audio.push(AudioTrigger::BossRoar(bpos));
            }
        }

        if self.wave_director.wave_number > self.progression.highest_wave {
            self.progression.highest_wave = self.wave_director.wave_number;
        }

        // Check player death -> GameOver.
        if !self.player.is_alive() && self.mission.status != MissionStatus::Failed {
            self.mission.on_player_died();
            self.screen = GameScreen::GameOver;
        }
    }

    /// Spawns `count` mixed zombies around the arena for `--benchmark-swarm N` stress testing.
    pub fn spawn_benchmark_swarm(&mut self, count: usize) {
        self.zombies.clear();
        let kinds = ZombieKind::all();
        let arena_r = (self.scene_manager.active_scene.biome.arena_radius - 3.0).max(12.0);

        for i in 0..count {
            let angle = (i as f32) * 2.399_963_2; // Golden angle distribution
            let dist = 8.0 + ((i as f32 / count.max(1) as f32) * (arena_r - 8.0));
            let pos = Vec3::new(angle.cos() * dist, 0.0, angle.sin() * dist);
            let kind = kinds[i % kinds.len()];
            let id = self.alloc_id();
            self.zombies.push(ZombieEntity::new(id, kind, pos, 1.0, 1.0, 1.0));
        }
    }

    /// Populates nearby loot auras, blood decals, and showcase boss for visual smoke tests.
    pub fn spawn_visual_showcase_fx(&mut self) {
        let med_id = self.alloc_id();
        self.loots.push(LootEntity::new(med_id, LootKind::Medkit, Vec3::new(-4.2, 0.0, 1.4), 0));
        let clover_id = self.alloc_id();
        self.loots.push(LootEntity::new(clover_id, LootKind::Clover, Vec3::new(3.8, 0.0, -1.6), 0));
        let chest_id = self.alloc_id();
        self.loots.push(LootEntity::new(chest_id, LootKind::Coin, Vec3::new(2.2, 0.0, 1.8), 10));

        let boss_kind = if self.scene_manager.active_scene.biome.id == BiomeId::Forest {
            crate::types::BossKind::FrankensteinMonstrosity
        } else {
            self.wave_director.biome_boss_kind()
        };
        let boss_id = self.alloc_id();
        self.bosses.push(BossEntity::new(
            boss_id,
            boss_kind,
            Vec3::new(-3.6, 0.0, -2.4),
            1.0,
        ));

        let showcase_kinds = if self.scene_manager.active_scene.biome.id == BiomeId::SnowyWilderness {
            [
                (ZombieKind::Penguin, Vec3::new(2.2, 0.0, -1.6)),
                (ZombieKind::BunnyBeast, Vec3::new(-2.0, 0.0, -3.4)),
                (ZombieKind::ZombieMoose, Vec3::new(3.4, 0.0, -0.4)),
                (ZombieKind::FurryImp, Vec3::new(-1.8, 0.0, 2.2)),
                (ZombieKind::GrimReaper, Vec3::new(0.8, 0.0, -3.8)),
                (ZombieKind::PorkGuard, Vec3::new(3.8, 0.0, 2.2)),
            ]
        } else {
            [
                (ZombieKind::ChefMinion, Vec3::new(2.0, 0.0, -1.6)),
                (ZombieKind::PorkGuard, Vec3::new(-1.8, 0.0, -3.2)),
                (ZombieKind::PorkDruid, Vec3::new(3.4, 0.0, -0.5)),
                (ZombieKind::ZombieMoose, Vec3::new(-1.9, 0.0, 2.3)),
                (ZombieKind::FurryImp, Vec3::new(1.0, 0.0, -3.6)),
                (ZombieKind::GrimReaper, Vec3::new(3.6, 0.0, 2.1)),
            ]
        };
        for (kind, pos) in showcase_kinds {
            let id = self.alloc_id();
            self.zombies.push(ZombieEntity::new(id, kind, pos, 1.0, 1.0, 1.0));
        }

        for (x, z, s) in [
            (-1.8, 1.2, 1.7),
            (1.9, -0.8, 1.4),
            (-0.6, -2.1, 2.0),
            (2.8, 1.5, 1.5),
        ] {
            self.pending_vfx.push(VfxEvent::BloodDecal {
                pos: Vec3::new(x, 0.0, z),
                scale: s,
            });
        }
    }

    // ---- Public getters for renderer / VFX / UI (Agent 9) ----

    #[inline]
    pub fn player(&self) -> &PlayerState {
        &self.player
    }

    #[inline]
    pub fn player_mut(&mut self) -> &mut PlayerState {
        &mut self.player
    }

    #[inline]
    pub fn weapons(&self) -> &WeaponInventory {
        &self.weapons
    }

    #[inline]
    pub fn weapons_mut(&mut self) -> &mut WeaponInventory {
        &mut self.weapons
    }

    #[inline]
    pub fn zombies(&self) -> &[ZombieEntity] {
        &self.zombies
    }

    #[inline]
    pub fn zombies_mut(&mut self) -> &mut Vec<ZombieEntity> {
        &mut self.zombies
    }

    #[inline]
    pub fn bosses(&self) -> &[BossEntity] {
        &self.bosses
    }

    #[inline]
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    #[inline]
    pub fn barrels(&self) -> &[BarrelEntity] {
        &self.barrels
    }

    #[inline]
    pub fn loots(&self) -> &[LootEntity] {
        &self.loots
    }

    #[inline]
    pub fn active_scene(&self) -> &LoadedScene {
        &self.scene_manager.active_scene
    }

    #[inline]
    pub fn scene_manager(&self) -> &SceneManager {
        &self.scene_manager
    }

    #[inline]
    pub fn wave_number(&self) -> u32 {
        self.wave_director.wave_number
    }

    #[inline]
    pub fn wave_director(&self) -> &WaveDirector {
        &self.wave_director
    }

    #[inline]
    pub fn mission(&self) -> &MissionState {
        &self.mission
    }

    #[inline]
    pub fn progression(&self) -> &ProgressionState {
        &self.progression
    }

    #[inline]
    pub fn progression_mut(&mut self) -> &mut ProgressionState {
        &mut self.progression
    }

    #[inline]
    pub fn combo(&self) -> &ComboTracker {
        &self.combo
    }

    #[inline]
    pub fn pending_audio(&self) -> &[AudioTrigger] {
        &self.pending_audio
    }

    pub fn drain_audio(&mut self) -> Vec<AudioTrigger> {
        std::mem::take(&mut self.pending_audio)
    }

    #[inline]
    pub fn pending_vfx(&self) -> &[VfxEvent] {
        &self.pending_vfx
    }

    pub fn drain_vfx(&mut self) -> Vec<VfxEvent> {
        std::mem::take(&mut self.pending_vfx)
    }

    #[inline]
    pub fn screen_shake_trauma(&self) -> f32 {
        self.screen_shake_trauma
    }

    /// Clears active combat entities so returning to the Main Menu shows a clean diorama.
    pub fn clear_run_entities(&mut self) {
        self.zombies.clear();
        self.bosses.clear();
        self.projectiles.clear();
        self.loots.clear();
        self.pending_audio.clear();
        self.pending_vfx.clear();
        self.screen_shake_trauma = 0.0;
    }

    /// Switches the preview diorama biome while on menu screens.
    pub fn preview_biome(&mut self, biome: BiomeId) {
        if self.scene_manager.active_scene.biome.id != biome {
            self.scene_manager.load_biome(biome);
            self.rebuild_world_physics_and_barrels();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn simulation_run_fires_kills_zombie_and_collects_mission_chest() {
        let mut sim = GameSimulation::default();
        sim.start_new_run(BiomeId::Forest, CharacterId::JohnHero, WeaponId::Shotgun);
        assert_eq!(sim.screen, GameScreen::Playing);
        assert_eq!(sim.active_scene().biome.id, BiomeId::Forest);

        // Place a weakened zombie just outside magnet radius (4.5m) directly in front of player.
        sim.zombies.clear();
        let mut target = ZombieEntity::new(
            900,
            ZombieKind::Basic,
            Vec3::new(0.0, 0.0, 6.0),
            1.0,
            1.0,
            1.0,
        );
        target.hp = 15.0;
        sim.zombies.push(target);

        sim.step(
            0.016,
            Vec2::ZERO,
            Vec3::new(0.0, 0.0, 8.0),
            true,
            false,
            false,
            false,
            None,
        );
        // Advance bullets until hit.
        for _ in 0..15 {
            sim.step(
                0.016,
                Vec2::ZERO,
                Vec3::new(0.0, 0.0, 8.0),
                false,
                false,
                false,
                false,
                None,
            );
        }

        assert!(sim.mission().current_kills >= 1);
        assert!(
            !sim.loots().is_empty() || sim.mission().gold_earned > 0,
            "dead zombie should drop loot or award gold"
        );

        // Spawn VictoryChest right on player to verify MissionVictory transition.
        sim.loots.push(LootEntity::new(999, LootKind::VictoryChest, Vec3::ZERO, 150));
        sim.step(0.016, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        assert_eq!(sim.screen, GameScreen::MissionVictory);
        assert!(sim.progression().completed_biomes.contains(&BiomeId::Forest));
    }

    #[test]
    fn benchmark_250_zombie_swarm_under_16ms_per_tick() {
        let mut sim = GameSimulation::default();
        sim.start_new_run(BiomeId::Desert, CharacterId::JennyHunter, WeaponId::Minigun);
        sim.spawn_benchmark_swarm(250);
        assert_eq!(sim.zombies().len(), 250);

        // Warm-up tick
        sim.step(0.016, Vec2::new(1.0, 0.0), Vec3::new(10.0, 0.0, 0.0), true, false, false, false, None);

        let ticks = 30;
        let start = Instant::now();
        for t in 0..ticks {
            let angle = (t as f32) * 0.2;
            sim.step(
                0.016,
                Vec2::new(angle.cos(), angle.sin()),
                Vec3::new(angle.cos() * 12.0, 0.0, angle.sin() * 12.0),
                true,
                false,
                false,
                false,
                None,
            );
        }
        let elapsed = start.elapsed();
        let avg_ms = (elapsed.as_secs_f64() * 1000.0) / (ticks as f64);
        assert!(
            avg_ms < 16.0,
            "250-zombie swarm tick took {avg_ms:.3} ms (must be < 16.0 ms)"
        );
    }

    #[test]
    fn firing_on_empty_mag_triggers_auto_reload() {
        let mut sim = GameSimulation::default();
        sim.start_new_run(BiomeId::Forest, CharacterId::JohnHero, WeaponId::Pistol);
        sim.weapons.active_slot_mut().mag_ammo = 0;

        sim.step(0.016, Vec2::ZERO, Vec3::Z, true, false, false, false, None);
        assert!(sim.weapons().active_slot().is_reloading());
    }
}
