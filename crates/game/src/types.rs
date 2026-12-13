//! Core gameplay identifiers, stat tables, UI screens, and audio/VFX event types.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Playable hero characters mapped to GLB assets in `assets/asset_manifest.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CharacterId {
    JohnHero,
    Ibrahim,
    JennyHunter,
    RangerWarden,
}

impl Default for CharacterId {
    fn default() -> Self {
        Self::JohnHero
    }
}

impl CharacterId {
    pub const fn all() -> [CharacterId; 4] {
        [
            CharacterId::JohnHero,
            CharacterId::Ibrahim,
            CharacterId::JennyHunter,
            CharacterId::RangerWarden,
        ]
    }

    pub const fn mesh_id(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "john_hero",
            CharacterId::Ibrahim => "ibrahim_hero",
            CharacterId::JennyHunter => "jenny_hunter",
            CharacterId::RangerWarden => "ranger_warden",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "John Gore",
            CharacterId::Ibrahim => "Ibrahim",
            CharacterId::JennyHunter => "Jenny Hunter",
            CharacterId::RangerWarden => "Ranger Warden",
        }
    }

    pub const fn base_hp(self) -> f32 {
        match self {
            CharacterId::JohnHero => 120.0,
            CharacterId::Ibrahim => 125.0,
            CharacterId::JennyHunter => 100.0,
            CharacterId::RangerWarden => 140.0,
        }
    }

    pub const fn base_speed(self) -> f32 {
        match self {
            CharacterId::JohnHero => 7.2,
            CharacterId::Ibrahim => 7.9,
            CharacterId::JennyHunter => 8.4,
            CharacterId::RangerWarden => 6.8,
        }
    }

    pub const fn damage_mult(self) -> f32 {
        match self {
            CharacterId::JohnHero => 1.0,
            CharacterId::Ibrahim => 1.10,
            CharacterId::JennyHunter => 1.08,
            CharacterId::RangerWarden => 1.15,
        }
    }

    pub const fn crit_bonus(self) -> f32 {
        match self {
            CharacterId::JohnHero => 0.08,
            CharacterId::Ibrahim => 0.16,
            CharacterId::JennyHunter => 0.18,
            CharacterId::RangerWarden => 0.12,
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "Balanced survivalist with steady firepower and solid grit.",
            CharacterId::Ibrahim => "Hoodie-clad studio legend with quick reflexes and sharp critical aim.",
            CharacterId::JennyHunter => "Agile tracker with blistering movement speed and high crit chance.",
            CharacterId::RangerWarden => "Heavy-armored frontier veteran built to weather relentless hordes.",
        }
    }

    pub const fn unlock_cost(self) -> u32 {
        match self {
            CharacterId::JohnHero => 0,
            CharacterId::Ibrahim => 0,
            CharacterId::JennyHunter => 350,
            CharacterId::RangerWarden => 650,
        }
    }
}

/// Static base parameters for a weapon archetype before upgrade scaling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponBaseStats {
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

/// Playable weapons mapped to GLB assets in `assets/asset_manifest.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponId {
    Pistol,
    Shotgun,
    AssaultRifle,
    Minigun,
    GrenadeLauncher,
    Chainsaw,
}

impl Default for WeaponId {
    fn default() -> Self {
        Self::Pistol
    }
}

impl WeaponId {
    pub const fn all() -> [WeaponId; 6] {
        [
            WeaponId::Pistol,
            WeaponId::Shotgun,
            WeaponId::AssaultRifle,
            WeaponId::Minigun,
            WeaponId::GrenadeLauncher,
            WeaponId::Chainsaw,
        ]
    }

    pub const fn mesh_id(self) -> &'static str {
        match self {
            WeaponId::Pistol => "weapon_pistol",
            WeaponId::Shotgun => "weapon_shotgun",
            WeaponId::AssaultRifle => "weapon_assault_rifle",
            WeaponId::Minigun => "weapon_minigun",
            WeaponId::GrenadeLauncher => "weapon_grenade_launcher",
            WeaponId::Chainsaw => "weapon_chainsaw",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            WeaponId::Pistol => "Dual Pistol",
            WeaponId::Shotgun => "Pump Shotgun",
            WeaponId::AssaultRifle => "Assault Rifle",
            WeaponId::Minigun => "Vulcan Minigun",
            WeaponId::GrenadeLauncher => "Grenade Launcher",
            WeaponId::Chainsaw => "Ripper Chainsaw",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            WeaponId::Pistol => 0,
            WeaponId::Shotgun => 1,
            WeaponId::AssaultRifle => 2,
            WeaponId::Minigun => 3,
            WeaponId::GrenadeLauncher => 4,
            WeaponId::Chainsaw => 5,
        }
    }

    pub const fn from_index(idx: usize) -> Option<WeaponId> {
        match idx {
            0 => Some(WeaponId::Pistol),
            1 => Some(WeaponId::Shotgun),
            2 => Some(WeaponId::AssaultRifle),
            3 => Some(WeaponId::Minigun),
            4 => Some(WeaponId::GrenadeLauncher),
            5 => Some(WeaponId::Chainsaw),
            _ => None,
        }
    }

    pub const fn unlock_cost(self) -> u32 {
        match self {
            WeaponId::Pistol => 0,
            WeaponId::Shotgun => 0,
            WeaponId::AssaultRifle => 250,
            WeaponId::Minigun => 600,
            WeaponId::GrenadeLauncher => 800,
            WeaponId::Chainsaw => 500,
        }
    }

    pub const fn base_stats(self) -> WeaponBaseStats {
        match self {
            WeaponId::Pistol => WeaponBaseStats {
                damage: 28.0,
                fire_interval: 0.22,
                mag_size: 15,
                max_reserve: 999,
                infinite_reserve: true,
                reload_time: 1.0,
                spread_rad: 0.025,
                pellets: 1,
                projectile_speed: 38.0,
                range: 32.0,
                knockback: 2.8,
                explosion_radius: 0.0,
                is_melee: false,
                muzzle_color: [1.0, 0.85, 0.35],
                tracer_color: [1.0, 0.92, 0.55],
            },
            WeaponId::Shotgun => WeaponBaseStats {
                damage: 18.0,
                fire_interval: 0.68,
                mag_size: 8,
                max_reserve: 48,
                infinite_reserve: false,
                reload_time: 1.5,
                spread_rad: 0.24,
                pellets: 6,
                projectile_speed: 34.0,
                range: 18.0,
                knockback: 5.5,
                explosion_radius: 0.0,
                is_melee: false,
                muzzle_color: [1.0, 0.65, 0.20],
                tracer_color: [1.0, 0.72, 0.28],
            },
            WeaponId::AssaultRifle => WeaponBaseStats {
                damage: 24.0,
                fire_interval: 0.11,
                mag_size: 30,
                max_reserve: 180,
                infinite_reserve: false,
                reload_time: 1.35,
                spread_rad: 0.045,
                pellets: 1,
                projectile_speed: 44.0,
                range: 36.0,
                knockback: 2.2,
                explosion_radius: 0.0,
                is_melee: false,
                muzzle_color: [1.0, 0.80, 0.30],
                tracer_color: [1.0, 0.88, 0.45],
            },
            WeaponId::Minigun => WeaponBaseStats {
                damage: 17.0,
                fire_interval: 0.055,
                mag_size: 120,
                max_reserve: 480,
                infinite_reserve: false,
                reload_time: 2.4,
                spread_rad: 0.095,
                pellets: 1,
                projectile_speed: 46.0,
                range: 34.0,
                knockback: 1.8,
                explosion_radius: 0.0,
                is_melee: false,
                muzzle_color: [1.0, 0.70, 0.18],
                tracer_color: [1.0, 0.80, 0.25],
            },
            WeaponId::GrenadeLauncher => WeaponBaseStats {
                damage: 135.0,
                fire_interval: 0.85,
                mag_size: 6,
                max_reserve: 30,
                infinite_reserve: false,
                reload_time: 1.9,
                spread_rad: 0.03,
                pellets: 1,
                projectile_speed: 22.0,
                range: 28.0,
                knockback: 11.0,
                explosion_radius: 4.8,
                is_melee: false,
                muzzle_color: [1.0, 0.45, 0.12],
                tracer_color: [1.0, 0.50, 0.15],
            },
            WeaponId::Chainsaw => WeaponBaseStats {
                damage: 34.0,
                fire_interval: 0.09,
                mag_size: 100,
                max_reserve: 100,
                infinite_reserve: true,
                reload_time: 0.5,
                spread_rad: 0.62,
                pellets: 1,
                projectile_speed: 0.0,
                range: 1.35,
                knockback: 4.2,
                explosion_radius: 0.0,
                is_melee: true,
                muzzle_color: [1.0, 0.30, 0.20],
                tracer_color: [1.0, 0.40, 0.25],
            },
        }
    }
}

/// All 16 standard & Giant Bomb enemy classes mapped to GLB assets in `assets/asset_manifest.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ZombieKind {
    Basic,
    Fast,
    Heavy,
    Ranged,
    Explosive,
    Armored,
    Elite,
    Giant,
    ChefMinion,
    PorkGuard,
    PorkDruid,
    ZombieMoose,
    FurryImp,
    Penguin,
    BunnyBeast,
    GrimReaper,
}

impl ZombieKind {
    pub const fn all() -> [ZombieKind; 16] {
        [
            ZombieKind::Basic,
            ZombieKind::Fast,
            ZombieKind::Heavy,
            ZombieKind::Ranged,
            ZombieKind::Explosive,
            ZombieKind::Armored,
            ZombieKind::Elite,
            ZombieKind::Giant,
            ZombieKind::ChefMinion,
            ZombieKind::PorkGuard,
            ZombieKind::PorkDruid,
            ZombieKind::ZombieMoose,
            ZombieKind::FurryImp,
            ZombieKind::Penguin,
            ZombieKind::BunnyBeast,
            ZombieKind::GrimReaper,
        ]
    }

    pub const fn mesh_id(self) -> &'static str {
        match self {
            ZombieKind::Basic => "zombie_basic",
            ZombieKind::Fast => "zombie_fast",
            ZombieKind::Heavy => "zombie_heavy",
            ZombieKind::Ranged => "zombie_ranged",
            ZombieKind::Explosive => "zombie_explosive",
            ZombieKind::Armored => "zombie_armored",
            ZombieKind::Elite => "zombie_elite",
            ZombieKind::Giant => "zombie_giant",
            ZombieKind::ChefMinion => "zombie_chef_minion",
            ZombieKind::PorkGuard => "zombie_pork_guard",
            ZombieKind::PorkDruid => "zombie_pork_druid",
            ZombieKind::ZombieMoose => "zombie_moose",
            ZombieKind::FurryImp => "zombie_furry_imp",
            ZombieKind::Penguin => "zombie_penguin",
            ZombieKind::BunnyBeast => "zombie_bunny_beast",
            ZombieKind::GrimReaper => "zombie_grim_reaper",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            ZombieKind::Basic => "Shambler",
            ZombieKind::Fast => "Sprinter",
            ZombieKind::Heavy => "Brute",
            ZombieKind::Ranged => "Spitter",
            ZombieKind::Explosive => "Boomer",
            ZombieKind::Armored => "Ironclad",
            ZombieKind::Elite => "Dread Stalker",
            ZombieKind::Giant => "Goliath",
            ZombieKind::ChefMinion => "Chef Minion",
            ZombieKind::PorkGuard => "Pork Guard",
            ZombieKind::PorkDruid => "Pork Druid",
            ZombieKind::ZombieMoose => "Zombie Moose",
            ZombieKind::FurryImp => "Furry Imp",
            ZombieKind::Penguin => "Zombie Penguin",
            ZombieKind::BunnyBeast => "Bunny Beast",
            ZombieKind::GrimReaper => "Grim Reaper",
        }
    }

    pub const fn base_hp(self) -> f32 {
        match self {
            ZombieKind::Basic => 55.0,
            ZombieKind::Fast => 38.0,
            ZombieKind::Heavy => 145.0,
            ZombieKind::Ranged => 50.0,
            ZombieKind::Explosive => 65.0,
            ZombieKind::Armored => 165.0,
            ZombieKind::Elite => 230.0,
            ZombieKind::Giant => 360.0,
            ZombieKind::ChefMinion => 48.0,
            ZombieKind::PorkGuard => 85.0,
            ZombieKind::PorkDruid => 72.0,
            ZombieKind::ZombieMoose => 110.0,
            ZombieKind::FurryImp => 36.0,
            ZombieKind::Penguin => 44.0,
            ZombieKind::BunnyBeast => 290.0,
            ZombieKind::GrimReaper => 210.0,
        }
    }

    pub const fn base_speed(self) -> f32 {
        match self {
            ZombieKind::Basic => 3.5,
            ZombieKind::Fast => 6.4,
            ZombieKind::Heavy => 2.5,
            ZombieKind::Ranged => 3.2,
            ZombieKind::Explosive => 4.2,
            ZombieKind::Armored => 2.8,
            ZombieKind::Elite => 4.6,
            ZombieKind::Giant => 2.3,
            ZombieKind::ChefMinion => 3.9,
            ZombieKind::PorkGuard => 4.5,
            ZombieKind::PorkDruid => 3.3,
            ZombieKind::ZombieMoose => 5.4,
            ZombieKind::FurryImp => 6.1,
            ZombieKind::Penguin => 3.8,
            ZombieKind::BunnyBeast => 3.2,
            ZombieKind::GrimReaper => 4.1,
        }
    }

    pub const fn base_damage(self) -> f32 {
        match self {
            ZombieKind::Basic => 10.0,
            ZombieKind::Fast => 9.0,
            ZombieKind::Heavy => 20.0,
            ZombieKind::Ranged => 12.0,
            ZombieKind::Explosive => 38.0,
            ZombieKind::Armored => 18.0,
            ZombieKind::Elite => 24.0,
            ZombieKind::Giant => 32.0,
            ZombieKind::ChefMinion => 11.0,
            ZombieKind::PorkGuard => 14.0,
            ZombieKind::PorkDruid => 13.0,
            ZombieKind::ZombieMoose => 18.0,
            ZombieKind::FurryImp => 8.0,
            ZombieKind::Penguin => 9.0,
            ZombieKind::BunnyBeast => 28.0,
            ZombieKind::GrimReaper => 24.0,
        }
    }

    pub const fn radius(self) -> f32 {
        match self {
            ZombieKind::Basic => 0.48,
            ZombieKind::Fast => 0.42,
            ZombieKind::Heavy => 0.68,
            ZombieKind::Ranged => 0.48,
            ZombieKind::Explosive => 0.55,
            ZombieKind::Armored => 0.62,
            ZombieKind::Elite => 0.65,
            ZombieKind::Giant => 0.92,
            ZombieKind::ChefMinion => 0.45,
            ZombieKind::PorkGuard => 0.50,
            ZombieKind::PorkDruid => 0.50,
            ZombieKind::ZombieMoose => 0.62,
            ZombieKind::FurryImp => 0.38,
            ZombieKind::Penguin => 0.42,
            ZombieKind::BunnyBeast => 0.85,
            ZombieKind::GrimReaper => 0.60,
        }
    }

    pub const fn knockback_resist(self) -> f32 {
        match self {
            ZombieKind::Basic => 0.0,
            ZombieKind::Fast => 0.0,
            ZombieKind::Heavy => 0.65,
            ZombieKind::Ranged => 0.1,
            ZombieKind::Explosive => 0.15,
            ZombieKind::Armored => 0.75,
            ZombieKind::Elite => 0.45,
            ZombieKind::Giant => 0.85,
            ZombieKind::ChefMinion => 0.05,
            ZombieKind::PorkGuard => 0.45,
            ZombieKind::PorkDruid => 0.15,
            ZombieKind::ZombieMoose => 0.35,
            ZombieKind::FurryImp => 0.0,
            ZombieKind::Penguin => 0.05,
            ZombieKind::BunnyBeast => 0.72,
            ZombieKind::GrimReaper => 0.50,
        }
    }

    pub const fn score_value(self) -> u32 {
        match self {
            ZombieKind::Basic => 25,
            ZombieKind::Fast => 35,
            ZombieKind::Heavy => 65,
            ZombieKind::Ranged => 55,
            ZombieKind::Explosive => 60,
            ZombieKind::Armored => 80,
            ZombieKind::Elite => 140,
            ZombieKind::Giant => 200,
            ZombieKind::ChefMinion => 30,
            ZombieKind::PorkGuard => 50,
            ZombieKind::PorkDruid => 60,
            ZombieKind::ZombieMoose => 75,
            ZombieKind::FurryImp => 32,
            ZombieKind::Penguin => 30,
            ZombieKind::BunnyBeast => 180,
            ZombieKind::GrimReaper => 150,
        }
    }

    pub const fn gold_value(self) -> u32 {
        match self {
            ZombieKind::Basic => 4,
            ZombieKind::Fast => 5,
            ZombieKind::Heavy => 10,
            ZombieKind::Ranged => 8,
            ZombieKind::Explosive => 9,
            ZombieKind::Armored => 12,
            ZombieKind::Elite => 22,
            ZombieKind::Giant => 35,
            ZombieKind::ChefMinion => 5,
            ZombieKind::PorkGuard => 8,
            ZombieKind::PorkDruid => 9,
            ZombieKind::ZombieMoose => 12,
            ZombieKind::FurryImp => 5,
            ZombieKind::Penguin => 5,
            ZombieKind::BunnyBeast => 28,
            ZombieKind::GrimReaper => 24,
        }
    }

    pub const fn scale(self) -> f32 {
        match self {
            ZombieKind::Basic => 1.0,
            ZombieKind::Fast => 0.92,
            ZombieKind::Heavy => 1.25,
            ZombieKind::Ranged => 1.0,
            ZombieKind::Explosive => 1.12,
            ZombieKind::Armored => 1.18,
            ZombieKind::Elite => 1.25,
            ZombieKind::Giant => 1.65,
            ZombieKind::ChefMinion => 0.92,
            ZombieKind::PorkGuard => 0.95,
            ZombieKind::PorkDruid => 1.0,
            ZombieKind::ZombieMoose => 1.12,
            ZombieKind::FurryImp => 0.80,
            ZombieKind::Penguin => 0.85,
            ZombieKind::BunnyBeast => 1.45,
            ZombieKind::GrimReaper => 1.22,
        }
    }
}

/// Boss monsters mapped to GLB assets in `assets/asset_manifest.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BossKind {
    LumberjackTitan,
    NecromancerLord,
    FrankensteinMonstrosity,
    WinterGeneral,
}

impl BossKind {
    pub const fn mesh_id(self) -> &'static str {
        match self {
            BossKind::LumberjackTitan => "boss_lumberjack_titan",
            BossKind::NecromancerLord => "boss_necromancer_lord",
            BossKind::FrankensteinMonstrosity => "boss_frankenstein",
            BossKind::WinterGeneral => "boss_winter_general",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            BossKind::LumberjackTitan => "Lumberjack Titan",
            BossKind::NecromancerLord => "Necromancer Lord",
            BossKind::FrankensteinMonstrosity => "Frankenstein",
            BossKind::WinterGeneral => "Winter General",
        }
    }

    pub const fn base_hp(self) -> f32 {
        match self {
            BossKind::LumberjackTitan => 2400.0,
            BossKind::NecromancerLord => 2050.0,
            BossKind::FrankensteinMonstrosity => 2650.0,
            BossKind::WinterGeneral => 2500.0,
        }
    }

    pub const fn radius(self) -> f32 {
        match self {
            BossKind::LumberjackTitan => 1.35,
            BossKind::NecromancerLord => 1.15,
            BossKind::FrankensteinMonstrosity => 1.40,
            BossKind::WinterGeneral => 1.35,
        }
    }

    pub const fn score_value(self) -> u32 {
        match self {
            BossKind::LumberjackTitan => 1500,
            BossKind::NecromancerLord => 1800,
            BossKind::FrankensteinMonstrosity => 2000,
            BossKind::WinterGeneral => 1900,
        }
    }

    pub const fn gold_value(self) -> u32 {
        match self {
            BossKind::LumberjackTitan => 150,
            BossKind::NecromancerLord => 180,
            BossKind::FrankensteinMonstrosity => 200,
            BossKind::WinterGeneral => 190,
        }
    }
}

/// Collectible world pickups mapped to GLB assets in `assets/asset_manifest.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LootKind {
    Coin,
    Medkit,
    AmmoCrate,
    Clover,
    VictoryChest,
}

impl LootKind {
    pub const fn mesh_id(self) -> &'static str {
        match self {
            LootKind::Coin => "loot_coin",
            LootKind::Medkit => "loot_medkit",
            LootKind::AmmoCrate => "loot_ammo_crate",
            LootKind::Clover => "loot_clover_powerup",
            LootKind::VictoryChest => "loot_chest",
        }
    }
}

/// Top-level UI / game flow screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameScreen {
    MainMenu,
    CharacterSelect,
    WeaponSelect,
    BiomeSelect,
    Shop,
    Settings,
    Credits,
    Playing,
    Paused,
    MissionVictory,
    GameOver,
}

impl Default for GameScreen {
    fn default() -> Self {
        Self::MainMenu
    }
}

/// Gameplay-emitted audio events consumed by the application/audio layer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AudioTrigger {
    WeaponFire(WeaponId),
    Reload,
    Explosion(Vec3),
    ZombieGroan(Vec3),
    ZombieHit(Vec3),
    ZombieDeath(Vec3),
    PlayerHit,
    CoinPickup,
    MedkitPickup,
    RageActivate,
    BossRoar(Vec3),
    UiClick,
}

/// Gameplay-emitted visual effect events consumed by `vfx` and renderer layers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VfxEvent {
    MuzzleFlash {
        pos: Vec3,
        dir: Vec3,
        color: [f32; 3],
    },
    BulletTracer {
        start: Vec3,
        end: Vec3,
        color: [f32; 3],
    },
    BloodBurst {
        pos: Vec3,
        count: u32,
        scale: f32,
    },
    BloodDecal {
        pos: Vec3,
        scale: f32,
    },
    Explosion {
        pos: Vec3,
        radius: f32,
    },
    HitSpark {
        pos: Vec3,
    },
}
