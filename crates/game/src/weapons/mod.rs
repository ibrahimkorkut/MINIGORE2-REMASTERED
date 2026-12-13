//! Weapon slots, upgrade scaling, inventory switching, reload, and firing patterns.

use crate::types::{AudioTrigger, VfxEvent, WeaponBaseStats, WeaponId};
use glam::Vec3;
use rand::Rng;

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
    pub explosion_radius: f32,
    pub color: [f32; 3],
}

/// Close-range frontal cone cleave produced by the Chainsaw.
#[derive(Debug, Clone, Copy)]
pub struct MeleeCleave {
    pub origin: Vec3,
    pub direction: Vec3,
    pub range: f32,
    pub cos_half_angle: f32,
    pub damage: f32,
    pub knockback: f32,
    pub is_crit: bool,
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

/// Player's 6-slot weapon inventory.
#[derive(Debug, Clone)]
pub struct WeaponInventory {
    pub slots: [WeaponSlot; 6],
    pub active_index: usize,
}

impl Default for WeaponInventory {
    fn default() -> Self {
        Self::from_progression(&[WeaponId::Pistol, WeaponId::Shotgun], &[1; 6])
    }
}

impl WeaponInventory {
    pub fn from_progression(unlocked: &[WeaponId], levels: &[u8; 6]) -> Self {
        let all = WeaponId::all();
        let slots = std::array::from_fn(|i| {
            let id = all[i];
            let is_unlocked = id == WeaponId::Pistol
                || id == WeaponId::Shotgun
                || unlocked.contains(&id);
            WeaponSlot::new(id, is_unlocked, levels[i])
        });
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
        let slot = &mut self.slots[self.active_index];
        let stats = slot.effective_stats();
        if stats.is_melee || slot.is_reloading() || slot.mag_ammo >= slot.max_mag {
            return false;
        }
        if !stats.infinite_reserve && slot.reserve_ammo == 0 {
            return false;
        }
        slot.reload_timer = stats.reload_time;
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

    /// Attempts to fire the currently active weapon.
    pub fn try_fire(
        &mut self,
        muzzle_origin: Vec3,
        aim_dir: Vec3,
        damage_mult: f32,
        fire_rate_mult: f32,
        crit_chance: f32,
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
            // Spins up from 1.7x slower interval to full speed.
            1.7 - 0.7 * slot.spin_up
        } else {
            1.0
        };
        slot.fire_cooldown = (stats.fire_interval * spin_factor) / fire_rate_mult.max(0.25);
        slot.recoil = 1.0;

        let base_dir = Vec3::new(aim_dir.x, 0.0, aim_dir.z)
            .try_normalize()
            .unwrap_or(Vec3::Z);

        let is_crit = rng.gen::<f32>() < crit_chance.clamp(0.0, 0.95);
        let crit_mult = if is_crit { 1.75 } else { 1.0 };
        let final_dmg = stats.damage * damage_mult * crit_mult;

        if stats.is_melee {
            let cleave = MeleeCleave {
                origin: muzzle_origin,
                direction: base_dir,
                range: stats.range,
                cos_half_angle: (stats.spread_rad * 0.5).cos(),
                damage: final_dmg,
                knockback: stats.knockback,
                is_crit,
            };
            return Some(WeaponFireResult {
                weapon_id: slot.id,
                shots: Vec::new(),
                melee: Some(cleave),
                audio: AudioTrigger::WeaponFire(slot.id),
                vfx: vec![VfxEvent::HitSpark {
                    pos: muzzle_origin + base_dir * 1.4,
                }],
                trauma: 0.06,
            });
        }

        let mut shots = Vec::with_capacity(stats.pellets as usize);
        let mut vfx = Vec::with_capacity(1 + stats.pellets as usize);
        vfx.push(VfxEvent::MuzzleFlash {
            pos: muzzle_origin,
            dir: base_dir,
            color: stats.muzzle_color,
        });

        let is_grenade = slot.id == WeaponId::GrenadeLauncher;
        for _ in 0..stats.pellets {
            let angle_offset = rng.gen_range(-stats.spread_rad * 0.5..=stats.spread_rad * 0.5);
            let dir = rotate_y(base_dir, angle_offset);
            shots.push(SpawnedShot {
                origin: muzzle_origin,
                direction: dir,
                speed: stats.projectile_speed,
                damage: final_dmg,
                knockback: stats.knockback,
                range: stats.range,
                is_crit,
                is_grenade,
                explosion_radius: stats.explosion_radius,
                color: stats.tracer_color,
            });
            if !is_grenade {
                vfx.push(VfxEvent::BulletTracer {
                    start: muzzle_origin,
                    end: muzzle_origin + dir * (stats.range * 0.5),
                    color: stats.tracer_color,
                });
            }
        }

        let trauma = match slot.id {
            WeaponId::Pistol => 0.07,
            WeaponId::Shotgun => 0.22,
            WeaponId::AssaultRifle => 0.08,
            WeaponId::Minigun => 0.09,
            WeaponId::GrenadeLauncher => 0.28,
            WeaponId::Chainsaw => 0.06,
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
    fn all_six_weapons_fire_and_chainsaw_preserves_ammo() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut inv = WeaponInventory::from_progression(&WeaponId::all(), &[1; 6]);

        // Pistol: 1 projectile, consumes 1 mag ammo.
        let pistol_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(pistol_res.shots.len(), 1);
        assert_eq!(inv.active_slot().mag_ammo, inv.active_slot().max_mag - 1);

        // Shotgun: 6 pellets.
        assert!(inv.switch_to_weapon(WeaponId::Shotgun));
        let sg_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(sg_res.shots.len(), 6);

        // Assault Rifle: fast fire.
        assert!(inv.switch_to_weapon(WeaponId::AssaultRifle));
        let ar_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(ar_res.shots.len(), 1);

        // Minigun: spins up while fire held.
        assert!(inv.switch_to_weapon(WeaponId::Minigun));
        inv.tick(0.4, true);
        assert!(inv.active_slot().spin_up > 0.9);
        let mg_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert_eq!(mg_res.shots.len(), 1);

        // Grenade Launcher: explosive shot.
        assert!(inv.switch_to_weapon(WeaponId::GrenadeLauncher));
        let gl_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert!(gl_res.shots[0].is_grenade);
        assert!(gl_res.shots[0].explosion_radius > 4.0);

        // Chainsaw: melee cleave, zero ammo depletion.
        assert!(inv.switch_to_weapon(WeaponId::Chainsaw));
        let before_mag = inv.active_slot().mag_ammo;
        let cs_res = inv.try_fire(Vec3::ZERO, Vec3::Z, 1.0, 1.0, 0.0, &mut rng).unwrap();
        assert!(cs_res.melee.is_some());
        assert_eq!(inv.active_slot().mag_ammo, before_mag);
    }

    #[test]
    fn reload_refills_magazine_from_reserve_and_upgrades_scale_damage() {
        let mut rng = StdRng::seed_from_u64(7);
        let mut inv = WeaponInventory::from_progression(&[WeaponId::Pistol, WeaponId::Shotgun], &[1, 5, 1, 1, 1, 1]);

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
