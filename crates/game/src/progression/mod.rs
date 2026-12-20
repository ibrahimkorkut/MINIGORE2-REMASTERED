//! Persistent meta-progression, shop unlocks, and player/weapon upgrade levels.

use crate::challenges::ChallengeId;
use crate::loot::DEFAULT_MAGNET_RADIUS;
use crate::tr_mark;
use crate::types::{CharacterId, WeaponId};
use engine_scene::BiomeId;
use serde::{Deserialize, Serialize};

/// Upgradable core hero attributes sold in the Shop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpgradeKind {
    MaxHp,
    MoveSpeed,
    Armor,
    MagnetRadius,
}

impl UpgradeKind {
    pub const fn all() -> [UpgradeKind; 4] {
        [
            UpgradeKind::MaxHp,
            UpgradeKind::MoveSpeed,
            UpgradeKind::Armor,
            UpgradeKind::MagnetRadius,
        ]
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            UpgradeKind::MaxHp => tr_mark!("Vitality Boost"),
            UpgradeKind::MoveSpeed => tr_mark!("Agility Boots"),
            UpgradeKind::Armor => tr_mark!("Reinforced Armor"),
            UpgradeKind::MagnetRadius => tr_mark!("Loot Magnet"),
        }
    }
}

/// Upgrade levels (0..=5) for permanent player passive bonuses.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayerUpgradeLevels {
    pub max_hp: u8,
    pub move_speed: u8,
    pub armor: u8,
    pub magnet_radius: u8,
}

fn default_weapon_levels() -> Vec<u8> {
    vec![1; WeaponId::COUNT]
}

/// Persistent player profile saved to disk across runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgressionState {
    pub gold: u32,
    pub total_kills: u64,
    pub highest_wave: u32,
    pub unlocked_characters: Vec<CharacterId>,
    pub unlocked_weapons: Vec<WeaponId>,
    #[serde(default = "default_weapon_levels")]
    pub weapon_levels: Vec<u8>,
    pub player_upgrade_levels: PlayerUpgradeLevels,
    pub completed_biomes: Vec<BiomeId>,
    #[serde(default)]
    pub story_completed_chapters: Vec<BiomeId>,
    #[serde(default)]
    pub completed_challenges: Vec<ChallengeId>,
}

impl Default for ProgressionState {
    fn default() -> Self {
        Self {
            gold: 0,
            total_kills: 0,
            highest_wave: 0,
            unlocked_characters: vec![
                CharacterId::JohnHero,
                CharacterId::NinjaShadow,
                CharacterId::SantaClaus,
            ],
            unlocked_weapons: vec![WeaponId::Pistol, WeaponId::Shotgun],
            weapon_levels: default_weapon_levels(),
            player_upgrade_levels: PlayerUpgradeLevels::default(),
            completed_biomes: Vec::new(),
            story_completed_chapters: Vec::new(),
            completed_challenges: Vec::new(),
        }
    }
}

impl ProgressionState {
    pub fn is_character_unlocked(&self, ch: CharacterId) -> bool {
        ch.unlock_cost() == 0 || self.unlocked_characters.contains(&ch)
    }

    pub fn is_biome_unlocked(&self, biome: BiomeId) -> bool {
        let all = BiomeId::all();
        let Some(idx) = all.iter().position(|&b| b == biome) else {
            return false;
        };
        idx == 0 || self.completed_biomes.contains(&all[idx - 1])
    }

    pub fn unlocked_biomes(&self) -> Vec<BiomeId> {
        BiomeId::all()
            .into_iter()
            .filter(|&b| self.is_biome_unlocked(b))
            .collect()
    }

    pub fn highest_unlocked_biome(&self) -> BiomeId {
        self.unlocked_biomes()
            .into_iter()
            .last()
            .unwrap_or(BiomeId::Forest)
    }

    pub fn is_weapon_unlocked(&self, w: WeaponId) -> bool {
        self.unlocked_weapons.contains(&w)
    }

    pub fn weapon_level(&self, w: WeaponId) -> u8 {
        self.weapon_levels.get(w.index()).copied().unwrap_or(1).clamp(1, 5)
    }

    pub fn player_upgrade_level(&self, kind: UpgradeKind) -> u8 {
        let lvl = match kind {
            UpgradeKind::MaxHp => self.player_upgrade_levels.max_hp,
            UpgradeKind::MoveSpeed => self.player_upgrade_levels.move_speed,
            UpgradeKind::Armor => self.player_upgrade_levels.armor,
            UpgradeKind::MagnetRadius => self.player_upgrade_levels.magnet_radius,
        };
        lvl.min(5)
    }

    pub fn bonus_max_hp(&self) -> f32 {
        self.player_upgrade_levels.max_hp.min(5) as f32 * 20.0
    }

    pub fn bonus_move_speed(&self) -> f32 {
        self.player_upgrade_levels.move_speed.min(5) as f32 * 0.45
    }

    pub fn bonus_max_armor(&self) -> f32 {
        self.player_upgrade_levels.armor.min(5) as f32 * 18.0
    }

    pub fn effective_magnet_radius(&self) -> f32 {
        DEFAULT_MAGNET_RADIUS + self.player_upgrade_levels.magnet_radius.min(5) as f32 * 0.9
    }

    pub fn unlock_character(&mut self, ch: CharacterId) -> bool {
        if self.is_character_unlocked(ch) {
            return false;
        }
        let cost = ch.unlock_cost();
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        self.unlocked_characters.push(ch);
        true
    }

    pub fn unlock_weapon(&mut self, w: WeaponId) -> bool {
        if self.is_weapon_unlocked(w) {
            return false;
        }
        let cost = w.unlock_cost();
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        self.unlocked_weapons.push(w);
        true
    }

    pub fn weapon_upgrade_cost(&self, w: WeaponId) -> Option<u32> {
        let lvl = self.weapon_level(w);
        if lvl >= 5 {
            None
        } else {
            Some(120 * (lvl as u32))
        }
    }

    pub fn upgrade_weapon(&mut self, w: WeaponId) -> bool {
        if !self.is_weapon_unlocked(w) {
            return false;
        }
        let Some(cost) = self.weapon_upgrade_cost(w) else {
            return false;
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        let idx = w.index();
        if self.weapon_levels.len() < WeaponId::COUNT {
            self.weapon_levels.resize(WeaponId::COUNT, 1);
        }
        self.weapon_levels[idx] = (self.weapon_levels[idx] + 1).min(5);
        true
    }

    pub fn player_upgrade_cost(&self, kind: UpgradeKind) -> Option<u32> {
        let lvl = self.player_upgrade_level(kind);
        if lvl >= 5 {
            None
        } else {
            Some(100 * (lvl as u32 + 1))
        }
    }

    pub fn upgrade_player_stat(&mut self, kind: UpgradeKind) -> bool {
        let Some(cost) = self.player_upgrade_cost(kind) else {
            return false;
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        let field = match kind {
            UpgradeKind::MaxHp => &mut self.player_upgrade_levels.max_hp,
            UpgradeKind::MoveSpeed => &mut self.player_upgrade_levels.move_speed,
            UpgradeKind::Armor => &mut self.player_upgrade_levels.armor,
            UpgradeKind::MagnetRadius => &mut self.player_upgrade_levels.magnet_radius,
        };
        *field = (*field + 1).min(5);
        true
    }

    pub fn mark_biome_completed(&mut self, biome: BiomeId) {
        if !self.completed_biomes.contains(&biome) {
            self.completed_biomes.push(biome);
        }
    }

    pub fn mark_story_chapter_completed(&mut self, biome: BiomeId) {
        if !self.story_completed_chapters.contains(&biome) {
            self.story_completed_chapters.push(biome);
        }
    }

    pub fn is_story_chapter_unlocked(&self, chapter_idx: usize) -> bool {
        let all = BiomeId::all();
        chapter_idx == 0
            || all
                .get(chapter_idx.saturating_sub(1))
                .is_some_and(|prev| self.story_completed_chapters.contains(prev))
    }

    pub fn next_story_chapter_idx(&self) -> usize {
        let all = BiomeId::all();
        for (i, b) in all.iter().enumerate() {
            if !self.story_completed_chapters.contains(b) {
                return i;
            }
        }
        all.len().saturating_sub(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shop_unlocks_and_upgrades_deduct_gold_and_clamp_levels() {
        let mut prog = ProgressionState::default();
        prog.gold = 2000;

        assert!(prog.unlock_weapon(WeaponId::AssaultRifle));
        assert!(prog.is_weapon_unlocked(WeaponId::AssaultRifle));
        assert!(prog.upgrade_weapon(WeaponId::AssaultRifle));
        assert_eq!(prog.weapon_level(WeaponId::AssaultRifle), 2);

        for _ in 0..10 {
            prog.upgrade_player_stat(UpgradeKind::MaxHp);
        }
        assert_eq!(prog.player_upgrade_level(UpgradeKind::MaxHp), 5);
        assert!((prog.bonus_max_hp() - 100.0).abs() < 1e-4);
    }

    #[test]
    fn stage_progression_unlocks_sequentially_after_clearing_previous_stage() {
        let mut prog = ProgressionState::default();
        let all = BiomeId::all();
        assert!(prog.is_biome_unlocked(all[0]));
        for &locked in &all[1..] {
            assert!(!prog.is_biome_unlocked(locked));
        }
        assert_eq!(prog.highest_unlocked_biome(), all[0]);

        for idx in 0..(all.len() - 1) {
            prog.mark_biome_completed(all[idx]);
            assert!(prog.is_biome_unlocked(all[idx + 1]));
            assert_eq!(prog.highest_unlocked_biome(), all[idx + 1]);
            for &still_locked in &all[(idx + 2)..] {
                assert!(!prog.is_biome_unlocked(still_locked));
            }
        }
        assert_eq!(prog.unlocked_biomes().len(), all.len());
    }

    #[test]
    fn legacy_six_element_weapon_levels_save_migrates_cleanly() {
        let legacy_json = r#"{
            "gold": 420,
            "total_kills": 99,
            "highest_wave": 4,
            "unlocked_characters": ["JohnHero"],
            "unlocked_weapons": ["Pistol", "Shotgun", "Minigun"],
            "weapon_levels": [2, 3, 1, 5, 1, 4]
        }"#;
        let mut parsed: ProgressionState = serde_json::from_str(legacy_json).expect("legacy save loads");
        assert_eq!(parsed.weapon_level(WeaponId::Shotgun), 3);
        assert_eq!(parsed.weapon_level(WeaponId::Chainsaw), 1);
        assert_eq!(parsed.weapon_level(WeaponId::SheepLauncher), 1);
        assert!(parsed.unlock_weapon(WeaponId::SheepLauncher) == false); // 420G < 1100G
        parsed.gold = 2000;
        assert!(parsed.unlock_weapon(WeaponId::SheepLauncher));
        assert!(parsed.upgrade_weapon(WeaponId::SheepLauncher));
        assert_eq!(parsed.weapon_level(WeaponId::SheepLauncher), 2);
    }

    #[test]
    fn legacy_save_without_story_chapters_loads_cleanly() {
        let old_json = r#"{"gold":150,"total_kills":10,"completed_biomes":["Forest"]}"#;
        let mut parsed: ProgressionState = serde_json::from_str(old_json).expect("legacy story save loads");
        assert!(parsed.story_completed_chapters.is_empty());
        assert!(parsed.is_story_chapter_unlocked(0));
        assert!(!parsed.is_story_chapter_unlocked(1));
        parsed.mark_story_chapter_completed(BiomeId::Forest);
        assert!(parsed.is_story_chapter_unlocked(1));
        assert_eq!(parsed.next_story_chapter_idx(), 1);
    }
}
