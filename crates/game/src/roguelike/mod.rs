//! Run-based roguelike XP, leveling, 10 passive upgrades, build archetypes, and 6 weapon evolutions.

use crate::types::WeaponId;
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// Run-only passive stats stacked during level-up selections (reset each run).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RunPassiveKind {
    Damage,
    AttackSpeed,
    ReloadSpeed,
    ProjectileSpeed,
    ProjectileCount,
    CriticalChance,
    PickupRadius,
    MovementSpeed,
    MaxHealth,
    Armor,
}

impl RunPassiveKind {
    pub const fn all() -> [RunPassiveKind; 10] {
        [
            RunPassiveKind::Damage,
            RunPassiveKind::AttackSpeed,
            RunPassiveKind::ReloadSpeed,
            RunPassiveKind::ProjectileSpeed,
            RunPassiveKind::ProjectileCount,
            RunPassiveKind::CriticalChance,
            RunPassiveKind::PickupRadius,
            RunPassiveKind::MovementSpeed,
            RunPassiveKind::MaxHealth,
            RunPassiveKind::Armor,
        ]
    }

    pub const fn index(self) -> usize {
        match self {
            RunPassiveKind::Damage => 0,
            RunPassiveKind::AttackSpeed => 1,
            RunPassiveKind::ReloadSpeed => 2,
            RunPassiveKind::ProjectileSpeed => 3,
            RunPassiveKind::ProjectileCount => 4,
            RunPassiveKind::CriticalChance => 5,
            RunPassiveKind::PickupRadius => 6,
            RunPassiveKind::MovementSpeed => 7,
            RunPassiveKind::MaxHealth => 8,
            RunPassiveKind::Armor => 9,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            RunPassiveKind::Damage => "Hollow-Point Rounds",
            RunPassiveKind::AttackSpeed => "Hair-Trigger Spring",
            RunPassiveKind::ReloadSpeed => "Sleight of Hand",
            RunPassiveKind::ProjectileSpeed => "Hyper Velocity Barrel",
            RunPassiveKind::ProjectileCount => "Split-Shot Chamber",
            RunPassiveKind::CriticalChance => "Eagle-Eye Optics",
            RunPassiveKind::PickupRadius => "Magnetic Vacuum",
            RunPassiveKind::MovementSpeed => "Adrenaline Stride",
            RunPassiveKind::MaxHealth => "Combat Vitality",
            RunPassiveKind::Armor => "Ballistic Plating",
        }
    }

    pub const fn short_code(self) -> &'static str {
        match self {
            RunPassiveKind::Damage => "DMG",
            RunPassiveKind::AttackSpeed => "SPD",
            RunPassiveKind::ReloadSpeed => "RLD",
            RunPassiveKind::ProjectileSpeed => "VEL",
            RunPassiveKind::ProjectileCount => "CNT",
            RunPassiveKind::CriticalChance => "CRT",
            RunPassiveKind::PickupRadius => "MAG",
            RunPassiveKind::MovementSpeed => "MOV",
            RunPassiveKind::MaxHealth => "HP",
            RunPassiveKind::Armor => "ARM",
        }
    }

    pub const fn max_level(self) -> u8 {
        match self {
            RunPassiveKind::ProjectileCount => 3,
            _ => 5,
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            RunPassiveKind::Damage => "+12% weapon damage per rank. Pairs with Grenade Launcher evolution.",
            RunPassiveKind::AttackSpeed => "+10% fire rate per rank. Pairs with Assault Rifle evolution.",
            RunPassiveKind::ReloadSpeed => "-12% reload time per rank for nonstop combat flow.",
            RunPassiveKind::ProjectileSpeed => "+14% bullet velocity per rank. Pairs with Minigun evolution.",
            RunPassiveKind::ProjectileCount => "+1 extra projectile per shot. Pairs with Shotgun evolution.",
            RunPassiveKind::CriticalChance => "+7% crit chance per rank. Pairs with Dual Pistol evolution.",
            RunPassiveKind::PickupRadius => "+22% loot & XP gem magnet range per rank.",
            RunPassiveKind::MovementSpeed => "+7% movement speed per rank. Pairs with Chainsaw evolution.",
            RunPassiveKind::MaxHealth => "+25 max HP and instant +25 heal per rank.",
            RunPassiveKind::Armor => "+20 max armor and instant +20 armor shield per rank.",
        }
    }

    pub const fn build_archetype(self) -> &'static str {
        match self {
            RunPassiveKind::Damage => "Heavy Hitter",
            RunPassiveKind::AttackSpeed | RunPassiveKind::ReloadSpeed => "Rapid Fire",
            RunPassiveKind::ProjectileCount => "Crowd Control",
            RunPassiveKind::CriticalChance | RunPassiveKind::ProjectileSpeed => "Critical Build",
            RunPassiveKind::MaxHealth | RunPassiveKind::Armor | RunPassiveKind::PickupRadius | RunPassiveKind::MovementSpeed => "Survivor",
        }
    }
}

/// Synergy specification allowing a Lv.3+ weapon paired with its catalyst passive to evolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeaponEvolutionSpec {
    pub weapon: WeaponId,
    pub catalyst: RunPassiveKind,
    pub evolved_name: &'static str,
    pub effect_summary: &'static str,
}

pub const fn evolution_spec(weapon: WeaponId) -> WeaponEvolutionSpec {
    match weapon {
        WeaponId::Pistol => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::CriticalChance,
            evolved_name: "Silver Twin Magnums",
            effect_summary: "Fires piercing golden twin rounds (+2 pierce, +45% dmg).",
        },
        WeaponId::Shotgun => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::ProjectileCount,
            evolved_name: "Hellfire Flak Cannon",
            effect_summary: "+4 pellets with heavy knockback & +35% damage.",
        },
        WeaponId::SuperShotgun => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::ProjectileCount,
            evolved_name: "Doomsday Twin Barrel",
            effect_summary: "Dual-Wield 14-pellet obliteration & +45% dmg.",
        },
        WeaponId::AssaultRifle => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::AttackSpeed,
            evolved_name: "Hyper Pulse Carbine",
            effect_summary: "Dual M60 pulse barrage with +35% faster cyclic rate.",
        },
        WeaponId::Minigun => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::ProjectileSpeed,
            evolved_name: "Rotary Rail-Shredder",
            effect_summary: "Twin high-velocity cyan rail slugs piercing up to 3 enemies.",
        },
        WeaponId::GrenadeLauncher => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: "Cluster Hellbomb",
            effect_summary: "Dual launchers +45% blast radius & 4 cluster bomblets.",
        },
        WeaponId::SheepLauncher => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: "Woolly Apocalypse",
            effect_summary: "Dual homing sheep launchers spawning 4 cluster lambs.",
        },
        WeaponId::PenguinPistol => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::CriticalChance,
            evolved_name: "Twin Cryo Blaster",
            effect_summary: "Deep-chills hordes with +2 pierce supersonic ice rounds.",
        },
        WeaponId::BombToss => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: "Tsar Bomba Satchel",
            effect_summary: "Massive shrapnel radius with 4 cascading cluster bombs.",
        },
        WeaponId::Chainsaw => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::MovementSpeed,
            evolved_name: "Bloodstorm Sawblade",
            effect_summary: "Wide 270° extended arc & +3 HP lifesteal per kill.",
        },
        WeaponId::Axe => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: "Gore-Splitter Axe",
            effect_summary: "Extended timber cleave with massive stagger.",
        },
        WeaponId::AxeSilver => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::CriticalChance,
            evolved_name: "Moonlight Bane",
            effect_summary: "Silver-forged vampire cleave with +3 HP lifesteal.",
        },
        WeaponId::Hammer => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Armor,
            evolved_name: "Earthshaker Maul",
            effect_summary: "Massive 360° seismic knockback smash.",
        },
        WeaponId::Sabre => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::AttackSpeed,
            evolved_name: "Phantom Scimitar",
            effect_summary: "Blistering crit slashes with +35% swing speed.",
        },
        WeaponId::Sword => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::MovementSpeed,
            evolved_name: "Excalibur Claymore",
            effect_summary: "Sweeping golden arc with +3 HP lifesteal per kill.",
        },
    }
}

/// One of the 3 cards presented on Level Up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunUpgradeChoice {
    EvolveWeapon(WeaponId),
    UpgradeWeapon(WeaponId),
    Passive(RunPassiveKind),
}

impl RunUpgradeChoice {
    pub fn category_tag(self) -> &'static str {
        match self {
            RunUpgradeChoice::EvolveWeapon(_) => "★ EVOLUTION!",
            RunUpgradeChoice::UpgradeWeapon(_) => "WEAPON LV UP",
            RunUpgradeChoice::Passive(p) => p.build_archetype(),
        }
    }

    pub fn title(self) -> String {
        match self {
            RunUpgradeChoice::EvolveWeapon(w) => {
                format!("{} -> {}", w.display_name(), evolution_spec(w).evolved_name)
            }
            RunUpgradeChoice::UpgradeWeapon(w) => format!("{} +1 Rank", w.display_name()),
            RunUpgradeChoice::Passive(p) => p.display_name().to_string(),
        }
    }
}

/// Complete run-scoped roguelike progression state (resets on every new run).
#[derive(Debug, Clone)]
pub struct RunBuildState {
    pub xp: u32,
    pub level: u32,
    pub xp_to_next: u32,
    pub pending_level_ups: u32,
    pub active_choices: Vec<RunUpgradeChoice>,
    pub passives: [u8; 10],
    pub weapon_run_levels: [u8; WeaponId::COUNT],
    pub evolved_weapons: [bool; WeaponId::COUNT],
    pub run_gold: u32,
}

impl Default for RunBuildState {
    fn default() -> Self {
        Self {
            xp: 0,
            level: 1,
            xp_to_next: 60,
            pending_level_ups: 0,
            active_choices: Vec::new(),
            passives: [0; 10],
            weapon_run_levels: [1; WeaponId::COUNT],
            evolved_weapons: [false; WeaponId::COUNT],
            run_gold: 0,
        }
    }
}

impl RunBuildState {
    pub fn new_for_run() -> Self {
        Self::default()
    }

    #[inline]
    pub fn passive_level(&self, kind: RunPassiveKind) -> u8 {
        self.passives[kind.index()]
    }

    #[inline]
    pub fn weapon_run_level(&self, w: WeaponId) -> u8 {
        self.weapon_run_levels[w.index()]
    }

    #[inline]
    pub fn is_evolved(&self, w: WeaponId) -> bool {
        self.evolved_weapons[w.index()]
    }

    pub fn evolved_count(&self) -> usize {
        self.evolved_weapons.iter().filter(|&&e| e).count()
    }

    pub fn weapon_display_name(&self, w: WeaponId) -> &'static str {
        if self.is_evolved(w) {
            evolution_spec(w).evolved_name
        } else {
            w.display_name()
        }
    }

    #[inline]
    pub fn xp_fraction(&self) -> f32 {
        if self.xp_to_next > 0 {
            (self.xp as f32 / self.xp_to_next as f32).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    #[inline]
    pub fn damage_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::Damage)) * 0.12
    }

    #[inline]
    pub fn attack_speed_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::AttackSpeed)) * 0.10
    }

    #[inline]
    pub fn reload_time_mult(&self) -> f32 {
        (1.0 - f32::from(self.passive_level(RunPassiveKind::ReloadSpeed)) * 0.12).max(0.40)
    }

    #[inline]
    pub fn projectile_speed_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::ProjectileSpeed)) * 0.14
    }

    #[inline]
    pub fn bonus_projectiles(&self) -> u32 {
        u32::from(self.passive_level(RunPassiveKind::ProjectileCount))
    }

    #[inline]
    pub fn bonus_crit_chance(&self) -> f32 {
        f32::from(self.passive_level(RunPassiveKind::CriticalChance)) * 0.07
    }

    #[inline]
    pub fn pickup_radius_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::PickupRadius)) * 0.22
    }

    #[inline]
    pub fn move_speed_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::MovementSpeed)) * 0.07
    }

    /// Adds XP and returns the number of new level-ups triggered.
    pub fn add_xp(&mut self, amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }
        self.xp += amount;
        let mut gained = 0u32;
        while self.xp >= self.xp_to_next {
            self.xp -= self.xp_to_next;
            self.level += 1;
            self.pending_level_ups += 1;
            gained += 1;
            self.xp_to_next = (60 + self.level * 28).min(600);
        }
        gained
    }

    /// True if `weapon` reached run rank 3+ and its required catalyst passive is >= 1.
    pub fn can_evolve(&self, weapon: WeaponId) -> bool {
        if self.is_evolved(weapon) || self.weapon_run_level(weapon) < 3 {
            return false;
        }
        let spec = evolution_spec(weapon);
        self.passive_level(spec.catalyst) >= 1
    }

    /// Rolls up to 3 distinct upgrade choices, prioritizing eligible weapon evolutions.
    pub fn roll_choices(&mut self, unlocked_weapons: &[WeaponId], rng: &mut impl Rng) {
        self.active_choices.clear();

        let mut evolutions: Vec<RunUpgradeChoice> = WeaponId::all()
            .into_iter()
            .filter(|w| {
                (*w == WeaponId::Pistol || *w == WeaponId::Shotgun || unlocked_weapons.contains(w))
                    && self.can_evolve(*w)
            })
            .map(RunUpgradeChoice::EvolveWeapon)
            .collect();
        evolutions.shuffle(rng);

        let mut pool: Vec<RunUpgradeChoice> = Vec::with_capacity(16);
        for w in WeaponId::all() {
            let owned = w == WeaponId::Pistol
                || w == WeaponId::Shotgun
                || unlocked_weapons.contains(&w);
            if owned && !self.is_evolved(w) && self.weapon_run_level(w) < 5 {
                pool.push(RunUpgradeChoice::UpgradeWeapon(w));
            }
        }
        for p in RunPassiveKind::all() {
            if self.passive_level(p) < p.max_level() {
                pool.push(RunUpgradeChoice::Passive(p));
            }
        }
        pool.shuffle(rng);

        for ev in evolutions {
            if self.active_choices.len() < 3 {
                self.active_choices.push(ev);
            }
        }
        for item in pool {
            if self.active_choices.len() >= 3 {
                break;
            }
            if !self.active_choices.contains(&item) {
                self.active_choices.push(item);
            }
        }
        // Fallback if everything maxed: grant Damage / AttackSpeed bonus rank capless
        if self.active_choices.is_empty() {
            self.active_choices
                .push(RunUpgradeChoice::Passive(RunPassiveKind::Damage));
        }
    }

    /// Applies one of the currently offered cards (`0..active_choices.len()`).
    pub fn apply_choice(&mut self, index: usize) -> Option<RunUpgradeChoice> {
        let choice = self.active_choices.get(index).copied()?;
        match choice {
            RunUpgradeChoice::EvolveWeapon(w) => {
                self.evolved_weapons[w.index()] = true;
                self.weapon_run_levels[w.index()] = self.weapon_run_levels[w.index()].max(5);
            }
            RunUpgradeChoice::UpgradeWeapon(w) => {
                let idx = w.index();
                self.weapon_run_levels[idx] = (self.weapon_run_levels[idx] + 1).min(5);
            }
            RunUpgradeChoice::Passive(p) => {
                let idx = p.index();
                self.passives[idx] = self.passives[idx].saturating_add(1);
            }
        }
        self.pending_level_ups = self.pending_level_ups.saturating_sub(1);
        self.active_choices.clear();
        Some(choice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn xp_accumulation_levels_up_and_scales_threshold() {
        let mut build = RunBuildState::new_for_run();
        assert_eq!(build.level, 1);
        assert_eq!(build.add_xp(50), 0);
        assert_eq!(build.add_xp(25), 1);
        assert_eq!(build.level, 2);
        assert_eq!(build.pending_level_ups, 1);
        assert!(build.xp_to_next > 60);
    }

    #[test]
    fn weapon_evolution_requires_level_three_and_matching_passive() {
        let mut build = RunBuildState::new_for_run();
        assert!(!build.can_evolve(WeaponId::Pistol));
        build.weapon_run_levels[WeaponId::Pistol.index()] = 3;
        assert!(!build.can_evolve(WeaponId::Pistol));
        build.passives[RunPassiveKind::CriticalChance.index()] = 1;
        assert!(build.can_evolve(WeaponId::Pistol));
    }

    #[test]
    fn roll_choices_offers_three_distinct_upgrades_and_prioritizes_evolution() {
        let mut rng = StdRng::seed_from_u64(19);
        let mut build = RunBuildState::new_for_run();
        build.weapon_run_levels[WeaponId::Shotgun.index()] = 3;
        build.passives[RunPassiveKind::ProjectileCount.index()] = 1;
        build.pending_level_ups = 1;

        build.roll_choices(&[WeaponId::Pistol, WeaponId::Shotgun], &mut rng);
        assert_eq!(build.active_choices.len(), 3);
        assert!(build
            .active_choices
            .contains(&RunUpgradeChoice::EvolveWeapon(WeaponId::Shotgun)));

        let applied = build.apply_choice(0).expect("choice applies");
        assert_eq!(applied, RunUpgradeChoice::EvolveWeapon(WeaponId::Shotgun));
        assert!(build.is_evolved(WeaponId::Shotgun));
        assert_eq!(build.weapon_display_name(WeaponId::Shotgun), "Hellfire Flak Cannon");
    }
}
