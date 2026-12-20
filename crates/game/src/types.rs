//! Core gameplay identifiers, stat tables, UI screens, and audio/VFX event types.

use crate::tr_mark;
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
            CharacterId::JohnHero => tr_mark!("John Gore"),
            CharacterId::JennyHunter => tr_mark!("Jenny Hunter"),
            CharacterId::RangerWarden => tr_mark!("Ranger Warden"),
            CharacterId::NinjaShadow => tr_mark!("Shadow Ninja"),
            CharacterId::KnightPaladin => tr_mark!("Sir Paladin"),
            CharacterId::SantaClaus => tr_mark!("Battle Santa"),
            CharacterId::GangsterGore => tr_mark!("Gangster Gore"),
            CharacterId::ZombieGore => tr_mark!("Zombie Gore"),
            CharacterId::ScarecrowHex => tr_mark!("Hex Scarecrow"),
            CharacterId::EmperorPenguin => tr_mark!("Emperor Penguin"),
            CharacterId::Grandpa => tr_mark!("Grandpa Gore"),
            CharacterId::Grandma => tr_mark!("Grandma Gore"),
            CharacterId::JerryGore => tr_mark!("Uncle Jerry"),
            CharacterId::KidGore => tr_mark!("Kid Gore"),
            CharacterId::HookChamp => tr_mark!("Hook Champ"),
            CharacterId::SenseiEvan => tr_mark!("Sensei Evan"),
            CharacterId::EnviroBear => tr_mark!("Enviro-Bear"),
            CharacterId::EasterBunny => tr_mark!("Easter Bunny"),
            CharacterId::FlyLord => tr_mark!("Fly Lord"),
            CharacterId::FriendlyFurry => tr_mark!("Friendly Furry"),
            CharacterId::UndeadJenny => tr_mark!("Undead Jenny"),
            CharacterId::Zombieville => tr_mark!("Zombieville"),
            CharacterId::WhiteGangsterGore => tr_mark!("White Suit Gore"),
            CharacterId::XmasGore => tr_mark!("Xmas John"),
            CharacterId::EvanHsu => tr_mark!("Evan Hsu"),
            CharacterId::MiniPenguin => tr_mark!("Baby Penguin"),
        }
    }

    pub const fn short_name(self) -> &'static str {
        match self {
            CharacterId::JohnHero => tr_mark!("JOHN GORE"),
            CharacterId::JennyHunter => tr_mark!("JENNY"),
            CharacterId::RangerWarden => tr_mark!("WARDEN"),
            CharacterId::NinjaShadow => tr_mark!("NINJA"),
            CharacterId::KnightPaladin => tr_mark!("KNIGHT"),
            CharacterId::SantaClaus => tr_mark!("SANTA"),
            CharacterId::GangsterGore => tr_mark!("GANGSTER"),
            CharacterId::ZombieGore => tr_mark!("ZOMBIE G."),
            CharacterId::ScarecrowHex => tr_mark!("SCARECROW"),
            CharacterId::EmperorPenguin => tr_mark!("EMP. PENGUIN"),
            CharacterId::Grandpa => tr_mark!("GRANDPA"),
            CharacterId::Grandma => tr_mark!("GRANDMA"),
            CharacterId::JerryGore => tr_mark!("JERRY GORE"),
            CharacterId::KidGore => tr_mark!("KID GORE"),
            CharacterId::HookChamp => tr_mark!("HOOK CHAMP"),
            CharacterId::SenseiEvan => tr_mark!("SENSEI EVAN"),
            CharacterId::EnviroBear => tr_mark!("ENVIRO-BEAR"),
            CharacterId::EasterBunny => tr_mark!("EASTER BUNNY"),
            CharacterId::FlyLord => tr_mark!("FLY LORD"),
            CharacterId::FriendlyFurry => tr_mark!("FURRY PAL"),
            CharacterId::UndeadJenny => tr_mark!("UNDEAD JENNY"),
            CharacterId::Zombieville => tr_mark!("ZOMBIEVILLE"),
            CharacterId::WhiteGangsterGore => tr_mark!("WHITE GORE"),
            CharacterId::XmasGore => tr_mark!("XMAS GORE"),
            CharacterId::EvanHsu => tr_mark!("EVAN HSU"),
            CharacterId::MiniPenguin => tr_mark!("PENGUIN"),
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
            CharacterId::JohnHero => tr_mark!("Balanced survivalist with steady firepower and solid grit."),
            CharacterId::JennyHunter => tr_mark!("Agile tracker with blistering speed, sharp crits, and fast rounds."),
            CharacterId::RangerWarden => tr_mark!("Heavy-armored frontier veteran with self-repairing plating."),
            CharacterId::NinjaShadow => tr_mark!("Lightning-fast assassin built for chaining crits and rapid dashes."),
            CharacterId::KnightPaladin => tr_mark!("Armored juggernaut who shrugs off blows and crushes hordes."),
            CharacterId::SantaClaus => tr_mark!("Demolitions jolly giant hauling bombs and extra loot."),
            CharacterId::GangsterGore => tr_mark!("Trigger-happy mobster stacking fast reloads and bonus gold."),
            CharacterId::ZombieGore => tr_mark!("Feral brawler who feeds on every kill to stay in the fight."),
            CharacterId::ScarecrowHex => tr_mark!("Cursed guardian whose dread aura slows approaching swarms."),
            CharacterId::EmperorPenguin => tr_mark!("Regal cryo tactician whose frostbite shots chill every foe."),
            CharacterId::Grandpa => tr_mark!("Tough war veteran whose blasts hit harder and shrug off hits."),
            CharacterId::Grandma => tr_mark!("Sharp-eyed matriarch baking explosive cookies and stacking gold."),
            CharacterId::JerryGore => tr_mark!("John's shotgun-toting uncle with snappy reloads and big booms."),
            CharacterId::KidGore => tr_mark!("Hyperactive ankle-biter dashing in circles around lumbering hordes."),
            CharacterId::HookChamp => tr_mark!("Swinging treasure hunter who reels in loot and crits."),
            CharacterId::SenseiEvan => tr_mark!("Master martial strategist landing surgical high-speed crits."),
            CharacterId::EnviroBear => tr_mark!("hulking forest guardian in an armored rage of claws and fury."),
            CharacterId::EasterBunny => tr_mark!("Spring-loaded brawler raining egg-grenades across the map."),
            CharacterId::FlyLord => tr_mark!("Swarming aerial terror commanding sonic bursts and fast evasions."),
            CharacterId::FriendlyFurry => tr_mark!("Lovable fluffball with surprising tank armor and heavy paws."),
            CharacterId::UndeadJenny => tr_mark!("Risen sharpshooter draining vitality with every undead kill."),
            CharacterId::Zombieville => tr_mark!("Streetwise undead survivor thriving in the thick of the mob."),
            CharacterId::WhiteGangsterGore => tr_mark!("High-roller syndicate boss with armored pinstripes and bonus cash."),
            CharacterId::XmasGore => tr_mark!("Festive John variant packing holiday explosives and clover magnet."),
            CharacterId::EvanHsu => tr_mark!("Creator-hero packing supersonic rounds and regenerative sheen."),
            CharacterId::MiniPenguin => tr_mark!("Pocket-sized cryo commando zipping between chilled zombies."),
        }
    }

    pub const fn passive_title(self) -> &'static str {
        match self {
            CharacterId::JohnHero => tr_mark!("Veteran Grit"),
            CharacterId::JennyHunter => tr_mark!("High Velocity"),
            CharacterId::RangerWarden => tr_mark!("Self-Repair Armor"),
            CharacterId::NinjaShadow => tr_mark!("Shadow Step"),
            CharacterId::KnightPaladin => tr_mark!("Iron Bulwark"),
            CharacterId::SantaClaus => tr_mark!("Jolly Arsenal"),
            CharacterId::GangsterGore => tr_mark!("Mobster Hustle"),
            CharacterId::ZombieGore => tr_mark!("Undead Feast"),
            CharacterId::ScarecrowHex => tr_mark!("Dread Aura"),
            CharacterId::EmperorPenguin => tr_mark!("Frostbite Rounds"),
            CharacterId::Grandpa => tr_mark!("Old Guard"),
            CharacterId::Grandma => tr_mark!("Cookie Basket"),
            CharacterId::JerryGore => tr_mark!("Uncle's Boomstick"),
            CharacterId::KidGore => tr_mark!("Sugar Rush"),
            CharacterId::HookChamp => tr_mark!("Grapple Plunder"),
            CharacterId::SenseiEvan => tr_mark!("Master Focus"),
            CharacterId::EnviroBear => tr_mark!("Grizzly Hide"),
            CharacterId::EasterBunny => tr_mark!("Hop & Magnet"),
            CharacterId::FlyLord => tr_mark!("Buzz Swarm"),
            CharacterId::FriendlyFurry => tr_mark!("Fluffy Tank"),
            CharacterId::UndeadJenny => tr_mark!("Vampiric Shot"),
            CharacterId::Zombieville => tr_mark!("Brain Fever"),
            CharacterId::WhiteGangsterGore => tr_mark!("Cartel Dividend"),
            CharacterId::XmasGore => tr_mark!("Holiday Firepower"),
            CharacterId::EvanHsu => tr_mark!("Dev Shield"),
            CharacterId::MiniPenguin => tr_mark!("Permafrost Zip"),
        }
    }

    pub const fn passive_desc(self) -> &'static str {
        match self {
            CharacterId::JohnHero => tr_mark!("+15% faster reload speed across all weapons."),
            CharacterId::JennyHunter => tr_mark!("+15% projectile speed and +18% base critical chance."),
            CharacterId::RangerWarden => tr_mark!("Starts with +35 Armor and regenerates 2.5 Armor/s."),
            CharacterId::NinjaShadow => tr_mark!("-35% Dash cooldown and +22% base critical chance."),
            CharacterId::KnightPaladin => tr_mark!("+30 starting Armor and -20% all incoming damage."),
            CharacterId::SantaClaus => tr_mark!("+35% loot magnet range and +20% explosion radius."),
            CharacterId::GangsterGore => tr_mark!("+35% gold from coins/kills and +25% reload speed."),
            CharacterId::ZombieGore => tr_mark!("Restores +4 HP on every zombie kill."),
            CharacterId::ScarecrowHex => tr_mark!("Nearby enemies within 5m are slowed by 25%."),
            CharacterId::EmperorPenguin => tr_mark!("Weapon hits chill enemies by 30% speed for 2.0s."),
            CharacterId::Grandpa => tr_mark!("+18% explosion radius and -12% incoming damage."),
            CharacterId::Grandma => tr_mark!("+20% gold gain and +15% base critical chance."),
            CharacterId::JerryGore => tr_mark!("+20% reload speed and +15% weapon damage."),
            CharacterId::KidGore => tr_mark!("-40% Dash cooldown and top base movement speed."),
            CharacterId::HookChamp => tr_mark!("-30% Dash cooldown and +25% gold drops."),
            CharacterId::SenseiEvan => tr_mark!("+20% projectile speed and +24% base critical chance."),
            CharacterId::EnviroBear => tr_mark!("+45 Armor, 2.0 Armor/s regen, and +22% weapon damage."),
            CharacterId::EasterBunny => tr_mark!("+35% loot magnet range and -40% Dash cooldown."),
            CharacterId::FlyLord => tr_mark!("+25% loot magnet range and -30% Dash cooldown."),
            CharacterId::FriendlyFurry => tr_mark!("+30 starting Armor, -15% damage taken, +18% damage."),
            CharacterId::UndeadJenny => tr_mark!("Restores +3.5 HP per kill and +19% crit chance."),
            CharacterId::Zombieville => tr_mark!("Restores +4.5 HP on every zombie kill."),
            CharacterId::WhiteGangsterGore => tr_mark!("+20 Armor, +45% gold gain, and +30% reload speed."),
            CharacterId::XmasGore => tr_mark!("+30% loot magnet and +25% explosion blast radius."),
            CharacterId::EvanHsu => tr_mark!("1.8 Armor/s regen and +22% projectile velocity."),
            CharacterId::MiniPenguin => tr_mark!("Weapon hits chill enemies by 30% + blistering speed."),
        }
    }

    pub const fn ability_name(self) -> &'static str {
        match self {
            CharacterId::JohnHero => tr_mark!("Adrenaline Rush"),
            CharacterId::JennyHunter => tr_mark!("Fan Barrage"),
            CharacterId::RangerWarden => tr_mark!("Iron Bastion"),
            CharacterId::NinjaShadow => tr_mark!("Shadow Slash"),
            CharacterId::KnightPaladin => tr_mark!("Holy Shockwave"),
            CharacterId::SantaClaus => tr_mark!("Present Barrage"),
            CharacterId::GangsterGore => tr_mark!("Bullet Storm"),
            CharacterId::ZombieGore => tr_mark!("Blood Nova"),
            CharacterId::ScarecrowHex => tr_mark!("Crow Storm"),
            CharacterId::EmperorPenguin => tr_mark!("Glacial Burst"),
            CharacterId::Grandpa => tr_mark!("Artillery Strike"),
            CharacterId::Grandma => tr_mark!("Hot Pie Blast"),
            CharacterId::JerryGore => tr_mark!("War Story Volley"),
            CharacterId::KidGore => tr_mark!("Tantrum Whirl"),
            CharacterId::HookChamp => tr_mark!("Chain Hook Nova"),
            CharacterId::SenseiEvan => tr_mark!("Dragon Piercer"),
            CharacterId::EnviroBear => tr_mark!("Grizzly Roar"),
            CharacterId::EasterBunny => tr_mark!("Eggsplosion Rain"),
            CharacterId::FlyLord => tr_mark!("Swarm Sonic"),
            CharacterId::FriendlyFurry => tr_mark!("Bear Hug Slam"),
            CharacterId::UndeadJenny => tr_mark!("Banshee Volley"),
            CharacterId::Zombieville => tr_mark!("Plague Eruption"),
            CharacterId::WhiteGangsterGore => tr_mark!("Syndicate Rain"),
            CharacterId::XmasGore => tr_mark!("Festive Blitz"),
            CharacterId::EvanHsu => tr_mark!("Creator Overdrive"),
            CharacterId::MiniPenguin => tr_mark!("blizzard Dash"),
        }
    }

    pub const fn ability_desc(self) -> &'static str {
        match self {
            CharacterId::JohnHero => tr_mark!("4.5s +45% fire rate, +25% damage & instant mag refill."),
            CharacterId::JennyHunter => tr_mark!("Fires a 9-shot piercing high-crit fan volley forward."),
            CharacterId::RangerWarden => tr_mark!("Restores +45 Armor and blasts enemies back in 6.5m."),
            CharacterId::NinjaShadow => tr_mark!("0.75s i-frames + guaranteed-crit slash wave in 5.5m."),
            CharacterId::KnightPaladin => tr_mark!("Heals +20 HP and slams & staggers foes within 7.5m."),
            CharacterId::SantaClaus => tr_mark!("Tosses 5 explosive gift grenades around the arena."),
            CharacterId::GangsterGore => tr_mark!("4.0s infinite magazine ammo + +85% fire rate."),
            CharacterId::ZombieGore => tr_mark!("Blood burst in 6.5m healing 30% of damage dealt."),
            CharacterId::ScarecrowHex => tr_mark!("Hex burst in 8.0m slowing all enemies by 50% for 4s."),
            CharacterId::EmperorPenguin => tr_mark!("Cryo blast in 8.5m deep-chilling foes by 70% for 3.5s."),
            CharacterId::Grandpa => tr_mark!("Fires 6 heavy grenades in a wide ring."),
            CharacterId::Grandma => tr_mark!("Heals +25 HP and knocks enemies back with warm explosions."),
            CharacterId::JerryGore => tr_mark!("Fires an 11-pellet crit buckshot blast forward."),
            CharacterId::KidGore => tr_mark!("Grants 1.0s invulnerability + rapid whirlwind slash."),
            CharacterId::HookChamp => tr_mark!("Slams a 7.0m pull-shockwave & refills ammo."),
            CharacterId::SenseiEvan => tr_mark!("Fires 7 ultra-fast 3-pierce spirit bolts forward."),
            CharacterId::EnviroBear => tr_mark!("+50 Armor + massive 8.0m seismic bear roar."),
            CharacterId::EasterBunny => tr_mark!("Launches 6 pastel egg bombs around the arena."),
            CharacterId::FlyLord => tr_mark!("Sonic 8.0m pulse slowing enemies by 60% for 3.5s."),
            CharacterId::FriendlyFurry => tr_mark!("Heals +30 HP and slams all nearby hordes backward."),
            CharacterId::UndeadJenny => tr_mark!("7-shot piercing crit fan + 25% damage lifesteal."),
            CharacterId::Zombieville => tr_mark!("Toxic plague nova damaging & healing +22 HP."),
            CharacterId::WhiteGangsterGore => tr_mark!("5.0s rapid overdrive + instant mag refill."),
            CharacterId::XmasGore => tr_mark!("Tosses 4 holiday bombs + restores +15 Armor."),
            CharacterId::EvanHsu => tr_mark!("4.5s Super Overdrive (+damage/+rate) + full mag."),
            CharacterId::MiniPenguin => tr_mark!("Chills foes in 7.5m by 75% and boosts i-frames."),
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
    SuperShotgun,
    AssaultRifle,
    Minigun,
    GrenadeLauncher,
    SheepLauncher,
    PenguinPistol,
    BombToss,
    Chainsaw,
    Axe,
    AxeSilver,
    Hammer,
    Sabre,
    Sword,
}

impl Default for WeaponId {
    fn default() -> Self {
        Self::Pistol
    }
}

impl WeaponId {
    pub const COUNT: usize = 15;

    pub const fn all() -> [WeaponId; Self::COUNT] {
        [
            WeaponId::Pistol,
            WeaponId::Shotgun,
            WeaponId::SuperShotgun,
            WeaponId::AssaultRifle,
            WeaponId::Minigun,
            WeaponId::GrenadeLauncher,
            WeaponId::SheepLauncher,
            WeaponId::PenguinPistol,
            WeaponId::BombToss,
            WeaponId::Chainsaw,
            WeaponId::Axe,
            WeaponId::AxeSilver,
            WeaponId::Hammer,
            WeaponId::Sabre,
            WeaponId::Sword,
        ]
    }

    pub const fn mesh_id(self) -> &'static str {
        match self {
            WeaponId::Pistol => "weapon_pistol",
            WeaponId::Shotgun => "weapon_shotgun",
            WeaponId::SuperShotgun => "weapon_super_shotgun",
            WeaponId::AssaultRifle => "weapon_assault_rifle",
            WeaponId::Minigun => "weapon_minigun",
            WeaponId::GrenadeLauncher => "weapon_grenade_launcher",
            WeaponId::SheepLauncher => "weapon_sheep_launcher",
            WeaponId::PenguinPistol => "weapon_penguin_pistol",
            WeaponId::BombToss => "weapon_bomb",
            WeaponId::Chainsaw => "weapon_chainsaw",
            WeaponId::Axe => "weapon_axe",
            WeaponId::AxeSilver => "weapon_axe_silver",
            WeaponId::Hammer => "weapon_hammer",
            WeaponId::Sabre => "weapon_sabre",
            WeaponId::Sword => "weapon_sword",
        }
    }

    pub const fn dw_mesh_id(self) -> Option<&'static str> {
        match self {
            WeaponId::Shotgun => Some("weapon_dw_shotgun"),
            WeaponId::SuperShotgun => Some("weapon_dw_super_shotgun"),
            WeaponId::AssaultRifle => Some("weapon_dw_m60"),
            WeaponId::Minigun => Some("weapon_dw_minigun"),
            WeaponId::GrenadeLauncher => Some("weapon_dw_grenade_launcher"),
            WeaponId::SheepLauncher => Some("weapon_dw_sheep_launcher"),
            WeaponId::PenguinPistol => Some("weapon_dw_machine_gun"),
            _ => None,
        }
    }

    pub const fn thumb_file(self) -> &'static str {
        match self {
            WeaponId::Pistol => "weapon_pistol.png",
            WeaponId::Shotgun => "weapon_shotgun.png",
            WeaponId::SuperShotgun => "weapon_super_shotgun.png",
            WeaponId::AssaultRifle => "weapon_assault_rifle.png",
            WeaponId::Minigun => "weapon_minigun.png",
            WeaponId::GrenadeLauncher => "weapon_grenade_launcher.png",
            WeaponId::SheepLauncher => "weapon_sheep_launcher.png",
            WeaponId::PenguinPistol => "weapon_penguin_pistol.png",
            WeaponId::BombToss => "weapon_bomb.png",
            WeaponId::Chainsaw => "weapon_chainsaw.png",
            WeaponId::Axe => "weapon_axe.png",
            WeaponId::AxeSilver => "weapon_axe_silver.png",
            WeaponId::Hammer => "weapon_hammer.png",
            WeaponId::Sabre => "weapon_sabre.png",
            WeaponId::Sword => "weapon_sword.png",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            WeaponId::Pistol => tr_mark!("Dual Pistol"),
            WeaponId::Shotgun => tr_mark!("Pump Shotgun"),
            WeaponId::SuperShotgun => tr_mark!("Super Shotgun"),
            WeaponId::AssaultRifle => tr_mark!("Assault Rifle"),
            WeaponId::Minigun => tr_mark!("Vulcan Minigun"),
            WeaponId::GrenadeLauncher => tr_mark!("Grenade Launcher"),
            WeaponId::SheepLauncher => tr_mark!("Sheep Launcher"),
            WeaponId::PenguinPistol => tr_mark!("Penguin Pistol"),
            WeaponId::BombToss => tr_mark!("Cossack Bomb"),
            WeaponId::Chainsaw => tr_mark!("Ripper Chainsaw"),
            WeaponId::Axe => tr_mark!("Timber Axe"),
            WeaponId::AxeSilver => tr_mark!("Silver Cleaver"),
            WeaponId::Hammer => tr_mark!("War Hammer"),
            WeaponId::Sabre => tr_mark!("Cossack Sabre"),
            WeaponId::Sword => tr_mark!("Paladin Sword"),
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            WeaponId::Pistol => tr_mark!("PISTOL"),
            WeaponId::Shotgun => tr_mark!("SHOT"),
            WeaponId::SuperShotgun => tr_mark!("SUPER"),
            WeaponId::AssaultRifle => tr_mark!("RIFLE"),
            WeaponId::Minigun => tr_mark!("MINI"),
            WeaponId::GrenadeLauncher => tr_mark!("GREN"),
            WeaponId::SheepLauncher => tr_mark!("SHEEP"),
            WeaponId::PenguinPistol => tr_mark!("PENGU"),
            WeaponId::BombToss => tr_mark!("BOMB"),
            WeaponId::Chainsaw => tr_mark!("SAW"),
            WeaponId::Axe => tr_mark!("AXE"),
            WeaponId::AxeSilver => tr_mark!("S.AXE"),
            WeaponId::Hammer => tr_mark!("HAMMR"),
            WeaponId::Sabre => tr_mark!("SABRE"),
            WeaponId::Sword => tr_mark!("SWORD"),
        }
    }

    pub const fn is_melee(self) -> bool {
        matches!(
            self,
            WeaponId::Chainsaw
                | WeaponId::Axe
                | WeaponId::AxeSilver
                | WeaponId::Hammer
                | WeaponId::Sabre
                | WeaponId::Sword
        )
    }

    pub const fn index(self) -> usize {
        match self {
            WeaponId::Pistol => 0,
            WeaponId::Shotgun => 1,
            WeaponId::SuperShotgun => 2,
            WeaponId::AssaultRifle => 3,
            WeaponId::Minigun => 4,
            WeaponId::GrenadeLauncher => 5,
            WeaponId::SheepLauncher => 6,
            WeaponId::PenguinPistol => 7,
            WeaponId::BombToss => 8,
            WeaponId::Chainsaw => 9,
            WeaponId::Axe => 10,
            WeaponId::AxeSilver => 11,
            WeaponId::Hammer => 12,
            WeaponId::Sabre => 13,
            WeaponId::Sword => 14,
        }
    }

    pub const fn from_index(idx: usize) -> Option<WeaponId> {
        match idx {
            0 => Some(WeaponId::Pistol),
            1 => Some(WeaponId::Shotgun),
            2 => Some(WeaponId::SuperShotgun),
            3 => Some(WeaponId::AssaultRifle),
            4 => Some(WeaponId::Minigun),
            5 => Some(WeaponId::GrenadeLauncher),
            6 => Some(WeaponId::SheepLauncher),
            7 => Some(WeaponId::PenguinPistol),
            8 => Some(WeaponId::BombToss),
            9 => Some(WeaponId::Chainsaw),
            10 => Some(WeaponId::Axe),
            11 => Some(WeaponId::AxeSilver),
            12 => Some(WeaponId::Hammer),
            13 => Some(WeaponId::Sabre),
            14 => Some(WeaponId::Sword),
            _ => None,
        }
    }

    pub const fn unlock_cost(self) -> u32 {
        match self {
            WeaponId::Pistol => 0,
            WeaponId::Shotgun => 0,
            WeaponId::AssaultRifle => 250,
            WeaponId::Axe => 300,
            WeaponId::PenguinPistol => 400,
            WeaponId::Chainsaw => 500,
            WeaponId::Sabre => 550,
            WeaponId::Minigun => 600,
            WeaponId::SuperShotgun => 650,
            WeaponId::Hammer => 700,
            WeaponId::BombToss => 750,
            WeaponId::GrenadeLauncher => 800,
            WeaponId::Sword => 850,
            WeaponId::AxeSilver => 950,
            WeaponId::SheepLauncher => 1100,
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
            WeaponId::SuperShotgun => WeaponBaseStats {
                damage: 21.0,
                fire_interval: 0.86,
                mag_size: 6,
                max_reserve: 42,
                infinite_reserve: false,
                reload_time: 1.75,
                spread_rad: 0.32,
                pellets: 10,
                projectile_speed: 36.0,
                range: 17.0,
                knockback: 7.5,
                explosion_radius: 0.0,
                is_melee: false,
                muzzle_color: [1.0, 0.52, 0.16],
                tracer_color: [1.0, 0.62, 0.20],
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
            WeaponId::SheepLauncher => WeaponBaseStats {
                damage: 165.0,
                fire_interval: 0.92,
                mag_size: 5,
                max_reserve: 30,
                infinite_reserve: false,
                reload_time: 1.8,
                spread_rad: 0.04,
                pellets: 1,
                projectile_speed: 17.5,
                range: 30.0,
                knockback: 12.0,
                explosion_radius: 5.4,
                is_melee: false,
                muzzle_color: [1.0, 0.92, 0.82],
                tracer_color: [1.0, 0.95, 0.88],
            },
            WeaponId::PenguinPistol => WeaponBaseStats {
                damage: 30.0,
                fire_interval: 0.17,
                mag_size: 18,
                max_reserve: 160,
                infinite_reserve: false,
                reload_time: 1.05,
                spread_rad: 0.03,
                pellets: 1,
                projectile_speed: 40.0,
                range: 32.0,
                knockback: 3.2,
                explosion_radius: 0.0,
                is_melee: false,
                muzzle_color: [0.40, 0.90, 1.0],
                tracer_color: [0.55, 0.95, 1.0],
            },
            WeaponId::BombToss => WeaponBaseStats {
                damage: 120.0,
                fire_interval: 0.72,
                mag_size: 8,
                max_reserve: 40,
                infinite_reserve: false,
                reload_time: 1.4,
                spread_rad: 0.06,
                pellets: 1,
                projectile_speed: 16.5,
                range: 24.0,
                knockback: 9.5,
                explosion_radius: 4.5,
                is_melee: false,
                muzzle_color: [1.0, 0.42, 0.15],
                tracer_color: [1.0, 0.35, 0.10],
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
                range: 1.55,
                knockback: 4.2,
                explosion_radius: 0.0,
                is_melee: true,
                muzzle_color: [1.0, 0.30, 0.20],
                tracer_color: [1.0, 0.40, 0.25],
            },
            WeaponId::Axe => WeaponBaseStats {
                damage: 78.0,
                fire_interval: 0.36,
                mag_size: 100,
                max_reserve: 100,
                infinite_reserve: true,
                reload_time: 0.5,
                spread_rad: 1.25,
                pellets: 1,
                projectile_speed: 0.0,
                range: 2.35,
                knockback: 8.5,
                explosion_radius: 0.0,
                is_melee: true,
                muzzle_color: [0.95, 0.85, 0.70],
                tracer_color: [0.95, 0.85, 0.70],
            },
            WeaponId::AxeSilver => WeaponBaseStats {
                damage: 96.0,
                fire_interval: 0.32,
                mag_size: 100,
                max_reserve: 100,
                infinite_reserve: true,
                reload_time: 0.5,
                spread_rad: 1.40,
                pellets: 1,
                projectile_speed: 0.0,
                range: 2.55,
                knockback: 9.2,
                explosion_radius: 0.0,
                is_melee: true,
                muzzle_color: [0.85, 0.95, 1.0],
                tracer_color: [0.85, 0.95, 1.0],
            },
            WeaponId::Hammer => WeaponBaseStats {
                damage: 112.0,
                fire_interval: 0.48,
                mag_size: 100,
                max_reserve: 100,
                infinite_reserve: true,
                reload_time: 0.5,
                spread_rad: 1.90,
                pellets: 1,
                projectile_speed: 0.0,
                range: 2.65,
                knockback: 14.0,
                explosion_radius: 0.0,
                is_melee: true,
                muzzle_color: [1.0, 0.78, 0.28],
                tracer_color: [1.0, 0.78, 0.28],
            },
            WeaponId::Sabre => WeaponBaseStats {
                damage: 58.0,
                fire_interval: 0.22,
                mag_size: 100,
                max_reserve: 100,
                infinite_reserve: true,
                reload_time: 0.5,
                spread_rad: 1.15,
                pellets: 1,
                projectile_speed: 0.0,
                range: 2.30,
                knockback: 5.5,
                explosion_radius: 0.0,
                is_melee: true,
                muzzle_color: [0.92, 0.96, 1.0],
                tracer_color: [0.92, 0.96, 1.0],
            },
            WeaponId::Sword => WeaponBaseStats {
                damage: 84.0,
                fire_interval: 0.28,
                mag_size: 100,
                max_reserve: 100,
                infinite_reserve: true,
                reload_time: 0.5,
                spread_rad: 1.50,
                pellets: 1,
                projectile_speed: 0.0,
                range: 2.65,
                knockback: 7.2,
                explosion_radius: 0.0,
                is_melee: true,
                muzzle_color: [1.0, 0.92, 0.48],
                tracer_color: [1.0, 0.92, 0.48],
            },
        }
    }
}

/// All 31 standard & themed enemy classes mapped to GLB assets in `assets/asset_manifest.json`.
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
    Alligator,
    Vulture,
    SheepSmall,
    Domovoi,
    Greedy,
    EvilGuard,
    ZombieBlind,
    ZombieElf,
    ZombieJester,
    ZombieGrandpa,
    ZombieGrandma,
    ZombieJenny,
    ZombieJerry,
    ZombieEnviroBear,
    ZombieZombieville,
}

impl ZombieKind {
    pub const fn all() -> [ZombieKind; 31] {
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
            ZombieKind::Alligator,
            ZombieKind::Vulture,
            ZombieKind::SheepSmall,
            ZombieKind::Domovoi,
            ZombieKind::Greedy,
            ZombieKind::EvilGuard,
            ZombieKind::ZombieBlind,
            ZombieKind::ZombieElf,
            ZombieKind::ZombieJester,
            ZombieKind::ZombieGrandpa,
            ZombieKind::ZombieGrandma,
            ZombieKind::ZombieJenny,
            ZombieKind::ZombieJerry,
            ZombieKind::ZombieEnviroBear,
            ZombieKind::ZombieZombieville,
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
            ZombieKind::Alligator => "zombie_alligator",
            ZombieKind::Vulture => "zombie_vulture",
            ZombieKind::SheepSmall => "zombie_sheep_small",
            ZombieKind::Domovoi => "zombie_domovoi",
            ZombieKind::Greedy => "zombie_greedy",
            ZombieKind::EvilGuard => "zombie_evil_guard",
            ZombieKind::ZombieBlind => "zombie_blind",
            ZombieKind::ZombieElf => "zombie_elf",
            ZombieKind::ZombieJester => "zombie_jester",
            ZombieKind::ZombieGrandpa => "zombie_grandpa",
            ZombieKind::ZombieGrandma => "zombie_grandma",
            ZombieKind::ZombieJenny => "zombie_jenny",
            ZombieKind::ZombieJerry => "zombie_jerry",
            ZombieKind::ZombieEnviroBear => "zombie_envirobear",
            ZombieKind::ZombieZombieville => "zombie_zombieville",
        }
    }

    pub const fn lod1_mesh_id(self) -> &'static str {
        match self {
            ZombieKind::Basic => "zombie_basic_lod1",
            ZombieKind::Fast => "zombie_fast_lod1",
            ZombieKind::Heavy => "zombie_heavy_lod1",
            ZombieKind::Ranged => "zombie_ranged_lod1",
            ZombieKind::Explosive => "zombie_explosive_lod1",
            ZombieKind::Armored => "zombie_armored_lod1",
            ZombieKind::Elite => "zombie_elite_lod1",
            ZombieKind::Giant => "zombie_giant_lod1",
            ZombieKind::ChefMinion => "zombie_chef_minion_lod1",
            ZombieKind::PorkGuard => "zombie_pork_guard_lod1",
            ZombieKind::PorkDruid => "zombie_pork_druid_lod1",
            ZombieKind::ZombieMoose => "zombie_moose_lod1",
            ZombieKind::FurryImp => "zombie_furry_imp_lod1",
            ZombieKind::Penguin => "zombie_penguin_lod1",
            ZombieKind::BunnyBeast => "zombie_bunny_beast_lod1",
            ZombieKind::GrimReaper => "zombie_grim_reaper_lod1",
            ZombieKind::Alligator => "zombie_alligator_lod1",
            ZombieKind::Vulture => "zombie_vulture_lod1",
            ZombieKind::SheepSmall => "zombie_sheep_small_lod1",
            ZombieKind::Domovoi => "zombie_domovoi_lod1",
            ZombieKind::Greedy => "zombie_greedy_lod1",
            ZombieKind::EvilGuard => "zombie_evil_guard_lod1",
            ZombieKind::ZombieBlind => "zombie_blind_lod1",
            ZombieKind::ZombieElf => "zombie_elf_lod1",
            ZombieKind::ZombieJester => "zombie_jester_lod1",
            ZombieKind::ZombieGrandpa => "zombie_grandpa_lod1",
            ZombieKind::ZombieGrandma => "zombie_grandma_lod1",
            ZombieKind::ZombieJenny => "zombie_jenny_lod1",
            ZombieKind::ZombieJerry => "zombie_jerry_lod1",
            ZombieKind::ZombieEnviroBear => "zombie_envirobear_lod1",
            ZombieKind::ZombieZombieville => "zombie_zombieville_lod1",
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
            ZombieKind::Alligator => "Swamp Alligator",
            ZombieKind::Vulture => "Carrion Vulture",
            ZombieKind::SheepSmall => "Feral Sheep",
            ZombieKind::Domovoi => "Domovoi Imp",
            ZombieKind::Greedy => "Greedy Goblin",
            ZombieKind::EvilGuard => "Evil Guard",
            ZombieKind::ZombieBlind => "Blind Walker",
            ZombieKind::ZombieElf => "Undead Elf",
            ZombieKind::ZombieJester => "Cursed Jester",
            ZombieKind::ZombieGrandpa => "Zombie Grandpa",
            ZombieKind::ZombieGrandma => "Zombie Grandma",
            ZombieKind::ZombieJenny => "Zombie Jenny",
            ZombieKind::ZombieJerry => "Zombie Jerry",
            ZombieKind::ZombieEnviroBear => "Undead Bear",
            ZombieKind::ZombieZombieville => "Zombieville Mob",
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
            ZombieKind::Alligator => 95.0,
            ZombieKind::Vulture => 42.0,
            ZombieKind::SheepSmall => 32.0,
            ZombieKind::Domovoi => 58.0,
            ZombieKind::Greedy => 75.0,
            ZombieKind::EvilGuard => 150.0,
            ZombieKind::ZombieBlind => 68.0,
            ZombieKind::ZombieElf => 40.0,
            ZombieKind::ZombieJester => 82.0,
            ZombieKind::ZombieGrandpa => 76.0,
            ZombieKind::ZombieGrandma => 64.0,
            ZombieKind::ZombieJenny => 68.0,
            ZombieKind::ZombieJerry => 80.0,
            ZombieKind::ZombieEnviroBear => 195.0,
            ZombieKind::ZombieZombieville => 70.0,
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
            ZombieKind::Alligator => 5.6,
            ZombieKind::Vulture => 6.2,
            ZombieKind::SheepSmall => 5.2,
            ZombieKind::Domovoi => 4.8,
            ZombieKind::Greedy => 5.9,
            ZombieKind::EvilGuard => 3.4,
            ZombieKind::ZombieBlind => 3.1,
            ZombieKind::ZombieElf => 5.8,
            ZombieKind::ZombieJester => 5.5,
            ZombieKind::ZombieGrandpa => 3.2,
            ZombieKind::ZombieGrandma => 3.6,
            ZombieKind::ZombieJenny => 5.1,
            ZombieKind::ZombieJerry => 4.4,
            ZombieKind::ZombieEnviroBear => 3.9,
            ZombieKind::ZombieZombieville => 4.2,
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
            ZombieKind::Alligator => 16.0,
            ZombieKind::Vulture => 10.0,
            ZombieKind::SheepSmall => 7.0,
            ZombieKind::Domovoi => 12.0,
            ZombieKind::Greedy => 11.0,
            ZombieKind::EvilGuard => 22.0,
            ZombieKind::ZombieBlind => 14.0,
            ZombieKind::ZombieElf => 9.0,
            ZombieKind::ZombieJester => 15.0,
            ZombieKind::ZombieGrandpa => 13.0,
            ZombieKind::ZombieGrandma => 12.0,
            ZombieKind::ZombieJenny => 14.0,
            ZombieKind::ZombieJerry => 15.0,
            ZombieKind::ZombieEnviroBear => 26.0,
            ZombieKind::ZombieZombieville => 13.0,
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
            ZombieKind::Alligator => 0.54,
            ZombieKind::Vulture => 0.44,
            ZombieKind::SheepSmall => 0.38,
            ZombieKind::Domovoi => 0.46,
            ZombieKind::Greedy => 0.48,
            ZombieKind::EvilGuard => 0.62,
            ZombieKind::ZombieBlind => 0.48,
            ZombieKind::ZombieElf => 0.40,
            ZombieKind::ZombieJester => 0.48,
            ZombieKind::ZombieGrandpa => 0.48,
            ZombieKind::ZombieGrandma => 0.46,
            ZombieKind::ZombieJenny => 0.46,
            ZombieKind::ZombieJerry => 0.50,
            ZombieKind::ZombieEnviroBear => 0.70,
            ZombieKind::ZombieZombieville => 0.48,
        }
    }

    pub const fn knockback_resist(self) -> f32 {
        match self {
            ZombieKind::Heavy => 0.65,
            ZombieKind::Armored | ZombieKind::EvilGuard => 0.75,
            ZombieKind::Elite | ZombieKind::PorkGuard => 0.45,
            ZombieKind::Giant => 0.85,
            ZombieKind::BunnyBeast | ZombieKind::ZombieEnviroBear => 0.70,
            ZombieKind::GrimReaper => 0.50,
            ZombieKind::ZombieMoose | ZombieKind::Alligator => 0.35,
            ZombieKind::Ranged | ZombieKind::Explosive | ZombieKind::PorkDruid => 0.12,
            _ => 0.0,
        }
    }

    pub const fn score_value(self) -> u32 {
        match self {
            ZombieKind::Giant | ZombieKind::BunnyBeast => 190,
            ZombieKind::GrimReaper | ZombieKind::ZombieEnviroBear | ZombieKind::Elite => 145,
            ZombieKind::Armored | ZombieKind::EvilGuard => 85,
            ZombieKind::Heavy | ZombieKind::ZombieMoose | ZombieKind::Alligator => 70,
            ZombieKind::Explosive | ZombieKind::PorkDruid | ZombieKind::ZombieJester | ZombieKind::Greedy => 58,
            ZombieKind::Ranged | ZombieKind::PorkGuard | ZombieKind::Domovoi | ZombieKind::ZombieJerry => 52,
            _ => 32,
        }
    }

    pub const fn gold_value(self) -> u32 {
        match self {
            ZombieKind::Giant | ZombieKind::BunnyBeast => 30,
            ZombieKind::GrimReaper | ZombieKind::ZombieEnviroBear | ZombieKind::Elite => 22,
            ZombieKind::Greedy => 26,
            ZombieKind::Armored | ZombieKind::EvilGuard => 13,
            ZombieKind::Heavy | ZombieKind::ZombieMoose | ZombieKind::Alligator => 10,
            _ => 5,
        }
    }

    pub const fn scale(self) -> f32 {
        match self {
            ZombieKind::Giant => 1.65,
            ZombieKind::BunnyBeast => 1.45,
            ZombieKind::Heavy | ZombieKind::Elite | ZombieKind::ZombieEnviroBear => 1.25,
            ZombieKind::GrimReaper | ZombieKind::EvilGuard => 1.20,
            ZombieKind::Armored => 1.18,
            ZombieKind::Explosive | ZombieKind::ZombieMoose => 1.12,
            ZombieKind::Alligator => 1.05,
            ZombieKind::FurryImp | ZombieKind::SheepSmall => 0.80,
            ZombieKind::Penguin | ZombieKind::ZombieElf => 0.85,
            _ => 1.0,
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
    Metusalem,
    Wormwolf,
    CossackGeneral,
    CossackGiant,
    PorkGiant,
    FurryGiant,
}

impl BossKind {
    pub const fn all() -> [BossKind; 10] {
        [
            BossKind::LumberjackTitan,
            BossKind::NecromancerLord,
            BossKind::FrankensteinMonstrosity,
            BossKind::WinterGeneral,
            BossKind::Metusalem,
            BossKind::Wormwolf,
            BossKind::CossackGeneral,
            BossKind::CossackGiant,
            BossKind::PorkGiant,
            BossKind::FurryGiant,
        ]
    }

    pub const fn mesh_id(self) -> &'static str {
        match self {
            BossKind::LumberjackTitan => "boss_lumberjack_titan",
            BossKind::NecromancerLord => "boss_necromancer_lord",
            BossKind::FrankensteinMonstrosity => "boss_frankenstein",
            BossKind::WinterGeneral => "boss_winter_general",
            BossKind::Metusalem => "boss_metusalem",
            BossKind::Wormwolf => "boss_wormwolf",
            BossKind::CossackGeneral => "boss_cossack_general",
            BossKind::CossackGiant => "boss_cossack_giant",
            BossKind::PorkGiant => "boss_pork_giant",
            BossKind::FurryGiant => "boss_furry_giant",
        }
    }

    pub const fn lod1_mesh_id(self) -> &'static str {
        match self {
            BossKind::LumberjackTitan => "boss_lumberjack_titan_lod1",
            BossKind::NecromancerLord => "boss_necromancer_lord_lod1",
            BossKind::FrankensteinMonstrosity => "boss_frankenstein_lod1",
            BossKind::WinterGeneral => "boss_winter_general_lod1",
            BossKind::Metusalem => "boss_metusalem_lod1",
            BossKind::Wormwolf => "boss_wormwolf_lod1",
            BossKind::CossackGeneral => "boss_cossack_general_lod1",
            BossKind::CossackGiant => "boss_cossack_giant_lod1",
            BossKind::PorkGiant => "boss_pork_giant_lod1",
            BossKind::FurryGiant => "boss_furry_giant_lod1",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            BossKind::LumberjackTitan => tr_mark!("Lumberjack Titan"),
            BossKind::NecromancerLord => tr_mark!("Necromancer Lord"),
            BossKind::FrankensteinMonstrosity => tr_mark!("Frankenstein"),
            BossKind::WinterGeneral => tr_mark!("Winter General"),
            BossKind::Metusalem => tr_mark!("Metusalem"),
            BossKind::Wormwolf => tr_mark!("Wormwolf"),
            BossKind::CossackGeneral => tr_mark!("Cossack General"),
            BossKind::CossackGiant => tr_mark!("Cossack Giant"),
            BossKind::PorkGiant => tr_mark!("Pork Giant"),
            BossKind::FurryGiant => tr_mark!("Furry Giant"),
        }
    }

    pub const fn base_hp(self) -> f32 {
        match self {
            BossKind::LumberjackTitan => 2400.0,
            BossKind::NecromancerLord => 2050.0,
            BossKind::FrankensteinMonstrosity => 2650.0,
            BossKind::WinterGeneral => 2500.0,
            BossKind::Metusalem => 3200.0,
            BossKind::Wormwolf => 2750.0,
            BossKind::CossackGeneral => 2350.0,
            BossKind::CossackGiant => 2900.0,
            BossKind::PorkGiant => 2450.0,
            BossKind::FurryGiant => 2800.0,
        }
    }

    pub const fn radius(self) -> f32 {
        match self {
            BossKind::NecromancerLord => 1.15,
            BossKind::Wormwolf | BossKind::CossackGeneral => 1.25,
            BossKind::Metusalem => 1.38,
            BossKind::CossackGiant | BossKind::FurryGiant => 1.48,
            _ => 1.35,
        }
    }

    pub const fn score_value(self) -> u32 {
        match self {
            BossKind::Metusalem => 3000,
            BossKind::Wormwolf | BossKind::CossackGiant | BossKind::FurryGiant => 2200,
            BossKind::FrankensteinMonstrosity => 2000,
            _ => 1800,
        }
    }

    pub const fn gold_value(self) -> u32 {
        match self {
            BossKind::Metusalem => 320,
            BossKind::Wormwolf | BossKind::CossackGiant | BossKind::FurryGiant => 220,
            BossKind::FrankensteinMonstrosity => 200,
            _ => 180,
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
    SoulBox,
    MegaLoot,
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
            LootKind::SoulBox => "loot_soul_box_closed",
            LootKind::MegaLoot => "loot_mega_loot",
        }
    }
}

/// Summoned ally companions unlocked via SoulBoxes or the Arena Merchant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompanionKind {
    GuardianDemon,
    GrimReaper,
    BattlePenguin,
}

impl CompanionKind {
    pub const fn mesh_id(self) -> &'static str {
        match self {
            CompanionKind::GuardianDemon => "companion_guardian_demon",
            CompanionKind::GrimReaper => "companion_grim_reaper",
            CompanionKind::BattlePenguin => "companion_penguin",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            CompanionKind::GuardianDemon => tr_mark!("Guardian Demon"),
            CompanionKind::GrimReaper => tr_mark!("Mini Reaper"),
            CompanionKind::BattlePenguin => tr_mark!("Battle Penguin"),
        }
    }
}

/// High-level gameplay ruleset: standard biome Campaign, Story Mode, or infinite Endless survival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum GameMode {
    #[default]
    Campaign,
    Endless,
    Story,
}

/// Top-level UI / game flow screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameScreen {
    MainMenu,
    StorySelect,
    Cutscene,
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
    CutsceneVoice(&'static str),
    StopCutsceneVoice,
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
    MeatChunks {
        pos: Vec3,
        count: u32,
    },
}
