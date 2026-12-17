//! World loot drops (`Coin`, `Medkit`, `AmmoCrate`, `Clover`, `VictoryChest`) and magnetic pickup logic.

use crate::player::PlayerState;
use crate::types::{AudioTrigger, LootKind};
use crate::weapons::WeaponInventory;
use glam::{Vec2, Vec3};
use rand::Rng;

pub const DEFAULT_MAGNET_RADIUS: f32 = 4.5;
pub const PICKUP_COLLECT_RADIUS: f32 = 1.15;

/// Runtime pickup item resting or magnetizing on the arena floor.
#[derive(Debug, Clone)]
pub struct LootEntity {
    pub id: u32,
    pub kind: LootKind,
    pub pos: Vec3,
    pub vel: Vec3,
    pub value: u32,
    pub ttl: f32,
    pub bob_phase: f32,
    pub collected: bool,
}

impl LootEntity {
    pub fn new(id: u32, kind: LootKind, pos: Vec3, value: u32) -> Self {
        Self {
            id,
            kind,
            pos: Vec3::new(pos.x, 0.0, pos.z),
            vel: Vec3::ZERO,
            value,
            ttl: if matches!(kind, LootKind::VictoryChest | LootKind::SoulBox | LootKind::MegaLoot) {
                f32::INFINITY
            } else {
                35.0
            },
            bob_phase: (id as f32) * 0.65,
            collected: false,
        }
    }
}

/// Summary of pickups collected during a simulation step.
#[derive(Debug, Default)]
pub struct LootStepOutput {
    pub gold_gained: u32,
    pub xp_gained: u32,
    pub pickups_collected: u32,
    pub victory_chest_collected: bool,
    pub rage_activated: bool,
    pub soul_box_picked: Option<Vec3>,
    pub mega_loot_picked: bool,
    pub audio: Vec<AudioTrigger>,
}

/// Spawns randomized loot drops on zombie death.
pub fn spawn_zombie_loot(
    next_id: &mut u32,
    pos: Vec3,
    gold_value: u32,
    is_elite_or_giant: bool,
    rng: &mut impl Rng,
    out_loots: &mut Vec<LootEntity>,
) {
    spawn_zombie_loot_with_luck(next_id, pos, gold_value, is_elite_or_giant, 1.0, rng, out_loots);
}

/// Spawns randomized loot drops on zombie death with Clover Luck multiplier.
pub fn spawn_zombie_loot_with_luck(
    next_id: &mut u32,
    pos: Vec3,
    gold_value: u32,
    is_elite_or_giant: bool,
    clover_luck_mult: f32,
    rng: &mut impl Rng,
    out_loots: &mut Vec<LootEntity>,
) {
    let xp_id = *next_id;
    *next_id += 1;
    let xp_val = if is_elite_or_giant { 28 } else { 12 };
    out_loots.push(LootEntity::new(
        xp_id,
        LootKind::XpGem,
        pos + Vec3::new(-0.35, 0.0, 0.35),
        xp_val,
    ));

    let coin_id = *next_id;
    *next_id += 1;
    out_loots.push(LootEntity::new(coin_id, LootKind::Coin, pos, gold_value));

    let roll: f32 = rng.gen();
    let clover_cap = (0.16 + 0.06 * clover_luck_mult.max(1.0)).min(0.32);
    if is_elite_or_giant {
        let extra_id = *next_id;
        *next_id += 1;
        let kind = if roll < 0.22 {
            LootKind::SoulBox
        } else if roll < 0.36 {
            LootKind::MegaLoot
        } else if roll < 0.62 {
            LootKind::Clover
        } else if roll < 0.82 {
            LootKind::Medkit
        } else {
            LootKind::AmmoCrate
        };
        out_loots.push(LootEntity::new(
            extra_id,
            kind,
            pos + Vec3::new(0.6, 0.0, -0.4),
            1,
        ));
    } else if roll < 0.08 {
        let id = *next_id;
        *next_id += 1;
        out_loots.push(LootEntity::new(id, LootKind::Medkit, pos + Vec3::X * 0.4, 35));
    } else if roll < 0.16 {
        let id = *next_id;
        *next_id += 1;
        out_loots.push(LootEntity::new(id, LootKind::AmmoCrate, pos - Vec3::X * 0.4, 1));
    } else if roll < clover_cap {
        let id = *next_id;
        *next_id += 1;
        out_loots.push(LootEntity::new(id, LootKind::Clover, pos + Vec3::Z * 0.4, 1));
    }
}

/// Single-player pickup wrapper delegating to `step_loots_multi`.
pub fn step_loots(
    loots: &mut Vec<LootEntity>,
    player: &mut PlayerState,
    weapons: &mut WeaponInventory,
    magnet_radius: f32,
    dt: f32,
) -> LootStepOutput {
    let mut collectors = [(player, weapons)];
    step_loots_multi(loots, &mut collectors, magnet_radius, dt)
}

/// Updates magnetic pull, bobbing animation, TTL expiration, and co-op player pickup effects.
pub fn step_loots_multi(
    loots: &mut Vec<LootEntity>,
    collectors: &mut [(&mut PlayerState, &mut WeaponInventory)],
    magnet_radius: f32,
    dt: f32,
) -> LootStepOutput {
    let mut out = LootStepOutput::default();
    let eff_magnet = magnet_radius.max(PICKUP_COLLECT_RADIUS);

    for loot in loots.iter_mut() {
        if loot.collected {
            continue;
        }
        loot.bob_phase += dt * 3.2;
        if loot.ttl.is_finite() {
            loot.ttl -= dt;
            if loot.ttl <= 0.0 {
                loot.collected = true;
                continue;
            }
        }

        let l_xz = Vec2::new(loot.pos.x, loot.pos.z);
        let mut nearest_idx = None;
        let mut best_dist = f32::MAX;
        for (ci, (pl, _)) in collectors.iter().enumerate() {
            if !pl.is_standing() {
                continue;
            }
            let d = Vec2::new(pl.position.x, pl.position.z).distance(l_xz);
            if d < best_dist {
                best_dist = d;
                nearest_idx = Some(ci);
            }
        }
        let Some(ci) = nearest_idx else {
            continue;
        };

        let collect_dist = if loot.kind == LootKind::VictoryChest {
            1.75
        } else {
            PICKUP_COLLECT_RADIUS
        };

        if best_dist <= collect_dist {
            loot.collected = true;
            let (player, weapons) = &mut collectors[ci];
            match loot.kind {
                LootKind::Coin => {
                    out.gold_gained += loot.value;
                    out.pickups_collected += 1;
                    out.audio.push(AudioTrigger::CoinPickup);
                }
                LootKind::XpGem => {
                    out.xp_gained += loot.value.max(8);
                    out.pickups_collected += 1;
                    out.audio.push(AudioTrigger::CoinPickup);
                }
                LootKind::Medkit => {
                    let heal = if loot.value > 0 { loot.value as f32 } else { 35.0 };
                    player.heal(heal);
                    out.pickups_collected += 1;
                    out.audio.push(AudioTrigger::MedkitPickup);
                }
                LootKind::AmmoCrate => {
                    weapons.add_ammo_all(0.35);
                    out.pickups_collected += 1;
                    out.audio.push(AudioTrigger::Reload);
                }
                LootKind::Clover => {
                    out.pickups_collected += 1;
                    out.audio.push(AudioTrigger::CoinPickup);
                    if player.collect_clover() {
                        out.rage_activated = true;
                        out.audio.push(AudioTrigger::RageActivate);
                    }
                }
                LootKind::VictoryChest => {
                    out.gold_gained += loot.value.max(100);
                    out.pickups_collected += 1;
                    out.victory_chest_collected = true;
                    out.audio.push(AudioTrigger::CoinPickup);
                }
                LootKind::SoulBox => {
                    out.pickups_collected += 1;
                    out.soul_box_picked = Some(loot.pos);
                    player.dual_wield_timer = player.dual_wield_timer.max(14.0);
                    out.audio.push(AudioTrigger::ExtraSfx("sfx_chest_open"));
                    out.audio.push(AudioTrigger::ExtraSfx("sfx_item_pickup"));
                }
                LootKind::MegaLoot => {
                    out.pickups_collected += 1;
                    out.gold_gained += 120;
                    out.xp_gained += 80;
                    out.mega_loot_picked = true;
                    player.heal(25.0);
                    weapons.add_ammo_all(0.5);
                    out.audio.push(AudioTrigger::ExtraSfx("sfx_mega_loot"));
                }
            }
            continue;
        }

        if loot.kind != LootKind::VictoryChest && best_dist <= eff_magnet && best_dist > 1e-4 {
            let pull_speed = 11.5 + (1.0 - best_dist / eff_magnet) * 8.0;
            let p = &collectors[ci].0;
            let dir = Vec2::new(p.position.x - l_xz.x, p.position.z - l_xz.y) / best_dist;
            loot.vel = Vec3::new(dir.x * pull_speed, 0.0, dir.y * pull_speed);
            loot.pos += loot.vel * dt;
        }
    }

    loots.retain(|l| !l.collected);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CharacterId;

    #[test]
    fn magnetic_pull_collects_coin_and_medkit_within_radius() {
        let mut player = PlayerState::new(CharacterId::JohnHero, 0.0, 0.0, 0.0);
        player.hp = 60.0;
        let mut weapons = WeaponInventory::default();

        let mut loots = vec![
            LootEntity::new(1, LootKind::Coin, Vec3::new(3.5, 0.0, 0.0), 25),
            LootEntity::new(2, LootKind::Medkit, Vec3::new(0.5, 0.0, 0.0), 35),
        ];

        let mut total_gold = 0;
        for _ in 0..30 {
            let out = step_loots(&mut loots, &mut player, &mut weapons, DEFAULT_MAGNET_RADIUS, 0.03);
            total_gold += out.gold_gained;
        }

        assert_eq!(total_gold, 25);
        assert!((player.hp - 95.0).abs() < 1e-3);
        assert!(loots.is_empty());
    }
}
