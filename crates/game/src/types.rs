//! Core gameplay identifiers, stat tables, UI screens, and audio/VFX event types.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Playable hero characters mapped to GLB assets in `assets/asset_manifest.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CharacterId {
    JohnHero,
    JennyHunter,
    RangerWarden,
    NinjaShadow,
    KnightPaladin,
    SantaClaus,
    GangsterGore,
    ZombieGore,
    ScarecrowHex,
    EmperorPenguin,
    Grandpa,
    Grandma,
    JerryGore,
    KidGore,
    HookChamp,
    SenseiEvan,
    EnviroBear,
    EasterBunny,
    FlyLord,
    FriendlyFurry,
    UndeadJenny,
    Zombieville,
    WhiteGangsterGore,
    XmasGore,
    EvanHsu,
    MiniPenguin,
}

impl Default for CharacterId {
    fn default() -> Self {
        Self::JohnHero
    }
}

/// Authentic Minigore 2 character voice pools (`assets/audio/vox/`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VoicePack {
    JohnGore,
    JerryGore,
    Santa,
    EasterBunny,
    EnviroBear,
}

/// Contextual gameplay moments that trigger hero voice quips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VoiceEvent {
    Start,
    KillStreak,
    Beast,
    Boss,
    Hit,
    Death,
}

impl CharacterId {
    pub const fn all() -> [CharacterId; 26] {
        [
            CharacterId::JohnHero,
            CharacterId::JennyHunter,
            CharacterId::RangerWarden,
            CharacterId::NinjaShadow,
            CharacterId::KnightPaladin,
            CharacterId::SantaClaus,
            CharacterId::GangsterGore,
            CharacterId::ZombieGore,
            CharacterId::ScarecrowHex,
            CharacterId::EmperorPenguin,
            CharacterId::Grandpa,
            CharacterId::Grandma,
            CharacterId::JerryGore,
            CharacterId::KidGore,
            CharacterId::HookChamp,
            CharacterId::SenseiEvan,
            CharacterId::EnviroBear,
            CharacterId::EasterBunny,
            CharacterId::FlyLord,
            CharacterId::FriendlyFurry,
            CharacterId::UndeadJenny,
            CharacterId::Zombieville,
            CharacterId::WhiteGangsterGore,
            CharacterId::XmasGore,
            CharacterId::EvanHsu,
            CharacterId::MiniPenguin,
        ]
    }

    pub const fn mesh_id(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "john_hero",
            CharacterId::JennyHunter => "jenny_hunter",
            CharacterId::RangerWarden => "ranger_warden",
            CharacterId::NinjaShadow => "ninja_hero",
            CharacterId::KnightPaladin => "knight_hero",
            CharacterId::SantaClaus => "santa_hero",
            CharacterId::GangsterGore => "gangster_hero",
            CharacterId::ZombieGore => "zombie_hero",
            CharacterId::ScarecrowHex => "scarecrow_hero",
            CharacterId::EmperorPenguin => "penguin_hero",
            CharacterId::Grandpa => "grandpa_hero",
            CharacterId::Grandma => "grandma_hero",
            CharacterId::JerryGore => "jerry_hero",
            CharacterId::KidGore => "kid_hero",
            CharacterId::HookChamp => "hookchamp_hero",
            CharacterId::SenseiEvan => "sensei_hero",
            CharacterId::EnviroBear => "envirobear_hero",
            CharacterId::EasterBunny => "easterbunny_hero",
            CharacterId::FlyLord => "flylord_hero",
            CharacterId::FriendlyFurry => "furry_hero",
            CharacterId::UndeadJenny => "undeadjenny_hero",
            CharacterId::Zombieville => "zombieville_hero",
            CharacterId::WhiteGangsterGore => "whitegangster_hero",
            CharacterId::XmasGore => "xmasgore_hero",
            CharacterId::EvanHsu => "evanhsu_hero",
            CharacterId::MiniPenguin => "minipenguin_hero",
        }
    }

    pub const fn beast_mesh_id(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "john_hero_beast",
            CharacterId::JennyHunter => "jenny_hunter_beast",
            CharacterId::RangerWarden => "ranger_warden_beast",
            CharacterId::NinjaShadow => "ninja_hero_beast",
            CharacterId::KnightPaladin => "knight_hero_beast",
            CharacterId::SantaClaus => "santa_hero_beast",
            CharacterId::GangsterGore => "gangster_hero_beast",
            CharacterId::ZombieGore => "zombie_hero_beast",
            CharacterId::ScarecrowHex => "scarecrow_hero_beast",
            CharacterId::EmperorPenguin => "penguin_hero_beast",
            CharacterId::Grandpa => "grandpa_hero_beast",
            CharacterId::Grandma => "grandma_hero_beast",
            CharacterId::JerryGore => "jerry_hero_beast",
            CharacterId::KidGore => "kid_hero_beast",
            CharacterId::HookChamp => "hookchamp_hero_beast",
            CharacterId::SenseiEvan => "sensei_hero_beast",
            CharacterId::EnviroBear => "envirobear_hero_beast",
            CharacterId::EasterBunny => "easterbunny_hero_beast",
            CharacterId::FlyLord => "flylord_hero_beast",
            CharacterId::FriendlyFurry => "furry_hero_beast",
            CharacterId::UndeadJenny => "undeadjenny_hero_beast",
            CharacterId::Zombieville => "zombieville_hero_beast",
            CharacterId::WhiteGangsterGore => "whitegangster_hero_beast",
            CharacterId::XmasGore => "xmasgore_hero_beast",
            CharacterId::EvanHsu => "evanhsu_hero_beast",
            CharacterId::MiniPenguin => "minipenguin_hero_beast",
        }
    }

    pub const fn thumb_file(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "hero_john.png",
            CharacterId::JennyHunter => "hero_jenny.png",
            CharacterId::RangerWarden => "hero_warden.png",
            CharacterId::NinjaShadow => "hero_ninja.png",
            CharacterId::KnightPaladin => "hero_knight.png",
            CharacterId::SantaClaus => "hero_santa.png",
            CharacterId::GangsterGore => "hero_gangster.png",
            CharacterId::ZombieGore => "hero_zombie.png",
            CharacterId::ScarecrowHex => "hero_scarecrow.png",
            CharacterId::EmperorPenguin => "hero_penguin.png",
            CharacterId::Grandpa => "hero_grandpa.png",
            CharacterId::Grandma => "hero_grandma.png",
            CharacterId::JerryGore => "hero_jerry.png",
            CharacterId::KidGore => "hero_kid.png",
            CharacterId::HookChamp => "hero_hookchamp.png",
            CharacterId::SenseiEvan => "hero_sensei.png",
            CharacterId::EnviroBear => "hero_envirobear.png",
            CharacterId::EasterBunny => "hero_easterbunny.png",
            CharacterId::FlyLord => "hero_flylord.png",
            CharacterId::FriendlyFurry => "hero_furry.png",
            CharacterId::UndeadJenny => "hero_undeadjenny.png",
            CharacterId::Zombieville => "hero_zombieville.png",
            CharacterId::WhiteGangsterGore => "hero_whitegangster.png",
            CharacterId::XmasGore => "hero_xmasgore.png",
            CharacterId::EvanHsu => "hero_evanhsu.png",
            CharacterId::MiniPenguin => "hero_minipenguin.png",
        }
    }

    pub const fn voice_pack(self) -> VoicePack {
        match self {
            CharacterId::SantaClaus | CharacterId::XmasGore => VoicePack::Santa,
            CharacterId::JerryGore | CharacterId::Grandpa | CharacterId::Grandma => {
                VoicePack::JerryGore
            }
            CharacterId::EasterBunny => VoicePack::EasterBunny,
            CharacterId::EnviroBear
            | CharacterId::FriendlyFurry
            | CharacterId::EmperorPenguin
            | CharacterId::MiniPenguin => VoicePack::EnviroBear,
            _ => VoicePack::JohnGore,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "John Gore",
            CharacterId::JennyHunter => "Jenny Hunter",
            CharacterId::RangerWarden => "Ranger Warden",
            CharacterId::NinjaShadow => "Shadow Ninja",
            CharacterId::KnightPaladin => "Sir Paladin",
            CharacterId::SantaClaus => "Battle Santa",
            CharacterId::GangsterGore => "Gangster Gore",
            CharacterId::ZombieGore => "Zombie Gore",
            CharacterId::ScarecrowHex => "Hex Scarecrow",
            CharacterId::EmperorPenguin => "Emperor Penguin",
            CharacterId::Grandpa => "Grandpa Gore",
            CharacterId::Grandma => "Grandma Gore",
            CharacterId::JerryGore => "Uncle Jerry",
            CharacterId::KidGore => "Kid Gore",
            CharacterId::HookChamp => "Hook Champ",
            CharacterId::SenseiEvan => "Sensei Evan",
            CharacterId::EnviroBear => "Enviro-Bear",
            CharacterId::EasterBunny => "Easter Bunny",
            CharacterId::FlyLord => "Fly Lord",
            CharacterId::FriendlyFurry => "Friendly Furry",
            CharacterId::UndeadJenny => "Undead Jenny",
            CharacterId::Zombieville => "Zombieville",
            CharacterId::WhiteGangsterGore => "White Suit Gore",
            CharacterId::XmasGore => "Xmas John",
            CharacterId::EvanHsu => "Evan Hsu",
            CharacterId::MiniPenguin => "Baby Penguin",
        }
    }

    pub const fn short_name(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "JOHN GORE",
            CharacterId::JennyHunter => "JENNY",
            CharacterId::RangerWarden => "WARDEN",
            CharacterId::NinjaShadow => "NINJA",
            CharacterId::KnightPaladin => "KNIGHT",
            CharacterId::SantaClaus => "SANTA",
            CharacterId::GangsterGore => "GANGSTER",
            CharacterId::ZombieGore => "ZOMBIE G.",
            CharacterId::ScarecrowHex => "SCARECROW",
            CharacterId::EmperorPenguin => "EMP. PENGUIN",
            CharacterId::Grandpa => "GRANDPA",
            CharacterId::Grandma => "GRANDMA",
            CharacterId::JerryGore => "JERRY GORE",
            CharacterId::KidGore => "KID GORE",
            CharacterId::HookChamp => "HOOK CHAMP",
            CharacterId::SenseiEvan => "SENSEI EVAN",
            CharacterId::EnviroBear => "ENVIRO-BEAR",
            CharacterId::EasterBunny => "EASTER BUNNY",
            CharacterId::FlyLord => "FLY LORD",
            CharacterId::FriendlyFurry => "FURRY PAL",
            CharacterId::UndeadJenny => "UNDEAD JENNY",
            CharacterId::Zombieville => "ZOMBIEVILLE",
            CharacterId::WhiteGangsterGore => "WHITE GORE",
            CharacterId::XmasGore => "XMAS GORE",
            CharacterId::EvanHsu => "EVAN HSU",
            CharacterId::MiniPenguin => "PENGUIN",
        }
    }

    pub const fn base_hp(self) -> f32 {
        match self {
            CharacterId::JohnHero => 120.0,
            CharacterId::JennyHunter => 100.0,
            CharacterId::RangerWarden => 140.0,
            CharacterId::NinjaShadow => 105.0,
            CharacterId::KnightPaladin => 165.0,
            CharacterId::SantaClaus => 130.0,
            CharacterId::GangsterGore => 115.0,
            CharacterId::ZombieGore => 135.0,
            CharacterId::ScarecrowHex => 115.0,
            CharacterId::EmperorPenguin => 125.0,
            CharacterId::Grandpa => 130.0,
            CharacterId::Grandma => 120.0,
            CharacterId::JerryGore => 125.0,
            CharacterId::KidGore => 95.0,
            CharacterId::HookChamp => 115.0,
            CharacterId::SenseiEvan => 110.0,
            CharacterId::EnviroBear => 175.0,
            CharacterId::EasterBunny => 105.0,
            CharacterId::FlyLord => 110.0,
            CharacterId::FriendlyFurry => 160.0,
            CharacterId::UndeadJenny => 118.0,
            CharacterId::Zombieville => 140.0,
            CharacterId::WhiteGangsterGore => 122.0,
            CharacterId::XmasGore => 130.0,
            CharacterId::EvanHsu => 120.0,
            CharacterId::MiniPenguin => 100.0,
        }
    }

    pub const fn base_speed(self) -> f32 {
        match self {
            CharacterId::JohnHero => 7.2,
            CharacterId::JennyHunter => 8.4,
            CharacterId::RangerWarden => 6.8,
            CharacterId::NinjaShadow => 8.8,
            CharacterId::KnightPaladin => 6.5,
            CharacterId::SantaClaus => 7.0,
            CharacterId::GangsterGore => 7.5,
            CharacterId::ZombieGore => 7.1,
            CharacterId::ScarecrowHex => 7.6,
            CharacterId::EmperorPenguin => 7.3,
            CharacterId::Grandpa => 6.9,
            CharacterId::Grandma => 7.2,
            CharacterId::JerryGore => 7.3,
            CharacterId::KidGore => 9.0,
            CharacterId::HookChamp => 8.1,
            CharacterId::SenseiEvan => 8.3,
            CharacterId::EnviroBear => 6.7,
            CharacterId::EasterBunny => 8.9,
            CharacterId::FlyLord => 8.2,
            CharacterId::FriendlyFurry => 7.0,
            CharacterId::UndeadJenny => 7.9,
            CharacterId::Zombieville => 7.1,
            CharacterId::WhiteGangsterGore => 7.6,
            CharacterId::XmasGore => 7.4,
            CharacterId::EvanHsu => 7.8,
            CharacterId::MiniPenguin => 8.4,
        }
    }

    pub const fn damage_mult(self) -> f32 {
        match self {
            CharacterId::JohnHero => 1.00,
            CharacterId::JennyHunter => 1.08,
            CharacterId::RangerWarden => 1.12,
            CharacterId::NinjaShadow => 1.06,
            CharacterId::KnightPaladin => 1.10,
            CharacterId::SantaClaus => 1.04,
            CharacterId::GangsterGore => 1.08,
            CharacterId::ZombieGore => 1.14,
            CharacterId::ScarecrowHex => 1.06,
            CharacterId::EmperorPenguin => 1.05,
            CharacterId::Grandpa => 1.12,
            CharacterId::Grandma => 1.08,
            CharacterId::JerryGore => 1.15,
            CharacterId::KidGore => 1.02,
            CharacterId::HookChamp => 1.10,
            CharacterId::SenseiEvan => 1.14,
            CharacterId::EnviroBear => 1.22,
            CharacterId::EasterBunny => 1.08,
            CharacterId::FlyLord => 1.11,
            CharacterId::FriendlyFurry => 1.18,
            CharacterId::UndeadJenny => 1.14,
            CharacterId::Zombieville => 1.16,
            CharacterId::WhiteGangsterGore => 1.12,
            CharacterId::XmasGore => 1.10,
            CharacterId::EvanHsu => 1.15,
            CharacterId::MiniPenguin => 1.04,
        }
    }

    pub const fn crit_bonus(self) -> f32 {
        match self {
            CharacterId::JohnHero => 0.08,
            CharacterId::JennyHunter => 0.18,
            CharacterId::RangerWarden => 0.12,
            CharacterId::NinjaShadow => 0.22,
            CharacterId::KnightPaladin => 0.10,
            CharacterId::SantaClaus => 0.10,
            CharacterId::GangsterGore => 0.14,
            CharacterId::ZombieGore => 0.10,
            CharacterId::ScarecrowHex => 0.15,
            CharacterId::EmperorPenguin => 0.14,
            CharacterId::Grandpa => 0.12,
            CharacterId::Grandma => 0.15,
            CharacterId::JerryGore => 0.16,
            CharacterId::KidGore => 0.18,
            CharacterId::HookChamp => 0.16,
            CharacterId::SenseiEvan => 0.24,
            CharacterId::EnviroBear => 0.10,
            CharacterId::EasterBunny => 0.20,
            CharacterId::FlyLord => 0.17,
            CharacterId::FriendlyFurry => 0.12,
            CharacterId::UndeadJenny => 0.19,
            CharacterId::Zombieville => 0.11,
            CharacterId::WhiteGangsterGore => 0.18,
            CharacterId::XmasGore => 0.14,
            CharacterId::EvanHsu => 0.20,
            CharacterId::MiniPenguin => 0.16,
        }
    }

    pub const fn base_armor(self) -> f32 {
        match self {
            CharacterId::RangerWarden => 35.0,
            CharacterId::KnightPaladin => 30.0,
            CharacterId::EnviroBear => 45.0,
            CharacterId::FriendlyFurry => 30.0,
            CharacterId::WhiteGangsterGore => 20.0,
            _ => 0.0,
        }
    }

    pub const fn armor_regen_per_sec(self) -> f32 {
        match self {
            CharacterId::RangerWarden => 2.5,
            CharacterId::EnviroBear => 2.0,
            CharacterId::EvanHsu => 1.8,
            _ => 0.0,
        }
    }

    pub const fn damage_reduction(self) -> f32 {
        match self {
            CharacterId::KnightPaladin => 0.20,
            CharacterId::FriendlyFurry => 0.15,
            CharacterId::Grandpa => 0.12,
            _ => 0.0,
        }
    }

    pub const fn reload_speed_mult(self) -> f32 {
        match self {
            CharacterId::JohnHero => 1.15,
            CharacterId::GangsterGore => 1.25,
            CharacterId::WhiteGangsterGore => 1.30,
            CharacterId::JerryGore => 1.20,
            _ => 1.0,
        }
    }

    pub const fn dash_cooldown_mult(self) -> f32 {
        match self {
            CharacterId::NinjaShadow => 0.65,
            CharacterId::KidGore | CharacterId::EasterBunny => 0.60,
            CharacterId::HookChamp | CharacterId::FlyLord => 0.70,
            _ => 1.0,
        }
    }

    pub const fn gold_mult(self) -> f32 {
        match self {
            CharacterId::GangsterGore => 1.35,
            CharacterId::WhiteGangsterGore => 1.45,
            CharacterId::HookChamp => 1.25,
            CharacterId::Grandma => 1.20,
            _ => 1.0,
        }
    }

    pub const fn magnet_mult(self) -> f32 {
        match self {
            CharacterId::SantaClaus => 1.35,
            CharacterId::XmasGore => 1.30,
            CharacterId::EasterBunny => 1.35,
            CharacterId::FlyLord => 1.25,
            _ => 1.0,
        }
    }

    pub const fn explosion_radius_mult(self) -> f32 {
        match self {
            CharacterId::SantaClaus => 1.20,
            CharacterId::XmasGore => 1.25,
            CharacterId::Grandpa => 1.18,
            _ => 1.0,
        }
    }

    pub const fn projectile_speed_mult(self) -> f32 {
        match self {
            CharacterId::JennyHunter => 1.15,
            CharacterId::SenseiEvan => 1.20,
            CharacterId::EvanHsu => 1.22,
            _ => 1.0,
        }
    }

    pub const fn lifesteal_on_kill(self) -> f32 {
        match self {
            CharacterId::ZombieGore => 4.0,
            CharacterId::UndeadJenny => 3.5,
            CharacterId::Zombieville => 4.5,
            _ => 0.0,
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "Balanced survivalist with steady firepower and solid grit.",
            CharacterId::JennyHunter => "Agile tracker with blistering speed, sharp crits, and fast rounds.",
            CharacterId::RangerWarden => "Heavy-armored frontier veteran with self-repairing plating.",
            CharacterId::NinjaShadow => "Lightning-fast assassin built for chaining crits and rapid dashes.",
            CharacterId::KnightPaladin => "Armored juggernaut who shrugs off blows and crushes hordes.",
            CharacterId::SantaClaus => "Demolitions jolly giant hauling bombs and extra loot.",
            CharacterId::GangsterGore => "Trigger-happy mobster stacking fast reloads and bonus gold.",
            CharacterId::ZombieGore => "Feral brawler who feeds on every kill to stay in the fight.",
            CharacterId::ScarecrowHex => "Cursed guardian whose dread aura slows approaching swarms.",
            CharacterId::EmperorPenguin => "Regal cryo tactician whose frostbite shots chill every foe.",
            CharacterId::Grandpa => "Tough war veteran whose blasts hit harder and shrug off hits.",
            CharacterId::Grandma => "Sharp-eyed matriarch baking explosive cookies and stacking gold.",
            CharacterId::JerryGore => "John's shotgun-toting uncle with snappy reloads and big booms.",
            CharacterId::KidGore => "Hyperactive ankle-biter dashing in circles around lumbering hordes.",
            CharacterId::HookChamp => "Swinging treasure hunter who reels in loot and crits.",
            CharacterId::SenseiEvan => "Master martial strategist landing surgical high-speed crits.",
            CharacterId::EnviroBear => "hulking forest guardian in an armored rage of claws and fury.",
            CharacterId::EasterBunny => "Spring-loaded brawler raining egg-grenades across the map.",
            CharacterId::FlyLord => "Swarming aerial terror commanding sonic bursts and fast evasions.",
            CharacterId::FriendlyFurry => "Lovable fluffball with surprising tank armor and heavy paws.",
            CharacterId::UndeadJenny => "Risen sharpshooter draining vitality with every undead kill.",
            CharacterId::Zombieville => "Streetwise undead survivor thriving in the thick of the mob.",
            CharacterId::WhiteGangsterGore => "High-roller syndicate boss with armored pinstripes and bonus cash.",
            CharacterId::XmasGore => "Festive John variant packing holiday explosives and clover magnet.",
            CharacterId::EvanHsu => "Creator-hero packing supersonic rounds and regenerative sheen.",
            CharacterId::MiniPenguin => "Pocket-sized cryo commando zipping between chilled zombies.",
        }
    }

    pub const fn passive_title(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "Veteran Grit",
            CharacterId::JennyHunter => "High Velocity",
            CharacterId::RangerWarden => "Self-Repair Armor",
            CharacterId::NinjaShadow => "Shadow Step",
            CharacterId::KnightPaladin => "Iron Bulwark",
            CharacterId::SantaClaus => "Jolly Arsenal",
            CharacterId::GangsterGore => "Mobster Hustle",
            CharacterId::ZombieGore => "Undead Feast",
            CharacterId::ScarecrowHex => "Dread Aura",
            CharacterId::EmperorPenguin => "Frostbite Rounds",
            CharacterId::Grandpa => "Old Guard",
            CharacterId::Grandma => "Cookie Basket",
            CharacterId::JerryGore => "Uncle's Boomstick",
            CharacterId::KidGore => "Sugar Rush",
            CharacterId::HookChamp => "Grapple Plunder",
            CharacterId::SenseiEvan => "Master Focus",
            CharacterId::EnviroBear => "Grizzly Hide",
            CharacterId::EasterBunny => "Hop & Magnet",
            CharacterId::FlyLord => "Buzz Swarm",
            CharacterId::FriendlyFurry => "Fluffy Tank",
            CharacterId::UndeadJenny => "Vampiric Shot",
            CharacterId::Zombieville => "Brain Fever",
            CharacterId::WhiteGangsterGore => "Cartel Dividend",
            CharacterId::XmasGore => "Holiday Firepower",
            CharacterId::EvanHsu => "Dev Shield",
            CharacterId::MiniPenguin => "Permafrost Zip",
        }
    }

    pub const fn passive_desc(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "+15% faster reload speed across all weapons.",
            CharacterId::JennyHunter => "+15% projectile speed and +18% base critical chance.",
            CharacterId::RangerWarden => "Starts with +35 Armor and regenerates 2.5 Armor/s.",
            CharacterId::NinjaShadow => "-35% Dash cooldown and +22% base critical chance.",
            CharacterId::KnightPaladin => "+30 starting Armor and -20% all incoming damage.",
            CharacterId::SantaClaus => "+35% loot magnet range and +20% explosion radius.",
            CharacterId::GangsterGore => "+35% gold from coins/kills and +25% reload speed.",
            CharacterId::ZombieGore => "Restores +4 HP on every zombie kill.",
            CharacterId::ScarecrowHex => "Nearby enemies within 5m are slowed by 25%.",
            CharacterId::EmperorPenguin => "Weapon hits chill enemies by 30% speed for 2.0s.",
            CharacterId::Grandpa => "+18% explosion radius and -12% incoming damage.",
            CharacterId::Grandma => "+20% gold gain and +15% base critical chance.",
            CharacterId::JerryGore => "+20% reload speed and +15% weapon damage.",
            CharacterId::KidGore => "-40% Dash cooldown and top base movement speed.",
            CharacterId::HookChamp => "-30% Dash cooldown and +25% gold drops.",
            CharacterId::SenseiEvan => "+20% projectile speed and +24% base critical chance.",
            CharacterId::EnviroBear => "+45 Armor, 2.0 Armor/s regen, and +22% weapon damage.",
            CharacterId::EasterBunny => "+35% loot magnet range and -40% Dash cooldown.",
            CharacterId::FlyLord => "+25% loot magnet range and -30% Dash cooldown.",
            CharacterId::FriendlyFurry => "+30 starting Armor, -15% damage taken, +18% damage.",
            CharacterId::UndeadJenny => "Restores +3.5 HP per kill and +19% crit chance.",
            CharacterId::Zombieville => "Restores +4.5 HP on every zombie kill.",
            CharacterId::WhiteGangsterGore => "+20 Armor, +45% gold gain, and +30% reload speed.",
            CharacterId::XmasGore => "+30% loot magnet and +25% explosion blast radius.",
            CharacterId::EvanHsu => "1.8 Armor/s regen and +22% projectile velocity.",
            CharacterId::MiniPenguin => "Weapon hits chill enemies by 30% + blistering speed.",
        }
    }

    pub const fn ability_name(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "Adrenaline Rush",
            CharacterId::JennyHunter => "Fan Barrage",
            CharacterId::RangerWarden => "Iron Bastion",
            CharacterId::NinjaShadow => "Shadow Slash",
            CharacterId::KnightPaladin => "Holy Shockwave",
            CharacterId::SantaClaus => "Present Barrage",
            CharacterId::GangsterGore => "Bullet Storm",
            CharacterId::ZombieGore => "Blood Nova",
            CharacterId::ScarecrowHex => "Crow Storm",
            CharacterId::EmperorPenguin => "Glacial Burst",
            CharacterId::Grandpa => "Artillery Strike",
            CharacterId::Grandma => "Hot Pie Blast",
            CharacterId::JerryGore => "War Story Volley",
            CharacterId::KidGore => "Tantrum Whirl",
            CharacterId::HookChamp => "Chain Hook Nova",
            CharacterId::SenseiEvan => "Dragon Piercer",
            CharacterId::EnviroBear => "Grizzly Roar",
            CharacterId::EasterBunny => "Eggsplosion Rain",
            CharacterId::FlyLord => "Swarm Sonic",
            CharacterId::FriendlyFurry => "Bear Hug Slam",
            CharacterId::UndeadJenny => "Banshee Volley",
            CharacterId::Zombieville => "Plague Eruption",
            CharacterId::WhiteGangsterGore => "Syndicate Rain",
            CharacterId::XmasGore => "Festive Blitz",
            CharacterId::EvanHsu => "Creator Overdrive",
            CharacterId::MiniPenguin => "blizzard Dash",
        }
    }

    pub const fn ability_desc(self) -> &'static str {
        match self {
            CharacterId::JohnHero => "4.5s +45% fire rate, +25% damage & instant mag refill.",
            CharacterId::JennyHunter => "Fires a 9-shot piercing high-crit fan volley forward.",
            CharacterId::RangerWarden => "Restores +45 Armor and blasts enemies back in 6.5m.",
            CharacterId::NinjaShadow => "0.75s i-frames + guaranteed-crit slash wave in 5.5m.",
            CharacterId::KnightPaladin => "Heals +20 HP and slams & staggers foes within 7.5m.",
            CharacterId::SantaClaus => "Tosses 5 explosive gift grenades around the arena.",
            CharacterId::GangsterGore => "4.0s infinite magazine ammo + +85% fire rate.",
            CharacterId::ZombieGore => "Blood burst in 6.5m healing 30% of damage dealt.",
            CharacterId::ScarecrowHex => "Hex burst in 8.0m slowing all enemies by 50% for 4s.",
            CharacterId::EmperorPenguin => "Cryo blast in 8.5m deep-chilling foes by 70% for 3.5s.",
            CharacterId::Grandpa => "Fires 6 heavy grenades in a wide ring.",
            CharacterId::Grandma => "Heals +25 HP and knocks enemies back with warm explosions.",
            CharacterId::JerryGore => "Fires an 11-pellet crit buckshot blast forward.",
            CharacterId::KidGore => "Grants 1.0s invulnerability + rapid whirlwind slash.",
            CharacterId::HookChamp => "Slams a 7.0m pull-shockwave & refills ammo.",
            CharacterId::SenseiEvan => "Fires 7 ultra-fast 3-pierce spirit bolts forward.",
            CharacterId::EnviroBear => "+50 Armor + massive 8.0m seismic bear roar.",
            CharacterId::EasterBunny => "Launches 6 pastel egg bombs around the arena.",
            CharacterId::FlyLord => "Sonic 8.0m pulse slowing enemies by 60% for 3.5s.",
            CharacterId::FriendlyFurry => "Heals +30 HP and slams all nearby hordes backward.",
            CharacterId::UndeadJenny => "7-shot piercing crit fan + 25% damage lifesteal.",
            CharacterId::Zombieville => "Toxic plague nova damaging & healing +22 HP.",
            CharacterId::WhiteGangsterGore => "5.0s rapid overdrive + instant mag refill.",
            CharacterId::XmasGore => "Tosses 4 holiday bombs + restores +15 Armor.",
            CharacterId::EvanHsu => "4.5s Super Overdrive (+damage/+rate) + full mag.",
            CharacterId::MiniPenguin => "Chills foes in 7.5m by 75% and boosts i-frames.",
        }
    }

    pub const fn ability_cooldown(self) -> f32 {
        match self {
            CharacterId::NinjaShadow | CharacterId::KidGore | CharacterId::EasterBunny => 8.0,
            CharacterId::JennyHunter | CharacterId::SenseiEvan | CharacterId::MiniPenguin => 9.0,
            CharacterId::ZombieGore | CharacterId::HookChamp | CharacterId::UndeadJenny => 10.0,
            CharacterId::EnviroBear | CharacterId::KnightPaladin => 13.0,
            _ => 11.0,
        }
    }

    pub const fn ability_color(self) -> [f32; 3] {
        match self {
            CharacterId::JohnHero => [1.0, 0.82, 0.22],
            CharacterId::JennyHunter => [0.22, 0.94, 0.48],
            CharacterId::RangerWarden => [0.22, 0.84, 1.0],
            CharacterId::NinjaShadow => [0.72, 0.30, 1.0],
            CharacterId::KnightPaladin => [1.0, 0.88, 0.45],
            CharacterId::SantaClaus => [1.0, 0.28, 0.22],
            CharacterId::GangsterGore => [1.0, 0.68, 0.14],
            CharacterId::ZombieGore => [0.92, 0.14, 0.24],
            CharacterId::ScarecrowHex => [0.55, 0.96, 0.22],
            CharacterId::EmperorPenguin => [0.38, 0.90, 1.0],
            CharacterId::Grandpa => [0.85, 0.65, 0.35],
            CharacterId::Grandma => [1.0, 0.58, 0.72],
            CharacterId::JerryGore => [0.96, 0.52, 0.20],
            CharacterId::KidGore => [0.35, 0.95, 0.85],
            CharacterId::HookChamp => [1.0, 0.76, 0.20],
            CharacterId::SenseiEvan => [0.98, 0.32, 0.32],
            CharacterId::EnviroBear => [0.42, 0.88, 0.32],
            CharacterId::EasterBunny => [0.98, 0.52, 0.92],
            CharacterId::FlyLord => [0.68, 0.95, 0.25],
            CharacterId::FriendlyFurry => [0.95, 0.78, 0.45],
            CharacterId::UndeadJenny => [0.78, 0.22, 0.85],
            CharacterId::Zombieville => [0.45, 0.92, 0.35],
            CharacterId::WhiteGangsterGore => [0.95, 0.95, 0.98],
            CharacterId::XmasGore => [0.95, 0.22, 0.28],
            CharacterId::EvanHsu => [0.28, 0.85, 1.0],
            CharacterId::MiniPenguin => [0.52, 0.94, 1.0],
        }
    }

    pub const fn unlock_cost(self) -> u32 {
        match self {
            CharacterId::JohnHero => 0,
            CharacterId::NinjaShadow => 0,
            CharacterId::SantaClaus => 0,
            CharacterId::KidGore => 200,
            CharacterId::JennyHunter => 350,
            CharacterId::Grandpa => 400,
            CharacterId::Grandma => 450,
            CharacterId::JerryGore => 500,
            CharacterId::RangerWarden => 550,
            CharacterId::GangsterGore => 600,
            CharacterId::MiniPenguin => 650,
            CharacterId::KnightPaladin => 750,
            CharacterId::HookChamp => 800,
            CharacterId::ZombieGore => 850,
            CharacterId::EasterBunny => 900,
            CharacterId::ScarecrowHex => 950,
            CharacterId::FriendlyFurry => 1000,
            CharacterId::SenseiEvan => 1050,
            CharacterId::UndeadJenny => 1100,
            CharacterId::EmperorPenguin => 1150,
            CharacterId::Zombieville => 1200,
            CharacterId::FlyLord => 1250,
            CharacterId::XmasGore => 1300,
            CharacterId::WhiteGangsterGore => 1400,
            CharacterId::EnviroBear => 1500,
            CharacterId::EvanHsu => 1600,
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
    XpGem,
}

impl LootKind {
    pub const fn mesh_id(self) -> &'static str {
        match self {
            LootKind::Coin => "loot_coin",
            LootKind::Medkit => "loot_medkit",
            LootKind::AmmoCrate => "loot_ammo_crate",
            LootKind::Clover => "loot_clover_powerup",
            LootKind::VictoryChest => "loot_chest",
            LootKind::XpGem => "vfx_cube",
        }
    }
}

/// High-level gameplay ruleset: standard biome Campaign or infinite Endless survival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum GameMode {
    #[default]
    Campaign,
    Endless,
}

/// Top-level UI / game flow screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameScreen {
    MainMenu,
    CharacterSelect,
    WeaponSelect,
    BiomeSelect,
    OnlineLobby,
    Shop,
    Challenges,
    Settings,
    Credits,
    Playing,
    LevelUp,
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
    HeroAbility,
    ExtraSfx(&'static str),
    VoiceLine(VoicePack, VoiceEvent),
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
    HeroAbility {
        pos: Vec3,
        radius: f32,
        color: [f32; 3],
    },
}
