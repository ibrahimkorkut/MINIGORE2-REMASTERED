//! Zombie swarm entities, distance-tiered AI, `SpatialGrid` O(1) separation, and `WaveDirector`.

use crate::types::{AudioTrigger, BossKind, GameMode, VfxEvent, ZombieKind};
use engine_physics::SpatialGrid;
use engine_scene::BiomeId;
use glam::{Vec2, Vec3};
use rand::Rng;

/// Behavioral state of a zombie entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZombieAiState {
    Chasing,
    Attacking,
    Stagger,
    Dead,
}

/// Runtime state of a zombie enemy in the arena.
#[derive(Debug, Clone)]
pub struct ZombieEntity {
    pub id: u32,
    pub kind: ZombieKind,
    pub pos: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub state: ZombieAiState,
    pub attack_cooldown: f32,
    pub ranged_cooldown: f32,
    pub stagger_timer: f32,
    pub hit_flash: f32,
    pub anim_clip: &'static str,
    pub anim_time: f32,
    pub ai_tier_frame: u8,
    pub lunge_timer: f32,
    pub death_timer: f32,
    pub exploded: bool,
    pub speed_scale: f32,
    pub damage_scale: f32,
    pub slow_timer: f32,
    pub slow_mult: f32,
}

impl ZombieEntity {
    pub fn new(id: u32, kind: ZombieKind, pos: Vec3, hp_scale: f32, speed_scale: f32, damage_scale: f32) -> Self {
        let max_hp = kind.base_hp() * hp_scale.max(0.5);
        Self {
            id,
            kind,
            pos: Vec3::new(pos.x, 0.0, pos.z),
            yaw: 0.0,
            vel: Vec3::ZERO,
            hp: max_hp,
            max_hp,
            radius: kind.radius(),
            state: ZombieAiState::Chasing,
            attack_cooldown: 0.0,
            ranged_cooldown: 1.2 + ((id % 5) as f32) * 0.25,
            stagger_timer: 0.0,
            hit_flash: 0.0,
            anim_clip: "Walk",
            anim_time: (id as f32) * 0.17,
            ai_tier_frame: 0,
            lunge_timer: 0.0,
            death_timer: 0.0,
            exploded: false,
            speed_scale: speed_scale.max(0.5),
            damage_scale: damage_scale.max(0.5),
            slow_timer: 0.0,
            slow_mult: 1.0,
        }
    }

    /// Applies or refreshes a movement-speed chill/hex slow debuff on this zombie.
    #[inline]
    pub fn apply_slow(&mut self, duration: f32, speed_mult: f32) {
        if duration <= 0.0 {
            return;
        }
        let clamped_mult = speed_mult.clamp(0.20, 1.0);
        if self.slow_timer <= 0.0 || clamped_mult < self.slow_mult {
            self.slow_mult = clamped_mult;
        }
        self.slow_timer = self.slow_timer.max(duration);
    }

    #[inline]
    pub fn is_alive(&self) -> bool {
        self.state != ZombieAiState::Dead && self.hp > 0.0
    }

    /// Returns an orange emissive glow for `Explosive` zombies or icy blue tint when chilled/slowed.
    #[inline]
    pub fn emissive_tint(&self) -> [f32; 3] {
        if self.kind == ZombieKind::Explosive && self.is_alive() {
            [1.0, 0.42, 0.06]
        } else if self.slow_timer > 0.0 && self.is_alive() {
            [0.16, 0.56, 0.92]
        } else {
            [0.0, 0.0, 0.0]
        }
    }

    /// Applies damage, respecting `Armored` body-armor reduction unless `is_crit || is_explosive`.
    /// Returns `(actual_damage, killed_now)`.
    pub fn apply_damage(
        &mut self,
        raw_damage: f32,
        knockback_dir: Vec3,
        knockback_force: f32,
        is_crit: bool,
        is_explosive: bool,
    ) -> (f32, bool) {
        if !self.is_alive() || raw_damage <= 0.0 {
            return (0.0, false);
        }

        let armor_mult = if !is_crit && !is_explosive {
            match self.kind {
                ZombieKind::Armored => 0.55,
                ZombieKind::PorkGuard => 0.72,
                _ => 1.0,
            }
        } else {
            1.0
        };
        let actual = raw_damage * armor_mult;
        self.hp = (self.hp - actual).max(0.0);
        self.hit_flash = 0.16;

        let resist = self.kind.knockback_resist();
        let effective_kb = knockback_force * (1.0 - resist);
        if effective_kb > 0.25 {
            let dir = Vec3::new(knockback_dir.x, 0.0, knockback_dir.z).normalize_or_zero();
            self.vel += dir * effective_kb;
            if effective_kb > 2.8 {
                self.state = ZombieAiState::Stagger;
                self.stagger_timer = 0.18;
            }
        }

        if self.hp <= 0.0 {
            self.state = ZombieAiState::Dead;
            self.death_timer = 0.75;
            self.anim_clip = "Death";
            self.anim_time = 0.0;
            (actual, true)
        } else {
            (actual, false)
        }
    }
}

/// Projectile request emitted by a `Ranged` zombie.
#[derive(Debug, Clone, Copy)]
pub struct EnemySpitSpawn {
    pub origin: Vec3,
    pub direction: Vec3,
    pub damage: f32,
}

/// Explosion request emitted by an `Explosive` zombie.
#[derive(Debug, Clone, Copy)]
pub struct ZombieExplosion {
    pub pos: Vec3,
    pub radius: f32,
    pub damage: f32,
}

/// Aggregated outputs from a swarm update tick.
#[derive(Debug, Default)]
pub struct SwarmStepOutput {
    pub player_melee_damage: f32,
    pub per_player_melee_damage: Vec<f32>,
    pub spit_spawns: Vec<EnemySpitSpawn>,
    pub explosions: Vec<ZombieExplosion>,
    pub audio: Vec<AudioTrigger>,
    pub vfx: Vec<VfxEvent>,
}

/// Reusable scratch memory for zero-allocation O(1) spatial separation across 250+ zombies.
#[derive(Debug, Default)]
pub struct SwarmScratch {
    pub neighbors: Vec<(u32, Vec2)>,
}

/// Single-player wrapper delegating to `step_zombie_swarm_multi`.
pub fn step_zombie_swarm(
    zombies: &mut [ZombieEntity],
    grid: &mut SpatialGrid,
    scratch: &mut SwarmScratch,
    player_pos: Vec3,
    player_radius: f32,
    player_alive: bool,
    arena_half_extents: Vec2,
    tick_index: u64,
    dt: f32,
) -> SwarmStepOutput {
    step_zombie_swarm_multi(
        zombies,
        grid,
        scratch,
        &[(player_pos, player_radius, player_alive)],
        arena_half_extents,
        tick_index,
        dt,
    )
}

/// Updates all zombies targeting the nearest standing player across `[0..N]` co-op peers.
pub fn step_zombie_swarm_multi(
    zombies: &mut [ZombieEntity],
    grid: &mut SpatialGrid,
    scratch: &mut SwarmScratch,
    players: &[(Vec3, f32, bool)],
    arena_half_extents: Vec2,
    tick_index: u64,
    dt: f32,
) -> SwarmStepOutput {
    let mut out = SwarmStepOutput {
        per_player_melee_damage: vec![0.0; players.len().max(1)],
        ..Default::default()
    };

    grid.clear();
    for (idx, z) in zombies.iter().enumerate() {
        if z.is_alive() {
            grid.insert(idx as u32, Vec2::new(z.pos.x, z.pos.z));
        }
    }

    let any_alive = players.iter().any(|p| p.2);
    let max_x = (arena_half_extents.x - 0.8).max(4.0);
    let max_z = (arena_half_extents.y - 0.8).max(4.0);

    // Snapshot alive positions and radii for separation reads without borrow conflicts.
    let len = zombies.len();
    for i in 0..len {
        let z = &mut zombies[i];
        z.anim_time += dt;
        z.hit_flash = (z.hit_flash - dt).max(0.0);
        z.attack_cooldown = (z.attack_cooldown - dt).max(0.0);
        z.ranged_cooldown = (z.ranged_cooldown - dt).max(0.0);
        z.lunge_timer = (z.lunge_timer - dt).max(0.0);
        if z.slow_timer > 0.0 {
            z.slow_timer = (z.slow_timer - dt).max(0.0);
            if z.slow_timer <= 0.0 {
                z.slow_mult = 1.0;
            }
        }

        if !z.is_alive() {
            z.death_timer = (z.death_timer - dt).max(0.0);
            if z.kind == ZombieKind::Explosive && !z.exploded {
                z.exploded = true;
                out.explosions.push(ZombieExplosion {
                    pos: z.pos,
                    radius: 4.2,
                    damage: z.kind.base_damage() * z.damage_scale,
                });
            }
            continue;
        }

        if z.state == ZombieAiState::Stagger {
            z.stagger_timer -= dt;
            if z.stagger_timer <= 0.0 {
                z.state = ZombieAiState::Chasing;
            }
        }

        let z_xz = Vec2::new(z.pos.x, z.pos.z);
        let mut target_idx = 0usize;
        let mut best_dist_sq = f32::MAX;
        for (pi, &(p_pos, _, p_standing)) in players.iter().enumerate() {
            if !p_standing {
                continue;
            }
            let d2 = Vec2::new(p_pos.x, p_pos.z).distance_squared(z_xz);
            if d2 < best_dist_sq {
                best_dist_sq = d2;
                target_idx = pi;
            }
        }
        let (target_pos, target_radius, target_alive) = if !players.is_empty() {
            players[target_idx]
        } else {
            (Vec3::ZERO, 0.45, false)
        };
        let player_xz = Vec2::new(target_pos.x, target_pos.z);
        let to_player = player_xz - z_xz;
        let dist_sq = to_player.length_squared();
        let dist = dist_sq.sqrt();

        // Assign distance tier:
        // Tier 0 (<18m): every tick
        // Tier 1 (18..38m): every 2nd tick
        // Tier 2 (>38m): every 4th tick
        let tier: u8 = if dist < 18.0 {
            0
        } else if dist <= 38.0 {
            1
        } else {
            2
        };
        z.ai_tier_frame = tier;

        let should_think = match tier {
            0 => true,
            1 => (tick_index + z.id as u64) % 2 == 0,
            _ => (tick_index + z.id as u64) % 4 == 0,
        };

        if should_think && z.state != ZombieAiState::Stagger && any_alive && target_alive {
            let dir_xz = if dist > 1e-4 {
                to_player / dist
            } else {
                Vec2::Y
            };
            z.yaw = dir_xz.x.atan2(dir_xz.y);

            let slow_factor = if z.slow_timer > 0.0 {
                z.slow_mult.clamp(0.20, 1.0)
            } else {
                1.0
            };
            let base_speed = z.kind.base_speed() * z.speed_scale * slow_factor;

            // Distinct zombie class behaviors.
            let desired_vel = match z.kind {
                ZombieKind::Fast | ZombieKind::FurryImp | ZombieKind::ZombieMoose => {
                    let lunge_mult = if dist < 6.5 && z.lunge_timer <= 0.0 {
                        z.lunge_timer = 1.8;
                        1.75
                    } else if z.lunge_timer > 1.25 {
                        1.65
                    } else {
                        1.0
                    };
                    dir_xz * (base_speed * lunge_mult)
                }
                ZombieKind::Ranged | ZombieKind::PorkDruid => {
                    if dist > 12.2 {
                        dir_xz * base_speed
                    } else if dist < 8.5 {
                        -dir_xz * (base_speed * 0.65)
                    } else {
                        // Strafe slightly and spit acid.
                        if z.ranged_cooldown <= 0.0 && tier == 0 {
                            z.ranged_cooldown = 2.1;
                            z.state = ZombieAiState::Attacking;
                            out.spit_spawns.push(EnemySpitSpawn {
                                origin: Vec3::new(z.pos.x, 1.0, z.pos.z),
                                direction: Vec3::new(dir_xz.x, 0.0, dir_xz.y),
                                damage: z.kind.base_damage() * z.damage_scale,
                            });
                        }
                        Vec2::new(-dir_xz.y, dir_xz.x) * (base_speed * 0.35)
                    }
                }
                ZombieKind::Explosive => {
                    if dist <= 1.65 && !z.exploded {
                        z.exploded = true;
                        z.hp = 0.0;
                        z.state = ZombieAiState::Dead;
                        z.death_timer = 0.35;
                        z.anim_clip = "Death";
                        out.explosions.push(ZombieExplosion {
                            pos: z.pos,
                            radius: 4.4,
                            damage: z.kind.base_damage() * z.damage_scale,
                        });
                        Vec2::ZERO
                    } else {
                        dir_xz * base_speed
                    }
                }
                _ => {
                    if dist <= z.radius + target_radius + 0.55 {
                        z.state = ZombieAiState::Attacking;
                        if z.attack_cooldown <= 0.0 {
                            z.attack_cooldown = 0.95;
                            out.per_player_melee_damage[target_idx] +=
                                z.kind.base_damage() * z.damage_scale;
                        }
                        dir_xz * (base_speed * 0.2)
                    } else {
                        z.state = ZombieAiState::Chasing;
                        dir_xz * base_speed
                    }
                }
            };

            // Fast/lunge close-contact fallback attack check.
            if matches!(
                z.kind,
                ZombieKind::Fast | ZombieKind::FurryImp | ZombieKind::ZombieMoose
            ) && dist <= z.radius + target_radius + 0.5
                && z.attack_cooldown <= 0.0
            {
                z.attack_cooldown = 0.75;
                z.state = ZombieAiState::Attacking;
                out.per_player_melee_damage[target_idx] += z.kind.base_damage() * z.damage_scale;
            }

            // O(1) spatial hash separation for Tier 0 & Tier 1.
            let mut sep = Vec2::ZERO;
            if tier <= 1 {
                let query_r = z.radius * 2.4 + 0.5;
                grid.query_radius_with_positions(z_xz, query_r, &mut scratch.neighbors);
                for &(other_idx, other_xz) in &scratch.neighbors {
                    if other_idx as usize == i {
                        continue;
                    }
                    let diff = z_xz - other_xz;
                    let d2 = diff.length_squared();
                    let min_d = z.radius * 1.9;
                    if d2 > 1e-6 && d2 < min_d * min_d {
                        let d = d2.sqrt();
                        sep += (diff / d) * ((min_d - d) * 6.5);
                    } else if d2 <= 1e-6 {
                        sep += Vec2::new(((i as f32) * 1.3).cos(), ((i as f32) * 1.3).sin()) * 2.0;
                    }
                }
            }

            let target_v = Vec3::new(desired_vel.x + sep.x, 0.0, desired_vel.y + sep.y);
            let blend = match tier {
                0 => (dt * 10.0).min(1.0),
                1 => (dt * 12.0).min(1.0),
                _ => (dt * 14.0).min(1.0),
            };
            z.vel = z.vel.lerp(target_v, blend);
        } else if z.state == ZombieAiState::Stagger {
            z.vel *= (1.0 - dt * 8.0).max(0.0);
        }

        // Smooth velocity integration every tick regardless of tier.
        if z.is_alive() {
            z.pos.x = (z.pos.x + z.vel.x * dt).clamp(-max_x, max_x);
            z.pos.z = (z.pos.z + z.vel.z * dt).clamp(-max_z, max_z);

            // Prevent overlap with standing players.
            for &(p_pos, p_radius, p_standing) in players {
                if !p_standing {
                    continue;
                }
                let p_diff = Vec2::new(z.pos.x - p_pos.x, z.pos.z - p_pos.z);
                let min_player_d = z.radius + p_radius;
                let pd2 = p_diff.length_squared();
                if pd2 > 1e-6 && pd2 < min_player_d * min_player_d {
                    let pd = pd2.sqrt();
                    let push = (p_diff / pd) * (min_player_d - pd);
                    z.pos.x += push.x;
                    z.pos.z += push.y;
                }
            }

            let spd_sq = Vec2::new(z.vel.x, z.vel.z).length_squared();
            z.anim_clip = if z.hit_flash > 0.08 {
                "Hit"
            } else if z.state == ZombieAiState::Attacking {
                "Attack"
            } else if spd_sq > 20.0 {
                "Run"
            } else if spd_sq > 0.15 {
                "Walk"
            } else {
                "Idle"
            };
        }
    }

    out.player_melee_damage = out.per_player_melee_damage.first().copied().unwrap_or(0.0);
    out
}

/// Progressive wave spawner that emits zombie batches and biome boss triggers across portals.
#[derive(Debug, Clone)]
pub struct WaveDirector {
    pub biome: BiomeId,
    pub mode: GameMode,
    pub player_count: usize,
    pub wave_number: u32,
    pub mission_waves: u32,
    pub wave_active: bool,
    pub remaining_to_spawn: u32,
    pub spawn_timer: f32,
    pub inter_wave_timer: f32,
    pub boss_spawned_for_wave: bool,
    portal_cursor: usize,
}

/// Spawn directive produced by `WaveDirector::update`.
#[derive(Debug, Default)]
pub struct WaveSpawnBatch {
    pub zombies: Vec<(ZombieKind, Vec3, f32, f32, f32)>,
    pub spawn_boss: Option<(BossKind, Vec3)>,
    pub wave_started: Option<u32>,
}

impl WaveDirector {
    pub fn new(biome: BiomeId, mission_waves: u32) -> Self {
        Self::new_with_mode(biome, mission_waves, GameMode::Campaign, 1)
    }

    pub fn new_with_mode(
        biome: BiomeId,
        mission_waves: u32,
        mode: GameMode,
        player_count: usize,
    ) -> Self {
        let mut director = Self {
            biome,
            mode,
            player_count: player_count.max(1),
            wave_number: 0,
            mission_waves: mission_waves.max(1),
            wave_active: false,
            remaining_to_spawn: 0,
            spawn_timer: 0.0,
            inter_wave_timer: 0.5,
            boss_spawned_for_wave: false,
            portal_cursor: 0,
        };
        director.start_next_wave();
        director
    }

    pub fn start_next_wave(&mut self) {
        self.wave_number += 1;
        self.wave_active = true;
        self.boss_spawned_for_wave = false;
        self.spawn_timer = 0.15;

        let biome_bonus = match self.biome {
            BiomeId::Forest => 0,
            BiomeId::Graveyard => 4,
            BiomeId::SnowyWilderness => 6,
            BiomeId::Desert => 8,
            BiomeId::AbandonedVillage => 10,
            BiomeId::DarkForest => 12,
            BiomeId::BossArena => 4,
            BiomeId::AutumnTimberland => 12,
            BiomeId::PlagueMire => 14,
            BiomeId::FrostbiteSummit => 15,
            BiomeId::BloodMoonCrypt => 16,
            BiomeId::RedCanyonOutpost => 18,
            BiomeId::BurningHamlet => 19,
            BiomeId::EmeraldGlade => 20,
            BiomeId::FrozenCatacombs => 22,
            BiomeId::ObsidianWastes => 24,
            BiomeId::FoggyLoggingCamp => 25,
            BiomeId::MidnightBriar => 27,
            BiomeId::GlacialBastion => 29,
            BiomeId::HellfireSanctum => 32,
        };

        let base_count = if self.biome == BiomeId::BossArena && self.wave_number == 1 {
            8
        } else {
            14 + self.wave_number * 7 + biome_bonus
        };
        let coop_mult = 1.0 + 0.45 * (self.player_count.max(1) - 1) as f32;
        self.remaining_to_spawn = ((base_count as f32) * coop_mult).round() as u32;
    }

    pub fn is_boss_wave(&self) -> bool {
        if self.mode == GameMode::Endless {
            self.wave_number % 3 == 0
        } else {
            self.wave_number >= self.mission_waves || (self.wave_number % 3 == 0)
        }
    }

    pub fn biome_boss_kind(&self) -> BossKind {
        let wave_slot = self.wave_number / 3;
        match self.biome {
            BiomeId::BossArena => BossKind::Metusalem,
            BiomeId::Graveyard => {
                if wave_slot % 2 == 1 {
                    BossKind::Wormwolf
                } else {
                    BossKind::NecromancerLord
                }
            }
            BiomeId::DarkForest => {
                if wave_slot % 2 == 1 {
                    BossKind::NecromancerLord
                } else {
                    BossKind::Wormwolf
                }
            }
            BiomeId::SnowyWilderness => BossKind::WinterGeneral,
            BiomeId::Desert => {
                if wave_slot % 2 == 1 {
                    BossKind::CossackGeneral
                } else {
                    BossKind::CossackGiant
                }
            }
            BiomeId::AbandonedVillage => {
                if wave_slot % 2 == 1 {
                    BossKind::FrankensteinMonstrosity
                } else {
                    BossKind::PorkGiant
                }
            }
            BiomeId::Forest | BiomeId::AutumnTimberland | BiomeId::FoggyLoggingCamp => {
                if wave_slot % 2 == 1 {
                    BossKind::LumberjackTitan
                } else {
                    BossKind::FurryGiant
                }
            }
            BiomeId::PlagueMire | BiomeId::EmeraldGlade => {
                if wave_slot % 2 == 1 {
                    BossKind::PorkGiant
                } else {
                    BossKind::LumberjackTitan
                }
            }
            BiomeId::FrostbiteSummit | BiomeId::GlacialBastion => BossKind::WinterGeneral,
            BiomeId::BloodMoonCrypt | BiomeId::MidnightBriar => {
                if wave_slot % 2 == 1 {
                    BossKind::Wormwolf
                } else {
                    BossKind::Metusalem
                }
            }
            BiomeId::RedCanyonOutpost | BiomeId::ObsidianWastes => {
                if wave_slot % 2 == 1 {
                    BossKind::CossackGeneral
                } else {
                    BossKind::CossackGiant
                }
            }
            BiomeId::BurningHamlet => {
                if wave_slot % 2 == 1 {
                    BossKind::FrankensteinMonstrosity
                } else {
                    BossKind::CossackGiant
                }
            }
            BiomeId::FrozenCatacombs => {
                if wave_slot % 2 == 1 {
                    BossKind::WinterGeneral
                } else {
                    BossKind::NecromancerLord
                }
            }
            BiomeId::HellfireSanctum => {
                if wave_slot % 2 == 1 {
                    BossKind::Metusalem
                } else {
                    BossKind::NecromancerLord
                }
            }
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        alive_zombies: usize,
        alive_bosses: usize,
        portals: &[Vec3],
        rng: &mut impl Rng,
    ) -> WaveSpawnBatch {
        let mut batch = WaveSpawnBatch::default();

        if !self.wave_active {
            self.inter_wave_timer -= dt;
            if self.inter_wave_timer <= 0.0 {
                self.start_next_wave();
                batch.wave_started = Some(self.wave_number);
            }
            return batch;
        }

        // Spawn boss on wave 3 / mission boss wave once wave kicks off.
        if self.is_boss_wave() && !self.boss_spawned_for_wave {
            self.boss_spawned_for_wave = true;
            let pos = self.next_portal(portals, rng);
            batch.spawn_boss = Some((self.biome_boss_kind(), pos));
        }

        let max_concurrent = (40 + self.wave_number as usize * 12).min(220);
        if self.remaining_to_spawn > 0 && alive_zombies < max_concurrent {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                let burst = (3 + self.wave_number / 2).min(self.remaining_to_spawn).min(8);
                let hp_scale = 1.0 + (self.wave_number.saturating_sub(1) as f32) * 0.14;
                let speed_scale = 1.0 + (self.wave_number.saturating_sub(1) as f32) * 0.03;
                let dmg_scale = 1.0 + (self.wave_number.saturating_sub(1) as f32) * 0.08;

                for _ in 0..burst {
                    let kind = self.pick_zombie_kind(rng);
                    let mut pos = self.next_portal(portals, rng);
                    pos.x += rng.gen_range(-1.8..=1.8);
                    pos.z += rng.gen_range(-1.8..=1.8);
                    batch.zombies.push((kind, pos, hp_scale, speed_scale, dmg_scale));
                    self.remaining_to_spawn -= 1;
                }

                self.spawn_timer = (1.1 - (self.wave_number as f32) * 0.07).max(0.32);
            }
        }

        if self.remaining_to_spawn == 0 && alive_zombies == 0 && alive_bosses == 0 {
            self.wave_active = false;
            self.inter_wave_timer = 2.5;
        }

        batch
    }

    fn next_portal(&mut self, portals: &[Vec3], rng: &mut impl Rng) -> Vec3 {
        if portals.is_empty() {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            Vec3::new(angle.cos() * 26.0, 0.0, angle.sin() * 26.0)
        } else {
            let pos = portals[self.portal_cursor % portals.len()];
            self.portal_cursor += 1;
            pos
        }
    }

    fn pick_zombie_kind(&self, rng: &mut impl Rng) -> ZombieKind {
        let roll: u32 = rng.gen_range(0..100);
        match self.biome {
            BiomeId::SnowyWilderness
            | BiomeId::FrostbiteSummit
            | BiomeId::FrozenCatacombs
            | BiomeId::GlacialBastion => match self.wave_number {
                1 => match roll {
                    0..=26 => ZombieKind::Penguin,
                    27..=50 => ZombieKind::ZombieElf,
                    51..=72 => ZombieKind::FurryImp,
                    73..=88 => ZombieKind::ZombieMoose,
                    _ => ZombieKind::SheepSmall,
                },
                2 => match roll {
                    0..=22 => ZombieKind::Penguin,
                    23..=42 => ZombieKind::ZombieElf,
                    43..=60 => ZombieKind::ZombieMoose,
                    61..=76 => ZombieKind::FurryImp,
                    77..=88 => ZombieKind::PorkDruid,
                    _ => ZombieKind::BunnyBeast,
                },
                _ => match roll {
                    0..=18 => ZombieKind::Penguin,
                    19..=34 => ZombieKind::ZombieElf,
                    35..=48 => ZombieKind::ZombieMoose,
                    49..=62 => ZombieKind::FurryImp,
                    63..=74 => ZombieKind::BunnyBeast,
                    75..=84 => ZombieKind::Armored,
                    85..=93 => ZombieKind::PorkGuard,
                    _ => ZombieKind::Giant,
                },
            },
            BiomeId::Graveyard
            | BiomeId::DarkForest
            | BiomeId::PlagueMire
            | BiomeId::BloodMoonCrypt
            | BiomeId::MidnightBriar => match self.wave_number {
                1 => match roll {
                    0..=20 => ZombieKind::Basic,
                    21..=36 => ZombieKind::ZombieBlind,
                    37..=52 => ZombieKind::Domovoi,
                    53..=68 => ZombieKind::Vulture,
                    69..=84 => ZombieKind::ZombieJester,
                    _ => ZombieKind::GrimReaper,
                },
                2 => match roll {
                    0..=16 => ZombieKind::Basic,
                    17..=30 => ZombieKind::ZombieGrandpa,
                    31..=44 => ZombieKind::ZombieGrandma,
                    45..=58 => ZombieKind::ZombieJester,
                    59..=72 => ZombieKind::Domovoi,
                    73..=84 => ZombieKind::PorkDruid,
                    85..=93 => ZombieKind::Explosive,
                    _ => ZombieKind::GrimReaper,
                },
                _ => match roll {
                    0..=14 => ZombieKind::GrimReaper,
                    15..=28 => ZombieKind::ZombieJester,
                    29..=42 => ZombieKind::ZombieGrandpa,
                    43..=54 => ZombieKind::ZombieGrandma,
                    55..=66 => ZombieKind::Vulture,
                    67..=78 => ZombieKind::ZombieBlind,
                    79..=89 => ZombieKind::Elite,
                    _ => ZombieKind::BunnyBeast,
                },
            },
            BiomeId::Desert
            | BiomeId::AbandonedVillage
            | BiomeId::RedCanyonOutpost
            | BiomeId::BurningHamlet
            | BiomeId::ObsidianWastes
            | BiomeId::HellfireSanctum => match self.wave_number {
                1 => match roll {
                    0..=18 => ZombieKind::Basic,
                    19..=34 => ZombieKind::Alligator,
                    35..=50 => ZombieKind::Vulture,
                    51..=66 => ZombieKind::Greedy,
                    67..=82 => ZombieKind::ChefMinion,
                    _ => ZombieKind::PorkGuard,
                },
                2 => match roll {
                    0..=16 => ZombieKind::Alligator,
                    17..=32 => ZombieKind::Greedy,
                    33..=48 => ZombieKind::EvilGuard,
                    49..=64 => ZombieKind::ZombieJenny,
                    65..=78 => ZombieKind::ZombieJerry,
                    79..=90 => ZombieKind::PorkDruid,
                    _ => ZombieKind::Ranged,
                },
                _ => match roll {
                    0..=15 => ZombieKind::EvilGuard,
                    16..=30 => ZombieKind::Alligator,
                    31..=45 => ZombieKind::Greedy,
                    46..=60 => ZombieKind::ZombieJenny,
                    61..=75 => ZombieKind::ZombieJerry,
                    76..=88 => ZombieKind::Armored,
                    _ => ZombieKind::Giant,
                },
            },
            _ => match self.wave_number {
                1 => match roll {
                    0..=18 => ZombieKind::Basic,
                    19..=32 => ZombieKind::Fast,
                    33..=46 => ZombieKind::SheepSmall,
                    47..=60 => ZombieKind::ChefMinion,
                    61..=74 => ZombieKind::PorkGuard,
                    75..=88 => ZombieKind::FurryImp,
                    _ => ZombieKind::ZombieZombieville,
                },
                2 => match roll {
                    0..=14 => ZombieKind::Basic,
                    15..=28 => ZombieKind::Heavy,
                    29..=42 => ZombieKind::Ranged,
                    43..=56 => ZombieKind::ZombieEnviroBear,
                    57..=70 => ZombieKind::ZombieZombieville,
                    71..=84 => ZombieKind::ZombieMoose,
                    95..=99 => ZombieKind::Explosive,
                    _ => ZombieKind::PorkDruid,
                },
                _ => match roll {
                    0..=12 => ZombieKind::Basic,
                    13..=24 => ZombieKind::Heavy,
                    25..=36 => ZombieKind::ZombieEnviroBear,
                    37..=48 => ZombieKind::ZombieZombieville,
                    49..=60 => ZombieKind::Alligator,
                    61..=72 => ZombieKind::SheepSmall,
                    73..=82 => ZombieKind::GrimReaper,
                    83..=92 => ZombieKind::Elite,
                    _ => ZombieKind::Giant,
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn all_thirtyone_zombie_classes_instantiate_and_take_damage() {
        let all = ZombieKind::all();
        assert_eq!(all.len(), 31);
        for (i, kind) in all.into_iter().enumerate() {
            let mut z = ZombieEntity::new(i as u32, kind, Vec3::new(5.0, 0.0, 0.0), 1.0, 1.0, 1.0);
            assert!(z.is_alive());
            assert_eq!(z.kind.mesh_id(), kind.mesh_id());

            let (dmg, killed) = z.apply_damage(9999.0, Vec3::X, 2.0, true, false);
            assert!(dmg > 0.0);
            assert!(killed);
            assert!(!z.is_alive());
        }
    }

    #[test]
    fn armored_reduces_body_damage_unless_crit_or_explosive() {
        let mut z1 = ZombieEntity::new(1, ZombieKind::Armored, Vec3::ZERO, 1.0, 1.0, 1.0);
        let mut z2 = ZombieEntity::new(2, ZombieKind::Armored, Vec3::ZERO, 1.0, 1.0, 1.0);

        let (body_dmg, _) = z1.apply_damage(100.0, Vec3::Z, 0.0, false, false);
        let (crit_dmg, _) = z2.apply_damage(100.0, Vec3::Z, 0.0, true, false);
        assert!(body_dmg < 60.0);
        assert!((crit_dmg - 100.0).abs() < 1e-3);
    }

    #[test]
    fn distance_tiers_and_explosive_detonation_work() {
        let mut grid = SpatialGrid::new(2.5);
        let mut scratch = SwarmScratch::default();
        let mut zombies = vec![
            ZombieEntity::new(1, ZombieKind::Explosive, Vec3::new(1.0, 0.0, 0.0), 1.0, 1.0, 1.0),
            ZombieEntity::new(2, ZombieKind::Basic, Vec3::new(25.0, 0.0, 0.0), 1.0, 1.0, 1.0),
            ZombieEntity::new(3, ZombieKind::Basic, Vec3::new(45.0, 0.0, 0.0), 1.0, 1.0, 1.0),
        ];

        assert_eq!(zombies[0].emissive_tint(), [1.0, 0.42, 0.06]);
        let out = step_zombie_swarm(
            &mut zombies,
            &mut grid,
            &mut scratch,
            Vec3::ZERO,
            0.45,
            true,
            Vec2::new(60.0, 60.0),
            0,
            0.016,
        );

        assert_eq!(zombies[0].ai_tier_frame, 0);
        assert_eq!(zombies[1].ai_tier_frame, 1);
        assert_eq!(zombies[2].ai_tier_frame, 2);
        assert_eq!(out.explosions.len(), 1);
    }

    #[test]
    fn wave_director_spawns_boss_on_wave_three() {
        let mut rng = StdRng::seed_from_u64(99);
        let mut dir = WaveDirector::new(BiomeId::Forest, 3);
        let portals = vec![Vec3::new(25.0, 0.0, 0.0), Vec3::new(-25.0, 0.0, 0.0)];

        assert!(!dir.is_boss_wave());
        dir.start_next_wave(); // wave 2
        assert!(!dir.is_boss_wave());
        dir.start_next_wave(); // wave 3
        assert!(dir.is_boss_wave());

        let batch = dir.update(0.2, 0, 0, &portals, &mut rng);
        assert!(batch.spawn_boss.is_some());
        assert!(!batch.zombies.is_empty());
    }
}
