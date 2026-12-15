//! Projectiles, explosive barrels, swept hit detection, explosions, melee cleave, and combo tracking.

use crate::bosses::BossEntity;
use crate::enemies::ZombieEntity;
use crate::player::PlayerState;
use crate::types::{AudioTrigger, VfxEvent};
use crate::weapons::MeleeCleave;
use glam::{Vec2, Vec3};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileOwner {
    Player,
    Enemy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileKind {
    Bullet,
    Grenade,
    Sheep,
    Bomb,
    ToxicSpit,
    AcidOrb,
}

/// Active projectile in the arena.
#[derive(Debug, Clone)]
pub struct Projectile {
    pub id: u32,
    pub owner: ProjectileOwner,
    pub kind: ProjectileKind,
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub damage: f32,
    pub knockback: f32,
    pub is_crit: bool,
    pub is_explosive: bool,
    pub explosion_radius: f32,
    pub pierce_remaining: u8,
    pub cluster_bomblets: u8,
    pub ttl: f32,
    pub color: [f32; 3],
    pub gravity: f32,
    pub chill_duration: f32,
    pub chill_slow_mult: f32,
    pub alive: bool,
}

/// Destructible explosive barrel scattered across the arena (`"prop_explosive_barrel"`).
#[derive(Debug, Clone)]
pub struct BarrelEntity {
    pub id: u32,
    pub pos: Vec3,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub explosion_radius: f32,
    pub explosion_damage: f32,
    pub exploded: bool,
    pub mesh_id: &'static str,
}

impl BarrelEntity {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            id,
            pos: Vec3::new(pos.x, 0.0, pos.z),
            radius: 0.55,
            hp: 30.0,
            max_hp: 30.0,
            explosion_radius: 5.5,
            explosion_damage: 185.0,
            exploded: false,
            mesh_id: "prop_explosive_barrel",
        }
    }
}

/// Tracks kill streak combo multiplier with decay timer.
#[derive(Debug, Clone, Default)]
pub struct ComboTracker {
    pub count: u32,
    pub timer: f32,
    pub best_combo: u32,
}

impl ComboTracker {
    pub fn register_kill(&mut self) {
        self.count += 1;
        self.timer = 3.2;
        if self.count > self.best_combo {
            self.best_combo = self.count;
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if self.timer > 0.0 {
            self.timer = (self.timer - dt).max(0.0);
            if self.timer <= 0.0 {
                self.count = 0;
            }
        }
    }

    #[inline]
    pub fn multiplier(&self) -> f32 {
        (1.0 + (self.count / 5) as f32 * 0.25).min(4.0)
    }
}

/// Describes a zombie or boss killed during combat resolution so simulation can spawn loot & award score.
#[derive(Debug, Clone, Copy)]
pub struct KillRecord {
    pub pos: Vec3,
    pub zombie_index: Option<usize>,
    pub boss_index: Option<usize>,
}

/// Aggregated combat resolution output for one tick.
#[derive(Debug, Default)]
pub struct CombatStepOutput {
    pub kills: Vec<KillRecord>,
    pub audio: Vec<AudioTrigger>,
    pub vfx: Vec<VfxEvent>,
    pub trauma: f32,
}

/// Closest point distance-squared from 2D segment `a..=b` to point `p`.
#[inline]
pub fn segment_point_dist_sq_xz(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-8 {
        return a.distance_squared(p);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    let proj = a + ab * t;
    proj.distance_squared(p)
}

/// Triggers an AoE explosion at `origin`, delegating to `resolve_explosion_chain_coop`.
pub fn resolve_explosion_chain(
    initial_origin: Vec3,
    initial_radius: f32,
    initial_damage: f32,
    hurt_player: bool,
    zombies: &mut [ZombieEntity],
    bosses: &mut [BossEntity],
    barrels: &mut [BarrelEntity],
    player: &mut PlayerState,
    out: &mut CombatStepOutput,
) {
    resolve_explosion_chain_coop(
        initial_origin,
        initial_radius,
        initial_damage,
        hurt_player,
        zombies,
        bosses,
        barrels,
        player,
        &mut [],
        out,
    );
}

/// Co-op aware AoE explosion resolution across `player` and any connected peers.
#[allow(clippy::too_many_arguments)]
pub fn resolve_explosion_chain_coop(
    initial_origin: Vec3,
    initial_radius: f32,
    initial_damage: f32,
    hurt_player: bool,
    zombies: &mut [ZombieEntity],
    bosses: &mut [BossEntity],
    barrels: &mut [BarrelEntity],
    player: &mut PlayerState,
    extra_players: &mut [&mut PlayerState],
    out: &mut CombatStepOutput,
) {
    let mut queue = VecDeque::new();
    queue.push_back((initial_origin, initial_radius, initial_damage, hurt_player));

    while let Some((origin, radius, damage, can_hurt_player)) = queue.pop_front() {
        out.audio.push(AudioTrigger::Explosion(origin));
        out.vfx.push(VfxEvent::Explosion {
            pos: origin,
            radius,
        });
        out.trauma = (out.trauma + 0.35).min(1.0);

        let origin_xz = Vec2::new(origin.x, origin.z);
        let r_sq = radius * radius;

        // Damage zombies inside radius.
        for (zi, z) in zombies.iter_mut().enumerate() {
            if !z.is_alive() {
                continue;
            }
            let z_xz = Vec2::new(z.pos.x, z.pos.z);
            let hit_r = radius + z.radius;
            let dist_sq = z_xz.distance_squared(origin_xz);
            if dist_sq <= hit_r * hit_r {
                let dist = dist_sq.sqrt();
                let falloff = (1.0 - (dist / hit_r) * 0.55).clamp(0.35, 1.0);
                let kb_dir = if dist > 1e-4 {
                    (z.pos - origin) / dist
                } else {
                    Vec3::Z
                };
                let (_, killed) = z.apply_damage(damage * falloff, kb_dir, 9.0, false, true);
                out.vfx.push(VfxEvent::BloodBurst {
                    pos: z.pos + Vec3::Y * 0.8,
                    count: if killed { 14 } else { 7 },
                    scale: z.kind.scale(),
                });
                if killed {
                    out.audio.push(AudioTrigger::ZombieDeath(z.pos));
                    out.vfx.push(VfxEvent::BloodDecal {
                        pos: z.pos,
                        scale: z.kind.scale() * 1.15,
                    });
                    out.vfx.push(VfxEvent::MeatChunks {
                        pos: z.pos + Vec3::Y * 0.45,
                        count: 4,
                    });
                    out.kills.push(KillRecord {
                        pos: z.pos,
                        zombie_index: Some(zi),
                        boss_index: None,
                    });
                }
            }
        }

        // Damage bosses inside radius.
        for (bi, b) in bosses.iter_mut().enumerate() {
            if !b.is_alive() {
                continue;
            }
            let b_xz = Vec2::new(b.pos.x, b.pos.z);
            let hit_r = radius + b.radius;
            let dist_sq = b_xz.distance_squared(origin_xz);
            if dist_sq <= hit_r * hit_r {
                let dist = dist_sq.sqrt();
                let falloff = (1.0 - (dist / hit_r) * 0.45).clamp(0.45, 1.0);
                let kb_dir = (b.pos - origin).normalize_or_zero();
                let (_, killed, enrage) = b.apply_damage(damage * falloff, kb_dir, 5.0);
                if enrage {
                    out.audio.push(AudioTrigger::BossRoar(b.pos));
                }
                if killed {
                    out.audio.push(AudioTrigger::BossRoar(b.pos));
                    out.vfx.push(VfxEvent::MeatChunks {
                        pos: b.pos + Vec3::Y * 0.7,
                        count: 6,
                    });
                    out.kills.push(KillRecord {
                        pos: b.pos,
                        zombie_index: None,
                        boss_index: Some(bi),
                    });
                }
            }
        }

        // Optionally damage standing players (enemy explosions / close barrel blast).
        if can_hurt_player {
            let standing_count = usize::from(player.is_standing())
                + extra_players.iter().filter(|p| p.is_standing()).count();
            for p in std::iter::once(&mut *player).chain(extra_players.iter_mut().map(|x| &mut **x)) {
                if !p.is_standing() {
                    continue;
                }
                let p_xz = Vec2::new(p.position.x, p.position.z);
                let dist = p_xz.distance(origin_xz);
                if dist <= radius + p.radius {
                    let falloff = (1.0 - (dist / (radius + p.radius)) * 0.5).clamp(0.35, 1.0);
                    let other_standing = standing_count > 1;
                    let dealt = p.take_damage_with_coop(damage * 0.45 * falloff, other_standing);
                    if dealt > 0.0 {
                        out.audio.push(AudioTrigger::PlayerHit);
                    }
                }
            }
        }

        // Chain-detonate nearby barrels!
        for barrel in barrels.iter_mut() {
            if barrel.exploded {
                continue;
            }
            let b_xz = Vec2::new(barrel.pos.x, barrel.pos.z);
            if b_xz.distance_squared(origin_xz) <= r_sq + barrel.radius * barrel.radius {
                barrel.exploded = true;
                barrel.hp = 0.0;
                queue.push_back((
                    barrel.pos,
                    barrel.explosion_radius,
                    barrel.explosion_damage,
                    true,
                ));
            }
        }
    }
}

/// Returns closest point on 2D segment `a..=b` to `target_xz` when within `hit_radius`.
#[inline]
fn blade_capsule_contact(seg_a: Vec2, seg_b: Vec2, target_xz: Vec2, hit_radius: f32) -> Option<Vec2> {
    if segment_point_dist_sq_xz(seg_a, seg_b, target_xz) > hit_radius * hit_radius {
        return None;
    }
    let ab = seg_b - seg_a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-8 {
        return Some(seg_a);
    }
    let t = ((target_xz - seg_a).dot(ab) / len_sq).clamp(0.0, 1.0);
    Some(seg_a + ab * t)
}

/// Applies a close-range Chainsaw blade capsule cleave against zombies, bosses, and barrels.
pub fn resolve_melee_cleave(
    cleave: &MeleeCleave,
    zombies: &mut [ZombieEntity],
    bosses: &mut [BossEntity],
    barrels: &mut [BarrelEntity],
    player: &mut PlayerState,
    out: &mut CombatStepOutput,
) {
    let origin_xz = Vec2::new(cleave.origin.x, cleave.origin.z);
    let dir_xz = Vec2::new(cleave.direction.x, cleave.direction.z)
        .try_normalize()
        .unwrap_or(Vec2::Y);
    let half_w = cleave.blade_half_width.max(0.12);
    let blade_len = (cleave.range - half_w).max(0.45);
    let seg_a = origin_xz + dir_xz * 0.30;
    let seg_b = origin_xz + dir_xz * blade_len;
    let spark_y = cleave.origin.y.max(0.5);
    let mut barrel_blasts = Vec::new();

    for (zi, z) in zombies.iter_mut().enumerate() {
        if !z.is_alive() {
            continue;
        }
        let target_xz = Vec2::new(z.pos.x, z.pos.z);
        if let Some(contact) = blade_capsule_contact(seg_a, seg_b, target_xz, z.radius + half_w) {
            let (_, killed) = z.apply_damage(
                cleave.damage,
                cleave.direction,
                cleave.knockback,
                cleave.is_crit,
                false,
            );
            out.audio.push(AudioTrigger::ZombieHit(z.pos));
            out.vfx.push(VfxEvent::HitSpark {
                pos: Vec3::new(contact.x, spark_y, contact.y),
            });
            out.vfx.push(VfxEvent::BloodBurst {
                pos: z.pos + Vec3::Y * 0.9,
                count: if killed { 14 } else { 6 },
                scale: z.kind.scale(),
            });
            if killed {
                if cleave.lifesteal_on_kill > 0.0 {
                    player.heal(cleave.lifesteal_on_kill);
                }
                out.audio.push(AudioTrigger::ZombieDeath(z.pos));
                out.vfx.push(VfxEvent::BloodDecal {
                    pos: z.pos,
                    scale: z.kind.scale(),
                });
                out.vfx.push(VfxEvent::MeatChunks {
                    pos: z.pos + Vec3::Y * 0.45,
                    count: 3,
                });
                out.kills.push(KillRecord {
                    pos: z.pos,
                    zombie_index: Some(zi),
                    boss_index: None,
                });
            }
        }
    }

    for (bi, b) in bosses.iter_mut().enumerate() {
        if !b.is_alive() {
            continue;
        }
        let target_xz = Vec2::new(b.pos.x, b.pos.z);
        if let Some(contact) = blade_capsule_contact(seg_a, seg_b, target_xz, b.radius + half_w) {
            let (_, killed, enrage) =
                b.apply_damage(cleave.damage, cleave.direction, cleave.knockback);
            out.vfx.push(VfxEvent::HitSpark {
                pos: Vec3::new(contact.x, spark_y, contact.y),
            });
            out.vfx.push(VfxEvent::BloodBurst {
                pos: b.pos + Vec3::Y * 1.1,
                count: 8,
                scale: 1.4,
            });
            if enrage {
                out.audio.push(AudioTrigger::BossRoar(b.pos));
            }
            if killed {
                out.audio.push(AudioTrigger::BossRoar(b.pos));
                out.vfx.push(VfxEvent::MeatChunks {
                    pos: b.pos + Vec3::Y * 0.7,
                    count: 6,
                });
                out.kills.push(KillRecord {
                    pos: b.pos,
                    zombie_index: None,
                    boss_index: Some(bi),
                });
            }
        }
    }

    for barrel in barrels.iter_mut() {
        if barrel.exploded {
            continue;
        }
        let target_xz = Vec2::new(barrel.pos.x, barrel.pos.z);
        if let Some(contact) =
            blade_capsule_contact(seg_a, seg_b, target_xz, barrel.radius + half_w)
        {
            out.vfx.push(VfxEvent::HitSpark {
                pos: Vec3::new(contact.x, spark_y, contact.y),
            });
            barrel.hp -= cleave.damage;
            if barrel.hp <= 0.0 {
                barrel.exploded = true;
                barrel_blasts.push((barrel.pos, barrel.explosion_radius, barrel.explosion_damage));
            }
        }
    }

    for (pos, rad, dmg) in barrel_blasts {
        resolve_explosion_chain(pos, rad, dmg, true, zombies, bosses, barrels, player, out);
    }
}

/// Integrates all projectiles for solo runs; delegates to `step_projectiles_coop`.
pub fn step_projectiles(
    projectiles: &mut Vec<Projectile>,
    zombies: &mut [ZombieEntity],
    bosses: &mut [BossEntity],
    barrels: &mut [BarrelEntity],
    player: &mut PlayerState,
    arena_half_extents: Vec2,
    dt: f32,
) -> CombatStepOutput {
    step_projectiles_coop(
        projectiles,
        zombies,
        bosses,
        barrels,
        player,
        &mut [],
        arena_half_extents,
        dt,
    )
}

/// Integrates all projectiles and checks swept hits against zombies, bosses, barrels, and co-op players.
#[allow(clippy::too_many_arguments)]
pub fn step_projectiles_coop(
    projectiles: &mut Vec<Projectile>,
    zombies: &mut [ZombieEntity],
    bosses: &mut [BossEntity],
    barrels: &mut [BarrelEntity],
    player: &mut PlayerState,
    extra_players: &mut [&mut PlayerState],
    arena_half_extents: Vec2,
    dt: f32,
) -> CombatStepOutput {
    let mut out = CombatStepOutput::default();
    let mut pending_explosions: Vec<(Vec3, f32, f32, bool, u8)> = Vec::new();
    let mut cluster_spawns: Vec<Projectile> = Vec::new();

    for proj in projectiles.iter_mut() {
        if !proj.alive {
            continue;
        }
        proj.ttl -= dt;
        if proj.ttl <= 0.0 {
            proj.alive = false;
            if proj.is_explosive {
                if proj.kind == ProjectileKind::Sheep {
                    out.audio.push(AudioTrigger::ExtraSfx("sfx_sheep_explode_1"));
                }
                pending_explosions.push((
                    Vec3::new(proj.pos.x, 0.0, proj.pos.z),
                    proj.explosion_radius,
                    proj.damage,
                    false,
                    proj.cluster_bomblets,
                ));
            }
            continue;
        }

        proj.prev_pos = proj.pos;
        if proj.kind == ProjectileKind::Sheep {
            // Gentle homing toward nearest alive zombie or boss within 10m.
            let proj_xz = Vec2::new(proj.pos.x, proj.pos.z);
            let mut best_target: Option<(f32, Vec2)> = None;
            for z in zombies.iter() {
                if !z.is_alive() {
                    continue;
                }
                let t_xz = Vec2::new(z.pos.x, z.pos.z);
                let d_sq = t_xz.distance_squared(proj_xz);
                if d_sq <= 100.0 && best_target.map_or(true, |(bd, _)| d_sq < bd) {
                    best_target = Some((d_sq, t_xz));
                }
            }
            for b in bosses.iter() {
                if !b.is_alive() {
                    continue;
                }
                let t_xz = Vec2::new(b.pos.x, b.pos.z);
                let d_sq = t_xz.distance_squared(proj_xz);
                if d_sq <= 100.0 && best_target.map_or(true, |(bd, _)| d_sq < bd) {
                    best_target = Some((d_sq, t_xz));
                }
            }
            if let Some((_, target_xz)) = best_target {
                let desired = (target_xz - proj_xz).normalize_or_zero();
                let horiz = Vec2::new(proj.vel.x, proj.vel.z);
                let speed = horiz.length().max(4.0);
                let cur_dir = horiz.normalize_or_zero();
                let steered = (cur_dir + desired * (6.0 * dt)).normalize_or_zero();
                proj.vel.x = steered.x * speed;
                proj.vel.z = steered.y * speed;
            }
            proj.pos.x += proj.vel.x * dt;
            proj.pos.z += proj.vel.z * dt;
            proj.pos.y = 0.25 + (proj.ttl * 11.0).sin().abs() * 0.45;
        } else {
            if proj.gravity != 0.0 {
                proj.vel.y -= proj.gravity * dt;
            }
            proj.pos += proj.vel * dt;
        }

        // Grenade hits ground or Bomb bounces.
        if proj.kind == ProjectileKind::Grenade && proj.pos.y <= 0.1 {
            proj.pos.y = 0.0;
            proj.alive = false;
            pending_explosions.push((
                proj.pos,
                proj.explosion_radius,
                proj.damage,
                false,
                proj.cluster_bomblets,
            ));
            continue;
        }
        if proj.kind == ProjectileKind::Bomb && proj.pos.y <= 0.12 {
            if proj.ttl > 0.28 {
                proj.pos.y = 0.12;
                proj.vel.y = (-proj.vel.y * 0.55).max(3.4);
                proj.vel.x *= 0.84;
                proj.vel.z *= 0.84;
            } else {
                proj.pos.y = 0.0;
                proj.alive = false;
                pending_explosions.push((
                    proj.pos,
                    proj.explosion_radius,
                    proj.damage,
                    false,
                    proj.cluster_bomblets,
                ));
                continue;
            }
        }

        // Out of arena bounds.
        if proj.pos.x.abs() > arena_half_extents.x || proj.pos.z.abs() > arena_half_extents.y {
            proj.alive = false;
            if proj.is_explosive {
                if proj.kind == ProjectileKind::Sheep {
                    out.audio.push(AudioTrigger::ExtraSfx("sfx_sheep_explode_1"));
                }
                pending_explosions.push((
                    Vec3::new(proj.pos.x, 0.0, proj.pos.z),
                    proj.explosion_radius,
                    proj.damage,
                    false,
                    proj.cluster_bomblets,
                ));
            }
            continue;
        }

        let seg_a = Vec2::new(proj.prev_pos.x, proj.prev_pos.z);
        let seg_b = Vec2::new(proj.pos.x, proj.pos.z);
        let dir = Vec3::new(proj.vel.x, 0.0, proj.vel.z).normalize_or_zero();

        match proj.owner {
            ProjectileOwner::Player => {
                let mut hit = false;

                // Check explosive barrels first or alongside enemies.
                for barrel in barrels.iter_mut() {
                    if barrel.exploded {
                        continue;
                    }
                    let b_xz = Vec2::new(barrel.pos.x, barrel.pos.z);
                    let r = proj.radius + barrel.radius;
                    if segment_point_dist_sq_xz(seg_a, seg_b, b_xz) <= r * r {
                        hit = true;
                        proj.alive = false;
                        if proj.is_explosive {
                            if proj.kind == ProjectileKind::Sheep {
                                out.audio.push(AudioTrigger::ExtraSfx("sfx_sheep_explode_1"));
                            }
                            pending_explosions.push((
                                Vec3::new(proj.pos.x, 0.0, proj.pos.z),
                                proj.explosion_radius,
                                proj.damage,
                                false,
                                proj.cluster_bomblets,
                            ));
                        } else {
                            barrel.hp -= proj.damage;
                            out.vfx.push(VfxEvent::HitSpark { pos: barrel.pos + Vec3::Y * 0.7 });
                            if barrel.hp <= 0.0 {
                                barrel.exploded = true;
                                pending_explosions.push((
                                    barrel.pos,
                                    barrel.explosion_radius,
                                    barrel.explosion_damage,
                                    true,
                                    0,
                                ));
                            }
                        }
                        break;
                    }
                }

                if hit {
                    continue;
                }

                // Check zombies.
                for (zi, z) in zombies.iter_mut().enumerate() {
                    if !z.is_alive() {
                        continue;
                    }
                    let z_xz = Vec2::new(z.pos.x, z.pos.z);
                    let r = proj.radius + z.radius;
                    if segment_point_dist_sq_xz(seg_a, seg_b, z_xz) <= r * r {
                        hit = true;
                        if proj.is_explosive {
                            proj.alive = false;
                            if proj.kind == ProjectileKind::Sheep {
                                out.audio.push(AudioTrigger::ExtraSfx("sfx_sheep_explode_1"));
                            }
                            pending_explosions.push((
                                Vec3::new(proj.pos.x, 0.0, proj.pos.z),
                                proj.explosion_radius,
                                proj.damage,
                                false,
                                proj.cluster_bomblets,
                            ));
                        } else {
                            let (_, killed) = z.apply_damage(
                                proj.damage,
                                dir,
                                proj.knockback,
                                proj.is_crit,
                                false,
                            );
                            if proj.chill_duration > 0.0 && !killed {
                                z.apply_slow(proj.chill_duration, proj.chill_slow_mult);
                            }
                            out.audio.push(AudioTrigger::ZombieHit(z.pos));
                            out.vfx.push(VfxEvent::BloodBurst {
                                pos: Vec3::new(z.pos.x, 1.0, z.pos.z),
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
                            if proj.pierce_remaining > 0 {
                                proj.pierce_remaining -= 1;
                                proj.damage *= 0.85;
                                proj.pos += dir * (z.radius + 0.45);
                            } else {
                                proj.alive = false;
                            }
                        }
                        break;
                    }
                }

                if hit {
                    continue;
                }

                // Check bosses.
                for (bi, b) in bosses.iter_mut().enumerate() {
                    if !b.is_alive() {
                        continue;
                    }
                    let b_xz = Vec2::new(b.pos.x, b.pos.z);
                    let r = proj.radius + b.radius;
                    if segment_point_dist_sq_xz(seg_a, seg_b, b_xz) <= r * r {
                        if proj.is_explosive {
                            proj.alive = false;
                            if proj.kind == ProjectileKind::Sheep {
                                out.audio.push(AudioTrigger::ExtraSfx("sfx_sheep_explode_1"));
                            }
                            pending_explosions.push((
                                Vec3::new(proj.pos.x, 0.0, proj.pos.z),
                                proj.explosion_radius,
                                proj.damage,
                                false,
                                proj.cluster_bomblets,
                            ));
                        } else {
                            let (_, killed, enrage) =
                                b.apply_damage(proj.damage, dir, proj.knockback);
                            if proj.chill_duration > 0.0 && !killed {
                                b.apply_slow(proj.chill_duration, proj.chill_slow_mult);
                            }
                            out.vfx.push(VfxEvent::HitSpark {
                                pos: Vec3::new(proj.pos.x, 1.1, proj.pos.z),
                            });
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
                            if proj.pierce_remaining > 0 {
                                proj.pierce_remaining -= 1;
                                proj.damage *= 0.85;
                                proj.pos += dir * (b.radius + 0.45);
                            } else {
                                proj.alive = false;
                            }
                        }
                        break;
                    }
                }
            }
            ProjectileOwner::Enemy => {
                let standing_count = usize::from(player.is_standing())
                    + extra_players.iter().filter(|p| p.is_standing()).count();
                for p in std::iter::once(&mut *player).chain(extra_players.iter_mut().map(|x| &mut **x)) {
                    if !p.is_standing() {
                        continue;
                    }
                    let p_xz = Vec2::new(p.position.x, p.position.z);
                    let r = proj.radius + p.radius;
                    if segment_point_dist_sq_xz(seg_a, seg_b, p_xz) <= r * r {
                        proj.alive = false;
                        let other_standing = standing_count > 1;
                        let dealt = p.take_damage_with_coop(proj.damage, other_standing);
                        if dealt > 0.0 {
                            out.audio.push(AudioTrigger::PlayerHit);
                            out.vfx.push(VfxEvent::HitSpark {
                                pos: p.position + Vec3::Y * 1.0,
                            });
                        }
                        break;
                    }
                }
            }
        }
    }

    for (pos, radius, damage, hurt_player, clusters) in pending_explosions {
        resolve_explosion_chain_coop(
            pos,
            radius,
            damage,
            hurt_player,
            zombies,
            bosses,
            barrels,
            player,
            extra_players,
            &mut out,
        );
        for c in 0..clusters {
            let ang = (c as f32) * std::f32::consts::FRAC_PI_2 + 0.35;
            let vel = Vec3::new(ang.cos() * 7.5, 4.6, ang.sin() * 7.5);
            let origin = Vec3::new(pos.x, 0.45, pos.z);
            cluster_spawns.push(Projectile {
                id: 900_000 + u32::from(c),
                owner: ProjectileOwner::Player,
                kind: ProjectileKind::Grenade,
                pos: origin,
                prev_pos: origin,
                vel,
                radius: 0.20,
                damage: damage * 0.45,
                knockback: 5.0,
                is_crit: false,
                is_explosive: true,
                explosion_radius: 2.6,
                pierce_remaining: 0,
                cluster_bomblets: 0,
                ttl: 0.55,
                color: [1.0, 0.38, 0.12],
                gravity: 14.5,
                chill_duration: 0.0,
                chill_slow_mult: 1.0,
                alive: true,
            });
        }
    }

    projectiles.retain(|p| p.alive);
    projectiles.extend(cluster_spawns);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CharacterId, ZombieKind};

    #[test]
    fn explosive_barrel_chain_detonation_destroys_linked_barrels_and_zombies() {
        let mut player = PlayerState::new(CharacterId::JohnHero, 0.0, 0.0, 0.0);
        player.position = Vec3::new(-25.0, 0.0, 0.0);

        let mut zombies = vec![ZombieEntity::new(
            1,
            ZombieKind::Basic,
            Vec3::new(6.0, 0.0, 0.0),
            1.0,
            1.0,
            1.0,
        )];
        let mut bosses = Vec::new();
        let mut barrels = vec![
            BarrelEntity::new(1, Vec3::new(0.0, 0.0, 0.0)),
            BarrelEntity::new(2, Vec3::new(4.2, 0.0, 0.0)),
        ];

        let mut projectiles = vec![Projectile {
            id: 1,
            owner: ProjectileOwner::Player,
            kind: ProjectileKind::Bullet,
            pos: Vec3::new(-1.0, 0.8, 0.0),
            prev_pos: Vec3::new(-1.0, 0.8, 0.0),
            vel: Vec3::new(40.0, 0.0, 0.0),
            radius: 0.15,
            damage: 35.0,
            knockback: 2.0,
            is_crit: false,
            is_explosive: false,
            explosion_radius: 0.0,
            pierce_remaining: 0,
            cluster_bomblets: 0,
            ttl: 1.0,
            color: [1.0, 1.0, 0.5],
            gravity: 0.0,
            chill_duration: 0.0,
            chill_slow_mult: 1.0,
            alive: true,
        }];

        let out = step_projectiles(
            &mut projectiles,
            &mut zombies,
            &mut bosses,
            &mut barrels,
            &mut player,
            Vec2::new(40.0, 40.0),
            0.05,
        );

        assert!(barrels[0].exploded, "first barrel should explode");
        assert!(barrels[1].exploded, "second barrel should chain-detonate");
        assert!(!zombies[0].is_alive(), "zombie near chain-detonated barrel should die");
        assert_eq!(out.kills.len(), 1);
    }

    #[test]
    fn chainsaw_hitbox_matches_blade_and_ignores_distant_or_rear_targets() {
        let mut player = PlayerState::new(CharacterId::JohnHero, 0.0, 0.0, 0.0);
        let mut zombies = vec![
            ZombieEntity::new(1, ZombieKind::Basic, Vec3::new(0.0, 0.0, 1.25), 1.0, 1.0, 1.0),
            ZombieEntity::new(2, ZombieKind::Basic, Vec3::new(0.0, 0.0, 2.3), 1.0, 1.0, 1.0),
            ZombieEntity::new(3, ZombieKind::Basic, Vec3::new(0.0, 0.0, -0.8), 1.0, 1.0, 1.0),
        ];
        let mut bosses = Vec::new();
        let mut barrels = vec![BarrelEntity::new(1, Vec3::new(0.0, 0.0, -0.8))];
        let mut out = CombatStepOutput::default();

        let cleave = MeleeCleave {
            origin: Vec3::new(0.0, 0.52, 0.0),
            direction: Vec3::Z,
            range: 1.35,
            blade_half_width: 0.22,
            cos_half_angle: (0.62 * 0.5_f32).cos(),
            damage: 34.0,
            knockback: 4.2,
            is_crit: false,
            lifesteal_on_kill: 0.0,
        };

        resolve_melee_cleave(
            &cleave,
            &mut zombies,
            &mut bosses,
            &mut barrels,
            &mut player,
            &mut out,
        );

        assert!(zombies[0].hp < zombies[0].max_hp, "front zombie at 1.25m should be hit");
        assert_eq!(zombies[1].hp, zombies[1].max_hp, "distant zombie at 2.3m should not be hit");
        assert_eq!(zombies[2].hp, zombies[2].max_hp, "rear zombie at -0.8m should not be hit");
        assert_eq!(barrels[0].hp, barrels[0].max_hp, "rear barrel at -0.8m should not be hit");
        assert!(
            out.vfx.iter().any(|ev| matches!(ev, VfxEvent::HitSpark { pos } if pos.z <= 1.35)),
            "contact HitSpark should spawn on blade within z <= 1.35"
        );
    }
}
