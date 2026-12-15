//! Boss enemy entities and multi-phase ability AI (`LumberjackTitan`, `NecromancerLord`).

use crate::types::{AudioTrigger, BossKind, VfxEvent, ZombieKind};
use glam::{Vec2, Vec3};
use rand::Rng;

/// High-level state of a boss monster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossState {
    Pursuing,
    Telegraphing,
    Attacking,
    Dead,
}

/// Active signature ability being executed or telegraphed by a boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossAbility {
    None,
    AxeCleave,
    LeapShockwave,
    AcidOrbVolley,
    SummonMinions,
    BlinkTeleport,
}

/// Projectile spawned by `NecromancerLord`.
#[derive(Debug, Clone, Copy)]
pub struct BossOrbSpawn {
    pub origin: Vec3,
    pub direction: Vec3,
    pub speed: f32,
    pub damage: f32,
}

/// Minion spawn request emitted by `NecromancerLord`.
#[derive(Debug, Clone, Copy)]
pub struct BossMinionSpawn {
    pub kind: ZombieKind,
    pub pos: Vec3,
}

/// Outputs produced by `BossEntity::update`.
#[derive(Debug, Default)]
pub struct BossStepOutput {
    pub player_damage: f32,
    pub shockwave_aoe: Option<(Vec3, f32, f32)>,
    pub orb_spawns: Vec<BossOrbSpawn>,
    pub minion_spawns: Vec<BossMinionSpawn>,
    pub audio: Vec<AudioTrigger>,
    pub vfx: Vec<VfxEvent>,
    pub trauma: f32,
}

/// Runtime state for a boss entity.
#[derive(Debug, Clone)]
pub struct BossEntity {
    pub id: u32,
    pub kind: BossKind,
    pub pos: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub state: BossState,
    pub active_ability: BossAbility,
    pub ability_cooldown: f32,
    pub ability_timer: f32,
    pub enraged: bool,
    pub hit_flash: f32,
    pub anim_clip: &'static str,
    pub anim_time: f32,
    pub leap_origin: Vec3,
    pub leap_target: Vec3,
    pub cycle_index: u32,
    pub slow_timer: f32,
    pub slow_mult: f32,
    pub trail: Vec<Vec3>,
}

impl BossEntity {
    pub fn new(id: u32, kind: BossKind, pos: Vec3, wave_scale: f32) -> Self {
        let max_hp = kind.base_hp() * wave_scale.max(0.6);
        let start_pos = Vec3::new(pos.x, 0.0, pos.z);
        Self {
            id,
            kind,
            pos: start_pos,
            yaw: 0.0,
            vel: Vec3::ZERO,
            hp: max_hp,
            max_hp,
            radius: kind.radius(),
            state: BossState::Pursuing,
            active_ability: BossAbility::None,
            ability_cooldown: 1.5,
            ability_timer: 0.0,
            enraged: false,
            hit_flash: 0.0,
            anim_clip: "Walk",
            anim_time: 0.0,
            leap_origin: Vec3::ZERO,
            leap_target: Vec3::ZERO,
            cycle_index: 0,
            slow_timer: 0.0,
            slow_mult: 1.0,
            trail: vec![start_pos],
        }
    }

    #[inline]
    pub fn apply_slow(&mut self, duration: f32, speed_mult: f32) {
        if duration <= 0.0 {
            return;
        }
        let clamped_mult = speed_mult.clamp(0.35, 1.0);
        if self.slow_timer <= 0.0 || clamped_mult < self.slow_mult {
            self.slow_mult = clamped_mult;
        }
        self.slow_timer = self.slow_timer.max(duration);
    }

    #[inline]
    pub fn is_alive(&self) -> bool {
        self.state != BossState::Dead && self.hp > 0.0
    }

    #[inline]
    pub fn hp_fraction(&self) -> f32 {
        if self.max_hp > 0.0 {
            (self.hp / self.max_hp).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Applies damage to the boss and triggers Enrage when dropping below 50% HP.
    /// Returns `(actual_damage, killed_now, triggered_enrage)`.
    pub fn apply_damage(
        &mut self,
        raw_damage: f32,
        knockback_dir: Vec3,
        knockback_force: f32,
    ) -> (f32, bool, bool) {
        if !self.is_alive() || raw_damage <= 0.0 {
            return (0.0, false, false);
        }

        self.hp = (self.hp - raw_damage).max(0.0);
        self.hit_flash = 0.14;
        // Bosses resist most knockback.
        let kb = knockback_force * 0.12;
        if kb > 0.1 {
            let d = Vec3::new(knockback_dir.x, 0.0, knockback_dir.z).normalize_or_zero();
            self.pos += d * (kb * 0.05);
        }

        let mut triggered_enrage = false;
        if self.hp > 0.0 && !self.enraged && self.hp <= self.max_hp * 0.5 {
            self.enraged = true;
            triggered_enrage = true;
            self.ability_cooldown = self.ability_cooldown.min(0.4);
        }

        if self.hp <= 0.0 {
            self.state = BossState::Dead;
            self.active_ability = BossAbility::None;
            self.anim_clip = "Death";
            self.anim_time = 0.0;
            (raw_damage, true, triggered_enrage)
        } else {
            (raw_damage, false, triggered_enrage)
        }
    }

    /// Advances boss AI, movement, and signature abilities.
    pub fn update(
        &mut self,
        dt: f32,
        player_pos: Vec3,
        player_alive: bool,
        arena_half_extents: Vec2,
        rng: &mut impl Rng,
    ) -> BossStepOutput {
        let mut out = BossStepOutput::default();
        self.anim_time += dt;
        self.hit_flash = (self.hit_flash - dt).max(0.0);
        if self.slow_timer > 0.0 {
            self.slow_timer = (self.slow_timer - dt).max(0.0);
            if self.slow_timer <= 0.0 {
                self.slow_mult = 1.0;
            }
        }

        if !self.is_alive() {
            self.anim_clip = "Death";
            return out;
        }

        if !player_alive {
            self.vel = Vec3::ZERO;
            self.anim_clip = "Idle";
            return out;
        }

        let to_player = Vec3::new(player_pos.x - self.pos.x, 0.0, player_pos.z - self.pos.z);
        let dist = to_player.length();
        let dir = if dist > 1e-4 {
            to_player / dist
        } else {
            Vec3::Z
        };
        self.yaw = dir.x.atan2(dir.z);

        let slow_factor = if self.slow_timer > 0.0 {
            self.slow_mult.clamp(0.35, 1.0)
        } else {
            1.0
        };
        let rage_speed = (if self.enraged { 1.35 } else { 1.0 }) * slow_factor;
        let rage_cd = if self.enraged { 0.68 } else { 1.0 };
        let max_x = (arena_half_extents.x - 1.5).max(5.0);
        let max_z = (arena_half_extents.y - 1.5).max(5.0);

        match self.kind {
            BossKind::LumberjackTitan | BossKind::PorkGiant | BossKind::FurryGiant => {
                self.update_lumberjack(dt, dist, dir, player_pos, max_x, max_z, false, rage_speed, rage_cd, &mut out);
            }
            BossKind::FrankensteinMonstrosity
            | BossKind::Wormwolf
            | BossKind::CossackGeneral
            | BossKind::CossackGiant => {
                self.update_lumberjack(dt, dist, dir, player_pos, max_x, max_z, true, rage_speed, rage_cd, &mut out);
            }
            BossKind::NecromancerLord => {
                self.update_necromancer(
                    dt,
                    dist,
                    dir,
                    player_pos,
                    max_x,
                    max_z,
                    false,
                    rage_speed,
                    rage_cd,
                    rng,
                    &mut out,
                );
            }
            BossKind::WinterGeneral => {
                self.update_necromancer(
                    dt,
                    dist,
                    dir,
                    player_pos,
                    max_x,
                    max_z,
                    true,
                    rage_speed,
                    rage_cd,
                    rng,
                    &mut out,
                );
            }
            BossKind::Metusalem => {
                self.update_necromancer(
                    dt,
                    dist,
                    dir,
                    player_pos,
                    max_x,
                    max_z,
                    false,
                    rage_speed * 1.08,
                    rage_cd * 0.85,
                    rng,
                    &mut out,
                );
            }
        }

        self.pos.x = self.pos.x.clamp(-max_x, max_x);
        self.pos.z = self.pos.z.clamp(-max_z, max_z);
        if self.trail.first().map_or(true, |p| p.distance_squared(self.pos) >= 0.75 * 0.75) {
            self.trail.insert(0, self.pos);
            self.trail.truncate(16);
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn update_lumberjack(
        &mut self,
        dt: f32,
        dist: f32,
        dir: Vec3,
        player_pos: Vec3,
        max_x: f32,
        max_z: f32,
        spawn_imps_on_slam: bool,
        rage_speed: f32,
        rage_cd: f32,
        out: &mut BossStepOutput,
    ) {
        self.ability_cooldown = (self.ability_cooldown - dt).max(0.0);

        match self.state {
            BossState::Pursuing => {
                let speed = 3.8 * rage_speed;
                self.vel = dir * speed;
                self.pos += self.vel * dt;
                self.anim_clip = if self.enraged { "Run" } else { "Walk" };

                if self.ability_cooldown <= 0.0 {
                    if dist <= 3.6 {
                        self.state = BossState::Telegraphing;
                        self.active_ability = BossAbility::AxeCleave;
                        self.ability_timer = 0.42;
                        self.anim_clip = "Attack";
                        self.anim_time = 0.0;
                    } else if dist <= 18.0 {
                        self.state = BossState::Telegraphing;
                        self.active_ability = BossAbility::LeapShockwave;
                        self.ability_timer = 0.45;
                        self.leap_origin = self.pos;
                        self.leap_target = Vec3::new(player_pos.x, 0.0, player_pos.z);
                        self.anim_clip = "Special";
                        self.anim_time = 0.0;
                        out.audio.push(AudioTrigger::BossRoar(self.pos));
                    }
                }
            }
            BossState::Telegraphing => {
                self.vel = Vec3::ZERO;
                self.ability_timer -= dt;
                if self.ability_timer <= 0.0 {
                    self.state = BossState::Attacking;
                    match self.active_ability {
                        BossAbility::AxeCleave => {
                            self.ability_timer = 0.25;
                            if dist <= 4.1 {
                                out.player_damage += if self.enraged { 42.0 } else { 30.0 };
                            }
                            out.vfx.push(VfxEvent::HitSpark {
                                pos: self.pos + dir * 2.0,
                            });
                            out.trauma = 0.28;
                        }
                        BossAbility::LeapShockwave => {
                            self.ability_timer = 0.55;
                        }
                        _ => {
                            self.state = BossState::Pursuing;
                            self.active_ability = BossAbility::None;
                        }
                    }
                }
            }
            BossState::Attacking => {
                self.ability_timer -= dt;
                if self.active_ability == BossAbility::LeapShockwave {
                    let frac = (1.0 - (self.ability_timer / 0.55).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                    let horizontal = self.leap_origin.lerp(self.leap_target, frac);
                    let arc_y = (frac * std::f32::consts::PI).sin() * 3.5;
                    self.pos = Vec3::new(horizontal.x, arc_y, horizontal.z);

                    if self.ability_timer <= 0.0 {
                        self.pos.y = 0.0;
                        let shock_radius = if self.enraged { 7.5 } else { 6.2 };
                        let shock_dmg = if self.enraged { 44.0 } else { 34.0 };
                        out.shockwave_aoe = Some((self.pos, shock_radius, shock_dmg));
                        out.vfx.push(VfxEvent::Explosion {
                            pos: self.pos,
                            radius: shock_radius,
                        });
                        out.audio.push(AudioTrigger::Explosion(self.pos));
                        out.trauma = 0.55;
                        if spawn_imps_on_slam {
                            for side in [-1.0_f32, 1.0_f32] {
                                out.minion_spawns.push(BossMinionSpawn {
                                    kind: ZombieKind::FurryImp,
                                    pos: Vec3::new(
                                        (self.pos.x + side * 2.2).clamp(-max_x, max_x),
                                        0.0,
                                        (self.pos.z + 1.4).clamp(-max_z, max_z),
                                    ),
                                });
                            }
                        }
                        self.state = BossState::Pursuing;
                        self.active_ability = BossAbility::None;
                        self.ability_cooldown = 2.8 * rage_cd;
                    }
                } else if self.ability_timer <= 0.0 {
                    self.state = BossState::Pursuing;
                    self.active_ability = BossAbility::None;
                    self.ability_cooldown = 1.6 * rage_cd;
                }
            }
            BossState::Dead => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn update_necromancer(
        &mut self,
        dt: f32,
        dist: f32,
        dir: Vec3,
        player_pos: Vec3,
        max_x: f32,
        max_z: f32,
        winter_roster: bool,
        rage_speed: f32,
        rage_cd: f32,
        rng: &mut impl Rng,
        out: &mut BossStepOutput,
    ) {
        self.ability_cooldown = (self.ability_cooldown - dt).max(0.0);

        match self.state {
            BossState::Pursuing => {
                // Necromancer maintains medium-long casting range (9..16m).
                let speed = 3.2 * rage_speed;
                let move_dir = if dist > 15.0 {
                    dir
                } else if dist < 8.0 {
                    -dir * 0.85
                } else {
                    Vec3::new(-dir.z, 0.0, dir.x) * 0.55
                };
                self.vel = move_dir * speed;
                self.pos += self.vel * dt;
                self.anim_clip = "Walk";

                if self.ability_cooldown <= 0.0 {
                    // Pick next ability: Blink if player is right on top of him, otherwise cycle Volley / Summon / Blink.
                    let chosen = if dist < 5.0 {
                        BossAbility::BlinkTeleport
                    } else {
                        match self.cycle_index % 3 {
                            0 => BossAbility::AcidOrbVolley,
                            1 => BossAbility::SummonMinions,
                            _ => BossAbility::BlinkTeleport,
                        }
                    };
                    self.cycle_index += 1;
                    self.state = BossState::Telegraphing;
                    self.active_ability = chosen;
                    self.ability_timer = 0.35;
                    self.anim_clip = match chosen {
                        BossAbility::AcidOrbVolley => "Shoot",
                        _ => "Special",
                    };
                    self.anim_time = 0.0;
                }
            }
            BossState::Telegraphing => {
                self.vel = Vec3::ZERO;
                self.ability_timer -= dt;
                if self.ability_timer <= 0.0 {
                    match self.active_ability {
                        BossAbility::AcidOrbVolley => {
                            let count: i32 = if self.enraged { 7 } else { 5 };
                            let half = count / 2;
                            for k in -half..=half {
                                let angle = (k as f32) * 0.16;
                                let (s, c) = angle.sin_cos();
                                let orb_dir = Vec3::new(
                                    dir.x * c + dir.z * s,
                                    0.0,
                                    -dir.x * s + dir.z * c,
                                )
                                .normalize_or_zero();
                                out.orb_spawns.push(BossOrbSpawn {
                                    origin: Vec3::new(self.pos.x, 1.1, self.pos.z),
                                    direction: orb_dir,
                                    speed: 14.5,
                                    damage: if self.enraged { 22.0 } else { 16.0 },
                                });
                            }
                            out.vfx.push(VfxEvent::MuzzleFlash {
                                pos: Vec3::new(self.pos.x, 1.1, self.pos.z),
                                dir,
                                color: [0.35, 1.0, 0.25],
                            });
                            self.ability_cooldown = 2.0 * rage_cd;
                        }
                        BossAbility::SummonMinions => {
                            let summon_count = if self.enraged { 4 } else { 3 };
                            for i in 0..summon_count {
                                let angle = (i as f32) * std::f32::consts::TAU / (summon_count as f32);
                                let offset = Vec3::new(angle.cos() * 3.0, 0.0, angle.sin() * 3.0);
                                let kind = if winter_roster {
                                    if i % 2 == 0 {
                                        ZombieKind::Penguin
                                    } else {
                                        ZombieKind::Armored
                                    }
                                } else if i % 2 == 0 {
                                    ZombieKind::Fast
                                } else {
                                    ZombieKind::Basic
                                };
                                out.minion_spawns.push(BossMinionSpawn {
                                    kind,
                                    pos: Vec3::new(
                                        (self.pos.x + offset.x).clamp(-max_x, max_x),
                                        0.0,
                                        (self.pos.z + offset.z).clamp(-max_z, max_z),
                                    ),
                                });
                            }
                            out.audio.push(AudioTrigger::BossRoar(self.pos));
                            self.ability_cooldown = 3.2 * rage_cd;
                        }
                        BossAbility::BlinkTeleport => {
                            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                            let blink_dist = 13.0;
                            let target = Vec3::new(
                                (player_pos.x + angle.cos() * blink_dist).clamp(-max_x, max_x),
                                0.0,
                                (player_pos.z + angle.sin() * blink_dist).clamp(-max_z, max_z),
                            );
                            out.vfx.push(VfxEvent::HitSpark { pos: self.pos });
                            self.pos = target;
                            out.vfx.push(VfxEvent::HitSpark { pos: self.pos });
                            self.ability_cooldown = 2.2 * rage_cd;
                        }
                        _ => {}
                    }
                    self.state = BossState::Pursuing;
                    self.active_ability = BossAbility::None;
                }
            }
            BossState::Attacking | BossState::Dead => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn lumberjack_titan_enrages_and_executes_leap_shockwave() {
        let mut rng = StdRng::seed_from_u64(10);
        let mut boss = BossEntity::new(1, BossKind::LumberjackTitan, Vec3::new(10.0, 0.0, 0.0), 1.0);
        assert_eq!(boss.kind.mesh_id(), "boss_lumberjack_titan");

        // Drop below 50% HP -> Enrage.
        let (_, killed, enrage) = boss.apply_damage(boss.max_hp * 0.55, Vec3::X, 1.0);
        assert!(!killed);
        assert!(enrage);
        assert!(boss.enraged);

        let mut saw_shockwave = false;
        for _ in 0..80 {
            let out = boss.update(0.05, Vec3::ZERO, true, Vec2::new(30.0, 30.0), &mut rng);
            if out.shockwave_aoe.is_some() {
                saw_shockwave = true;
                break;
            }
        }
        assert!(saw_shockwave, "LumberjackTitan should trigger LeapShockwave");
    }

    #[test]
    fn necromancer_lord_casts_orb_volley_summons_and_blinks() {
        let mut rng = StdRng::seed_from_u64(20);
        let mut boss = BossEntity::new(2, BossKind::NecromancerLord, Vec3::new(12.0, 0.0, 0.0), 1.0);
        assert_eq!(boss.kind.mesh_id(), "boss_necromancer_lord");

        let mut saw_orbs = false;
        let mut saw_summons = false;
        let mut saw_blink = false;

        for _ in 0..260 {
            let prev_pos = boss.pos;
            let out = boss.update(0.05, Vec3::ZERO, true, Vec2::new(35.0, 35.0), &mut rng);
            if !out.orb_spawns.is_empty() {
                saw_orbs = true;
            }
            if !out.minion_spawns.is_empty() {
                saw_summons = true;
            }
            if prev_pos.distance(boss.pos) > 4.0 {
                saw_blink = true;
            }
        }

        assert!(saw_orbs, "NecromancerLord should cast AcidOrbVolley");
        assert!(saw_summons, "NecromancerLord should cast SummonMinions");
        assert!(saw_blink, "NecromancerLord should cast BlinkTeleport");
    }

    #[test]
    fn all_ten_boss_kinds_instantiate_step_and_take_damage() {
        let mut rng = StdRng::seed_from_u64(42);
        let all = BossKind::all();
        assert_eq!(all.len(), 10);
        for (i, kind) in all.into_iter().enumerate() {
            let mut boss = BossEntity::new(i as u32, kind, Vec3::new(12.0, 0.0, 0.0), 1.0);
            assert!(boss.is_alive());
            let _ = boss.update(0.05, Vec3::ZERO, true, Vec2::new(35.0, 35.0), &mut rng);
            let (_, killed, _) = boss.apply_damage(99_999.0, Vec3::X, 1.0);
            assert!(killed);
        }
    }
}
