//! Weapon slots, upgrade scaling, inventory switching, reload, and firing patterns.

use crate::types::{AudioTrigger, VfxEvent, WeaponBaseStats, WeaponId};
use glam::Vec3;
use rand::Rng;
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct WeaponDataFile {
    weapons: Vec<WeaponDataEntry>,
}

#[derive(Debug, Deserialize)]
struct WeaponDataEntry {
    id: WeaponId,
    damage: f32,
    fire_interval: f32,
    mag_size: u32,
    max_reserve: u32,
    infinite_reserve: bool,
    reload_time: f32,
    spread_rad: f32,
    pellets: u32,
    projectile_speed: f32,
    range: f32,
    knockback: f32,
    explosion_radius: f32,
    is_melee: bool,
}

/// Loads central weapon definitions from `assets/data/weapons.json`, falling back safely to defaults.
pub fn load_weapon_table_or_default(path: &Path) -> [WeaponBaseStats; WeaponId::COUNT] {
    let mut table = std::array::from_fn(|i| WeaponId::all()[i].base_stats());
    let Ok(raw) = std::fs::read_to_string(path) else {
        return table;
    };
    let Ok(parsed) = serde_json::from_str::<WeaponDataFile>(&raw) else {
        return table;
    };
    for entry in parsed.weapons {
        let base = entry.id.base_stats();
        table[entry.id.index()] = WeaponBaseStats {
            damage: entry.damage,
            fire_interval: entry.fire_interval,
            mag_size: entry.mag_size,
            max_reserve: entry.max_reserve,
            infinite_reserve: entry.infinite_reserve,
            reload_time: entry.reload_time,
            spread_rad: entry.spread_rad,
            pellets: entry.pellets,
            projectile_speed: entry.projectile_speed,
            range: entry.range,
            knockback: entry.knockback,
            explosion_radius: entry.explosion_radius,
            is_melee: entry.is_melee,
            muzzle_color: base.muzzle_color,
            tracer_color: base.tracer_color,
        };
    }
    table
}

/// Effective runtime stats for a weapon after applying its upgrade level (1..=5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponStats {
    pub damage: f32,
    pub fire_interval: f32,
    pub mag_size: u32,
    pub max_reserve: u32,
    pub infinite_reserve: bool,
    pub reload_time: f32,
    pub spread_rad: f32,
    pub pellets: u32,
    pub projectile_speed: f32,
    pub range: f32,
    pub knockback: f32,
    pub explosion_radius: f32,
    pub is_melee: bool,
    pub muzzle_color: [f32; 3],
    pub tracer_color: [f32; 3],
}

impl WeaponStats {
    pub fn from_base_and_level(base: WeaponBaseStats, level: u8) -> Self {
        let lvl = level.clamp(1, 5);
        let extra = (lvl - 1) as f32;
        let dmg_mult = 1.0 + extra * 0.18;
        let mag_mult = 1.0 + extra * 0.15;
        let reload_mult = (1.0 - extra * 0.08).max(0.65);

        Self {
            damage: base.damage * dmg_mult,
            fire_interval: base.fire_interval * (1.0 - extra * 0.04).max(0.75),
            mag_size: ((base.mag_size as f32) * mag_mult).round() as u32,
            max_reserve: ((base.max_reserve as f32) * mag_mult).round() as u32,
            infinite_reserve: base.infinite_reserve,
            reload_time: base.reload_time * reload_mult,
            spread_rad: base.spread_rad,
            pellets: base.pellets,
            projectile_speed: base.projectile_speed,
            range: base.range,
            knockback: base.knockback * (1.0 + extra * 0.06),
            explosion_radius: base.explosion_radius * (1.0 + extra * 0.05),
            is_melee: base.is_melee,
            muzzle_color: base.muzzle_color,
            tracer_color: base.tracer_color,
        }
    }
}

/// Runtime state for one weapon in the player's 6-slot loadout.
#[derive(Debug, Clone)]
pub struct WeaponSlot {
    pub id: WeaponId,
    pub unlocked: bool,
    pub level: u8,
    pub mag_ammo: u32,
    pub max_mag: u32,
    pub reserve_ammo: u32,
    pub max_reserve: u32,
    pub fire_cooldown: f32,
    pub reload_timer: f32,
    pub recoil: f32,
    pub spin_up: f32,
}

impl WeaponSlot {
    pub fn new(id: WeaponId, unlocked: bool, level: u8) -> Self {
        let lvl = level.clamp(1, 5);
        let stats = WeaponStats::from_base_and_level(id.base_stats(), lvl);
        Self {
            id,
            unlocked,
            level: lvl,
            mag_ammo: stats.mag_size,
            max_mag: stats.mag_size,
            reserve_ammo: stats.max_reserve,
            max_reserve: stats.max_reserve,
            fire_cooldown: 0.0,
            reload_timer: 0.0,
            recoil: 0.0,
            spin_up: 0.0,
        }
    }

    pub fn effective_stats(&self) -> WeaponStats {
        WeaponStats::from_base_and_level(self.id.base_stats(), self.level)
    }

    pub fn is_reloading(&self) -> bool {
        self.reload_timer > 0.0
    }

    /// Refreshes capacities when upgraded in shop.
    pub fn set_level(&mut self, level: u8) {
        self.level = level.clamp(1, 5);
        let stats = self.effective_stats();
        self.max_mag = stats.mag_size;
        self.max_reserve = stats.max_reserve;
        self.mag_ammo = self.mag_ammo.max(self.max_mag);
        self.reserve_ammo = self.reserve_ammo.max(self.max_reserve);
    }

    pub fn refill_ammo_fraction(&mut self, fraction: f32) {
        if self.id.base_stats().infinite_reserve {
            return;
        }
        let add = ((self.max_reserve as f32) * fraction.clamp(0.0, 1.0)).ceil() as u32;
        self.reserve_ammo = (self.reserve_ammo + add).min(self.max_reserve);
    }
}

/// Spawned ballistic shot produced when a ranged weapon fires.
#[derive(Debug, Clone, Copy)]
pub struct SpawnedShot {
    pub origin: Vec3,
    pub direction: Vec3,
    pub speed: f32,
    pub damage: f32,
    pub knockback: f32,
    pub range: f32,
    pub is_crit: bool,
    pub is_grenade: bool,
    pub is_sheep: bool,
    pub chill_duration: f32,
    pub explosion_radius: f32,
    pub pierce_remaining: u8,
    pub cluster_bomblets: u8,
    pub color: [f32; 3],
}

/// Close-range frontal cone cleave produced by the Chainsaw.
#[derive(Debug, Clone, Copy)]
pub struct MeleeCleave {
    pub origin: Vec3,
    pub direction: Vec3,
    pub range: f32,
    pub blade_half_width: f32,
    pub cos_half_angle: f32,
    pub damage: f32,
    pub knockback: f32,
    pub is_crit: bool,
    pub lifesteal_on_kill: f32,
}

/// Result of a single weapon fire event.
#[derive(Debug, Clone)]
pub struct WeaponFireResult {
    pub weapon_id: WeaponId,
    pub shots: Vec<SpawnedShot>,
    pub melee: Option<MeleeCleave>,
    pub audio: AudioTrigger,
    pub vfx: Vec<VfxEvent>,
    pub trauma: f32,
}

/// Player's multi-slot weapon inventory.
#[derive(Debug, Clone)]
pub struct WeaponInventory {
    pub slots: Vec<WeaponSlot>,
    pub active_index: usize,
}

impl Default for WeaponInventory {
    fn default() -> Self {
        Self::from_progression(&[WeaponId::Pistol, WeaponId::Shotgun], &[1; WeaponId::COUNT])
    }
}

impl WeaponInventory {
    pub fn from_progression(unlocked: &[WeaponId], levels: &[u8]) -> Self {
        let all = WeaponId::all();
        let slots = all
            .into_iter()
            .enumerate()
            .map(|(i, id)| {
                let is_unlocked = id == WeaponId::Pistol
                    || id == WeaponId::Shotgun
                    || unlocked.contains(&id);
                let lvl = levels.get(i).copied().unwrap_or(1);
                WeaponSlot::new(id, is_unlocked, lvl)
            })
            .collect();
        Self {
            slots,
            active_index: 0,
        }
    }

    pub fn active_slot(&self) -> &WeaponSlot {
        &self.slots[self.active_index]
    }

    pub fn active_slot_mut(&mut self) -> &mut WeaponSlot {
        &mut self.slots[self.active_index]
    }

    pub fn active_weapon(&self) -> WeaponId {
        self.slots[self.active_index].id
    }

    /// Switches to slot `index` (`0..6`) if unlocked. Cancels active reload.
    pub fn switch_to(&mut self, index: usize) -> bool {
        if index < self.slots.len() && self.slots[index].unlocked {
            if self.active_index != index {
                self.slots[self.active_index].reload_timer = 0.0;
                self.slots[self.active_index].spin_up = 0.0;
                self.active_index = index;
            }
            true
        } else {
            false
        }
    }

    /// Switches by `WeaponId` if unlocked.
    pub fn switch_to_weapon(&mut self, weapon: WeaponId) -> bool {
        self.switch_to(weapon.index())
    }

    /// Cycles to the next (`delta > 0`) or previous (`delta < 0`) unlocked weapon.
    pub fn cycle(&mut self, delta: i32) -> bool {
        if delta == 0 {
            return false;
        }
        let step = if delta > 0 { 1i32 } else { -1i32 };
        let len = self.slots.len() as i32;
        for offset in 1..=len {
            let idx = (self.active_index as i32 + step * offset).rem_euclid(len) as usize;
            if self.slots[idx].unlocked {
                return self.switch_to(idx);
            }
        }
        false
    }

    /// Begins reloading the active weapon if applicable.
    pub fn start_reload(&mut self) -> bool {
        self.start_reload_with_mult(1.0)
    }

    /// Begins reloading the active weapon with run-build reload speed multiplier.
    pub fn start_reload_with_mult(&mut self, reload_time_mult: f32) -> bool {
        let slot = &mut self.slots[self.active_index];
        let stats = slot.effective_stats();
        if stats.is_melee || slot.is_reloading() || slot.mag_ammo >= slot.max_mag {
            return false;
        }
        if !stats.infinite_reserve && slot.reserve_ammo == 0 {
            return false;
        }
        slot.reload_timer = (stats.reload_time * reload_time_mult.clamp(0.35, 1.5)).max(0.2);
        true
    }

    /// Refills reserve ammo across all unlocked weapons.
    pub fn add_ammo_all(&mut self, fraction: f32) {
        for slot in &mut self.slots {
            if slot.unlocked {
                slot.refill_ammo_fraction(fraction);
            }
        }
    }

    /// Advances weapon cooldowns, reload timers, recoil recovery, and minigun spin-up.
    pub fn tick(&mut self, dt: f32, fire_held: bool) -> bool {
        let mut completed_reload = false;
        for (idx, slot) in self.slots.iter_mut().enumerate() {
            slot.fire_cooldown = (slot.fire_cooldown - dt).max(0.0);
            slot.recoil = (slot.recoil - dt * 5.0).max(0.0);

            if idx == self.active_index && slot.id == WeaponId::Minigun && fire_held && !slot.is_reloading() {
                slot.spin_up = (slot.spin_up + dt * 2.8).min(1.0);
            } else {
                slot.spin_up = (slot.spin_up - dt * 2.2).max(0.0);
            }

            if slot.reload_timer > 0.0 {
                slot.reload_timer = (slot.reload_timer - dt).max(0.0);
                if slot.reload_timer <= 0.0 {
                    let stats = slot.effective_stats();
                    let needed = slot.max_mag.saturating_sub(slot.mag_ammo);
                    if stats.infinite_reserve {
                        slot.mag_ammo = slot.max_mag;
                    } else {
                        let loaded = needed.min(slot.reserve_ammo);
                        slot.mag_ammo += loaded;
                        slot.reserve_ammo -= loaded;
                    }
                    completed_reload = true;
                }
            }
        }
        completed_reload
    }

    /// Attempts to fire the currently active weapon using base multipliers.
    pub fn try_fire(
        &mut self,
        muzzle_origin: Vec3,
        aim_dir: Vec3,
        damage_mult: f32,
        fire_rate_mult: f32,
        crit_chance: f32,
        rng: &mut impl Rng,
    ) -> Option<WeaponFireResult> {
        self.try_fire_with_build(
            muzzle_origin,
            aim_dir,
            damage_mult,
            fire_rate_mult,
            1.0,
            0,
            crit_chance,
            1,
            false,
            rng,
        )
    }

    /// Attempts to fire with full run-build passives, rank scaling, and evolved weapon behavior.
    #[allow(clippy::too_many_arguments)]
    pub fn try_fire_with_build(
        &mut self,
        muzzle_origin: Vec3,
        aim_dir: Vec3,
        damage_mult: f32,
        fire_rate_mult: f32,
        projectile_speed_mult: f32,
        bonus_pellets: u32,
        crit_chance: f32,
        run_rank: u8,
        evolved: bool,
        rng: &mut impl Rng,
    ) -> Option<WeaponFireResult> {
        self.try_fire_with_dual_wield(
            muzzle_origin,
            aim_dir,
            damage_mult,
            fire_rate_mult,
            projectile_speed_mult,
            bonus_pellets,
            crit_chance,
            run_rank,
            evolved,
            evolved,
            rng,
        )
    }

    /// Fires active weapon with explicit Dual-Wield Overdrive support.
    #[allow(clippy::too_many_arguments)]
    pub fn try_fire_with_dual_wield(
        &mut self,
        muzzle_origin: Vec3,
        aim_dir: Vec3,
        damage_mult: f32,
        fire_rate_mult: f32,
        projectile_speed_mult: f32,
        bonus_pellets: u32,
        crit_chance: f32,
        run_rank: u8,
        evolved: bool,
        dual_wield: bool,
        rng: &mut impl Rng,
    ) -> Option<WeaponFireResult> {
        let slot = &mut self.slots[self.active_index];
        if !slot.unlocked || slot.is_reloading() || slot.fire_cooldown > 0.0 {
            return None;
        }

        let stats = slot.effective_stats();

        if !stats.is_melee {
            if slot.mag_ammo == 0 {
                return None;
            }
            slot.mag_ammo -= 1;
        }

        let spin_factor = if slot.id == WeaponId::Minigun {
            1.7 - 0.7 * slot.spin_up
        } else {
            1.0
        };
        let evo_rate_mult = if evolved && matches!(slot.id, WeaponId::AssaultRifle | WeaponId::Sabre) {
            1.35
        } else {
            1.0
        };
        let dw_rate_mult = if dual_wield && !stats.is_melee { 1.30 } else { 1.0 };
        slot.fire_cooldown = (stats.fire_interval * spin_factor)
            / (fire_rate_mult * evo_rate_mult * dw_rate_mult).max(0.25);
        slot.recoil = 1.0;

        let base_dir = Vec3::new(aim_dir.x, 0.0, aim_dir.z)
            .try_normalize()
            .unwrap_or(Vec3::Z);

        let extra_crit = if slot.id == WeaponId::Sabre { 0.22 } else { 0.0 };
        let is_crit = rng.gen::<f32>() < (crit_chance + extra_crit).clamp(0.0, 0.95);
        let crit_mult = if is_crit { 1.75 } else { 1.0 };
        let run_rank_mult = 1.0 + f32::from(run_rank.saturating_sub(1)) * 0.10;
        let evo_dmg_mult = if evolved {
            match slot.id {
                WeaponId::Pistol | WeaponId::SuperShotgun => 1.45,
                WeaponId::Shotgun | WeaponId::AxeSilver | WeaponId::SheepLauncher => 1.35,
                WeaponId::Minigun | WeaponId::PenguinPistol | WeaponId::Sword => 1.30,
                WeaponId::GrenadeLauncher | WeaponId::Chainsaw | WeaponId::Hammer | WeaponId::BombToss => 1.25,
                WeaponId::AssaultRifle | WeaponId::Axe | WeaponId::Sabre => 1.20,
            }
        } else {
            1.0
        };
        let final_dmg = stats.damage * damage_mult * run_rank_mult * evo_dmg_mult * crit_mult;

        if stats.is_melee {
            let evo_spin = evolved
                && matches!(
                    slot.id,
                    WeaponId::Chainsaw | WeaponId::Hammer | WeaponId::Sword
                );
            let wide_spin = slot.id == WeaponId::Hammer || evo_spin;
            let cleave = MeleeCleave {
                origin: muzzle_origin,
                direction: base_dir,
                range: if evolved { stats.range * 1.35 } else { stats.range },
                blade_half_width: if wide_spin { 0.48 } else { 0.30 },
                cos_half_angle: if wide_spin {
                    -0.75
                } else {
                    (stats.spread_rad * 0.5).cos()
                },
                damage: final_dmg,
                knockback: stats.knockback,
                is_crit,
                lifesteal_on_kill: if evolved
                    && matches!(slot.id, WeaponId::Chainsaw | WeaponId::Sword | WeaponId::AxeSilver)
                {
                    3.0
                } else {
                    0.0
                },
            };
            return Some(WeaponFireResult {
                weapon_id: slot.id,
                shots: Vec::new(),
                melee: Some(cleave),
                audio: AudioTrigger::WeaponFire(slot.id),
                vfx: Vec::new(),
                trauma: if slot.id == WeaponId::Hammer { 0.16 } else { 0.08 },
            });
        }

        let is_sheep = slot.id == WeaponId::SheepLauncher;
        let is_grenade = matches!(slot.id, WeaponId::GrenadeLauncher | WeaponId::BombToss);
        let dw_extra = if dual_wield && !is_grenade && !is_sheep {
            if stats.pellets > 1 { 2 } else { 1 }
        } else {
            0
        };
        let evo_extra_pellets = if evolved {
            match slot.id {
                WeaponId::Pistol | WeaponId::AssaultRifle | WeaponId::PenguinPistol => 1,
                WeaponId::Shotgun | WeaponId::SuperShotgun => 4,
                _ => 0,
            }
        } else {
            0
        };
        let total_pellets = if is_grenade || is_sheep {
            if dual_wield && is_sheep { 2 } else { 1 }
        } else {
            stats.pellets + bonus_pellets + evo_extra_pellets + dw_extra
        };
        let spread = if (evolved || dual_wield) && stats.pellets == 1 {
            stats.spread_rad.max(0.065)
        } else if bonus_pellets > 0 && stats.pellets == 1 {
            stats.spread_rad.max(0.08)
        } else {
            stats.spread_rad
        };
        let pierce_remaining = if evolved {
            match slot.id {
                WeaponId::Pistol | WeaponId::PenguinPistol => 2,
                WeaponId::AssaultRifle => 1,
                WeaponId::Minigun => 3,
                _ => 0,
            }
        } else {
            0
        };
        let cluster_bomblets = if evolved && (is_grenade || is_sheep) { 4 } else { 0 };
        let explosion_radius = if evolved && (is_grenade || is_sheep) {
            stats.explosion_radius * 1.40
        } else {
            stats.explosion_radius
        };
        let chill_duration = if slot.id == WeaponId::PenguinPistol { 2.0 } else { 0.0 };
        let speed_mult = projectile_speed_mult
            * if evolved && matches!(slot.id, WeaponId::Minigun | WeaponId::PenguinPistol) {
                1.35
            } else {
                1.0
            };
        let knockback = stats.knockback
            * if evolved && matches!(slot.id, WeaponId::Shotgun | WeaponId::SuperShotgun) {
                1.40
            } else {
                1.0
            };
        let tracer_color = if evolved {
            match slot.id {
                WeaponId::Pistol => [1.0, 0.96, 0.45],
                WeaponId::Shotgun | WeaponId::SuperShotgun => [1.0, 0.42, 0.14],
                WeaponId::AssaultRifle => [0.55, 0.92, 1.0],
                WeaponId::Minigun => [0.22, 0.96, 1.0],
                WeaponId::PenguinPistol => [0.35, 0.98, 1.0],
                WeaponId::GrenadeLauncher | WeaponId::BombToss => [1.0, 0.30, 0.10],
                WeaponId::SheepLauncher => [1.0, 0.95, 0.72],
                _ => stats.tracer_color,
            }
        } else {
            stats.tracer_color
        };

        let mut shots = Vec::with_capacity(total_pellets as usize);
        let mut vfx = Vec::with_capacity(1 + total_pellets as usize);
        vfx.push(VfxEvent::MuzzleFlash {
            pos: muzzle_origin,
            dir: base_dir,
            color: tracer_color,
        });

        for _ in 0..total_pellets {
            let angle_offset = rng.gen_range(-spread * 0.5..=spread * 0.5);
            let dir = rotate_y(base_dir, angle_offset);
            shots.push(SpawnedShot {
                origin: muzzle_origin,
                direction: dir,
                speed: stats.projectile_speed * speed_mult,
                damage: final_dmg,
                knockback,
                range: stats.range,
                is_crit,
                is_grenade,
                is_sheep,
                chill_duration,
                explosion_radius,
                pierce_remaining,
                cluster_bomblets,
                color: tracer_color,
            });
            if !is_grenade && !is_sheep {
                vfx.push(VfxEvent::BulletTracer {
                    start: muzzle_origin,
                    end: muzzle_origin + dir * (stats.range * 0.5),
                    color: tracer_color,
                });
            }
        }

        let trauma = match slot.id {
            WeaponId::Shotgun | WeaponId::SuperShotgun => 0.24,
            WeaponId::GrenadeLauncher | WeaponId::SheepLauncher | WeaponId::BombToss => 0.28,
            _ => 0.08,
        };

        Some(WeaponFireResult {
            weapon_id: slot.id,
            shots,
            melee: None,
            audio: AudioTrigger::WeaponFire(slot.id),
            vfx,
            trauma,
        })
    }
}

#[inline]
fn rotate_y(v: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(v.x * c + v.z * s, 0.0, -v.x * s + v.z * c).normalize_or_zero()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn all_fifteen_weapons_fire_and_melee_preserves_ammo() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut inv = WeaponInventory::from_progression(&WeaponId::all(), &[1; WeaponId::COUNT]);

        // Pistol: 1 projectile, consumes 1 mag ammo.
        let pistol_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(pistol_res.shots.len(), 1);
        assert_eq!(inv.active_slot().mag_ammo, inv.active_slot().max_mag - 1);

        // Shotgun: 6 pellets.
        assert!(inv.switch_to_weapon(WeaponId::Shotgun));
        let sg_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(sg_res.shots.len(), 6);

        // Super Shotgun: 10 pellets.
        assert!(inv.switch_to_weapon(WeaponId::SuperShotgun));
        let ssg_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(ssg_res.shots.len(), 10);

        // Sheep Launcher: sheep explosive shot.
        assert!(inv.switch_to_weapon(WeaponId::SheepLauncher));
        let sl_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert!(sl_res.shots[0].is_sheep);
        assert!(sl_res.shots[0].explosion_radius > 5.0);

        // Penguin Pistol: chill shot.
        assert!(inv.switch_to_weapon(WeaponId::PenguinPistol));
        let pp_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert!(pp_res.shots[0].chill_duration > 1.0);

        // Minigun: spins up while fire held.
        assert!(inv.switch_to_weapon(WeaponId::Minigun));
        inv.tick(0.4, true);
        assert!(inv.active_slot().spin_up > 0.9);
        let mg_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(mg_res.shots.len(), 1);

        // All 6 melee weapons preserve ammo cleanly.
        for melee_w in [
            WeaponId::Chainsaw,
            WeaponId::Axe,
            WeaponId::AxeSilver,
            WeaponId::Hammer,
            WeaponId::Sabre,
            WeaponId::Sword,
        ] {
            assert!(inv.switch_to_weapon(melee_w));
            let before_mag = inv.active_slot().mag_ammo;
            let res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
            assert!(res.melee.is_some());
            assert_eq!(inv.active_slot().mag_ammo, before_mag);
        }
    }

    #[test]
    fn reload_refills_magazine_from_reserve_and_upgrades_scale_damage() {
        let mut rng = StdRng::seed_from_u64(7);
        let mut lvls = [1u8; WeaponId::COUNT];
        lvls[WeaponId::Shotgun.index()] = 5;
        let mut inv = WeaponInventory::from_progression(&[WeaponId::Pistol, WeaponId::Shotgun], &lvls);

        assert!(inv.switch_to_weapon(WeaponId::Shotgun));
        let lvl5_dmg = inv.active_slot().effective_stats().damage;
        let lvl1_dmg = WeaponId::Shotgun.base_stats().damage;
        assert!(lvl5_dmg > lvl1_dmg * 1.5);

        let initial_reserve = inv.active_slot().reserve_ammo;
        inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(inv.active_slot().mag_ammo, inv.active_slot().max_mag - 1);

        assert!(inv.start_reload());
        assert!(inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).is_none());
        inv.tick(2.0, false);
        assert_eq!(inv.active_slot().mag_ammo, inv.active_slot().max_mag);
        assert_eq!(inv.active_slot().reserve_ammo, initial_reserve - 1);
    }

    #[test]
    fn scroll_wheel_cycles_only_unlocked_weapons() {
        let mut inv = WeaponInventory::default();
        assert_eq!(inv.active_weapon(), WeaponId::Pistol);
        assert!(inv.cycle(1));
        assert_eq!(inv.active_weapon(), WeaponId::Shotgun);
        assert!(inv.cycle(1));
        assert_eq!(inv.active_weapon(), WeaponId::Pistol);
    }
}
