//! Per-biome mission objectives, wave/kill tracking, and VictoryChest completion flow.

use crate::i18n::{tr, tr_fmt};
use crate::types::GameMode;
use engine_scene::{biome_config, BiomeId};

/// Current lifecycle phase of an active biome mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionStatus {
    InProgress,
    BossSpawned,
    ChestSpawned,
    Completed,
    Failed,
}

/// Active run objective and scoreboard state.
#[derive(Debug, Clone)]
pub struct MissionState {
    pub mode: GameMode,
    pub biome: BiomeId,
    pub target_kills: u32,
    pub current_kills: u32,
    pub target_waves: u32,
    pub current_wave: u32,
    pub boss_defeated: bool,
    pub chest_spawned: bool,
    pub status: MissionStatus,
    pub elapsed_seconds: f32,
    pub score: u64,
    pub gold_earned: u32,
}

impl MissionState {
    pub fn for_biome(biome: BiomeId) -> Self {
        Self::for_biome_and_mode(biome, GameMode::Campaign)
    }

    pub fn for_biome_and_mode(biome: BiomeId, mode: GameMode) -> Self {
        let cfg = biome_config(biome);
        Self {
            mode,
            biome,
            target_kills: cfg.mission_target_kills,
            current_kills: 0,
            target_waves: cfg.mission_waves,
            current_wave: 1,
            boss_defeated: false,
            chest_spawned: false,
            status: MissionStatus::InProgress,
            elapsed_seconds: 0.0,
            score: 0,
            gold_earned: 0,
        }
    }

    pub fn objective_text(&self) -> String {
        match self.status {
            MissionStatus::InProgress => {
                if self.mode == GameMode::Endless {
                    tr_fmt("Endless Wave {} ({} Kills)", &[&self.current_wave, &self.current_kills])
                } else {
                    tr_fmt(
                        "Survive Wave {}/{} ({}/{} Kills)",
                        &[
                            &self.current_wave.min(self.target_waves),
                            &self.target_waves,
                            &self.current_kills,
                            &self.target_kills,
                        ],
                    )
                }
            }
            MissionStatus::BossSpawned => {
                if self.mode == GameMode::Endless {
                    tr_fmt("Wave {} Boss! ({} Kills)", &[&self.current_wave, &self.current_kills])
                } else {
                    tr("Defeat the Biome Boss!").to_string()
                }
            }
            MissionStatus::ChestSpawned => tr("Collect the Victory Chest!").to_string(),
            MissionStatus::Completed => tr("Mission Complete!").to_string(),
            MissionStatus::Failed => tr("Hero Fallen").to_string(),
        }
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.mode == GameMode::Endless {
            return ((self.current_kills % 50) as f32 / 50.0).clamp(0.05, 1.0);
        }
        let wave_part = (self.current_wave as f32 / self.target_waves.max(1) as f32).min(1.0);
        let kill_part = (self.current_kills as f32 / self.target_kills.max(1) as f32).min(1.0);
        ((wave_part + kill_part) * 0.5).clamp(0.0, 1.0)
    }

    pub fn on_boss_spawned(&mut self) {
        if self.status == MissionStatus::InProgress {
            self.status = MissionStatus::BossSpawned;
        }
    }

    /// Marks the biome boss defeated; returns `true` if the VictoryChest should spawn now.
    pub fn on_boss_defeated(&mut self) -> bool {
        self.boss_defeated = true;
        if self.mode == GameMode::Endless {
            if self.status == MissionStatus::BossSpawned {
                self.status = MissionStatus::InProgress;
            }
            return false;
        }
        if !self.chest_spawned && self.status != MissionStatus::Failed {
            self.chest_spawned = true;
            self.status = MissionStatus::ChestSpawned;
            true
        } else {
            false
        }
    }

    pub fn on_victory_chest_collected(&mut self) {
        if self.status != MissionStatus::Failed {
            self.status = MissionStatus::Completed;
        }
    }

    pub fn on_player_died(&mut self) {
        self.status = MissionStatus::Failed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mission_transitions_from_boss_to_victory_chest_to_completed() {
        let mut mission = MissionState::for_biome(BiomeId::Forest);
        assert_eq!(mission.status, MissionStatus::InProgress);

        mission.on_boss_spawned();
        assert_eq!(mission.status, MissionStatus::BossSpawned);

        assert!(mission.on_boss_defeated());
        assert_eq!(mission.status, MissionStatus::ChestSpawned);
        assert!(mission.chest_spawned);

        mission.on_victory_chest_collected();
        assert_eq!(mission.status, MissionStatus::Completed);
    }
}
