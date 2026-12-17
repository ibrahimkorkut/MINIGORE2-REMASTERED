//! Top-level gameplay simulation orchestrating physics, player, weapons, swarm AI, bosses, combat, loot, and missions.

use crate::bosses::BossEntity;
use crate::challenges::RunChallengeTracker;
use crate::combat::{
    resolve_explosion_chain_coop, resolve_melee_cleave, step_projectiles_coop, BarrelEntity,
    CombatStepOutput, ComboTracker, KillRecord, Projectile, ProjectileKind, ProjectileOwner,
};
use crate::enemies::{
    step_zombie_swarm_multi, SwarmScratch, WaveDirector, ZombieAiState, ZombieEntity,
};
use crate::loot::{spawn_zombie_loot_with_luck, step_loots_multi, LootEntity};
use crate::missions::{MissionState, MissionStatus};
use crate::player::{PlayerState, REVIVE_DURATION_SECS, REVIVE_RADIUS};
use crate::progression::ProgressionState;
use crate::roguelike::{RunBuildState, RunPassiveKind, RunTacticalKind, RunUpgradeChoice};
use crate::story::{
    CutsceneStepResult, CutsceneTriggerZone, StoryBeat, StoryCutsceneState, STORY_CHAPTERS,
};
use crate::types::{
    AudioTrigger, BossKind, CharacterId, CompanionKind, GameMode, GameScreen, LootKind, VfxEvent,
    VoiceEvent, WeaponId, ZombieKind,
};
use crate::weapons::{load_weapon_table_or_default, MeleeCleave, WeaponInventory};
use engine_core::InputState;
use engine_net::{
    NetBarrelState, NetBossState, NetLobbyState, NetLootState, NetMode, NetPlayerInput,
    NetPlayerState, NetProjectileState, NetVfxHint, NetWorldSnapshot, NetZombieState,
};
use engine_physics::{PhysicsWorld, SpatialGrid};
use engine_scene::{BiomeId, LoadedScene, SceneManager};
use glam::{Vec2, Vec3};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// Active allied companion orbiting the player and auto-firing at nearby enemies.
#[derive(Debug, Clone)]
pub struct ActiveCompanion {
    pub id: u32,
    pub kind: CompanionKind,
    pub pos: Vec3,
    pub yaw: f32,
    pub attack_cooldown: f32,
    pub orbit_angle: f32,
    pub ttl: f32,
}

/// Remote or co-op teammate runtime state managed by the simulation host/snapshot.
#[derive(Debug, Clone)]
pub struct CoopPeer {
    pub peer_id: u8,
    pub name: String,
    pub player: PlayerState,
    pub weapons: WeaponInventory,
    pub last_input: NetPlayerInput,
    pub connected: bool,
    pub ping_ms: u32,
}

/// Master gameplay state container and fixed-timestep simulation driver.
pub struct GameSimulation {
    pub screen: GameScreen,
    pub selected_character: CharacterId,
    pub selected_weapon: WeaponId,
    pub selected_biome: BiomeId,
    pub game_mode: GameMode,
    pub progression: ProgressionState,
    pub coop_peers: Vec<CoopPeer>,
    pub local_peer_id: u8,
    pub local_player_name: String,
    pub is_net_client: bool,
    pub local_revive_held: bool,
    pub nearby_revive_target: Option<(u8, String, f32)>,
    pub net_vfx_outbox: Vec<NetVfxHint>,
    pub run_build: RunBuildState,
    pub challenge_tracker: RunChallengeTracker,
    pub active_cutscene: Option<StoryCutsceneState>,
    pub pending_cutscene_zone: Option<CutsceneTriggerZone>,
    pub story_chapter_idx: usize,
    pub preview_character: CharacterId,
    pub preview_beast_form: bool,
    pub hero_turntable_yaw: f32,
    pub hero_turntable_auto_spin: bool,

    physics: PhysicsWorld,
    spatial_grid: SpatialGrid,
    swarm_scratch: SwarmScratch,
    scene_manager: SceneManager,

    player: PlayerState,
    weapons: WeaponInventory,
    pre_rage_weapon_index: Option<usize>,
    zombies: Vec<ZombieEntity>,
    bosses: Vec<BossEntity>,
    projectiles: Vec<Projectile>,
    barrels: Vec<BarrelEntity>,
    loots: Vec<LootEntity>,
    companions: Vec<ActiveCompanion>,
    pub merchant_nearby: bool,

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
        let _weapon_table = load_weapon_table_or_default(std::path::Path::new("assets/data/weapons.json"));
        let mission = MissionState::for_biome(biome);
        let wave_director = WaveDirector::new(biome, mission.target_waves);

        let mut sim = Self {
            screen: GameScreen::MainMenu,
            selected_character: CharacterId::JohnHero,
            selected_weapon: WeaponId::Pistol,
            selected_biome: biome,
            game_mode: GameMode::Campaign,
            progression,
            coop_peers: Vec::new(),
            local_peer_id: 0,
            local_player_name: "Player".to_string(),
            is_net_client: false,
            local_revive_held: false,
            nearby_revive_target: None,
            net_vfx_outbox: Vec::new(),
            run_build: RunBuildState::new_for_run(),
            challenge_tracker: RunChallengeTracker::default(),
            active_cutscene: None,
            pending_cutscene_zone: None,
            story_chapter_idx: 0,
            preview_character: CharacterId::JohnHero,
            preview_beast_form: false,
            hero_turntable_yaw: 0.35,
            hero_turntable_auto_spin: true,
            physics: PhysicsWorld::default(),
            spatial_grid: SpatialGrid::new(2.5),
            swarm_scratch: SwarmScratch::default(),
            scene_manager,
            player,
            weapons,
            pre_rage_weapon_index: None,
            zombies: Vec::with_capacity(300),
            bosses: Vec::with_capacity(4),
            projectiles: Vec::with_capacity(256),
            barrels: Vec::with_capacity(16),
            loots: Vec::with_capacity(128),
            companions: Vec::with_capacity(4),
            merchant_nearby: false,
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

    /// Initializes a fresh solo arena run in the chosen mode (Campaign or Endless).
    pub fn start_new_run(
        &mut self,
        biome: BiomeId,
        character: CharacterId,
        starting_weapon: WeaponId,
    ) {
        self.start_new_run_with_mode(biome, character, starting_weapon, GameMode::Campaign);
    }

    /// Initializes a fresh solo arena run in either `Campaign` or `Endless` mode.
    pub fn start_new_run_with_mode(
        &mut self,
        biome: BiomeId,
        character: CharacterId,
        starting_weapon: WeaponId,
        mode: GameMode,
    ) {
        self.selected_biome = biome;
        self.selected_character = character;
        self.selected_weapon = starting_weapon;
        self.game_mode = mode;
        self.coop_peers.clear();
        self.local_peer_id = 0;
        self.is_net_client = false;
        self.local_revive_held = false;
        self.nearby_revive_target = None;
        self.net_vfx_outbox.clear();
        self.run_build = RunBuildState::new_for_run();
        self.challenge_tracker = RunChallengeTracker::default();
        self.active_cutscene = None;
        self.pending_cutscene_zone = None;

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
        self.pre_rage_weapon_index = None;

        self.zombies.clear();
        self.bosses.clear();
        self.projectiles.clear();
        self.loots.clear();
        self.companions.clear();
        self.merchant_nearby = false;
        self.combo = ComboTracker::default();
        self.pending_audio.clear();
        self.pending_vfx.clear();
        self.screen_shake_trauma = 0.0;
        self.tick_index = 0;

        self.mission = MissionState::for_biome_and_mode(biome, mode);
        self.wave_director = WaveDirector::new_with_mode(biome, self.mission.target_waves, mode, 1);
        self.rebuild_world_physics_and_barrels();
        if mode != GameMode::Story {
            self.pending_audio.push(AudioTrigger::VoiceLine(
                character.voice_pack(),
                VoiceEvent::Start,
            ));
        }

        self.screen = GameScreen::Playing;
    }

    /// Initializes a host-authoritative 2-4 player online co-op match from the P2P lobby.
    pub fn start_coop_host_run(&mut self, biome: BiomeId, mode: GameMode, lobby: &NetLobbyState) {
        let host_entry = lobby.players.iter().find(|p| p.peer_id == 0);
        let host_ch = host_entry
            .and_then(|p| character_from_idx(p.hero_idx))
            .unwrap_or(self.selected_character);
        let host_wp = host_entry
            .and_then(|p| weapon_from_idx(p.weapon_idx))
            .unwrap_or(self.selected_weapon);
        let host_name = host_entry
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Host".to_string());

        self.start_new_run_with_mode(biome, host_ch, host_wp, mode);
        self.local_player_name = host_name;

        let remote_players: Vec<_> = lobby
            .players
            .iter()
            .filter(|p| p.peer_id != 0 && p.connected)
            .collect();
        let total_players = 1 + remote_players.len();
        self.wave_director =
            WaveDirector::new_with_mode(biome, self.mission.target_waves, mode, total_players);

        let offsets = [
            Vec3::new(2.2, 0.0, 0.0),
            Vec3::new(-2.2, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -2.2),
        ];
        for (idx, lp) in remote_players.into_iter().enumerate() {
            let ch = character_from_idx(lp.hero_idx).unwrap_or(CharacterId::JohnHero);
            let wp = weapon_from_idx(lp.weapon_idx).unwrap_or(WeaponId::Pistol);
            let mut p = PlayerState::new(
                ch,
                self.progression.bonus_max_hp(),
                self.progression.bonus_move_speed(),
                self.progression.bonus_max_armor(),
            );
            p.position = offsets[idx % offsets.len()];
            let mut inv = WeaponInventory::from_progression(&WeaponId::all(), &[1; WeaponId::COUNT]);
            inv.switch_to_weapon(wp);
            self.coop_peers.push(CoopPeer {
                peer_id: lp.peer_id,
                name: lp.name.clone(),
                player: p,
                weapons: inv,
                last_input: NetPlayerInput::default(),
                connected: true,
                ping_ms: lp.ping_ms,
            });
        }
    }

    /// Initializes a client match shell before receiving authoritative host snapshots.
    pub fn start_coop_client_run(
        &mut self,
        biome: BiomeId,
        mode: GameMode,
        local_peer_id: u8,
        local_hero: CharacterId,
        local_weapon: WeaponId,
    ) {
        self.start_new_run_with_mode(biome, local_hero, local_weapon, mode);
        self.is_net_client = true;
        self.local_peer_id = local_peer_id;
    }

    pub fn set_coop_peer_input(&mut self, peer_id: u8, input: NetPlayerInput) {
        if let Some(peer) = self
            .coop_peers
            .iter_mut()
            .find(|p| p.peer_id == peer_id && p.connected)
        {
            peer.last_input = input;
        }
    }

    pub fn remove_coop_peer(&mut self, peer_id: u8) {
        for peer in &mut self.coop_peers {
            if peer.peer_id == peer_id {
                peer.connected = false;
                peer.player.downed = false;
                peer.player.hp = 0.0;
            }
        }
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

    /// Cycles active weapon via mouse scroll wheel (disabled while in Beast Mode).
    pub fn scroll_weapon(&mut self, delta: i32) {
        if self.player.is_raging() {
            return;
        }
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
        let ability_pressed = input.is_key_just_pressed(KeyCode::KeyF);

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
        } else if input.is_key_just_pressed(KeyCode::Digit7) {
            Some(6)
        } else if input.is_key_just_pressed(KeyCode::Digit8) {
            Some(7)
        } else if input.is_key_just_pressed(KeyCode::Digit9) {
            Some(8)
        } else if input.is_key_just_pressed(KeyCode::Digit0) {
            Some(9)
        } else {
            None
        };

        let scroll_y = input.scroll_delta().y;
        if scroll_y > 0.1 {
            self.scroll_weapon(-1);
        } else if scroll_y < -0.1 {
            self.scroll_weapon(1);
        }

        self.step_from_input_with_latched_ability(
            dt,
            input,
            aim_world,
            reload_pressed,
            dash_pressed,
            rage_pressed,
            ability_pressed,
            weapon_switch,
        );
    }

    /// Fixed-timestep input adapter without ability parameter (kept for backward compatibility).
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
        self.step_from_input_with_latched_ability(
            dt,
            input,
            aim_world,
            reload_pressed,
            dash_pressed,
            rage_pressed,
            false,
            weapon_switch,
        );
    }

    /// Fixed-timestep input adapter including latched `[F]` Hero Signature Skill trigger.
    #[allow(clippy::too_many_arguments)]
    pub fn step_from_input_with_latched_ability(
        &mut self,
        dt: f32,
        input: &InputState,
        aim_world: Vec3,
        reload_pressed: bool,
        dash_pressed: bool,
        rage_pressed: bool,
        ability_pressed: bool,
        weapon_switch: Option<usize>,
    ) {
        let raw_move = input.movement_axis();
        let move_axis = Vec2::new(raw_move.x, -raw_move.y);

        let fire_held = input.is_mouse_pressed(MouseButton::Left)
            || input.gamepad.right_trigger > 0.25;
        self.local_revive_held = input.is_key_pressed(KeyCode::KeyE);
        if input.is_key_just_pressed(KeyCode::KeyE)
            && self.nearby_revive_target.is_none()
            && self.merchant_nearby
        {
            self.try_buy_merchant_supply();
        }

        if let Some(stick) = input.gamepad_aim_axis() {
            let stick_target = self.player.position + Vec3::new(stick.x, 0.0, -stick.y) * 8.0;
            self.step_with_ability(
                dt,
                move_axis,
                stick_target,
                fire_held,
                reload_pressed,
                dash_pressed,
                rage_pressed,
                ability_pressed,
                weapon_switch,
            );
        } else {
            self.step_with_ability(
                dt,
                move_axis,
                aim_world,
                fire_held,
                reload_pressed,
                dash_pressed,
                rage_pressed,
                ability_pressed,
                weapon_switch,
            );
        }
    }

    /// Advances the entire gameplay simulation by `dt` seconds (delegating with `ability_pressed = false`).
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
        self.step_with_ability(
            dt,
            move_axis,
            aim_world,
            fire_held,
            reload_pressed,
            dash_pressed,
            rage_pressed,
            false,
            weapon_switch,
        );
    }

    /// Advances the entire gameplay simulation by `dt` seconds with optional `[F]` active skill trigger.
    #[allow(clippy::too_many_arguments)]
    pub fn step_with_ability(
        &mut self,
        dt: f32,
        move_axis: Vec2,
        aim_world: Vec3,
        fire_held: bool,
        reload_pressed: bool,
        dash_pressed: bool,
        rage_pressed: bool,
        ability_pressed: bool,
        weapon_switch: Option<usize>,
    ) {
        let dt = dt.clamp(0.0, 0.1);
        if dt <= 0.0 {
            return;
        }

        self.tick_index += 1;
        self.screen_shake_trauma = (self.screen_shake_trauma - dt * 1.4).max(0.0);
        self.combo.tick(dt);
        let vfx_start = self.pending_vfx.len();

        // Net clients only run smooth local movement prediction; host drives all combat & AI.
        if self.is_net_client {
            let move_dir = if move_axis.length_squared() > 1e-4 {
                let n = move_axis.normalize();
                Vec3::new(n.x, 0.0, n.y)
            } else {
                Vec3::ZERO
            };
            if self.player.is_standing() {
                self.player.aim_at_world(aim_world);
                let delta = move_dir * self.player.effective_speed() * dt;
                let capsule_y = self.player.half_height + self.player.radius;
                let moved = self.physics.move_and_slide(
                    Vec3::new(self.player.position.x, capsule_y, self.player.position.z),
                    Vec3::new(delta.x, 0.0, delta.z),
                    self.player.radius,
                    self.player.half_height,
                    None,
                );
                self.player.position = Vec3::new(moved.x, 0.0, moved.z);
                let arena_ext = self.scene_manager.active_scene.biome.arena_half_extents;
                Self::clamp_player_to_fence(&mut self.player, arena_ext);
                self.player.anim_time += dt;
            }
            for peer in &mut self.coop_peers {
                peer.player.anim_time += dt;
            }
            self.update_nearby_revive_prompt();
            return;
        }

        let any_standing_pre = self.player.is_standing()
            || self.coop_peers.iter().any(|p| p.connected && p.player.is_standing());
        if self.screen == GameScreen::Playing && any_standing_pre {
            self.mission.elapsed_seconds += dt;
        }

        // Weapon switching & reload for Peer 0 (blocked while in Beast/Claw Mode).
        self.challenge_tracker.tick(dt);
        let activating_rage = !self.player.is_raging() && rage_pressed && self.player.clovers >= 3;
        if !self.player.is_raging() && !activating_rage {
            if let Some(idx) = weapon_switch {
                if self.weapons.switch_to(idx) {
                    self.pending_audio.push(AudioTrigger::UiClick);
                }
            }
            if reload_pressed
                && self
                    .weapons
                    .start_reload_with_mult(self.run_build.reload_time_mult() / self.player.character.reload_speed_mult())
            {
                self.pending_audio.push(AudioTrigger::Reload);
            }
        }

        let completed_reload = self.weapons.tick(dt, fire_held && !self.player.is_raging());
        if completed_reload {
            self.pending_audio.push(AudioTrigger::UiClick);
        }

        let run_armor_regen = self.run_build.armor_regen_per_sec();
        if run_armor_regen > 0.0 && self.player.max_armor > 0.0 && self.player.is_standing() {
            self.player.armor = (self.player.armor + run_armor_regen * dt).min(self.player.max_armor);
        }

        // Downed bleedout ticking.
        self.player.tick_downed(dt);
        for peer in &mut self.coop_peers {
            if peer.connected {
                peer.player.tick_downed(dt);
            }
        }

        // Player 0 movement, dash, rage, aim.
        let was_raging = self.player.is_raging();
        let is_reloading = !was_raging && self.weapons.active_slot().is_reloading();
        let player_events = self.player.update(
            dt,
            move_axis,
            aim_world,
            fire_held && self.player.is_standing(),
            is_reloading,
            dash_pressed,
            rage_pressed,
            &self.physics,
        );
        if player_events.dashed {
            self.player.dash_cooldown *= self.run_build.cooldown_mult();
        }
        let arena_ext_bounds = self.scene_manager.active_scene.biome.arena_half_extents;
        Self::clamp_player_to_fence(&mut self.player, arena_ext_bounds);
        self.pending_audio.extend(player_events.audio);
        if !was_raging && self.player.is_raging() {
            self.pre_rage_weapon_index = Some(self.weapons.active_index);
            self.weapons.active_slot_mut().reload_timer = 0.0;
            self.player.extend_rage_duration(self.run_build.bonus_rage_duration());
        } else if was_raging && !self.player.is_raging() {
            if let Some(saved_idx) = self.pre_rage_weapon_index.take() {
                self.weapons.switch_to(saved_idx);
            }
        }
        if player_events.triggered_rage {
            self.screen_shake_trauma = (self.screen_shake_trauma + 0.4).min(1.0);
            self.pending_audio.push(AudioTrigger::VoiceLine(
                self.player.character.voice_pack(),
                VoiceEvent::Beast,
            ));
        }

        // ScarecrowHex passive Dread Aura: chills enemies within 5m.
        if self.player.character == CharacterId::ScarecrowHex && self.player.is_standing() {
            let p_xz = Vec2::new(self.player.position.x, self.player.position.z);
            for z in &mut self.zombies {
                if z.is_alive() && Vec2::new(z.pos.x, z.pos.z).distance_squared(p_xz) <= 25.0 {
                    z.apply_slow(0.35, 0.75);
                }
            }
        }

        // Update connected remote co-op peers' movement, weapons, and firing.
        let mut combat_out = CombatStepOutput::default();
        if ability_pressed {
            self.activate_hero_ability(&mut combat_out);
        }
        if fire_held && self.player.is_standing() {
            Self::fire_actor_weapon(
                &mut self.player,
                &mut self.weapons,
                Some(&self.run_build),
                &mut self.projectiles,
                &mut self.zombies,
                &mut self.bosses,
                &mut self.barrels,
                &mut self.next_entity_id,
                &mut self.rng,
                &mut combat_out,
                &mut self.pending_audio,
                &mut self.pending_vfx,
                &mut self.screen_shake_trauma,
            );
        }

        for pi in 0..self.coop_peers.len() {
            if !self.coop_peers[pi].connected {
                continue;
            }
            let inp = self.coop_peers[pi].last_input;
            let peer_raging = self.coop_peers[pi].player.is_raging();
            if !peer_raging {
                self.coop_peers[pi].weapons.switch_to(inp.weapon_idx as usize);
                if inp.reload_pressed {
                    let _ = self.coop_peers[pi].weapons.start_reload();
                }
            }
            self.coop_peers[pi]
                .weapons
                .tick(dt, inp.fire_held && !peer_raging);
            let p_reloading = self.coop_peers[pi].weapons.active_slot().is_reloading();
            let peer_standing = self.coop_peers[pi].player.is_standing();
            let ev = self.coop_peers[pi].player.update(
                dt,
                Vec2::from(inp.move_axis),
                Vec3::from(inp.aim_world),
                inp.fire_held && peer_standing,
                p_reloading,
                inp.dash_pressed,
                inp.rage_pressed,
                &self.physics,
            );
            Self::clamp_player_to_fence(&mut self.coop_peers[pi].player, arena_ext_bounds);
            self.pending_audio.extend(ev.audio);
            self.coop_peers[pi].last_input.dash_pressed = false;
            self.coop_peers[pi].last_input.rage_pressed = false;
            self.coop_peers[pi].last_input.reload_pressed = false;

            if inp.fire_held && peer_standing {
                let peer_ptr = &mut self.coop_peers[pi];
                Self::fire_actor_weapon(
                    &mut peer_ptr.player,
                    &mut peer_ptr.weapons,
                    None,
                    &mut self.projectiles,
                    &mut self.zombies,
                    &mut self.bosses,
                    &mut self.barrels,
                    &mut self.next_entity_id,
                    &mut self.rng,
                    &mut combat_out,
                    &mut self.pending_audio,
                    &mut self.pending_vfx,
                    &mut self.screen_shake_trauma,
                );
            }
        }

        // Revive channel resolution across all standing <-> downed pairs.
        self.resolve_coop_revives(dt);
        self.update_nearby_revive_prompt();

        let camp_pos = self.merchant_camp_pos();
        let camp_dist_sq = Vec2::new(
            self.player.position.x - camp_pos.x,
            self.player.position.z - camp_pos.z,
        )
        .length_squared();
        self.merchant_nearby = self.player.is_standing()
            && self.nearby_revive_target.is_none()
            && camp_dist_sq <= 4.2 * 4.2;

        // Orbiting companions AI + auto-fire.
        self.step_companions(dt);

        // Projectiles & hit resolution across all players.
        let arena_ext = self.scene_manager.active_scene.biome.arena_half_extents;
        let def_before_proj = self.player.hp + self.player.armor;
        let proj_out = {
            let mut extra_players: Vec<&mut PlayerState> = self
                .coop_peers
                .iter_mut()
                .filter(|p| p.connected)
                .map(|p| &mut p.player)
                .collect();
            step_projectiles_coop(
                &mut self.projectiles,
                &mut self.zombies,
                &mut self.bosses,
                &mut self.barrels,
                &mut self.player,
                &mut extra_players,
                arena_ext,
                dt,
            )
        };
        combat_out.kills.extend(proj_out.kills);
        combat_out.audio.extend(proj_out.audio);
        combat_out.vfx.extend(proj_out.vfx);
        combat_out.trauma = (combat_out.trauma + proj_out.trauma).min(1.0);
        if self.player.hp + self.player.armor < def_before_proj {
            self.challenge_tracker.on_damage_taken();
        }

        // Swarm AI (multi-player targeting + O(1) SpatialGrid separation).
        let mut player_targets: Vec<(Vec3, f32, bool)> = Vec::with_capacity(4);
        player_targets.push((
            self.player.position,
            self.player.radius,
            self.player.is_standing(),
        ));
        for peer in &self.coop_peers {
            if peer.connected {
                player_targets.push((
                    peer.player.position,
                    peer.player.radius,
                    peer.player.is_standing(),
                ));
            }
        }
        let swarm_out = step_zombie_swarm_multi(
            &mut self.zombies,
            &mut self.spatial_grid,
            &mut self.swarm_scratch,
            &player_targets,
            arena_ext,
            self.tick_index,
            dt,
        );
        let standing_count = player_targets.iter().filter(|t| t.2).count();
        if let Some(&dmg0) = swarm_out.per_player_melee_damage.first() {
            if dmg0 > 0.0 {
                let other_standing = standing_count.saturating_sub(usize::from(self.player.is_standing())) > 0;
                let dealt = self.player.take_damage_with_coop(dmg0, other_standing);
                if dealt > 0.0 {
                    self.challenge_tracker.on_damage_taken();
                    self.pending_audio.push(AudioTrigger::PlayerHit);
                    self.pending_audio.push(AudioTrigger::VoiceLine(
                        self.player.character.voice_pack(),
                        VoiceEvent::Hit,
                    ));
                    self.screen_shake_trauma = (self.screen_shake_trauma + 0.25).min(1.0);
                    let thorns = self.run_build.thorns_damage();
                    if thorns > 0.0 {
                        let p_pos = self.player.position;
                        let p_xz = Vec2::new(p_pos.x, p_pos.z);
                        for z in &mut self.zombies {
                            if z.is_alive() && Vec2::new(z.pos.x, z.pos.z).distance_squared(p_xz) <= 2.4 * 2.4 {
                                let kb_dir = (z.pos - p_pos).normalize_or_zero();
                                let (_, killed) = z.apply_damage(thorns, kb_dir, 6.5, false, false);
                                self.pending_vfx.push(VfxEvent::HitSpark {
                                    pos: z.pos + Vec3::Y * 0.8,
                                });
                                if killed {
                                    self.mission.current_kills += 1;
                                    self.progression.total_kills += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut target_cursor = 1usize;
        for peer in &mut self.coop_peers {
            if !peer.connected {
                continue;
            }
            if let Some(&pdmg) = swarm_out.per_player_melee_damage.get(target_cursor) {
                if pdmg > 0.0 {
                    let other_standing = standing_count.saturating_sub(usize::from(peer.player.is_standing())) > 0;
                    let dealt = peer.player.take_damage_with_coop(pdmg, other_standing);
                    if dealt > 0.0 {
                        self.pending_audio.push(AudioTrigger::PlayerHit);
                    }
                }
            }
            target_cursor += 1;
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
                pierce_remaining: 0,
                cluster_bomblets: 0,
                ttl: 2.2,
                color: [0.4, 1.0, 0.2],
                gravity: 0.0,
                chill_duration: 0.0,
                chill_slow_mult: 1.0,
                alive: true,
            });
        }
        let def_before_hazards = self.player.hp + self.player.armor;
        for exp in swarm_out.explosions {
            let mut extra_players: Vec<&mut PlayerState> = self
                .coop_peers
                .iter_mut()
                .filter(|p| p.connected)
                .map(|p| &mut p.player)
                .collect();
            resolve_explosion_chain_coop(
                exp.pos,
                exp.radius,
                exp.damage,
                true,
                &mut self.zombies,
                &mut self.bosses,
                &mut self.barrels,
                &mut self.player,
                &mut extra_players,
                &mut combat_out,
            );
        }

        // Boss AI updates targeting nearest standing player.
        let mut boss_minions = Vec::new();
        let mut boss_orbs = Vec::new();
        for boss in &mut self.bosses {
            let mut target_pos = self.player.position;
            let mut target_alive = self.player.is_standing();
            let mut best_d2 = if target_alive {
                Vec2::new(target_pos.x - boss.pos.x, target_pos.z - boss.pos.z).length_squared()
            } else {
                f32::MAX
            };
            for peer in &self.coop_peers {
                if !peer.connected || !peer.player.is_standing() {
                    continue;
                }
                let d2 = Vec2::new(peer.player.position.x - boss.pos.x, peer.player.position.z - boss.pos.z)
                    .length_squared();
                if d2 < best_d2 {
                    best_d2 = d2;
                    target_pos = peer.player.position;
                    target_alive = true;
                }
            }
            let b_out = boss.update(dt, target_pos, target_alive, arena_ext, &mut self.rng);
            let standing_now = usize::from(self.player.is_standing())
                + self
                    .coop_peers
                    .iter()
                    .filter(|p| p.connected && p.player.is_standing())
                    .count();
            if b_out.player_damage > 0.0 {
                for p in std::iter::once(&mut self.player)
                    .chain(self.coop_peers.iter_mut().filter(|c| c.connected).map(|c| &mut c.player))
                {
                    if !p.is_standing() {
                        continue;
                    }
                    let d = Vec2::new(p.position.x - boss.pos.x, p.position.z - boss.pos.z).length();
                    if d <= 4.3 {
                        let other_standing = standing_now > 1;
                        let dealt = p.take_damage_with_coop(b_out.player_damage, other_standing);
                        if dealt > 0.0 {
                            self.pending_audio.push(AudioTrigger::PlayerHit);
                        }
                    }
                }
            }
            if let Some((center, radius, dmg)) = b_out.shockwave_aoe {
                for p in std::iter::once(&mut self.player)
                    .chain(self.coop_peers.iter_mut().filter(|c| c.connected).map(|c| &mut c.player))
                {
                    if !p.is_standing() {
                        continue;
                    }
                    let p_dist = Vec2::new(p.position.x - center.x, p.position.z - center.z).length();
                    if p_dist <= radius + p.radius {
                        let other_standing = standing_now > 1;
                        let dealt = p.take_damage_with_coop(dmg, other_standing);
                        if dealt > 0.0 {
                            self.pending_audio.push(AudioTrigger::PlayerHit);
                        }
                    }
                }
            }
            boss_orbs.extend(b_out.orb_spawns);
            boss_minions.extend(b_out.minion_spawns);
            self.pending_audio.extend(b_out.audio);
            self.pending_vfx.extend(b_out.vfx);
            self.screen_shake_trauma = (self.screen_shake_trauma + b_out.trauma).min(1.0);
        }
        if self.player.hp + self.player.armor < def_before_hazards {
            self.challenge_tracker.on_damage_taken();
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
                pierce_remaining: 0,
                cluster_bomblets: 0,
                ttl: 2.8,
                color: [0.35, 1.0, 0.28],
                gravity: 0.0,
                chill_duration: 0.0,
                chill_slow_mult: 1.0,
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
            if matches!(self.combo.count, 10 | 25) || (self.combo.count >= 50 && self.combo.count % 50 == 0) {
                self.pending_audio.push(AudioTrigger::VoiceLine(
                    self.player.character.voice_pack(),
                    VoiceEvent::KillStreak,
                ));
            }

            if let Some(zi) = kill.zombie_index {
                let kind = self.zombies[zi].kind;
                let steal = self.player.character.lifesteal_on_kill() + self.run_build.lifesteal_on_kill();
                if steal > 0.0 {
                    self.player.heal(steal);
                }
                self.mission.current_kills += 1;
                self.progression.total_kills += 1;
                self.challenge_tracker.run_kills += 1;
                if !self.player.is_raging() && self.weapons.active_weapon() == WeaponId::Shotgun {
                    self.challenge_tracker.shotgun_kills += 1;
                }
                self.mission.score += ((kind.score_value() as f32) * mult).round() as u64;

                let is_big = matches!(
                    kind,
                    ZombieKind::Elite
                        | ZombieKind::Giant
                        | ZombieKind::BunnyBeast
                        | ZombieKind::GrimReaper
                );
                let mut next_id = self.next_entity_id;
                spawn_zombie_loot_with_luck(
                    &mut next_id,
                    kill.pos,
                    kind.gold_value(),
                    is_big,
                    self.run_build.clover_luck_mult(),
                    &mut self.rng,
                    &mut self.loots,
                );
                self.next_entity_id = next_id;

                let arc_chance = self.run_build.chain_lightning_chance();
                if arc_chance > 0.0 && self.rng.gen::<f32>() < arc_chance {
                    let k_xz = Vec2::new(kill.pos.x, kill.pos.z);
                    if let Some((target_idx, _)) = self
                        .zombies
                        .iter()
                        .enumerate()
                        .filter(|(idx, z)| *idx != zi && z.is_alive())
                        .map(|(idx, z)| (idx, Vec2::new(z.pos.x, z.pos.z).distance_squared(k_xz)))
                        .filter(|(_, d2)| *d2 <= 7.5 * 7.5)
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                    {
                        let arc_dmg = 36.0 * self.player.damage_multiplier() * self.run_build.damage_mult();
                        let t_pos = self.zombies[target_idx].pos;
                        let (_, arc_killed) = self.zombies[target_idx].apply_damage(
                            arc_dmg,
                            (t_pos - kill.pos).normalize_or_zero(),
                            3.0,
                            true,
                            false,
                        );
                        self.pending_vfx.push(VfxEvent::HitSpark {
                            pos: t_pos + Vec3::Y * 0.9,
                        });
                        self.pending_vfx.push(VfxEvent::MuzzleFlash {
                            pos: kill.pos + Vec3::Y * 0.9,
                            dir: (t_pos - kill.pos).normalize_or_zero(),
                            color: [0.35, 0.85, 1.0],
                        });
                        if arc_killed {
                            self.mission.current_kills += 1;
                            self.progression.total_kills += 1;
                        }
                    }
                }

                let det_chance = self.run_build.corpse_explosion_chance();
                if det_chance > 0.0 && self.rng.gen::<f32>() < det_chance {
                    let rad = 3.2 * self.run_build.blast_radius_mult();
                    let dmg = 55.0 * self.run_build.blast_damage_mult();
                    self.pending_vfx.push(VfxEvent::Explosion {
                        pos: kill.pos + Vec3::Y * 0.4,
                        radius: rad,
                    });
                    self.pending_audio.push(AudioTrigger::Explosion(kill.pos));
                    let k_xz = Vec2::new(kill.pos.x, kill.pos.z);
                    for (oidx, oz) in self.zombies.iter_mut().enumerate() {
                        if oidx == zi || !oz.is_alive() {
                            continue;
                        }
                        if Vec2::new(oz.pos.x, oz.pos.z).distance_squared(k_xz) <= rad * rad {
                            let (_, det_killed) = oz.apply_damage(
                                dmg,
                                (oz.pos - kill.pos).normalize_or_zero(),
                                6.0,
                                false,
                                true,
                            );
                            if det_killed {
                                self.mission.current_kills += 1;
                                self.progression.total_kills += 1;
                            }
                        }
                    }
                }
            }

            if let Some(bi) = kill.boss_index {
                let bkind = self.bosses[bi].kind;
                self.mission.current_kills += 1;
                self.progression.total_kills += 1;
                self.challenge_tracker.run_kills += 1;
                self.challenge_tracker.bosses_slain += 1;
                self.mission.score += ((bkind.score_value() as f32) * mult).round() as u64;

                let xp_id = self.alloc_id();
                self.loots.push(LootEntity::new(
                    xp_id,
                    LootKind::XpGem,
                    kill.pos + Vec3::new(0.8, 0.0, 0.8),
                    80,
                ));

                let chest_id = self.alloc_id();
                if self.mission.on_boss_defeated() {
                    if self.game_mode == GameMode::Story {
                        self.loots.push(LootEntity::new(
                            chest_id,
                            LootKind::Coin,
                            kill.pos,
                            bkind.gold_value(),
                        ));
                        self.spawn_cutscene_zone(
                            self.story_chapter_idx,
                            StoryBeat::Victory,
                            Some(kill.pos),
                            None,
                        );
                    } else {
                        self.loots.push(LootEntity::new(
                            chest_id,
                            LootKind::VictoryChest,
                            kill.pos,
                            bkind.gold_value(),
                        ));
                    }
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

        // Loot magnetic pull & pickup effects across all standing players.
        let loot_out = {
            let magnet = self.progression.effective_magnet_radius()
                * self.run_build.pickup_radius_mult()
                * self.player.character.magnet_mult();
            let mut collectors: Vec<(&mut PlayerState, &mut WeaponInventory)> = Vec::with_capacity(4);
            collectors.push((&mut self.player, &mut self.weapons));
            for peer in &mut self.coop_peers {
                if peer.connected {
                    collectors.push((&mut peer.player, &mut peer.weapons));
                }
            }
            step_loots_multi(&mut self.loots, &mut collectors, magnet, dt)
        };
        self.pending_audio.extend(loot_out.audio);
        self.challenge_tracker.pickups_collected += loot_out.pickups_collected;
        if loot_out.gold_gained > 0 {
            let bonus_gold = ((loot_out.gold_gained as f32)
                * self.player.character.gold_mult()
                * self.run_build.xp_gold_mult())
                .round()
                .max(1.0) as u32;
            self.run_build.run_gold += bonus_gold;
            self.mission.gold_earned += bonus_gold;
            self.progression.gold += bonus_gold;
        }
        if loot_out.xp_gained > 0 {
            let scaled_xp = ((loot_out.xp_gained as f32) * self.run_build.xp_gold_mult())
                .round()
                .max(1.0) as u32;
            let gained_lvls = self.run_build.add_xp(scaled_xp);
            if gained_lvls > 0 && self.run_build.active_choices.is_empty() {
                self.run_build.roll_choices_for_active(
                    &self.progression.unlocked_weapons,
                    self.weapons.active_weapon(),
                    &mut self.rng,
                );
                self.pending_audio.push(AudioTrigger::UiClick);
                if self.coop_peers.is_empty() && !self.is_net_client {
                    self.screen = GameScreen::LevelUp;
                }
            }
        }
        if loot_out.rage_activated {
            if self.pre_rage_weapon_index.is_none() && self.player.is_raging() {
                self.pre_rage_weapon_index = Some(self.weapons.active_index);
                self.weapons.active_slot_mut().reload_timer = 0.0;
                self.player.extend_rage_duration(self.run_build.bonus_rage_duration());
            }
            self.screen_shake_trauma = (self.screen_shake_trauma + 0.4).min(1.0);
            self.pending_audio.push(AudioTrigger::VoiceLine(
                self.player.character.voice_pack(),
                VoiceEvent::Beast,
            ));
        }
        if loot_out.soul_box_picked.is_some() {
            self.spawn_companion(CompanionKind::GrimReaper, 25.0);
            self.pending_vfx.push(VfxEvent::HeroAbility {
                pos: self.player.position,
                radius: 4.5,
                color: [0.68, 0.32, 1.0],
            });
        }
        if loot_out.mega_loot_picked {
            self.spawn_companion(CompanionKind::BattlePenguin, 22.0);
            self.pending_vfx.push(VfxEvent::HeroAbility {
                pos: self.player.position,
                radius: 4.2,
                color: [1.0, 0.84, 0.22],
            });
        }
        if loot_out.victory_chest_collected {
            if self.game_mode == GameMode::Story {
                self.mission.on_victory_chest_collected();
                self.progression.mark_biome_completed(self.mission.biome);
                self.progression.mark_story_chapter_completed(self.mission.biome);
                self.open_story_cutscene(self.story_chapter_idx, StoryBeat::Victory);
            } else if self.game_mode == GameMode::Campaign {
                self.mission.on_victory_chest_collected();
                self.progression.mark_biome_completed(self.mission.biome);
                self.screen = GameScreen::MissionVictory;
            }
        }

        let challenge_bonus = self
            .challenge_tracker
            .evaluate(&mut self.progression.completed_challenges);
        if challenge_bonus > 0 {
            self.progression.gold += challenge_bonus;
            self.mission.gold_earned += challenge_bonus;
            self.pending_audio.push(AudioTrigger::RageActivate);
        }

        // Check Story Mode red `!` cutscene trigger zone entry before spawning new waves.
        if self.game_mode == GameMode::Story && self.screen == GameScreen::Playing {
            let triggered = if let Some(ref mut zone) = self.pending_cutscene_zone {
                zone.pulse_time += dt;
                let in_zone = |p: &PlayerState| {
                    p.is_standing()
                        && Vec2::new(p.position.x - zone.pos.x, p.position.z - zone.pos.z).length()
                            <= zone.radius
                };
                in_zone(&self.player)
                    || self
                        .coop_peers
                        .iter()
                        .any(|peer| peer.connected && in_zone(&peer.player))
            } else {
                false
            };
            if triggered {
                if let Some(zone) = self.pending_cutscene_zone.take() {
                    self.activate_cutscene_zone(zone);
                }
            }
        }

        // WaveDirector spawning (paused while a Story Mode red trigger zone awaits entry).
        let any_standing_now = self.player.is_standing()
            || self.coop_peers.iter().any(|p| p.connected && p.player.is_standing());
        let any_alive_now = self.player.is_alive()
            || self.coop_peers.iter().any(|p| p.connected && p.player.is_alive());
        if any_alive_now
            && self.pending_cutscene_zone.is_none()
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
                if self.game_mode == GameMode::Story {
                    self.spawn_cutscene_zone(
                        self.story_chapter_idx,
                        StoryBeat::BossIntro,
                        Some(bpos),
                        Some((bkind, bpos)),
                    );
                } else {
                    let id = self.alloc_id();
                    let coop_hp_scale = 1.0 + 0.45 * self.coop_peers.iter().filter(|p| p.connected).count() as f32;
                    let scale = (1.0 + (self.wave_director.wave_number.saturating_sub(1) as f32) * 0.1)
                        * coop_hp_scale;
                    self.bosses.push(BossEntity::new(id, bkind, bpos, scale));
                    self.mission.on_boss_spawned();
                    self.pending_audio.push(AudioTrigger::BossRoar(bpos));
                    self.pending_audio.push(AudioTrigger::VoiceLine(
                        self.player.character.voice_pack(),
                        VoiceEvent::Boss,
                    ));
                }
            }
        }

        if self.wave_director.wave_number > self.progression.highest_wave {
            self.progression.highest_wave = self.wave_director.wave_number;
        }

        // Record new VFX hints for co-op clients when hosting.
        if !self.coop_peers.is_empty() && vfx_start < self.pending_vfx.len() {
            for ev in &self.pending_vfx[vfx_start..] {
                if let Some(hint) = vfx_to_hint(ev) {
                    if self.net_vfx_outbox.len() < 128 {
                        self.net_vfx_outbox.push(hint);
                    }
                }
            }
        }

        // Check team wipe: GameOver triggers only when zero connected players remain standing.
        if !any_standing_now && self.mission.status != MissionStatus::Failed {
            let finalize_dead = |p: &mut PlayerState| {
                if p.is_downed() || p.is_dead() {
                    p.downed = false;
                    p.hp = 0.0;
                    p.downed_timer = 0.0;
                    p.revive_progress = 0.0;
                    p.rage_active_timer = 0.0;
                    p.ability_active_timer = 0.0;
                    p.dual_wield_timer = 0.0;
                    p.death_elapsed = 0.0;
                    p.anim_clip = "Death";
                    p.anim_time = 0.0;
                }
            };
            finalize_dead(&mut self.player);
            for peer in &mut self.coop_peers {
                if peer.connected {
                    finalize_dead(&mut peer.player);
                }
            }

            let death_pos = self.player.position;
            self.pending_vfx.push(VfxEvent::BloodBurst {
                pos: death_pos + Vec3::Y * 0.45,
                count: 24,
                scale: 1.15,
            });
            self.pending_vfx.push(VfxEvent::BloodDecal {
                pos: death_pos,
                scale: 1.25,
            });
            self.pending_vfx.push(VfxEvent::BloodDecal {
                pos: death_pos + Vec3::new(0.32, 0.0, -0.35),
                scale: 0.95,
            });
            self.pending_vfx.push(VfxEvent::BloodDecal {
                pos: death_pos + Vec3::new(-0.28, 0.0, -0.55),
                scale: 0.85,
            });
            self.projectiles.clear();

            self.mission.on_player_died();
            self.pending_audio.push(AudioTrigger::VoiceLine(
                self.player.character.voice_pack(),
                VoiceEvent::Death,
            ));
            self.screen = GameScreen::GameOver;
        }
    }

    /// Advances dead player collapse timers while on the Game Over screen.
    pub fn tick_game_over(&mut self, dt: f32) {
        self.player.tick_dead(dt);
        for peer in &mut self.coop_peers {
            if peer.connected && peer.player.is_dead() {
                peer.player.tick_dead(dt);
            }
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

    /// Populates V1.6 combat showcase for `--smoke-showcase-v16`: Dual-Wield SheepLauncher,
    /// Metusalem, Wormwolf with trailing body segments, new themed zombies, SoulBox, MegaLoot, and companions.
    pub fn spawn_visual_showcase_v16(&mut self) {
        self.zombies.clear();
        self.bosses.clear();
        self.projectiles.clear();
        self.loots.clear();
        self.companions.clear();

        self.progression.unlock_weapon(WeaponId::SheepLauncher);
        self.weapons = WeaponInventory::from_progression(
            &self.progression.unlocked_weapons,
            &self.progression.weapon_levels,
        );
        self.weapons.switch_to_weapon(WeaponId::SheepLauncher);
        self.player.position = Vec3::new(0.0, 0.0, 2.4);
        self.player.yaw = std::f32::consts::PI;
        self.player.dual_wield_timer = 15.0;
        self.run_build.xp_to_next = 9999;

        let sb_id = self.alloc_id();
        self.loots.push(LootEntity::new(sb_id, LootKind::SoulBox, Vec3::new(-4.5, 0.0, -2.2), 0));
        let ml_id = self.alloc_id();
        self.loots.push(LootEntity::new(ml_id, LootKind::MegaLoot, Vec3::new(4.5, 0.0, -2.2), 120));

        self.spawn_companion(CompanionKind::GuardianDemon, 24.0);
        self.spawn_companion(CompanionKind::GrimReaper, 24.0);
        self.spawn_companion(CompanionKind::BattlePenguin, 24.0);

        let m_id = self.alloc_id();
        self.bosses.push(BossEntity::new(m_id, BossKind::Metusalem, Vec3::new(-3.4, 0.0, -3.5), 1.0));

        let w_id = self.alloc_id();
        let mut worm = BossEntity::new(w_id, BossKind::Wormwolf, Vec3::new(3.6, 0.0, -3.0), 1.0);
        worm.trail = vec![
            Vec3::new(3.6, 0.0, -3.0),
            Vec3::new(4.3, 0.0, -4.1),
            Vec3::new(5.1, 0.0, -5.0),
            Vec3::new(6.0, 0.0, -5.6),
            Vec3::new(6.9, 0.0, -6.0),
        ];
        self.bosses.push(worm);

        for (kind, pos) in [
            (ZombieKind::Alligator, Vec3::new(-1.8, 0.0, -1.5)),
            (ZombieKind::ZombieElf, Vec3::new(1.8, 0.0, -1.3)),
            (ZombieKind::ZombieJester, Vec3::new(0.2, 0.0, -2.8)),
            (ZombieKind::ZombieBlind, Vec3::new(-4.8, 0.0, -0.5)),
        ] {
            let id = self.alloc_id();
            self.zombies.push(ZombieEntity::new(id, kind, pos, 1.0, 1.0, 1.0));
        }

        for (i, offset) in [Vec3::new(-0.9, 0.55, -0.5), Vec3::new(0.9, 0.45, -1.2)].into_iter().enumerate() {
            let pid = self.alloc_id();
            self.projectiles.push(Projectile {
                id: pid,
                owner: ProjectileOwner::Player,
                kind: ProjectileKind::Sheep,
                pos: self.player.position + offset,
                prev_pos: self.player.position + offset,
                vel: Vec3::new(if i == 0 { -2.0 } else { 2.0 }, 0.0, -12.0),
                radius: 0.30,
                damage: 90.0,
                knockback: 6.0,
                is_crit: false,
                is_explosive: true,
                explosion_radius: 3.4,
                pierce_remaining: 0,
                cluster_bomblets: 0,
                ttl: 1.5,
                color: [1.0, 0.96, 0.92],
                gravity: 0.0,
                chill_duration: 0.0,
                chill_slow_mult: 1.0,
                alive: true,
            });
        }
    }

    /// Hard containment safety clamp keeping players strictly inside the visual perimeter fence.
    #[inline]
    fn clamp_player_to_fence(player: &mut PlayerState, arena_ext: Vec2) {
        let pad = player.radius + 0.02;
        let max_x = (arena_ext.x - pad).max(1.0);
        let max_z = (arena_ext.y - pad).max(1.0);
        player.position.x = player.position.x.clamp(-max_x, max_x);
        player.position.z = player.position.z.clamp(-max_z, max_z);
    }

    /// Positions player and showcase zombies near the northern perimeter fence for edge screenshots.
    pub fn place_player_near_fence_for_showcase(&mut self) {
        let arena_ext = self.scene_manager.active_scene.biome.arena_half_extents;
        let north_z = -(arena_ext.y - 2.6);
        self.player.position = Vec3::new(0.0, 0.0, north_z);
        self.player.yaw = std::f32::consts::PI;
        for (idx, z) in self.zombies.iter_mut().enumerate() {
            let side = if idx % 2 == 0 { -1.0 } else { 1.0 };
            let px = (side * (3.2 + (idx / 2) as f32 * 1.15)).clamp(-(arena_ext.x - 1.5), arena_ext.x - 1.5);
            let pz = (north_z + 1.4 + (idx % 3) as f32 * 1.3).clamp(-(arena_ext.y - 1.2), arena_ext.y - 1.5);
            z.pos = Vec3::new(px, 0.0, pz);
        }
        for (idx, b) in self.bosses.iter_mut().enumerate() {
            let px = (5.8 + idx as f32 * 2.0).clamp(-(arena_ext.x - 2.0), arena_ext.x - 2.0);
            b.pos = Vec3::new(px, 0.0, (north_z + 2.5).min(arena_ext.y - 2.0));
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
    pub fn companions(&self) -> &[ActiveCompanion] {
        &self.companions
    }

    #[inline]
    pub fn merchant_nearby(&self) -> bool {
        self.merchant_nearby
    }

    #[inline]
    pub fn merchant_camp_pos(&self) -> Vec3 {
        let ext = self.scene_manager.active_scene.biome.arena_half_extents;
        Vec3::new(-(ext.x - 4.5).min(18.0), 0.0, -(ext.y - 4.5).min(16.0))
    }

    /// Spawns a friendly companion around the player (capped at 3 concurrent allies).
    pub fn spawn_companion(&mut self, kind: CompanionKind, ttl: f32) {
        if self.companions.len() >= 3 {
            self.companions.remove(0);
        }
        let id = self.alloc_id();
        let angle = (self.companions.len() as f32) * 2.094_395_2;
        let offset = Vec3::new(angle.cos() * 2.2, 0.0, angle.sin() * 2.2);
        self.companions.push(ActiveCompanion {
            id,
            kind,
            pos: self.player.position + offset,
            yaw: self.player.yaw,
            attack_cooldown: 0.25,
            orbit_angle: angle,
            ttl: ttl.max(1.0),
        });
    }

    /// Spends 100G at the arena merchant camp to restore HP/ammo and summon a Guardian Demon.
    pub fn try_buy_merchant_supply(&mut self) -> bool {
        if !self.merchant_nearby || self.progression.gold < 100 {
            return false;
        }
        self.progression.gold -= 100;
        self.player.heal(45.0);
        self.weapons.add_ammo_all(0.50);
        self.spawn_companion(CompanionKind::GuardianDemon, 24.0);
        self.pending_audio.push(AudioTrigger::ExtraSfx("sfx_merchant_land"));
        self.pending_vfx.push(VfxEvent::HeroAbility {
            pos: self.player.position,
            radius: 4.0,
            color: [1.0, 0.78, 0.22],
        });
        true
    }

    fn step_companions(&mut self, dt: f32) {
        let p_pos = self.player.position;
        for comp in &mut self.companions {
            comp.ttl -= dt;
            comp.orbit_angle = (comp.orbit_angle + dt * 1.9) % std::f32::consts::TAU;
            comp.attack_cooldown = (comp.attack_cooldown - dt).max(0.0);

            let desired = Vec3::new(
                p_pos.x + comp.orbit_angle.cos() * 2.2,
                0.0,
                p_pos.z + comp.orbit_angle.sin() * 2.2,
            );
            comp.pos += (desired - comp.pos) * (dt * 7.5).min(1.0);

            if comp.attack_cooldown <= 0.0 && comp.ttl > 0.0 {
                let c_xz = Vec2::new(comp.pos.x, comp.pos.z);
                let mut best: Option<(f32, Vec3)> = None;
                for z in &self.zombies {
                    if !z.is_alive() {
                        continue;
                    }
                    let d_sq = Vec2::new(z.pos.x, z.pos.z).distance_squared(c_xz);
                    if d_sq <= 14.0 * 14.0 && best.map_or(true, |(bd, _)| d_sq < bd) {
                        best = Some((d_sq, z.pos));
                    }
                }
                for b in &self.bosses {
                    if !b.is_alive() {
                        continue;
                    }
                    let d_sq = Vec2::new(b.pos.x, b.pos.z).distance_squared(c_xz);
                    if d_sq <= 14.0 * 14.0 && best.map_or(true, |(bd, _)| d_sq < bd) {
                        best = Some((d_sq, b.pos));
                    }
                }
                if let Some((_, target)) = best {
                    let dir = Vec3::new(target.x - comp.pos.x, 0.0, target.z - comp.pos.z)
                        .normalize_or_zero();
                    comp.yaw = dir.x.atan2(dir.z);
                    let (interval, dmg, color) = match comp.kind {
                        CompanionKind::GuardianDemon => (0.55, 38.0, [1.0, 0.35, 0.15]),
                        CompanionKind::GrimReaper => (0.75, 52.0, [0.72, 0.30, 1.0]),
                        CompanionKind::BattlePenguin => (0.45, 28.0, [0.35, 0.85, 1.0]),
                    };
                    comp.attack_cooldown = interval;
                    let origin = comp.pos + Vec3::Y * 0.95 + dir * 0.45;
                    let pid = self.next_entity_id;
                    self.next_entity_id = self.next_entity_id.wrapping_add(1).max(1);
                    self.projectiles.push(Projectile {
                        id: pid,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Bullet,
                        pos: origin,
                        prev_pos: origin,
                        vel: dir * 28.0,
                        radius: 0.16,
                        damage: dmg,
                        knockback: 3.5,
                        is_crit: false,
                        is_explosive: false,
                        explosion_radius: 0.0,
                        pierce_remaining: 0,
                        cluster_bomblets: 0,
                        ttl: 0.75,
                        color,
                        gravity: 0.0,
                        chill_duration: if comp.kind == CompanionKind::BattlePenguin { 1.6 } else { 0.0 },
                        chill_slow_mult: 0.65,
                        alive: true,
                    });
                    self.pending_vfx.push(VfxEvent::MuzzleFlash {
                        pos: origin,
                        dir,
                        color,
                    });
                }
            }
        }
        self.companions.retain(|c| c.ttl > 0.0);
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

    #[inline]
    pub fn pending_cutscene_zone(&self) -> Option<&CutsceneTriggerZone> {
        self.pending_cutscene_zone.as_ref()
    }

    /// Clears active combat entities so returning to the Main Menu shows a clean diorama.
    pub fn clear_run_entities(&mut self) {
        self.zombies.clear();
        self.bosses.clear();
        self.projectiles.clear();
        self.loots.clear();
        self.companions.clear();
        self.merchant_nearby = false;
        self.pre_rage_weapon_index = None;
        self.active_cutscene = None;
        self.pending_cutscene_zone = None;
        self.pending_audio.clear();
        self.pending_vfx.clear();
        self.screen_shake_trauma = 0.0;
    }

    fn pick_cutscene_zone_pos(&self, beat: StoryBeat, preferred: Option<Vec3>) -> Vec3 {
        let ext = self.scene_manager.active_scene.biome.arena_half_extents;
        let max_x = (ext.x - 4.2).max(2.0);
        let max_z = (ext.y - 4.2).max(2.0);
        if beat == StoryBeat::Intro {
            return Vec3::new(
                (3.8_f32).clamp(-max_x, max_x),
                0.0,
                (-2.8_f32).clamp(-max_z, max_z),
            );
        }

        let p_xz = Vec2::new(self.player.position.x, self.player.position.z);
        let raw = preferred.unwrap_or(Vec3::new(0.0, 0.0, -6.5));
        let mut cand = Vec2::new(raw.x.clamp(-max_x, max_x), raw.z.clamp(-max_z, max_z));
        let delta = cand - p_xz;
        let dist = delta.length();
        if dist < 5.8 {
            let dir = if p_xz.length_squared() > 1.0 {
                (-p_xz).normalize()
            } else {
                Vec2::new(0.0, -1.0)
            };
            cand = Vec2::new(
                (p_xz.x + dir.x * 6.8).clamp(-max_x, max_x),
                (p_xz.y + dir.y * 6.8).clamp(-max_z, max_z),
            );
            if (cand - p_xz).length() < 4.5 {
                let alt = (-p_xz).normalize_or(Vec2::NEG_Y);
                cand = Vec2::new(
                    (p_xz.x + alt.x * 6.8).clamp(-max_x, max_x),
                    (p_xz.y + alt.y * 6.8).clamp(-max_z, max_z),
                );
            }
        } else if dist > 11.0 {
            let pulled = p_xz + (delta / dist) * 9.5;
            cand = Vec2::new(pulled.x.clamp(-max_x, max_x), pulled.y.clamp(-max_z, max_z));
        }
        Vec3::new(cand.x, 0.0, cand.y)
    }

    fn safe_boss_spawn_pos(&self, preferred: Vec3) -> Vec3 {
        let ext = self.scene_manager.active_scene.biome.arena_half_extents;
        let max_x = (ext.x - 3.0).max(2.0);
        let max_z = (ext.y - 3.0).max(2.0);
        let mut bx = preferred.x.clamp(-max_x, max_x);
        let mut bz = preferred.z.clamp(-max_z, max_z);
        let p_xz = Vec2::new(self.player.position.x, self.player.position.z);
        let delta = Vec2::new(bx - p_xz.x, bz - p_xz.y);
        if delta.length() < 6.5 {
            let dir = if delta.length_squared() > 1e-4 {
                delta.normalize()
            } else {
                (-p_xz).normalize_or(Vec2::NEG_Y)
            };
            let pushed = p_xz + dir * 7.5;
            bx = pushed.x.clamp(-max_x, max_x);
            bz = pushed.y.clamp(-max_z, max_z);
            if Vec2::new(bx - p_xz.x, bz - p_xz.y).length() < 5.0 {
                let away = (-p_xz).normalize_or(Vec2::Y);
                bx = (p_xz.x + away.x * 7.5).clamp(-max_x, max_x);
                bz = (p_xz.y + away.y * 7.5).clamp(-max_z, max_z);
            }
        }
        Vec3::new(bx, 0.0, bz)
    }

    fn spawn_cutscene_zone(
        &mut self,
        chapter_idx: usize,
        beat: StoryBeat,
        preferred: Option<Vec3>,
        pending_boss: Option<(BossKind, Vec3)>,
    ) {
        let pos = self.pick_cutscene_zone_pos(beat, preferred);
        self.pending_cutscene_zone = Some(CutsceneTriggerZone::new(
            chapter_idx,
            beat,
            pos,
            pending_boss,
        ));
        self.pending_audio.push(AudioTrigger::UiClick);
    }

    fn activate_cutscene_zone(&mut self, zone: CutsceneTriggerZone) {
        match zone.beat {
            StoryBeat::Intro => {
                self.open_story_cutscene(zone.chapter_idx, StoryBeat::Intro);
            }
            StoryBeat::BossIntro => {
                if let Some((bkind, raw_bpos)) = zone.pending_boss {
                    let safe_bpos = self.safe_boss_spawn_pos(raw_bpos);
                    let id = self.alloc_id();
                    let coop_hp_scale =
                        1.0 + 0.45 * self.coop_peers.iter().filter(|p| p.connected).count() as f32;
                    let scale = (1.0
                        + (self.wave_director.wave_number.saturating_sub(1) as f32) * 0.1)
                        * coop_hp_scale;
                    self.bosses.push(BossEntity::new(id, bkind, safe_bpos, scale));
                    self.mission.on_boss_spawned();
                }
                self.open_story_cutscene(zone.chapter_idx, StoryBeat::BossIntro);
            }
            StoryBeat::Victory => {
                self.mission.on_victory_chest_collected();
                self.progression.mark_biome_completed(self.mission.biome);
                self.progression
                    .mark_story_chapter_completed(self.mission.biome);
                self.open_story_cutscene(zone.chapter_idx, StoryBeat::Victory);
            }
        }
    }

    /// Launches Story Mode on chapter `chapter_idx` (`0..7`), placing a red `!` Intro trigger zone in the arena.
    pub fn start_story_chapter(&mut self, chapter_idx: usize) {
        let idx = chapter_idx.min(STORY_CHAPTERS.len() - 1);
        let ch = &STORY_CHAPTERS[idx];
        let hero = self.selected_character;
        let weapon = self.selected_weapon;
        self.start_new_run_with_mode(ch.biome, hero, weapon, GameMode::Story);
        self.story_chapter_idx = idx;
        self.spawn_cutscene_zone(idx, StoryBeat::Intro, None, None);
    }

    /// Opens an interactive 3D letterbox cutscene beat (`Intro`, `BossIntro`, or `Victory`) on the chapter biome.
    pub fn open_story_cutscene(&mut self, chapter_idx: usize, beat: StoryBeat) {
        let idx = chapter_idx.min(STORY_CHAPTERS.len() - 1);
        let ch = &STORY_CHAPTERS[idx];
        self.selected_biome = ch.biome;
        self.story_chapter_idx = idx;
        self.preview_biome(ch.biome);
        self.pending_cutscene_zone = None;
        self.pending_audio
            .retain(|t| !matches!(t, AudioTrigger::VoiceLine(_, _) | AudioTrigger::BossRoar(_)));
        self.pending_audio.push(AudioTrigger::StopCutsceneVoice);
        let cs = StoryCutsceneState::new(idx, beat);
        if let Some(vox) = cs.current_line().vox_id {
            self.pending_audio.push(AudioTrigger::CutsceneVoice(vox));
        }
        self.active_cutscene = Some(cs);
        self.screen = GameScreen::Cutscene;
    }

    /// Reveals full text or advances to the next dialogue line; finishes the cutscene when complete.
    pub fn advance_cutscene(&mut self) {
        let Some(ref mut cs) = self.active_cutscene else {
            self.pending_audio.push(AudioTrigger::StopCutsceneVoice);
            self.screen = GameScreen::Playing;
            return;
        };
        match cs.advance_or_finish() {
            CutsceneStepResult::RevealedCurrent => {}
            CutsceneStepResult::AdvancedLine(vox_opt) => {
                if let Some(vox) = vox_opt {
                    self.pending_audio.push(AudioTrigger::CutsceneVoice(vox));
                }
            }
            CutsceneStepResult::CompletedBeat(idx, beat) => {
                self.finish_cutscene_beat(idx, beat);
            }
        }
    }

    /// Immediately skips the active cutscene beat and transitions to gameplay or next Story chapter.
    pub fn skip_cutscene(&mut self) {
        self.pending_audio.push(AudioTrigger::StopCutsceneVoice);
        if let Some(cs) = self.active_cutscene.take() {
            self.finish_cutscene_beat(cs.chapter_idx, cs.beat);
        } else {
            self.screen = GameScreen::Playing;
        }
    }

    fn finish_cutscene_beat(&mut self, chapter_idx: usize, beat: StoryBeat) {
        self.active_cutscene = None;
        match beat {
            StoryBeat::Intro | StoryBeat::BossIntro => {
                self.pending_audio.push(AudioTrigger::StopCutsceneVoice);
                self.screen = GameScreen::Playing;
            }
            StoryBeat::Victory => {
                if let Some(ch) = STORY_CHAPTERS.get(chapter_idx) {
                    self.progression.mark_biome_completed(ch.biome);
                    self.progression.mark_story_chapter_completed(ch.biome);
                }
                if chapter_idx + 1 < STORY_CHAPTERS.len() {
                    self.start_story_chapter(chapter_idx + 1);
                } else {
                    self.pending_audio.push(AudioTrigger::StopCutsceneVoice);
                    self.screen = GameScreen::MissionVictory;
                }
            }
        }
    }

    /// Switches the preview diorama biome while on menu screens.
    pub fn preview_biome(&mut self, biome: BiomeId) {
        if self.scene_manager.active_scene.biome.id != biome {
            self.scene_manager.load_biome(biome);
            self.rebuild_world_physics_and_barrels();
        }
    }

    /// Applies a selected Level-Up card (`0..active_choices.len()`), updates player stats,
    /// and rolls the next pending level-up or resumes gameplay.
    pub fn choose_level_up(&mut self, index: usize) -> bool {
        let Some(choice) = self.run_build.apply_choice(index) else {
            return false;
        };
        match choice {
            RunUpgradeChoice::EvolveWeapon(w) => {
                self.challenge_tracker.evolved_count += 1;
                if self.player.is_raging() {
                    self.pre_rage_weapon_index = Some(w.index());
                } else {
                    let _ = self.weapons.switch_to_weapon(w);
                }
                self.pending_audio.push(AudioTrigger::RageActivate);
            }
            RunUpgradeChoice::UpgradeWeapon(_) => {
                self.pending_audio.push(AudioTrigger::UiClick);
            }
            RunUpgradeChoice::Passive(p) => {
                match p {
                    RunPassiveKind::MaxHealth => {
                        self.player.max_hp += 25.0;
                        self.player.hp = (self.player.hp + 25.0).min(self.player.max_hp);
                    }
                    RunPassiveKind::Armor => {
                        self.player.max_armor += 20.0;
                        self.player.armor = (self.player.armor + 20.0).min(self.player.max_armor);
                    }
                    RunPassiveKind::MovementSpeed => {
                        self.player.speed += self.player.character.base_speed() * 0.07;
                    }
                    _ => {}
                }
                self.pending_audio.push(AudioTrigger::UiClick);
            }
            RunUpgradeChoice::Tactical(t) => {
                match t {
                    RunTacticalKind::SummonDrone => {
                        self.spawn_companion(CompanionKind::GuardianDemon, 35.0);
                        self.spawn_companion(CompanionKind::BattlePenguin, 35.0);
                        self.pending_audio.push(AudioTrigger::HeroAbility);
                    }
                    RunTacticalKind::DualWieldSurge => {
                        self.player.dual_wield_timer = self.player.dual_wield_timer.max(22.0);
                        self.weapons.add_ammo_all(0.60);
                        self.pending_audio.push(AudioTrigger::RageActivate);
                    }
                    RunTacticalKind::BeastElixir => {
                        self.player.heal(self.player.max_hp * 0.35);
                        let was_raging = self.player.is_raging();
                        let mut rage_triggered = false;
                        for _ in 0..2 {
                            if self.player.collect_clover() {
                                rage_triggered = true;
                            }
                        }
                        if rage_triggered || (!was_raging && self.player.is_raging()) {
                            self.pre_rage_weapon_index = Some(self.weapons.active_index);
                            self.weapons.active_slot_mut().reload_timer = 0.0;
                            self.player.extend_rage_duration(self.run_build.bonus_rage_duration());
                            self.pending_audio.push(AudioTrigger::RageActivate);
                        } else {
                            self.pending_audio.push(AudioTrigger::MedkitPickup);
                        }
                    }
                    RunTacticalKind::SupplyDrop => {
                        self.progression.gold += 150;
                        self.mission.gold_earned += 150;
                        self.run_build.run_gold += 150;
                        self.weapons.add_ammo_all(0.50);
                        self.player.max_armor = self.player.max_armor.max(40.0);
                        self.player.armor = self.player.max_armor;
                        self.pending_audio.push(AudioTrigger::CoinPickup);
                    }
                }
            }
        }

        if self.run_build.pending_level_ups > 0 {
            self.run_build.rerolls_left = 1;
            self.run_build.roll_choices_for_active(
                &self.progression.unlocked_weapons,
                self.weapons.active_weapon(),
                &mut self.rng,
            );
        } else if self.screen == GameScreen::LevelUp {
            self.screen = GameScreen::Playing;
        }
        true
    }

    /// Consumes a level-up reroll to refresh the 3 upgrade cards without duplicates.
    pub fn reroll_level_up(&mut self) -> bool {
        if self.run_build.reroll_choices(
            &self.progression.unlocked_weapons,
            self.weapons.active_weapon(),
            &mut self.rng,
        ) {
            self.pending_audio.push(AudioTrigger::UiClick);
            true
        } else {
            false
        }
    }

    /// Populates a realistic Level 3 showcase with a ready Weapon Evolution card for `--screen levelup`.
    pub fn setup_levelup_showcase(&mut self) {
        self.run_build.level = 3;
        self.run_build.xp = 42;
        self.run_build.xp_to_next = 144;
        self.run_build.pending_level_ups = 1;
        self.run_build.rerolls_left = 1;
        self.run_build.weapon_run_levels[WeaponId::Shotgun.index()] = 3;
        self.run_build.passives[RunPassiveKind::ProjectileCount.index()] = 1;
        self.run_build.passives[RunPassiveKind::Damage.index()] = 1;
        self.run_build.active_choices = vec![
            RunUpgradeChoice::EvolveWeapon(WeaponId::Shotgun),
            RunUpgradeChoice::Passive(RunPassiveKind::ChainLightning),
            RunUpgradeChoice::Tactical(RunTacticalKind::DualWieldSurge),
        ];
        self.screen = GameScreen::LevelUp;
    }

    /// Populates a realistic Game Over showcase with the hero lying dead in blood for `--screen gameover`.
    pub fn setup_gameover_showcase(&mut self) {
        self.mission.current_kills = 47;
        self.mission.score = 3753;
        self.mission.gold_earned = 266;
        self.mission.elapsed_seconds = 34.0;
        self.mission.current_wave = 2;
        self.run_build.level = 4;

        let p_pos = self.player.position;
        for (idx, z) in self.zombies.iter_mut().enumerate() {
            let offset = Vec2::new(z.pos.x - p_pos.x, z.pos.z - p_pos.z);
            let dist = offset.length();
            if dist < 2.2 {
                let dir = if dist > 1e-3 {
                    offset / dist
                } else {
                    let ang = (idx as f32) * 1.1;
                    Vec2::new(ang.cos(), ang.sin())
                };
                z.pos.x = p_pos.x + dir.x * 2.4;
                z.pos.z = p_pos.z + dir.y * 2.4;
            }
        }
        for (idx, b) in self.bosses.iter_mut().enumerate() {
            let offset = Vec2::new(b.pos.x - p_pos.x, b.pos.z - p_pos.z);
            let dist = offset.length();
            if dist < 3.0 {
                let dir = if dist > 1e-3 {
                    offset / dist
                } else {
                    let ang = (idx as f32) * 1.7 + 0.6;
                    Vec2::new(ang.cos(), ang.sin())
                };
                b.pos.x = p_pos.x + dir.x * 3.2;
                b.pos.z = p_pos.z + dir.y * 3.2;
            }
        }

        self.player.armor = 0.0;
        self.player.invuln_timer = 0.0;
        self.player.take_damage(9999.0);
        self.player.death_elapsed = 1.0;
        self.player.anim_time = 1.4;
        self.player.hit_flash = 0.0;
        self.projectiles.clear();

        self.pending_vfx.push(VfxEvent::BloodDecal {
            pos: p_pos,
            scale: 1.25,
        });
        self.pending_vfx.push(VfxEvent::BloodDecal {
            pos: p_pos + Vec3::new(0.32, 0.0, -0.35),
            scale: 0.95,
        });
        self.pending_vfx.push(VfxEvent::BloodDecal {
            pos: p_pos + Vec3::new(-0.28, 0.0, -0.55),
            scale: 0.85,
        });

        self.mission.on_player_died();
        self.screen = GameScreen::GameOver;
    }

    /// Populates a live Story Mode arena showcase with a glowing red `!` trigger zone for `--screen story_zone`.
    pub fn setup_story_zone_showcase(&mut self, chapter_idx: usize, beat: StoryBeat) {
        self.start_story_chapter(chapter_idx);
        let ch = &STORY_CHAPTERS[self.story_chapter_idx];
        let zone_pos = Vec3::new(3.8, 0.0, -2.4);
        let pending_boss = if beat == StoryBeat::BossIntro {
            self.wave_director.wave_number = self.mission.target_waves;
            self.mission.current_wave = self.mission.target_waves;
            self.mission.current_kills = 32;
            self.mission.score = 2450;
            for (kind, pos) in [
                (ZombieKind::Basic, Vec3::new(-4.8, 0.0, -2.5)),
                (ZombieKind::FurryImp, Vec3::new(5.6, 0.0, 1.4)),
                (ZombieKind::Giant, Vec3::new(-4.2, 0.0, 2.2)),
            ] {
                let id = self.alloc_id();
                self.zombies.push(ZombieEntity::new(id, kind, pos, 1.0, 1.0, 1.0));
            }
            Some((ch.boss, Vec3::new(0.0, 0.0, -9.0)))
        } else {
            None
        };
        self.pending_cutscene_zone = Some(CutsceneTriggerZone::new(
            self.story_chapter_idx,
            beat,
            zone_pos,
            pending_boss,
        ));
        self.player.yaw = std::f32::consts::PI;
    }

    #[allow(clippy::too_many_arguments)]
    fn fire_actor_weapon(
        actor: &mut PlayerState,
        weapons: &mut WeaponInventory,
        run_build: Option<&RunBuildState>,
        projectiles: &mut Vec<Projectile>,
        zombies: &mut [ZombieEntity],
        bosses: &mut [BossEntity],
        barrels: &mut [BarrelEntity],
        next_entity_id: &mut u32,
        rng: &mut StdRng,
        combat_out: &mut CombatStepOutput,
        pending_audio: &mut Vec<AudioTrigger>,
        pending_vfx: &mut Vec<VfxEvent>,
        screen_shake_trauma: &mut f32,
    ) {
        let hp_frac = if actor.max_hp > 0.0 {
            (actor.hp / actor.max_hp).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let aim_dir = actor.aim_direction();
        let scale = actor.model_scale();
        let dmg_mult = actor.damage_multiplier()
            * run_build.map_or(1.0, |b| b.damage_mult() * b.berserk_damage_mult(hp_frac));
        let rate_mult = actor.fire_rate_multiplier()
            * run_build.map_or(1.0, |b| b.attack_speed_mult() * b.berserk_rate_mult(hp_frac));
        let crit = actor.character.crit_bonus() + run_build.map_or(0.0, |b| b.bonus_crit_chance());
        let crit_dmg_mult = run_build.map_or(1.0, |b| b.crit_damage_mult());
        let blast_rad_mult = run_build.map_or(1.0, |b| b.blast_radius_mult());
        let blast_dmg_mult = run_build.map_or(1.0, |b| b.blast_damage_mult());
        let run_vamp = run_build.map_or(0.0, |b| b.lifesteal_on_kill());

        // Werewolf / Beast Mode: claws-only savage melee swipe; no guns or ammo usage until Beast Mode ends.
        if actor.is_raging() {
            if actor.beast_claw_cooldown <= 0.0 {
                actor.beast_claw_cooldown = (0.24 / rate_mult).clamp(0.11, 0.35);
                actor.beast_claw_combo_side ^= 1;
                actor.anim_clip = "Attack";
                actor.anim_time = 0.0;
                let is_crit = rng.gen::<f32>() < crit.clamp(0.0, 0.95);
                let c_mult = if is_crit { 1.75 * crit_dmg_mult } else { 1.0 };
                let cleave = MeleeCleave {
                    origin: actor.position + Vec3::Y * (0.65 * scale),
                    direction: aim_dir,
                    range: 2.75 * scale * blast_rad_mult,
                    blade_half_width: 1.40 * scale * blast_rad_mult,
                    cos_half_angle: 0.25,
                    damage: 38.0 * dmg_mult * c_mult,
                    knockback: 8.5,
                    is_crit,
                    lifesteal_on_kill: 3.0 + run_vamp,
                };
                resolve_melee_cleave(&cleave, zombies, bosses, barrels, actor, combat_out);

                let right = Vec3::new(aim_dir.z, 0.0, -aim_dir.x);
                let swipe_sign = if actor.beast_claw_combo_side == 0 { 1.0 } else { -1.0 };
                for step in [-0.75_f32, 0.0, 0.75] {
                    let slash_pos = actor.position
                        + Vec3::Y * (0.78 * scale)
                        + aim_dir * (1.35 * scale)
                        + right * (step * swipe_sign * 0.85 * scale);
                    pending_vfx.push(VfxEvent::HitSpark { pos: slash_pos });
                }
                pending_audio.push(AudioTrigger::WeaponFire(WeaponId::Sabre));
                *screen_shake_trauma = (*screen_shake_trauma + 0.06).min(1.0);
            }
            return;
        }

        let reload_mult = run_build.map_or(1.0, |b| b.reload_time_mult())
            / actor.character.reload_speed_mult();
        let need_auto_reload = {
            let slot = weapons.active_slot();
            !slot.effective_stats().is_melee && !slot.is_reloading() && slot.mag_ammo == 0
        };
        if need_auto_reload && weapons.start_reload_with_mult(reload_mult) {
            pending_audio.push(AudioTrigger::Reload);
        }
        let active_id = weapons.active_weapon();
        let is_melee = weapons.active_slot().effective_stats().is_melee;
        let muzzle = if is_melee {
            actor.position + Vec3::Y * (0.52 * scale)
        } else {
            actor.position + Vec3::Y * 1.05 + aim_dir * 0.75
        };
        let proj_spd_mult = run_build.map_or(1.0, |b| b.projectile_speed_mult())
            * actor.character.projectile_speed_mult();
        let bonus_pellets = run_build.map_or(0, |b| b.bonus_projectiles());
        let run_rank = run_build.map_or(1, |b| b.weapon_run_level(active_id));
        let evolved = run_build.is_some_and(|b| b.is_evolved(active_id));
        let dual_wield =
            evolved || weapons.active_slot().level >= 5 || actor.dual_wield_timer > 0.0;

        if let Some(fire_res) = weapons.try_fire_with_dual_wield(
            muzzle,
            aim_dir,
            dmg_mult,
            rate_mult,
            proj_spd_mult,
            bonus_pellets,
            crit,
            run_rank,
            evolved,
            dual_wield,
            rng,
        ) {
            pending_audio.push(fire_res.audio);
            pending_vfx.extend(fire_res.vfx);
            *screen_shake_trauma = (*screen_shake_trauma + fire_res.trauma).min(1.0);

            if actor.has_infinite_ammo_buff() && !is_melee {
                let slot = weapons.active_slot_mut();
                slot.mag_ammo = (slot.mag_ammo + 1).min(slot.max_mag);
            }

            let base_chill: f32 = if matches!(
                actor.character,
                CharacterId::EmperorPenguin | CharacterId::MiniPenguin
            ) {
                2.0
            } else {
                0.0
            };
            let chill_duration: f32 = base_chill.max(run_build.map_or(0.0, |b| b.chill_duration()));
            let expl_mult = actor.character.explosion_radius_mult() * blast_rad_mult;
            let bonus_pierce = run_build.map_or(0, |b| b.bonus_pierce());

            for shot in fire_res.shots {
                let id = *next_entity_id;
                *next_entity_id = (*next_entity_id).wrapping_add(1).max(1);
                let ttl = (shot.range / shot.speed.max(1.0)).max(0.25);
                let kind = if shot.is_sheep {
                    ProjectileKind::Sheep
                } else if active_id == WeaponId::BombToss {
                    ProjectileKind::Bomb
                } else if shot.is_grenade {
                    ProjectileKind::Grenade
                } else {
                    ProjectileKind::Bullet
                };
                let vel = if shot.is_grenade && !shot.is_sheep {
                    Vec3::new(shot.direction.x * shot.speed, 5.2, shot.direction.z * shot.speed)
                } else {
                    shot.direction * shot.speed
                };
                let extra_crit_dmg = if shot.is_crit { crit_dmg_mult } else { 1.0 };
                let extra_blast_dmg = if shot.is_grenade || shot.is_sheep { blast_dmg_mult } else { 1.0 };
                projectiles.push(Projectile {
                    id,
                    owner: ProjectileOwner::Player,
                    kind,
                    pos: shot.origin,
                    prev_pos: shot.origin,
                    vel,
                    radius: if shot.is_sheep {
                        0.30
                    } else if shot.is_grenade {
                        0.25
                    } else {
                        0.14
                    },
                    damage: shot.damage * extra_crit_dmg * extra_blast_dmg,
                    knockback: shot.knockback,
                    is_crit: shot.is_crit,
                    is_explosive: shot.is_grenade || shot.is_sheep,
                    explosion_radius: shot.explosion_radius * expl_mult,
                    pierce_remaining: shot.pierce_remaining.saturating_add(bonus_pierce),
                    cluster_bomblets: shot.cluster_bomblets,
                    ttl,
                    color: shot.color,
                    gravity: if shot.is_grenade && !shot.is_sheep { 14.5 } else { 0.0 },
                    chill_duration: chill_duration.max(shot.chill_duration),
                    chill_slow_mult: 0.70,
                    alive: true,
                });
            }

            if let Some(mut cleave) = fire_res.melee {
                cleave.range *= scale * blast_rad_mult;
                cleave.blade_half_width *= scale * blast_rad_mult;
                if cleave.is_crit {
                    cleave.damage *= crit_dmg_mult;
                }
                resolve_melee_cleave(&cleave, zombies, bosses, barrels, actor, combat_out);
            }
        }
    }

    /// Triggers the selected hero's `[F]` Signature Active Skill when off cooldown.
    pub fn activate_hero_ability(&mut self, combat_out: &mut CombatStepOutput) -> bool {
        if !self.player.is_standing() || self.player.ability_cooldown > 0.0 {
            return false;
        }
        let ch = self.player.character;
        let p_pos = self.player.position;
        let dmg_mult = self.player.damage_multiplier() * self.run_build.damage_mult();
        let color = ch.ability_color();

        self.player.ability_cooldown = ch.ability_cooldown() * self.run_build.cooldown_mult();
        self.player.anim_clip = "Special";
        self.player.anim_time = 0.0;
        self.screen_shake_trauma = (self.screen_shake_trauma + 0.35).min(1.0);

        let aoe_damage = |sim_zombies: &mut [ZombieEntity],
                          sim_bosses: &mut [BossEntity],
                          origin: Vec3,
                          radius: f32,
                          dmg: f32,
                          kb: f32,
                          crit: bool,
                          slow: Option<(f32, f32)>,
                          out: &mut CombatStepOutput|
         -> f32 {
            let mut total_dealt = 0.0;
            let o_xz = Vec2::new(origin.x, origin.z);
            for (zi, z) in sim_zombies.iter_mut().enumerate() {
                if !z.is_alive() {
                    continue;
                }
                let hit_r = radius + z.radius;
                if Vec2::new(z.pos.x, z.pos.z).distance_squared(o_xz) <= hit_r * hit_r {
                    let kb_dir = (z.pos - origin).normalize_or_zero();
                    let (dealt, killed) = z.apply_damage(dmg, kb_dir, kb, crit, false);
                    total_dealt += dealt;
                    if let Some((dur, mult)) = slow {
                        if !killed {
                            z.apply_slow(dur, mult);
                        }
                    }
                    out.vfx.push(VfxEvent::BloodBurst {
                        pos: z.pos + Vec3::Y * 0.85,
                        count: if killed { 12 } else { 5 },
                        scale: z.kind.scale(),
                    });
                    if killed {
                        out.audio.push(AudioTrigger::ZombieDeath(z.pos));
                        out.vfx.push(VfxEvent::BloodDecal {
                            pos: z.pos,
                            scale: z.kind.scale(),
                        });
                        out.kills.push(KillRecord {
                            pos: z.pos,
                            zombie_index: Some(zi),
                            boss_index: None,
                        });
                    }
                }
            }
            for (bi, b) in sim_bosses.iter_mut().enumerate() {
                if !b.is_alive() {
                    continue;
                }
                let hit_r = radius + b.radius;
                if Vec2::new(b.pos.x, b.pos.z).distance_squared(o_xz) <= hit_r * hit_r {
                    let kb_dir = (b.pos - origin).normalize_or_zero();
                    let (dealt, killed, enrage) = b.apply_damage(dmg * 0.85, kb_dir, kb);
                    total_dealt += dealt;
                    if let Some((dur, mult)) = slow {
                        if !killed {
                            b.apply_slow(dur, mult);
                        }
                    }
                    if enrage {
                        out.audio.push(AudioTrigger::BossRoar(b.pos));
                    }
                    if killed {
                        out.audio.push(AudioTrigger::BossRoar(b.pos));
                        out.kills.push(KillRecord {
                            pos: b.pos,
                            zombie_index: None,
                            boss_index: Some(bi),
                        });
                    }
                }
            }
            total_dealt
        };

        let burst_radius = match ch {
            CharacterId::JohnHero => {
                self.player.ability_active_timer = 4.5;
                let slot = self.weapons.active_slot_mut();
                slot.mag_ammo = slot.max_mag;
                self.pending_audio.push(AudioTrigger::RageActivate);
                4.0
            }
            CharacterId::JennyHunter => {
                let aim = self.player.aim_direction();
                let base_yaw = aim.x.atan2(aim.z);
                let muzzle = p_pos + Vec3::Y * 1.0;
                for k in -4_i32..=4_i32 {
                    let ang = base_yaw + (k as f32) * 0.21;
                    let dir = Vec3::new(ang.sin(), 0.0, ang.cos());
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Bullet,
                        pos: muzzle + dir * 0.55,
                        prev_pos: muzzle,
                        vel: dir * 32.0,
                        radius: 0.18,
                        damage: 42.0 * dmg_mult,
                        knockback: 4.5,
                        is_crit: true,
                        is_explosive: false,
                        explosion_radius: 0.0,
                        pierce_remaining: 2,
                        cluster_bomblets: 0,
                        ttl: 0.85,
                        color,
                        gravity: 0.0,
                        chill_duration: 0.0,
                        chill_slow_mult: 1.0,
                        alive: true,
                    });
                }
                self.pending_audio.push(AudioTrigger::WeaponFire(WeaponId::Shotgun));
                4.5
            }
            CharacterId::RangerWarden => {
                self.player.max_armor = self.player.max_armor.max(45.0);
                self.player.armor = (self.player.armor + 45.0).min(self.player.max_armor);
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 6.5, 35.0 * dmg_mult, 9.5, false, None, combat_out);
                self.pending_audio.push(AudioTrigger::Explosion(p_pos));
                6.5
            }
            CharacterId::NinjaShadow => {
                self.player.invuln_timer = self.player.invuln_timer.max(0.75);
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 5.5, 95.0 * dmg_mult, 6.5, true, None, combat_out);
                self.pending_audio.push(AudioTrigger::RageActivate);
                5.5
            }
            CharacterId::KnightPaladin => {
                self.player.heal(20.0);
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 7.5, 65.0 * dmg_mult, 11.5, false, Some((1.5, 0.5)), combat_out);
                self.pending_audio.push(AudioTrigger::Explosion(p_pos));
                7.5
            }
            CharacterId::SantaClaus => {
                for i in 0..5 {
                    let ang = (i as f32) * std::f32::consts::TAU / 5.0 + 0.25;
                    let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
                    let origin = p_pos + Vec3::Y * 1.1;
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Grenade,
                        pos: origin,
                        prev_pos: origin,
                        vel: Vec3::new(dir.x * 9.0, 5.6, dir.z * 9.0),
                        radius: 0.26,
                        damage: 95.0 * dmg_mult,
                        knockback: 8.0,
                        is_crit: false,
                        is_explosive: true,
                        explosion_radius: 3.8 * ch.explosion_radius_mult(),
                        pierce_remaining: 0,
                        cluster_bomblets: 0,
                        ttl: 0.85,
                        color,
                        gravity: 14.5,
                        chill_duration: 0.0,
                        chill_slow_mult: 1.0,
                        alive: true,
                    });
                }
                self.pending_audio.push(AudioTrigger::WeaponFire(WeaponId::GrenadeLauncher));
                5.0
            }
            CharacterId::GangsterGore => {
                self.player.ability_active_timer = 4.0;
                let slot = self.weapons.active_slot_mut();
                slot.mag_ammo = slot.max_mag;
                self.pending_audio.push(AudioTrigger::RageActivate);
                4.2
            }
            CharacterId::ZombieGore => {
                let dealt = aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 6.5, 75.0 * dmg_mult, 6.0, false, None, combat_out);
                self.player.heal((dealt * 0.30).clamp(10.0, 60.0));
                self.pending_audio.push(AudioTrigger::MedkitPickup);
                6.5
            }
            CharacterId::ScarecrowHex => {
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 8.0, 45.0 * dmg_mult, 5.0, false, Some((4.0, 0.50)), combat_out);
                self.pending_audio.push(AudioTrigger::RageActivate);
                8.0
            }
            CharacterId::EmperorPenguin => {
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 8.5, 60.0 * dmg_mult, 5.5, false, Some((3.5, 0.30)), combat_out);
                self.pending_audio.push(AudioTrigger::HeroAbility);
                8.5
            }
            CharacterId::Grandpa | CharacterId::EasterBunny => {
                let count = 6;
                for i in 0..count {
                    let ang = (i as f32) * std::f32::consts::TAU / (count as f32) + 0.15;
                    let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
                    let origin = p_pos + Vec3::Y * 1.1;
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Grenade,
                        pos: origin,
                        prev_pos: origin,
                        vel: Vec3::new(dir.x * 10.0, 5.4, dir.z * 10.0),
                        radius: 0.26,
                        damage: 90.0 * dmg_mult,
                        knockback: 8.5,
                        is_crit: false,
                        is_explosive: true,
                        explosion_radius: 4.0 * ch.explosion_radius_mult(),
                        pierce_remaining: 0,
                        cluster_bomblets: 0,
                        ttl: 0.90,
                        color,
                        gravity: 14.5,
                        chill_duration: 0.0,
                        chill_slow_mult: 1.0,
                        alive: true,
                    });
                }
                self.pending_audio.push(AudioTrigger::WeaponFire(WeaponId::GrenadeLauncher));
                5.5
            }
            CharacterId::Grandma | CharacterId::FriendlyFurry => {
                self.player.heal(if ch == CharacterId::Grandma { 25.0 } else { 30.0 });
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 7.0, 70.0 * dmg_mult, 12.0, false, None, combat_out);
                self.pending_audio.push(AudioTrigger::HeroAbility);
                7.0
            }
            CharacterId::JerryGore => {
                let aim = self.player.aim_direction();
                let base_yaw = aim.x.atan2(aim.z);
                let muzzle = p_pos + Vec3::Y * 1.0;
                for k in -5_i32..=5_i32 {
                    let ang = base_yaw + (k as f32) * 0.14;
                    let dir = Vec3::new(ang.sin(), 0.0, ang.cos());
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Bullet,
                        pos: muzzle + dir * 0.55,
                        prev_pos: muzzle,
                        vel: dir * 34.0,
                        radius: 0.16,
                        damage: 34.0 * dmg_mult,
                        knockback: 6.5,
                        is_crit: true,
                        is_explosive: false,
                        explosion_radius: 0.0,
                        pierce_remaining: 1,
                        cluster_bomblets: 0,
                        ttl: 0.65,
                        color,
                        gravity: 0.0,
                        chill_duration: 0.0,
                        chill_slow_mult: 1.0,
                        alive: true,
                    });
                }
                self.pending_audio.push(AudioTrigger::WeaponFire(WeaponId::Shotgun));
                5.0
            }
            CharacterId::KidGore => {
                self.player.invuln_timer = self.player.invuln_timer.max(1.0);
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 5.2, 82.0 * dmg_mult, 8.0, true, None, combat_out);
                self.pending_audio.push(AudioTrigger::HeroAbility);
                5.2
            }
            CharacterId::HookChamp => {
                let slot = self.weapons.active_slot_mut();
                slot.mag_ammo = slot.max_mag;
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 7.0, 62.0 * dmg_mult, -7.0, false, Some((2.0, 0.5)), combat_out);
                self.pending_audio.push(AudioTrigger::HeroAbility);
                7.0
            }
            CharacterId::SenseiEvan => {
                let aim = self.player.aim_direction();
                let base_yaw = aim.x.atan2(aim.z);
                let muzzle = p_pos + Vec3::Y * 1.0;
                for k in -3_i32..=3_i32 {
                    let ang = base_yaw + (k as f32) * 0.16;
                    let dir = Vec3::new(ang.sin(), 0.0, ang.cos());
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Bullet,
                        pos: muzzle + dir * 0.55,
                        prev_pos: muzzle,
                        vel: dir * 42.0,
                        radius: 0.18,
                        damage: 55.0 * dmg_mult,
                        knockback: 4.0,
                        is_crit: true,
                        is_explosive: false,
                        explosion_radius: 0.0,
                        pierce_remaining: 3,
                        cluster_bomblets: 0,
                        ttl: 0.90,
                        color,
                        gravity: 0.0,
                        chill_duration: 0.0,
                        chill_slow_mult: 1.0,
                        alive: true,
                    });
                }
                self.pending_audio.push(AudioTrigger::HeroAbility);
                4.5
            }
            CharacterId::EnviroBear => {
                self.player.max_armor = self.player.max_armor.max(50.0);
                self.player.armor = (self.player.armor + 50.0).min(self.player.max_armor);
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 8.0, 88.0 * dmg_mult, 12.5, false, None, combat_out);
                self.pending_audio.push(AudioTrigger::ExtraSfx("sfx_beast_roar"));
                8.0
            }
            CharacterId::FlyLord => {
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 8.0, 52.0 * dmg_mult, 6.0, false, Some((3.5, 0.40)), combat_out);
                self.pending_audio.push(AudioTrigger::HeroAbility);
                8.0
            }
            CharacterId::UndeadJenny => {
                let aim = self.player.aim_direction();
                let base_yaw = aim.x.atan2(aim.z);
                let muzzle = p_pos + Vec3::Y * 1.0;
                for k in -3_i32..=3_i32 {
                    let ang = base_yaw + (k as f32) * 0.19;
                    let dir = Vec3::new(ang.sin(), 0.0, ang.cos());
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Bullet,
                        pos: muzzle + dir * 0.55,
                        prev_pos: muzzle,
                        vel: dir * 35.0,
                        radius: 0.18,
                        damage: 46.0 * dmg_mult,
                        knockback: 4.5,
                        is_crit: true,
                        is_explosive: false,
                        explosion_radius: 0.0,
                        pierce_remaining: 2,
                        cluster_bomblets: 0,
                        ttl: 0.85,
                        color,
                        gravity: 0.0,
                        chill_duration: 0.0,
                        chill_slow_mult: 1.0,
                        alive: true,
                    });
                }
                self.player.heal(16.0);
                self.pending_audio.push(AudioTrigger::HeroAbility);
                5.0
            }
            CharacterId::Zombieville => {
                self.player.heal(22.0);
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 7.2, 74.0 * dmg_mult, 7.0, false, Some((2.5, 0.60)), combat_out);
                self.pending_audio.push(AudioTrigger::MedkitPickup);
                7.2
            }
            CharacterId::WhiteGangsterGore | CharacterId::EvanHsu => {
                self.player.ability_active_timer = if ch == CharacterId::WhiteGangsterGore { 5.0 } else { 4.5 };
                let slot = self.weapons.active_slot_mut();
                slot.mag_ammo = slot.max_mag;
                self.pending_audio.push(AudioTrigger::HeroAbility);
                4.5
            }
            CharacterId::XmasGore => {
                self.player.max_armor = self.player.max_armor.max(25.0);
                self.player.armor = (self.player.armor + 15.0).min(self.player.max_armor);
                for i in 0..4 {
                    let ang = (i as f32) * std::f32::consts::TAU / 4.0 + 0.4;
                    let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
                    let origin = p_pos + Vec3::Y * 1.1;
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        owner: ProjectileOwner::Player,
                        kind: ProjectileKind::Grenade,
                        pos: origin,
                        prev_pos: origin,
                        vel: Vec3::new(dir.x * 8.5, 5.4, dir.z * 8.5),
                        radius: 0.25,
                        damage: 98.0 * dmg_mult,
                        knockback: 8.5,
                        is_crit: false,
                        is_explosive: true,
                        explosion_radius: 4.0 * ch.explosion_radius_mult(),
                        pierce_remaining: 0,
                        cluster_bomblets: 0,
                        ttl: 0.85,
                        color,
                        gravity: 14.5,
                        chill_duration: 0.0,
                        chill_slow_mult: 1.0,
                        alive: true,
                    });
                }
                self.pending_audio.push(AudioTrigger::WeaponFire(WeaponId::GrenadeLauncher));
                5.5
            }
            CharacterId::MiniPenguin => {
                self.player.invuln_timer = self.player.invuln_timer.max(0.85);
                aoe_damage(&mut self.zombies, &mut self.bosses, p_pos, 7.5, 55.0 * dmg_mult, 6.0, false, Some((3.5, 0.25)), combat_out);
                self.pending_audio.push(AudioTrigger::ExtraSfx("sfx_penguin_chirp"));
                7.5
            }
        };

        self.pending_vfx.push(VfxEvent::HeroAbility {
            pos: p_pos,
            radius: burst_radius,
            color,
        });
        true
    }

    fn resolve_coop_revives(&mut self, dt: f32) {
        let mut saviors: Vec<(Vec3, bool)> = Vec::with_capacity(4);
        saviors.push((
            self.player.position,
            self.player.is_standing() && self.local_revive_held,
        ));
        for peer in &self.coop_peers {
            saviors.push((
                peer.player.position,
                peer.connected && peer.player.is_standing() && peer.last_input.revive_held,
            ));
        }

        // Check Peer 0 downed revive by peers 1..=3
        if self.player.is_downed() {
            let being_revived = saviors.iter().enumerate().any(|(si, &(s_pos, held))| {
                si != 0
                    && held
                    && Vec2::new(s_pos.x - self.player.position.x, s_pos.z - self.player.position.z)
                        .length()
                        <= REVIVE_RADIUS
            });
            if being_revived {
                self.player.revive_progress += dt / REVIVE_DURATION_SECS;
                if self.player.revive_progress >= 1.0 {
                    self.player.revive();
                    self.pending_audio.push(AudioTrigger::MedkitPickup);
                }
            } else {
                self.player.revive_progress = (self.player.revive_progress - dt * 0.4).max(0.0);
            }
        }

        // Check each connected peer downed revive
        for (pi, peer) in self.coop_peers.iter_mut().enumerate() {
            if !peer.connected || !peer.player.is_downed() {
                continue;
            }
            let savior_slot = pi + 1;
            let being_revived = saviors.iter().enumerate().any(|(si, &(s_pos, held))| {
                si != savior_slot
                    && held
                    && Vec2::new(s_pos.x - peer.player.position.x, s_pos.z - peer.player.position.z)
                        .length()
                        <= REVIVE_RADIUS
            });
            if being_revived {
                peer.player.revive_progress += dt / REVIVE_DURATION_SECS;
                if peer.player.revive_progress >= 1.0 {
                    peer.player.revive();
                    self.pending_audio.push(AudioTrigger::MedkitPickup);
                }
            } else {
                peer.player.revive_progress = (peer.player.revive_progress - dt * 0.4).max(0.0);
            }
        }
    }

    fn update_nearby_revive_prompt(&mut self) {
        self.nearby_revive_target = None;
        if !self.player.is_standing() {
            return;
        }
        let mut best_d = REVIVE_RADIUS;
        for peer in &self.coop_peers {
            if !peer.connected || !peer.player.is_downed() {
                continue;
            }
            let d = Vec2::new(
                peer.player.position.x - self.player.position.x,
                peer.player.position.z - self.player.position.z,
            )
            .length();
            if d <= best_d {
                best_d = d;
                self.nearby_revive_target =
                    Some((peer.peer_id, peer.name.clone(), peer.player.revive_progress));
            }
        }
    }

    /// Serializes the authoritative world state into a compact network snapshot for co-op clients.
    pub fn build_net_snapshot(&mut self, lobby_pings: &[(u8, u32)]) -> NetWorldSnapshot {
        let mut players = Vec::with_capacity(1 + self.coop_peers.len());
        players.push(player_to_net(
            0,
            &self.local_player_name,
            &self.player,
            &self.weapons,
            0,
        ));
        for peer in &self.coop_peers {
            if !peer.connected {
                continue;
            }
            let ping = lobby_pings
                .iter()
                .find(|&&(id, _)| id == peer.peer_id)
                .map(|&(_, ms)| ms)
                .unwrap_or(peer.ping_ms);
            players.push(player_to_net(
                peer.peer_id,
                &peer.name,
                &peer.player,
                &peer.weapons,
                ping,
            ));
        }

        let zombies = self
            .zombies
            .iter()
            .map(|z| NetZombieState {
                id: z.id,
                kind_idx: zombie_to_idx(z.kind),
                pos: z.pos.to_array(),
                yaw: z.yaw,
                hp: z.hp,
                max_hp: z.max_hp,
                dead: !z.is_alive(),
                death_timer: z.death_timer,
                hit_flash: z.hit_flash,
                anim_id: anim_to_id(z.anim_clip),
                anim_time: z.anim_time,
            })
            .collect();

        let bosses = self
            .bosses
            .iter()
            .map(|b| NetBossState {
                id: b.id,
                kind_idx: boss_to_idx(b.kind),
                pos: b.pos.to_array(),
                yaw: b.yaw,
                hp: b.hp,
                max_hp: b.max_hp,
                enraged: b.enraged,
                dead: !b.is_alive(),
                hit_flash: b.hit_flash,
                anim_id: anim_to_id(b.anim_clip),
                anim_time: b.anim_time,
            })
            .collect();

        let projectiles = self
            .projectiles
            .iter()
            .map(|p| NetProjectileState {
                id: p.id,
                owner_enemy: p.owner == ProjectileOwner::Enemy,
                is_grenade: p.kind == ProjectileKind::Grenade,
                kind_idx: match p.kind {
                    ProjectileKind::Bullet => 0,
                    ProjectileKind::Grenade => 1,
                    ProjectileKind::ToxicSpit => 2,
                    ProjectileKind::AcidOrb => 3,
                    ProjectileKind::Sheep => 4,
                    ProjectileKind::Bomb => 5,
                },
                pos: p.pos.to_array(),
                color: p.color,
            })
            .collect();

        let barrels = self
            .barrels
            .iter()
            .map(|b| NetBarrelState {
                id: b.id,
                pos: b.pos.to_array(),
                exploded: b.exploded,
            })
            .collect();

        let loots = self
            .loots
            .iter()
            .map(|l| NetLootState {
                id: l.id,
                kind_idx: match l.kind {
                    LootKind::Coin => 0,
                    LootKind::Medkit => 1,
                    LootKind::AmmoCrate => 2,
                    LootKind::Clover => 3,
                    LootKind::VictoryChest => 4,
                    LootKind::XpGem => 5,
                    LootKind::SoulBox => 6,
                    LootKind::MegaLoot => 7,
                },
                pos: l.pos.to_array(),
            })
            .collect();

        NetWorldSnapshot {
            tick: self.tick_index,
            mode: match self.game_mode {
                GameMode::Campaign | GameMode::Story => NetMode::Campaign,
                GameMode::Endless => NetMode::Endless,
            },
            biome_idx: biome_to_idx(self.mission.biome),
            mission_status: match self.mission.status {
                MissionStatus::InProgress => 0,
                MissionStatus::BossSpawned => 1,
                MissionStatus::ChestSpawned => 2,
                MissionStatus::Completed => 3,
                MissionStatus::Failed => 4,
            },
            current_wave: self.mission.current_wave,
            target_waves: self.mission.target_waves,
            current_kills: self.mission.current_kills,
            target_kills: self.mission.target_kills,
            score: self.mission.score,
            gold_earned: self.mission.gold_earned,
            screen_shake: self.screen_shake_trauma,
            players,
            zombies,
            bosses,
            projectiles,
            barrels,
            loots,
            vfx: std::mem::take(&mut self.net_vfx_outbox),
        }
    }

    /// Applies an authoritative host snapshot onto this client simulation.
    pub fn apply_net_snapshot(&mut self, snap: &NetWorldSnapshot, local_peer_id: u8) {
        self.tick_index = snap.tick;
        self.local_peer_id = local_peer_id;
        self.game_mode = match snap.mode {
            NetMode::Campaign => GameMode::Campaign,
            NetMode::Endless => GameMode::Endless,
        };
        if let Some(biome) = biome_from_idx(snap.biome_idx) {
            if self.scene_manager.active_scene.biome.id != biome {
                self.selected_biome = biome;
                self.scene_manager.load_biome(biome);
                self.rebuild_world_physics_and_barrels();
            }
        }

        self.mission.mode = self.game_mode;
        self.mission.current_wave = snap.current_wave;
        self.mission.target_waves = snap.target_waves;
        self.mission.current_kills = snap.current_kills;
        self.mission.target_kills = snap.target_kills;
        self.mission.score = snap.score;
        self.mission.gold_earned = snap.gold_earned;
        self.mission.status = match snap.mission_status {
            1 => MissionStatus::BossSpawned,
            2 => MissionStatus::ChestSpawned,
            3 => {
                self.screen = GameScreen::MissionVictory;
                MissionStatus::Completed
            }
            4 => {
                self.screen = GameScreen::GameOver;
                MissionStatus::Failed
            }
            _ => MissionStatus::InProgress,
        };
        self.wave_director.wave_number = snap.current_wave;
        self.screen_shake_trauma = self.screen_shake_trauma.max(snap.screen_shake);

        let mut next_peers = Vec::with_capacity(4);
        for np in &snap.players {
            if np.peer_id == local_peer_id {
                apply_net_to_player(np, &mut self.player, &mut self.weapons, true);
                self.selected_character = self.player.character;
                self.selected_weapon = self.weapons.active_weapon();
            } else {
                let ch = character_from_idx(np.hero_idx).unwrap_or(CharacterId::JohnHero);
                let mut ps = PlayerState::new(ch, 0.0, 0.0, 0.0);
                let mut inv = WeaponInventory::from_progression(&WeaponId::all(), &[1; WeaponId::COUNT]);
                apply_net_to_player(np, &mut ps, &mut inv, false);
                next_peers.push(CoopPeer {
                    peer_id: np.peer_id,
                    name: np.name.clone(),
                    player: ps,
                    weapons: inv,
                    last_input: NetPlayerInput::default(),
                    connected: true,
                    ping_ms: np.ping_ms,
                });
            }
        }
        self.coop_peers = next_peers;

        self.zombies = snap
            .zombies
            .iter()
            .map(|nz| {
                let kind = zombie_from_idx(nz.kind_idx);
                let mut z = ZombieEntity::new(nz.id, kind, Vec3::from(nz.pos), 1.0, 1.0, 1.0);
                z.yaw = nz.yaw;
                z.hp = nz.hp;
                z.max_hp = nz.max_hp;
                z.death_timer = nz.death_timer;
                z.hit_flash = nz.hit_flash;
                z.anim_clip = id_to_anim(nz.anim_id);
                z.anim_time = nz.anim_time;
                if nz.dead || nz.hp <= 0.0 {
                    z.state = ZombieAiState::Dead;
                }
                z
            })
            .collect();

        self.bosses = snap
            .bosses
            .iter()
            .map(|nb| {
                let kind = boss_from_idx(nb.kind_idx);
                let mut b = BossEntity::new(nb.id, kind, Vec3::from(nb.pos), 1.0);
                b.yaw = nb.yaw;
                b.hp = nb.hp;
                b.max_hp = nb.max_hp;
                b.enraged = nb.enraged;
                b.hit_flash = nb.hit_flash;
                b.anim_clip = id_to_anim(nb.anim_id);
                b.anim_time = nb.anim_time;
                if nb.dead || nb.hp <= 0.0 {
                    b.state = crate::bosses::BossState::Dead;
                }
                b
            })
            .collect();

        self.projectiles = snap
            .projectiles
            .iter()
            .map(|np| Projectile {
                id: np.id,
                owner: if np.owner_enemy {
                    ProjectileOwner::Enemy
                } else {
                    ProjectileOwner::Player
                },
                kind: match np.kind_idx {
                    1 => ProjectileKind::Grenade,
                    2 => ProjectileKind::ToxicSpit,
                    3 => ProjectileKind::AcidOrb,
                    4 => ProjectileKind::Sheep,
                    5 => ProjectileKind::Bomb,
                    _ => ProjectileKind::Bullet,
                },
                pos: Vec3::from(np.pos),
                prev_pos: Vec3::from(np.pos),
                vel: Vec3::ZERO,
                radius: if np.is_grenade { 0.25 } else { 0.14 },
                damage: 0.0,
                knockback: 0.0,
                is_crit: false,
                is_explosive: np.is_grenade,
                explosion_radius: 0.0,
                pierce_remaining: 0,
                cluster_bomblets: 0,
                ttl: 1.0,
                color: np.color,
                gravity: 0.0,
                chill_duration: 0.0,
                chill_slow_mult: 1.0,
                alive: true,
            })
            .collect();

        for nb in &snap.barrels {
            if let Some(local_b) = self.barrels.iter_mut().find(|b| b.id == nb.id) {
                local_b.exploded = nb.exploded;
                local_b.pos = Vec3::from(nb.pos);
            }
        }
        self.barrels.retain(|b| !b.exploded);

        self.loots = snap
            .loots
            .iter()
            .map(|nl| {
                let kind = match nl.kind_idx {
                    1 => LootKind::Medkit,
                    2 => LootKind::AmmoCrate,
                    3 => LootKind::Clover,
                    4 => LootKind::VictoryChest,
                    5 => LootKind::XpGem,
                    6 => LootKind::SoulBox,
                    7 => LootKind::MegaLoot,
                    _ => LootKind::Coin,
                };
                LootEntity::new(nl.id, kind, Vec3::from(nl.pos), 5)
            })
            .collect();

        for hint in &snap.vfx {
            match *hint {
                NetVfxHint::MuzzleFlash { pos, dir, color } => {
                    self.pending_vfx.push(VfxEvent::MuzzleFlash {
                        pos: Vec3::from(pos),
                        dir: Vec3::from(dir),
                        color,
                    });
                }
                NetVfxHint::Explosion { pos, radius } => {
                    self.pending_vfx.push(VfxEvent::Explosion {
                        pos: Vec3::from(pos),
                        radius,
                    });
                    self.pending_audio.push(AudioTrigger::Explosion(Vec3::from(pos)));
                }
                NetVfxHint::BloodBurst { pos, count, scale } => {
                    self.pending_vfx.push(VfxEvent::BloodBurst {
                        pos: Vec3::from(pos),
                        count: u32::from(count),
                        scale,
                    });
                }
                NetVfxHint::BloodDecal { pos, scale } => {
                    self.pending_vfx.push(VfxEvent::BloodDecal {
                        pos: Vec3::from(pos),
                        scale,
                    });
                }
                NetVfxHint::HitSpark { pos } => {
                    self.pending_vfx.push(VfxEvent::HitSpark {
                        pos: Vec3::from(pos),
                    });
                }
                NetVfxHint::PlayerHit => self.pending_audio.push(AudioTrigger::PlayerHit),
                NetVfxHint::BossRoar => self.pending_audio.push(AudioTrigger::BossRoar(Vec3::ZERO)),
                NetVfxHint::Pickup => self.pending_audio.push(AudioTrigger::CoinPickup),
            }
        }
        self.update_nearby_revive_prompt();
    }
}

fn player_to_net(
    peer_id: u8,
    name: &str,
    p: &PlayerState,
    weapons: &WeaponInventory,
    ping_ms: u32,
) -> NetPlayerState {
    let slot = weapons.active_slot();
    NetPlayerState {
        peer_id,
        name: name.to_string(),
        hero_idx: character_to_idx(p.character),
        weapon_idx: slot.id.index() as u8,
        pos: p.position.to_array(),
        yaw: p.yaw,
        hp: p.hp,
        max_hp: p.max_hp,
        armor: p.armor,
        clovers: p.clovers,
        raging: p.is_raging(),
        downed: p.is_downed(),
        downed_timer: p.downed_timer,
        revive_progress: p.revive_progress,
        dead: !p.is_alive(),
        mag_ammo: slot.mag_ammo,
        reserve_ammo: slot.reserve_ammo,
        anim_id: anim_to_id(p.anim_clip),
        anim_time: p.anim_time,
        hit_flash: p.hit_flash,
        ping_ms,
    }
}

fn apply_net_to_player(
    np: &NetPlayerState,
    p: &mut PlayerState,
    weapons: &mut WeaponInventory,
    smooth_pos: bool,
) {
    if let Some(ch) = character_from_idx(np.hero_idx) {
        p.character = ch;
    }
    let server_pos = Vec3::from(np.pos);
    if smooth_pos && p.is_standing() && !np.downed && !np.dead {
        let d = p.position.distance(server_pos);
        p.position = if d > 1.8 {
            server_pos
        } else {
            p.position.lerp(server_pos, 0.35)
        };
    } else {
        p.position = server_pos;
        p.yaw = np.yaw;
    }
    p.hp = np.hp;
    p.max_hp = np.max_hp;
    p.armor = np.armor;
    p.clovers = np.clovers;
    p.rage_active_timer = if np.raging { 1.0 } else { 0.0 };
    p.downed = np.downed;
    p.downed_timer = np.downed_timer;
    p.revive_progress = np.revive_progress;
    p.hit_flash = np.hit_flash;
    if np.dead {
        p.death_elapsed = p.death_elapsed.max(np.anim_time);
    } else {
        p.death_elapsed = 0.0;
    }
    if !smooth_pos || np.downed || np.dead {
        p.anim_clip = id_to_anim(np.anim_id);
        p.anim_time = np.anim_time;
    }
    weapons.switch_to(np.weapon_idx as usize);
    weapons.active_slot_mut().mag_ammo = np.mag_ammo;
    weapons.active_slot_mut().reserve_ammo = np.reserve_ammo;
}

fn vfx_to_hint(ev: &VfxEvent) -> Option<NetVfxHint> {
    match *ev {
        VfxEvent::MuzzleFlash { pos, dir, color } => Some(NetVfxHint::MuzzleFlash {
            pos: pos.to_array(),
            dir: dir.to_array(),
            color,
        }),
        VfxEvent::Explosion { pos, radius } => Some(NetVfxHint::Explosion {
            pos: pos.to_array(),
            radius,
        }),
        VfxEvent::BloodBurst { pos, count, scale } => Some(NetVfxHint::BloodBurst {
            pos: pos.to_array(),
            count: count.min(255) as u8,
            scale,
        }),
        VfxEvent::BloodDecal { pos, scale } => Some(NetVfxHint::BloodDecal {
            pos: pos.to_array(),
            scale,
        }),
        VfxEvent::HitSpark { pos } => Some(NetVfxHint::HitSpark {
            pos: pos.to_array(),
        }),
        VfxEvent::BulletTracer { .. } | VfxEvent::HeroAbility { .. } | VfxEvent::MeatChunks { .. } => None,
    }
}

pub fn character_to_idx(ch: CharacterId) -> u8 {
    CharacterId::all().iter().position(|&c| c == ch).unwrap_or(0) as u8
}

pub fn character_from_idx(idx: u8) -> Option<CharacterId> {
    CharacterId::all().get(idx as usize).copied()
}

pub fn weapon_from_idx(idx: u8) -> Option<WeaponId> {
    WeaponId::from_index(idx as usize)
}

pub fn biome_to_idx(b: BiomeId) -> u8 {
    BiomeId::all().iter().position(|&x| x == b).unwrap_or(0) as u8
}

pub fn biome_from_idx(idx: u8) -> Option<BiomeId> {
    BiomeId::all().get(idx as usize).copied()
}

fn zombie_to_idx(kind: ZombieKind) -> u8 {
    ZombieKind::all().iter().position(|&k| k == kind).unwrap_or(0) as u8
}

fn zombie_from_idx(idx: u8) -> ZombieKind {
    ZombieKind::all().get(idx as usize).copied().unwrap_or(ZombieKind::Basic)
}

fn boss_to_idx(kind: BossKind) -> u8 {
    BossKind::all()
        .iter()
        .position(|&k| k == kind)
        .unwrap_or(0) as u8
}

fn boss_from_idx(idx: u8) -> BossKind {
    BossKind::all()
        .get(idx as usize)
        .copied()
        .unwrap_or(BossKind::LumberjackTitan)
}

fn anim_to_id(clip: &str) -> u8 {
    match clip {
        "Idle" => 0,
        "Walk" => 1,
        "Run" => 2,
        "Shoot" => 3,
        "Reload" => 4,
        "Attack" => 5,
        "Hit" => 6,
        "Death" => 7,
        "Special" => 8,
        _ => 0,
    }
}

fn id_to_anim(id: u8) -> &'static str {
    match id {
        1 => "Walk",
        2 => "Run",
        3 => "Shoot",
        4 => "Reload",
        5 => "Attack",
        6 => "Hit",
        7 => "Death",
        8 => "Special",
        _ => "Idle",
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

    #[test]
    fn coop_downed_and_revive_restores_teammate_and_prevents_premature_gameover() {
        let mut sim = GameSimulation::default();
        let lobby = NetLobbyState {
            biome_idx: 0,
            mode: NetMode::Campaign,
            players: vec![
                engine_net::NetLobbyPlayer {
                    peer_id: 0,
                    name: "Host".into(),
                    hero_idx: 0,
                    weapon_idx: 0,
                    ready: true,
                    connected: true,
                    ping_ms: 0,
                },
                engine_net::NetLobbyPlayer {
                    peer_id: 1,
                    name: "Buddy".into(),
                    hero_idx: 1,
                    weapon_idx: 0,
                    ready: true,
                    connected: true,
                    ping_ms: 12,
                },
            ],
            ..Default::default()
        };
        sim.start_coop_host_run(BiomeId::Forest, GameMode::Campaign, &lobby);
        assert_eq!(sim.coop_peers.len(), 1);

        // Fatal damage on Buddy while Host is standing should put Buddy into Downed (not GameOver).
        sim.coop_peers[0].player.position = Vec3::new(1.0, 0.0, 0.0);
        sim.coop_peers[0].player.armor = 0.0;
        sim.coop_peers[0].player.take_damage_with_coop(999.0, true);
        assert!(sim.coop_peers[0].player.is_downed());

        // Advance simulation: game should remain Playing (no premature GameOver).
        sim.local_revive_held = true;
        for _ in 0..60 {
            sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        }
        assert_eq!(sim.screen, GameScreen::Playing);
        assert!(
            !sim.coop_peers[0].player.is_downed() && sim.coop_peers[0].player.is_standing(),
            "Holding E near downed teammate for 3s should revive them"
        );
        assert!(sim.coop_peers[0].player.hp >= sim.coop_peers[0].player.max_hp * 0.45);
    }

    #[test]
    fn endless_mode_continues_past_boss_without_ending_mission() {
        let mut sim = GameSimulation::default();
        sim.start_new_run_with_mode(
            BiomeId::Forest,
            CharacterId::JohnHero,
            WeaponId::Shotgun,
            GameMode::Endless,
        );
        assert_eq!(sim.game_mode, GameMode::Endless);
        assert!(!sim.mission.on_boss_defeated(), "Endless boss kill should not spawn VictoryChest");
        assert_eq!(sim.screen, GameScreen::Playing);
    }

    #[test]
    fn xp_gem_collection_opens_levelup_and_choosing_evolution_transforms_weapon() {
        let mut sim = GameSimulation::default();
        sim.start_new_run(BiomeId::Forest, CharacterId::JohnHero, WeaponId::Shotgun);
        sim.run_build.weapon_run_levels[WeaponId::Shotgun.index()] = 3;
        sim.run_build.passives[RunPassiveKind::ProjectileCount.index()] = 1;
        sim.loots.push(LootEntity::new(
            777,
            LootKind::XpGem,
            sim.player.position + Vec3::new(0.2, 0.0, 0.0),
            90,
        ));

        sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        assert_eq!(sim.screen, GameScreen::LevelUp);
        assert_eq!(sim.run_build.level, 2);
        assert!(sim
            .run_build
            .active_choices
            .contains(&RunUpgradeChoice::EvolveWeapon(WeaponId::Shotgun)));

        assert!(sim.choose_level_up(0));
        assert_eq!(sim.screen, GameScreen::Playing);
        assert!(sim.run_build.is_evolved(WeaponId::Shotgun));
        assert_eq!(sim.challenge_tracker.evolved_count, 1);
    }

    #[test]
    fn player_cannot_escape_fence_bounds_in_any_biome() {
        for biome in BiomeId::all() {
            let mut sim = GameSimulation::default();
            sim.start_new_run(biome, CharacterId::JohnHero, WeaponId::Shotgun);
            let ext = sim.active_scene().biome.arena_half_extents;
            let r = sim.player().radius;

            // Check scatter props and spawn portals are strictly inside fence bounds
            for portal in &sim.active_scene().spawn_portals {
                assert!(
                    portal.x.abs() < ext.x && portal.z.abs() < ext.y,
                    "Portal {portal:?} escaped fence {ext:?} in {biome:?}"
                );
            }
            for prop in &sim.active_scene().props {
                assert!(
                    prop.position.x.abs() < ext.x && prop.position.z.abs() < ext.y,
                    "Prop escaped fence in {biome:?}"
                );
            }

            // Walk and dash aggressively against all 4 perimeter fence edges
            let dirs = [
                Vec2::new(0.0, -1.0),
                Vec2::new(0.0, 1.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(-1.0, 0.0),
            ];
            for dir in dirs {
                sim.player_mut().position = Vec3::ZERO;
                for i in 0..140 {
                    sim.step(0.05, dir, Vec3::ZERO, false, false, i % 30 == 0, false, None);
                    let pos = sim.player().position;
                    assert!(
                        pos.x.abs() <= ext.x - r + 1e-3 && pos.z.abs() <= ext.y - r + 1e-3,
                        "Player escaped fence in {biome:?}: pos={pos:?}, ext={ext:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn all_twentysix_heroes_instantiate_roundtrip_idx_and_activate_abilities() {
        let prog = ProgressionState::default();
        assert_eq!(CharacterId::all().len(), 26);
        assert!(prog.is_character_unlocked(CharacterId::JohnHero));
        assert!(prog.is_character_unlocked(CharacterId::NinjaShadow));
        assert!(prog.is_character_unlocked(CharacterId::SantaClaus));
        assert!(!prog.is_character_unlocked(CharacterId::EmperorPenguin));
        assert!(!prog.is_character_unlocked(CharacterId::EnviroBear));

        for (expected_idx, ch) in CharacterId::all().into_iter().enumerate() {
            assert_eq!(character_to_idx(ch) as usize, expected_idx);
            assert_eq!(character_from_idx(expected_idx as u8), Some(ch));
            assert!(ch.beast_mesh_id().ends_with("_beast"));

            let mut sim = GameSimulation::default();
            sim.start_new_run(BiomeId::Forest, ch, WeaponId::Pistol);
            sim.zombies.clear();
            sim.zombies.push(ZombieEntity::new(
                999,
                ZombieKind::Heavy,
                Vec3::new(0.0, 0.0, 3.0),
                1.0,
                1.0,
                1.0,
            ));

            // Trigger [F] Signature Ability
            sim.step_with_ability(0.05, Vec2::ZERO, Vec3::new(0.0, 0.0, 5.0), false, false, false, false, true, None);
            assert!(
                sim.player().ability_cooldown > 0.0,
                "{ch:?} should enter cooldown after [F] ability"
            );
            assert!(
                sim.pending_vfx.iter().any(|v| matches!(v, VfxEvent::HeroAbility { .. })),
                "{ch:?} should emit VfxEvent::HeroAbility"
            );

            // Second trigger while on cooldown should not reset cooldown
            let cd_after_first = sim.player().ability_cooldown;
            let mut dummy_out = CombatStepOutput::default();
            assert!(!sim.activate_hero_ability(&mut dummy_out));
            assert!((sim.player().ability_cooldown - cd_after_first).abs() < 1e-4);
        }
    }

    #[test]
    fn story_chapter_start_emits_only_cutscene_voice_without_gameplay_overlap() {
        let mut sim = GameSimulation::default();
        sim.start_story_chapter(0);

        // Chapter starts in Playing with a red `!` Intro zone safely away from the player.
        assert_eq!(sim.screen, GameScreen::Playing);
        let zone = sim
            .pending_cutscene_zone()
            .expect("Story chapter start must place an Intro trigger zone")
            .clone();
        assert_eq!(zone.beat, StoryBeat::Intro);
        assert!(
            Vec2::new(
                zone.pos.x - sim.player().position.x,
                zone.pos.z - sim.player().position.z
            )
            .length()
                >= 4.5
        );
        let _ = sim.drain_audio();

        // Walking into the red `!` zone opens the Intro cutscene with exclusive voice.
        sim.player_mut().position = zone.pos;
        sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        assert_eq!(sim.screen, GameScreen::Cutscene);
        assert!(sim.pending_cutscene_zone().is_none());

        let audio = sim.drain_audio();
        assert!(
            !audio.iter().any(|t| matches!(t, AudioTrigger::VoiceLine(_, _))),
            "Story intro must not emit overlapping gameplay VoiceLine: {audio:?}"
        );
        assert!(
            audio.iter().any(|t| matches!(t, AudioTrigger::CutsceneVoice("dlg_ch01_intro_01"))),
            "Story intro must emit exclusive CutsceneVoice: {audio:?}"
        );
    }

    #[test]
    fn story_boss_spawn_emits_only_cutscene_voice_without_overlap() {
        let mut sim = GameSimulation::default();
        sim.start_story_chapter(0);
        let intro_zone = sim.pending_cutscene_zone().unwrap().clone();
        sim.player_mut().position = intro_zone.pos;
        sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        assert_eq!(sim.screen, GameScreen::Cutscene);
        sim.skip_cutscene();
        assert_eq!(sim.screen, GameScreen::Playing);
        let _ = sim.drain_audio();

        // Advance wave_director timer to trigger boss wave in Story Mode -> spawns BossIntro zone.
        sim.wave_director.wave_number = sim.mission.target_waves;
        sim.wave_director.boss_spawned_for_wave = false;
        sim.wave_director.spawn_timer = 0.0;
        sim.wave_director.remaining_to_spawn = 0;
        sim.zombies.clear();
        sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);

        assert_eq!(sim.screen, GameScreen::Playing, "Boss wave should place a red zone instead of hijacking immediately");
        assert!(sim.bosses.is_empty(), "Boss must wait until player enters BossIntro zone");
        let boss_zone = sim
            .pending_cutscene_zone()
            .expect("Boss wave in Story Mode must spawn BossIntro trigger zone")
            .clone();
        assert_eq!(boss_zone.beat, StoryBeat::BossIntro);
        assert!(
            Vec2::new(
                boss_zone.pos.x - sim.player().position.x,
                boss_zone.pos.z - sim.player().position.z
            )
            .length()
                >= 4.5
        );

        // Entering the red `!` zone spawns the boss safely away and opens BossIntro cutscene.
        sim.player_mut().position = boss_zone.pos;
        sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);

        assert_eq!(sim.screen, GameScreen::Cutscene);
        assert_eq!(sim.bosses.len(), 1);
        assert!(
            Vec2::new(
                sim.bosses[0].pos.x - sim.player().position.x,
                sim.bosses[0].pos.z - sim.player().position.z
            )
            .length()
                >= 4.5,
            "Spawned boss must keep safe distance from player"
        );
        let audio = sim.drain_audio();
        assert!(
            !audio.iter().any(|t| matches!(t, AudioTrigger::VoiceLine(_, _) | AudioTrigger::BossRoar(_))),
            "Story boss cutscene must suppress overlapping BossRoar and VoiceLine: {audio:?}"
        );
        assert!(
            audio.iter().any(|t| matches!(t, AudioTrigger::CutsceneVoice("dlg_ch01_boss_01"))),
            "Story boss cutscene must emit exclusive CutsceneVoice: {audio:?}"
        );
    }

    #[test]
    fn story_boss_defeat_spawns_victory_zone_instead_of_abrupt_cutscene() {
        let mut sim = GameSimulation::default();
        sim.start_story_chapter(0);
        sim.pending_cutscene_zone = None;
        sim.weapons.switch_to_weapon(WeaponId::Shotgun);
        sim.player_mut().position = Vec3::ZERO;

        let mut boss = BossEntity::new(901, BossKind::LumberjackTitan, Vec3::new(0.0, 0.0, 3.0), 1.0);
        boss.hp = 10.0;
        sim.bosses.push(boss);
        sim.mission.on_boss_spawned();

        for _ in 0..8 {
            sim.step(0.03, Vec2::ZERO, Vec3::new(0.0, 0.0, 3.0), true, false, false, false, None);
            if sim.pending_cutscene_zone().is_some() {
                break;
            }
        }

        assert_eq!(sim.screen, GameScreen::Playing);
        let victory_zone = sim
            .pending_cutscene_zone()
            .expect("Defeating Story Mode boss must spawn a Victory trigger zone")
            .clone();
        assert_eq!(victory_zone.beat, StoryBeat::Victory);
        assert!(
            Vec2::new(
                victory_zone.pos.x - sim.player().position.x,
                victory_zone.pos.z - sim.player().position.z
            )
            .length()
                >= 4.5
        );

        sim.player_mut().position = victory_zone.pos;
        sim.step(0.05, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        assert_eq!(sim.screen, GameScreen::Cutscene);
        assert_eq!(
            sim.active_cutscene.as_ref().map(|c| c.beat),
            Some(StoryBeat::Victory)
        );
        assert!(sim.progression().completed_biomes.contains(&BiomeId::Forest));
        assert!(sim.progression().story_completed_chapters.contains(&BiomeId::Forest));
    }

    #[test]
    fn solo_fatal_damage_enters_gameover_clears_projectiles_and_collapses_hero() {
        let mut sim = GameSimulation::default();
        sim.start_new_run(BiomeId::Forest, CharacterId::JohnHero, WeaponId::Shotgun);
        sim.player.armor = 0.0;
        sim.player.invuln_timer = 0.0;

        // Fire a projectile so we verify GameOver clears mid-air projectiles.
        sim.step(0.016, Vec2::ZERO, Vec3::new(0.0, 0.0, 8.0), true, false, false, false, None);
        assert!(!sim.projectiles.is_empty());

        sim.player.take_damage(9999.0);
        sim.step(0.016, Vec2::ZERO, Vec3::Z, false, false, false, false, None);

        assert_eq!(sim.screen, GameScreen::GameOver);
        assert_eq!(sim.mission.status, MissionStatus::Failed);
        assert!(sim.player.is_dead());
        assert!(!sim.player.is_downed());
        assert_eq!(sim.player.anim_clip, "Death");
        assert!(sim.projectiles.is_empty(), "GameOver must clear frozen projectiles");

        let vfx = sim.drain_vfx();
        assert!(
            vfx.iter().any(|ev| matches!(ev, VfxEvent::BloodDecal { .. })),
            "GameOver must spawn blood pool decals under fallen hero"
        );

        sim.tick_game_over(0.8);
        assert!((sim.player.death_fall_progress() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn beast_mode_uses_claws_only_and_restores_previous_weapon() {
        let mut sim = GameSimulation::default();
        sim.start_new_run(BiomeId::Forest, CharacterId::JohnHero, WeaponId::Shotgun);
        assert_eq!(sim.weapons().active_weapon(), WeaponId::Shotgun);
        let initial_mag = sim.weapons().active_slot().mag_ammo;

        // Place a zombie directly in front of the player within claw range.
        sim.zombies.clear();
        let z = ZombieEntity::new(9901, ZombieKind::Basic, Vec3::new(0.0, 0.0, 1.8), 1.0, 1.0, 1.0);
        let start_hp = z.hp;
        sim.zombies.push(z);

        // Collect 3 clovers to trigger Beast Mode.
        assert!(!sim.player.collect_clover());
        assert!(!sim.player.collect_clover());
        // Step once with rage_pressed via clover on 3rd clover:
        sim.player.clovers = 3;
        sim.step(0.016, Vec2::ZERO, Vec3::new(0.0, 0.0, 5.0), true, false, false, true, Some(0));

        assert!(sim.player().is_raging(), "Beast Mode must activate");
        // Weapon switch to Pistol (slot 0) must be blocked during Beast Mode.
        assert_eq!(sim.weapons().active_weapon(), WeaponId::Shotgun);
        // Zero bullets must be spawned and zero ammo consumed in Beast Mode.
        assert!(sim.projectiles.is_empty(), "Beast Mode must use claws only, not guns");
        assert_eq!(sim.weapons().active_slot().mag_ammo, initial_mag);
        // Claw swipe must have damaged or killed the zombie in front.
        let damaged_or_dead = sim.zombies.is_empty() || sim.zombies[0].hp < start_hp;
        assert!(damaged_or_dead, "Beast Mode claws must hit enemies in front");

        // Advance past full Beast Mode duration (10s) and verify previous weapon (Shotgun) is restored.
        for _ in 0..110 {
            sim.step(0.1, Vec2::ZERO, Vec3::Z, false, false, false, false, None);
        }
        assert!(!sim.player().is_raging(), "Beast Mode must expire after duration");
        assert_eq!(
            sim.weapons().active_weapon(),
            WeaponId::Shotgun,
            "Previous weapon must be restored when Beast Mode ends"
        );
    }
}
