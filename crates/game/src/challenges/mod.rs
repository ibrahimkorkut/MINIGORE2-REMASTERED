//! Challenge objectives encouraging varied builds, weapons, and boss encounters.

use crate::i18n::{tr_fmt, tr_raw};
use crate::tr_mark;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChallengeId {
    HordeSlayer100,
    Untouchable45s,
    WeaponEvolutionist,
    ShotgunSurgeon40,
    BossVanquisher,
    LootHoarder60,
}

impl ChallengeId {
    pub const fn all() -> [ChallengeId; 6] {
        [
            ChallengeId::HordeSlayer100,
            ChallengeId::Untouchable45s,
            ChallengeId::WeaponEvolutionist,
            ChallengeId::ShotgunSurgeon40,
            ChallengeId::BossVanquisher,
            ChallengeId::LootHoarder60,
        ]
    }

    pub const fn title(self) -> &'static str {
        match self {
            ChallengeId::HordeSlayer100 => tr_mark!("Horde Slayer"),
            ChallengeId::Untouchable45s => tr_mark!("Untouchable Footwork"),
            ChallengeId::WeaponEvolutionist => tr_mark!("Apex Engineer"),
            ChallengeId::ShotgunSurgeon40 => tr_mark!("Buckshot Virtuoso"),
            ChallengeId::BossVanquisher => tr_mark!("Giant Killer"),
            ChallengeId::LootHoarder60 => tr_mark!("Relic Scavenger"),
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            ChallengeId::HordeSlayer100 => tr_mark!("Eliminate 100 enemies in a single run."),
            ChallengeId::Untouchable45s => tr_mark!("Survive 45 consecutive seconds without taking damage."),
            ChallengeId::WeaponEvolutionist => tr_mark!("Evolve any weapon during a run."),
            ChallengeId::ShotgunSurgeon40 => tr_mark!("Score 40 kills with the Pump Shotgun / Hellfire Flak."),
            ChallengeId::BossVanquisher => tr_mark!("Defeat a stage boss in Campaign or Endless."),
            ChallengeId::LootHoarder60 => tr_mark!("Collect 60 coins, XP gems, or crates in one run."),
        }
    }

    pub const fn reward_gold(self) -> u32 {
        match self {
            ChallengeId::HordeSlayer100 => 150,
            ChallengeId::Untouchable45s => 200,
            ChallengeId::WeaponEvolutionist => 250,
            ChallengeId::ShotgunSurgeon40 => 175,
            ChallengeId::BossVanquisher => 225,
            ChallengeId::LootHoarder60 => 150,
        }
    }
}

/// Per-run challenge progress tracker and toast queue.
#[derive(Debug, Clone, Default)]
pub struct RunChallengeTracker {
    pub run_kills: u32,
    pub no_damage_secs: f32,
    pub max_no_damage_secs: f32,
    pub evolved_count: u32,
    pub shotgun_kills: u32,
    pub bosses_slain: u32,
    pub pickups_collected: u32,
    pub recent_toast: Option<(String, f32)>,
}

impl RunChallengeTracker {
    pub fn tick(&mut self, dt: f32) {
        self.no_damage_secs += dt;
        if self.no_damage_secs > self.max_no_damage_secs {
            self.max_no_damage_secs = self.no_damage_secs;
        }
        if let Some((_, timer)) = &mut self.recent_toast {
            *timer -= dt;
            if *timer <= 0.0 {
                self.recent_toast = None;
            }
        }
    }

    pub fn on_damage_taken(&mut self) {
        self.no_damage_secs = 0.0;
    }

    pub fn is_satisfied(&self, id: ChallengeId) -> bool {
        match id {
            ChallengeId::HordeSlayer100 => self.run_kills >= 100,
            ChallengeId::Untouchable45s => self.max_no_damage_secs >= 45.0,
            ChallengeId::WeaponEvolutionist => self.evolved_count >= 1,
            ChallengeId::ShotgunSurgeon40 => self.shotgun_kills >= 40,
            ChallengeId::BossVanquisher => self.bosses_slain >= 1,
            ChallengeId::LootHoarder60 => self.pickups_collected >= 60,
        }
    }

    pub fn evaluate(&mut self, completed: &mut Vec<ChallengeId>) -> u32 {
        let mut gold = 0u32;
        for ch in ChallengeId::all() {
            if !completed.contains(&ch) && self.is_satisfied(ch) {
                completed.push(ch);
                let reward = ch.reward_gold();
                gold += reward;
                let localized_title = tr_raw(ch.title()).to_uppercase();
                self.recent_toast = Some((
                    tr_fmt("CHALLENGE COMPLETE: {} (+{}G)", &[&localized_title, &reward]),
                    4.0,
                ));
            }
        }
        gold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenges_complete_once_and_award_bonus_gold() {
        let mut tracker = RunChallengeTracker::default();
        let mut completed = Vec::new();
        tracker.run_kills = 100;
        let first_gold = tracker.evaluate(&mut completed);
        assert_eq!(first_gold, ChallengeId::HordeSlayer100.reward_gold());
        assert!(completed.contains(&ChallengeId::HordeSlayer100));
        assert!(tracker.recent_toast.is_some());

        let second_gold = tracker.evaluate(&mut completed);
        assert_eq!(second_gold, 0);
    }
}
