//! Run-based roguelike XP, leveling, 22 passive upgrades, tactical cards, build archetypes, and 15 weapon evolutions.

use crate::tr_mark;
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
    CritDamage,
    PiercingRounds,
    VampiricFangs,
    FrostbiteRounds,
    BlastRadius,
    ChainLightning,
    CorpseExplosion,
    DashCooldown,
    CloverLuck,
    XpAmplifier,
    ThornsAura,
    BerserkFury,
}

impl RunPassiveKind {
    pub const COUNT: usize = 22;

    pub const fn all() -> [RunPassiveKind; Self::COUNT] {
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
            RunPassiveKind::CritDamage,
            RunPassiveKind::PiercingRounds,
            RunPassiveKind::VampiricFangs,
            RunPassiveKind::FrostbiteRounds,
            RunPassiveKind::BlastRadius,
            RunPassiveKind::ChainLightning,
            RunPassiveKind::CorpseExplosion,
            RunPassiveKind::DashCooldown,
            RunPassiveKind::CloverLuck,
            RunPassiveKind::XpAmplifier,
            RunPassiveKind::ThornsAura,
            RunPassiveKind::BerserkFury,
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
            RunPassiveKind::CritDamage => 10,
            RunPassiveKind::PiercingRounds => 11,
            RunPassiveKind::VampiricFangs => 12,
            RunPassiveKind::FrostbiteRounds => 13,
            RunPassiveKind::BlastRadius => 14,
            RunPassiveKind::ChainLightning => 15,
            RunPassiveKind::CorpseExplosion => 16,
            RunPassiveKind::DashCooldown => 17,
            RunPassiveKind::CloverLuck => 18,
            RunPassiveKind::XpAmplifier => 19,
            RunPassiveKind::ThornsAura => 20,
            RunPassiveKind::BerserkFury => 21,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            RunPassiveKind::Damage => tr_mark!("Hollow-Point Rounds"),
            RunPassiveKind::AttackSpeed => tr_mark!("Hair-Trigger Spring"),
            RunPassiveKind::ReloadSpeed => tr_mark!("Sleight of Hand"),
            RunPassiveKind::ProjectileSpeed => tr_mark!("Hyper Velocity Barrel"),
            RunPassiveKind::ProjectileCount => tr_mark!("Split-Shot Chamber"),
            RunPassiveKind::CriticalChance => tr_mark!("Eagle-Eye Optics"),
            RunPassiveKind::PickupRadius => tr_mark!("Magnetic Vacuum"),
            RunPassiveKind::MovementSpeed => tr_mark!("Adrenaline Stride"),
            RunPassiveKind::MaxHealth => tr_mark!("Combat Vitality"),
            RunPassiveKind::Armor => tr_mark!("Ballistic Plating"),
            RunPassiveKind::CritDamage => tr_mark!("Executioner Sight"),
            RunPassiveKind::PiercingRounds => tr_mark!("Tungsten Core"),
            RunPassiveKind::VampiricFangs => tr_mark!("Blood Leech"),
            RunPassiveKind::FrostbiteRounds => tr_mark!("Cryo Payload"),
            RunPassiveKind::BlastRadius => tr_mark!("Thermobaric Charge"),
            RunPassiveKind::ChainLightning => tr_mark!("Tesla Coil"),
            RunPassiveKind::CorpseExplosion => tr_mark!("Volatile Gore"),
            RunPassiveKind::DashCooldown => tr_mark!("Phantom Reflexes"),
            RunPassiveKind::CloverLuck => tr_mark!("Four-Leaf Fortune"),
            RunPassiveKind::XpAmplifier => tr_mark!("Combat Scholar"),
            RunPassiveKind::ThornsAura => tr_mark!("Barbed Chassis"),
            RunPassiveKind::BerserkFury => tr_mark!("Last Stand Fury"),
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
            RunPassiveKind::CritDamage => "CRD",
            RunPassiveKind::PiercingRounds => "PRC",
            RunPassiveKind::VampiricFangs => "VMP",
            RunPassiveKind::FrostbiteRounds => "ICE",
            RunPassiveKind::BlastRadius => "AOE",
            RunPassiveKind::ChainLightning => "ARC",
            RunPassiveKind::CorpseExplosion => "DET",
            RunPassiveKind::DashCooldown => "DSH",
            RunPassiveKind::CloverLuck => "LCK",
            RunPassiveKind::XpAmplifier => "EXP",
            RunPassiveKind::ThornsAura => "THN",
            RunPassiveKind::BerserkFury => "BRK",
        }
    }

    pub const fn max_level(self) -> u8 {
        match self {
            RunPassiveKind::ProjectileCount | RunPassiveKind::PiercingRounds | RunPassiveKind::FrostbiteRounds => 3,
            RunPassiveKind::CritDamage
            | RunPassiveKind::VampiricFangs
            | RunPassiveKind::BlastRadius
            | RunPassiveKind::ChainLightning
            | RunPassiveKind::CorpseExplosion
            | RunPassiveKind::DashCooldown
            | RunPassiveKind::CloverLuck
            | RunPassiveKind::XpAmplifier
            | RunPassiveKind::ThornsAura
            | RunPassiveKind::BerserkFury => 4,
            _ => 5,
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            RunPassiveKind::Damage => tr_mark!("+12% weapon damage per rank. Pairs with Grenade Launcher evolution."),
            RunPassiveKind::AttackSpeed => tr_mark!("+10% fire rate per rank. Pairs with Assault Rifle evolution."),
            RunPassiveKind::ReloadSpeed => tr_mark!("-12% reload time per rank for nonstop combat flow."),
            RunPassiveKind::ProjectileSpeed => tr_mark!("+14% bullet velocity per rank. Pairs with Minigun evolution."),
            RunPassiveKind::ProjectileCount => tr_mark!("+1 extra projectile per shot. Pairs with Shotgun evolution."),
            RunPassiveKind::CriticalChance => tr_mark!("+7% crit chance per rank. Pairs with Dual Pistol evolution."),
            RunPassiveKind::PickupRadius => tr_mark!("+22% loot & XP gem magnet range per rank."),
            RunPassiveKind::MovementSpeed => tr_mark!("+7% movement speed per rank. Pairs with Chainsaw evolution."),
            RunPassiveKind::MaxHealth => tr_mark!("+25 max HP and instant +25 heal per rank."),
            RunPassiveKind::Armor => tr_mark!("+20 max armor and instant +20 armor shield per rank."),
            RunPassiveKind::CritDamage => tr_mark!("+30% critical hit damage multiplier per rank."),
            RunPassiveKind::PiercingRounds => tr_mark!("+1 projectile pierce through enemies per rank."),
            RunPassiveKind::VampiricFangs => tr_mark!("Heal +2.5 HP on every kill per rank."),
            RunPassiveKind::FrostbiteRounds => tr_mark!("Attacks chill enemies (-28% speed) for 1.8s (+0.6s/rank)."),
            RunPassiveKind::BlastRadius => tr_mark!("+20% explosion & cleave radius and +12% blast dmg per rank."),
            RunPassiveKind::ChainLightning => tr_mark!("18% chance/rank on kill to arc lightning for AoE shock damage."),
            RunPassiveKind::CorpseExplosion => tr_mark!("22% chance/rank on kill to detonate enemy in a gore blast."),
            RunPassiveKind::DashCooldown => tr_mark!("-15% Dash & [F] signature skill cooldown per rank."),
            RunPassiveKind::CloverLuck => tr_mark!("+25% clover drop chance & +1.5s Beast Mode duration per rank."),
            RunPassiveKind::XpAmplifier => tr_mark!("+22% XP gem & gold pickup value per rank."),
            RunPassiveKind::ThornsAura => tr_mark!("+1.2 armor/s regen & reflects 35 dmg/rank to melee attackers."),
            RunPassiveKind::BerserkFury => tr_mark!("Up to +25% damage & +15% fire rate/rank at low HP."),
        }
    }

    pub const fn build_archetype(self) -> &'static str {
        match self {
            RunPassiveKind::Damage | RunPassiveKind::BerserkFury => tr_mark!("Heavy Hitter"),
            RunPassiveKind::AttackSpeed | RunPassiveKind::ReloadSpeed => tr_mark!("Rapid Fire"),
            RunPassiveKind::ProjectileCount | RunPassiveKind::PiercingRounds => tr_mark!("Ballistics"),
            RunPassiveKind::CriticalChance | RunPassiveKind::ProjectileSpeed | RunPassiveKind::CritDamage => tr_mark!("Critical Build"),
            RunPassiveKind::FrostbiteRounds | RunPassiveKind::ChainLightning => tr_mark!("Elemental"),
            RunPassiveKind::BlastRadius | RunPassiveKind::CorpseExplosion => tr_mark!("Demolition"),
            RunPassiveKind::VampiricFangs => tr_mark!("Vampiric"),
            RunPassiveKind::DashCooldown => tr_mark!("Mobility"),
            RunPassiveKind::CloverLuck => tr_mark!("Beast Craft"),
            RunPassiveKind::ThornsAura => tr_mark!("Juggernaut"),
            RunPassiveKind::MaxHealth | RunPassiveKind::Armor | RunPassiveKind::PickupRadius | RunPassiveKind::XpAmplifier | RunPassiveKind::MovementSpeed => tr_mark!("Survivor"),
        }
    }
}

/// Instant tactical support cards mixed into level-up choices for build variety.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RunTacticalKind {
    SummonDrone,
    DualWieldSurge,
    BeastElixir,
    SupplyDrop,
}

impl RunTacticalKind {
    pub const fn all() -> [RunTacticalKind; 4] {
        [
            RunTacticalKind::SummonDrone,
            RunTacticalKind::DualWieldSurge,
            RunTacticalKind::BeastElixir,
            RunTacticalKind::SupplyDrop,
        ]
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            RunTacticalKind::SummonDrone => tr_mark!("Deploy Battle Companion"),
            RunTacticalKind::DualWieldSurge => tr_mark!("Dual-Wield Overdrive"),
            RunTacticalKind::BeastElixir => tr_mark!("Clover Adrenaline"),
            RunTacticalKind::SupplyDrop => tr_mark!("Tactical Supply Drop"),
        }
    }

    pub const fn short_code(self) -> &'static str {
        match self {
            RunTacticalKind::SummonDrone => tr_mark!("ALLY"),
            RunTacticalKind::DualWieldSurge => tr_mark!("DUAL"),
            RunTacticalKind::BeastElixir => tr_mark!("CLVR"),
            RunTacticalKind::SupplyDrop => tr_mark!("DROP"),
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            RunTacticalKind::SummonDrone => tr_mark!("Summon an orbiting Guardian Demon & Battle Penguin for 35s."),
            RunTacticalKind::DualWieldSurge => tr_mark!("Grants 22s Dual-Wield Overdrive and refills +60% reserve ammo."),
            RunTacticalKind::BeastElixir => tr_mark!("Grants +2 Clovers immediately and heals +35% Max HP."),
            RunTacticalKind::SupplyDrop => tr_mark!("Grants +150 Gold, +50% ammo on all guns, and full Armor."),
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
            evolved_name: tr_mark!("Silver Twin Magnums"),
            effect_summary: tr_mark!("Fires piercing golden twin rounds (+2 pierce, +45% dmg)."),
        },
        WeaponId::Shotgun => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::ProjectileCount,
            evolved_name: tr_mark!("Hellfire Flak Cannon"),
            effect_summary: tr_mark!("+4 pellets with heavy knockback & +35% damage."),
        },
        WeaponId::SuperShotgun => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::ProjectileCount,
            evolved_name: tr_mark!("Doomsday Twin Barrel"),
            effect_summary: tr_mark!("Dual-Wield 14-pellet obliteration & +45% dmg."),
        },
        WeaponId::AssaultRifle => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::AttackSpeed,
            evolved_name: tr_mark!("Hyper Pulse Carbine"),
            effect_summary: tr_mark!("Dual M60 pulse barrage with +35% faster cyclic rate."),
        },
        WeaponId::Minigun => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::ProjectileSpeed,
            evolved_name: tr_mark!("Rotary Rail-Shredder"),
            effect_summary: tr_mark!("Twin high-velocity cyan rail slugs piercing up to 3 enemies."),
        },
        WeaponId::GrenadeLauncher => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: tr_mark!("Cluster Hellbomb"),
            effect_summary: tr_mark!("Dual launchers +45% blast radius & 4 cluster bomblets."),
        },
        WeaponId::SheepLauncher => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: tr_mark!("Woolly Apocalypse"),
            effect_summary: tr_mark!("Dual homing sheep launchers spawning 4 cluster lambs."),
        },
        WeaponId::PenguinPistol => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::CriticalChance,
            evolved_name: tr_mark!("Twin Cryo Blaster"),
            effect_summary: tr_mark!("Deep-chills hordes with +2 pierce supersonic ice rounds."),
        },
        WeaponId::BombToss => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: tr_mark!("Tsar Bomba Satchel"),
            effect_summary: tr_mark!("Massive shrapnel radius with 4 cascading cluster bombs."),
        },
        WeaponId::Chainsaw => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::MovementSpeed,
            evolved_name: tr_mark!("Bloodstorm Sawblade"),
            effect_summary: tr_mark!("Wide 270° extended arc & +3 HP lifesteal per kill."),
        },
        WeaponId::Axe => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Damage,
            evolved_name: tr_mark!("Gore-Splitter Axe"),
            effect_summary: tr_mark!("Extended timber cleave with massive stagger."),
        },
        WeaponId::AxeSilver => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::CriticalChance,
            evolved_name: tr_mark!("Moonlight Bane"),
            effect_summary: tr_mark!("Silver-forged vampire cleave with +3 HP lifesteal."),
        },
        WeaponId::Hammer => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::Armor,
            evolved_name: tr_mark!("Earthshaker Maul"),
            effect_summary: tr_mark!("Massive 360° seismic knockback smash."),
        },
        WeaponId::Sabre => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::AttackSpeed,
            evolved_name: tr_mark!("Phantom Scimitar"),
            effect_summary: tr_mark!("Blistering crit slashes with +35% swing speed."),
        },
        WeaponId::Sword => WeaponEvolutionSpec {
            weapon,
            catalyst: RunPassiveKind::MovementSpeed,
            evolved_name: tr_mark!("Excalibur Claymore"),
            effect_summary: tr_mark!("Sweeping golden arc with +3 HP lifesteal per kill."),
        },
    }
}

/// One of the 3 cards presented on Level Up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunUpgradeChoice {
    EvolveWeapon(WeaponId),
    UpgradeWeapon(WeaponId),
    Passive(RunPassiveKind),
    Tactical(RunTacticalKind),
}

impl RunUpgradeChoice {
    pub fn category_tag(self) -> &'static str {
        match self {
            RunUpgradeChoice::EvolveWeapon(_) => tr_mark!("★ EVOLUTION!"),
            RunUpgradeChoice::UpgradeWeapon(_) => tr_mark!("WEAPON LV UP"),
            RunUpgradeChoice::Passive(p) => p.build_archetype(),
            RunUpgradeChoice::Tactical(_) => tr_mark!("TACTICAL"),
        }
    }

    pub fn title(self) -> String {
        match self {
            RunUpgradeChoice::EvolveWeapon(w) => crate::i18n::shape_for_display(&format!(
                "{} -> {}",
                crate::i18n::tr_raw(w.display_name()),
                crate::i18n::tr_raw(evolution_spec(w).evolved_name)
            )),
            RunUpgradeChoice::UpgradeWeapon(w) => crate::i18n::tr_fmt(
                "{} +1 Rank",
                &[&crate::i18n::tr_raw(w.display_name())],
            ),
            RunUpgradeChoice::Passive(p) => crate::i18n::tr(p.display_name()).to_string(),
            RunUpgradeChoice::Tactical(t) => crate::i18n::tr(t.display_name()).to_string(),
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
    pub last_offered: Vec<RunUpgradeChoice>,
    pub rerolls_left: u8,
    pub passives: [u8; RunPassiveKind::COUNT],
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
            last_offered: Vec::new(),
            rerolls_left: 0,
            passives: [0; RunPassiveKind::COUNT],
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

    #[inline]
    pub fn crit_damage_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::CritDamage)) * 0.30
    }

    #[inline]
    pub fn bonus_pierce(&self) -> u8 {
        self.passive_level(RunPassiveKind::PiercingRounds)
    }

    #[inline]
    pub fn lifesteal_on_kill(&self) -> f32 {
        f32::from(self.passive_level(RunPassiveKind::VampiricFangs)) * 2.5
    }

    #[inline]
    pub fn chill_duration(&self) -> f32 {
        let lvl = self.passive_level(RunPassiveKind::FrostbiteRounds);
        if lvl == 0 {
            0.0
        } else {
            1.2 + f32::from(lvl) * 0.6
        }
    }

    #[inline]
    pub fn blast_radius_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::BlastRadius)) * 0.20
    }

    #[inline]
    pub fn blast_damage_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::BlastRadius)) * 0.12
    }

    #[inline]
    pub fn chain_lightning_chance(&self) -> f32 {
        f32::from(self.passive_level(RunPassiveKind::ChainLightning)) * 0.18
    }

    #[inline]
    pub fn corpse_explosion_chance(&self) -> f32 {
        f32::from(self.passive_level(RunPassiveKind::CorpseExplosion)) * 0.22
    }

    #[inline]
    pub fn cooldown_mult(&self) -> f32 {
        (1.0 - f32::from(self.passive_level(RunPassiveKind::DashCooldown)) * 0.15).max(0.35)
    }

    #[inline]
    pub fn clover_luck_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::CloverLuck)) * 0.25
    }

    #[inline]
    pub fn bonus_rage_duration(&self) -> f32 {
        f32::from(self.passive_level(RunPassiveKind::CloverLuck)) * 1.5
    }

    #[inline]
    pub fn xp_gold_mult(&self) -> f32 {
        1.0 + f32::from(self.passive_level(RunPassiveKind::XpAmplifier)) * 0.22
    }

    #[inline]
    pub fn thorns_damage(&self) -> f32 {
        f32::from(self.passive_level(RunPassiveKind::ThornsAura)) * 35.0
    }

    #[inline]
    pub fn armor_regen_per_sec(&self) -> f32 {
        f32::from(self.passive_level(RunPassiveKind::ThornsAura)) * 1.2
    }

    #[inline]
    pub fn berserk_damage_mult(&self, hp_frac: f32) -> f32 {
        let lvl = f32::from(self.passive_level(RunPassiveKind::BerserkFury));
        let missing = (1.0 - hp_frac.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        1.0 + lvl * 0.25 * missing
    }

    #[inline]
    pub fn berserk_rate_mult(&self, hp_frac: f32) -> f32 {
        let lvl = f32::from(self.passive_level(RunPassiveKind::BerserkFury));
        let missing = (1.0 - hp_frac.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        1.0 + lvl * 0.15 * missing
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
        if gained > 0 {
            self.rerolls_left = 1;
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
        self.roll_choices_for_active(unlocked_weapons, WeaponId::Pistol, rng);
    }

    /// Rolls up to 3 diverse, non-repetitive upgrade choices with active-weapon awareness.
    /// - Caps weapon rank-ups to at most 1 card per level-up (preferring `active_weapon`).
    /// - Excludes cards offered on the previous level-up whenever enough fresh candidates exist.
    /// - Mixes distinct passive archetypes + occasional tactical support cards.
    pub fn roll_choices_for_active(
        &mut self,
        unlocked_weapons: &[WeaponId],
        active_weapon: WeaponId,
        rng: &mut impl Rng,
    ) {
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

        let mut weapon_upgrades: Vec<RunUpgradeChoice> = WeaponId::all()
            .into_iter()
            .filter(|&w| {
                let owned = w == WeaponId::Pistol
                    || w == WeaponId::Shotgun
                    || unlocked_weapons.contains(&w);
                owned && !self.is_evolved(w) && self.weapon_run_level(w) < 5
            })
            .map(RunUpgradeChoice::UpgradeWeapon)
            .collect();
        weapon_upgrades.shuffle(rng);
        // Prefer active weapon ~60% of the time if upgradable and not just offered.
        let active_choice = RunUpgradeChoice::UpgradeWeapon(active_weapon);
        if weapon_upgrades.contains(&active_choice)
            && !self.last_offered.contains(&active_choice)
            && rng.gen_bool(0.60)
        {
            weapon_upgrades.retain(|&c| c != active_choice);
            weapon_upgrades.insert(0, active_choice);
        }

        let mut passives_pool: Vec<RunUpgradeChoice> = RunPassiveKind::all()
            .into_iter()
            .filter(|&p| self.passive_level(p) < p.max_level())
            .map(RunUpgradeChoice::Passive)
            .collect();
        passives_pool.shuffle(rng);

        let mut tacticals_pool: Vec<RunUpgradeChoice> = RunTacticalKind::all()
            .into_iter()
            .map(RunUpgradeChoice::Tactical)
            .collect();
        tacticals_pool.shuffle(rng);

        let is_fresh = |c: &RunUpgradeChoice, prev: &[RunUpgradeChoice]| !prev.contains(c);

        // 1. Prioritize eligible weapon evolutions (up to 2).
        for ev in evolutions {
            if self.active_choices.len() < 2 {
                self.active_choices.push(ev);
            }
        }

        // 2. Offer at most ONE weapon rank-up so cards aren't flooded with gun rank-ups.
        if self.active_choices.len() < 3 {
            let fresh_wpn = weapon_upgrades
                .iter()
                .find(|c| is_fresh(c, &self.last_offered) && !self.active_choices.contains(c))
                .copied();
            let chosen_wpn = fresh_wpn.or_else(|| {
                weapon_upgrades
                    .iter()
                    .find(|c| !self.active_choices.contains(c))
                    .copied()
            });
            if let Some(wpn) = chosen_wpn {
                // ~75% chance to include 1 weapon rank-up when available, leaving room for pure passive/tactical rolls.
                if rng.gen_bool(0.75) {
                    self.active_choices.push(wpn);
                }
            }
        }

        // 3. Optional Tactical card (~30% chance if not offered last time).
        if self.active_choices.len() < 3 && rng.gen_bool(0.32) {
            if let Some(&tac) = tacticals_pool
                .iter()
                .find(|c| is_fresh(c, &self.last_offered) && !self.active_choices.contains(c))
            {
                self.active_choices.push(tac);
            }
        }

        // 4. Fill remaining slots with fresh passives from distinct archetypes first.
        let mut seen_archetypes: Vec<&'static str> = Vec::new();
        for &c in &passives_pool {
            if self.active_choices.len() >= 3 {
                break;
            }
            if !is_fresh(&c, &self.last_offered) || self.active_choices.contains(&c) {
                continue;
            }
            let arch = c.category_tag();
            if !seen_archetypes.contains(&arch) {
                seen_archetypes.push(arch);
                self.active_choices.push(c);
            }
        }
        // Any remaining fresh passives regardless of archetype
        for &c in &passives_pool {
            if self.active_choices.len() >= 3 {
                break;
            }
            if is_fresh(&c, &self.last_offered) && !self.active_choices.contains(&c) {
                self.active_choices.push(c);
            }
        }
        // Fallback if almost everything is maxed: allow previously offered items, tacticals, or remaining weapons
        for c in passives_pool
            .into_iter()
            .chain(tacticals_pool)
            .chain(weapon_upgrades)
        {
            if self.active_choices.len() >= 3 {
                break;
            }
            if !self.active_choices.contains(&c) {
                self.active_choices.push(c);
            }
        }

        if self.active_choices.is_empty() {
            self.active_choices
                .push(RunUpgradeChoice::Tactical(RunTacticalKind::SupplyDrop));
        }

        self.last_offered = self.active_choices.clone();
    }

    /// Consumes 1 reroll (if available) and rolls 3 new cards excluding the current ones.
    pub fn reroll_choices(
        &mut self,
        unlocked_weapons: &[WeaponId],
        active_weapon: WeaponId,
        rng: &mut impl Rng,
    ) -> bool {
        if self.rerolls_left == 0 || self.active_choices.is_empty() {
            return false;
        }
        self.rerolls_left -= 1;
        self.last_offered = self.active_choices.clone();
        self.roll_choices_for_active(unlocked_weapons, active_weapon, rng);
        true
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
            RunUpgradeChoice::Tactical(_) => {}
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

    #[test]
    fn expanded_passives_anti_repeat_and_reroll_work() {
        assert_eq!(RunPassiveKind::all().len(), RunPassiveKind::COUNT);
        let mut rng = StdRng::seed_from_u64(42);
        let mut build = RunBuildState::new_for_run();
        build.add_xp(100);
        assert_eq!(build.rerolls_left, 1);

        let unlocked = [WeaponId::Pistol, WeaponId::Shotgun, WeaponId::AssaultRifle];
        build.roll_choices_for_active(&unlocked, WeaponId::Pistol, &mut rng);
        assert_eq!(build.active_choices.len(), 3);
        let weapon_cards = build
            .active_choices
            .iter()
            .filter(|c| matches!(c, RunUpgradeChoice::UpgradeWeapon(_)))
            .count();
        assert!(weapon_cards <= 1, "at most 1 weapon rank-up card should appear per level");

        let first_roll = build.active_choices.clone();
        assert!(build.reroll_choices(&unlocked, WeaponId::Pistol, &mut rng));
        assert_eq!(build.rerolls_left, 0);
        assert!(!build.reroll_choices(&unlocked, WeaponId::Pistol, &mut rng));
        for c in &build.active_choices {
            assert!(
                !first_roll.contains(c),
                "reroll must avoid repeating cards from previous roll: {:?}",
                c
            );
        }
    }
}
