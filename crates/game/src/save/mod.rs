//! Safe JSON persistence for `ProgressionState` with graceful fallback on missing/corrupt files.

use crate::progression::ProgressionState;
use std::fs;
use std::path::Path;
use tracing::warn;

/// Saves `state` to `path` as pretty JSON, creating parent directories if necessary.
pub fn save_profile(path: &Path, state: &ProgressionState) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(state)?;
    fs::write(path, json)?;
    Ok(())
}

/// Loads `ProgressionState` from `path`, returning `ProgressionState::default()` if the file
/// is missing or contains invalid JSON.
pub fn load_profile(path: &Path) -> ProgressionState {
    match fs::read_to_string(path) {
        Ok(contents) => match serde_json::from_str::<ProgressionState>(&contents) {
            Ok(state) => state,
            Err(err) => {
                warn!("Corrupt profile at {}: {}; falling back to defaults", path.display(), err);
                ProgressionState::default()
            }
        },
        Err(_) => ProgressionState::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CharacterId, WeaponId};
    use engine_scene::BiomeId;

    #[test]
    fn json_save_and_load_round_trip_and_corrupt_fallback() {
        let dir = std::env::temp_dir().join("minigore2_save_test");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("profile_test.json");
        let corrupt_path = dir.join("profile_corrupt.json");

        let mut state = ProgressionState::default();
        state.gold = 1234;
        state.total_kills = 567;
        state.highest_wave = 9;
        state.unlocked_characters.push(CharacterId::JennyHunter);
        state.unlocked_weapons.push(WeaponId::Minigun);
        state.weapon_levels[WeaponId::Minigun.index()] = 4;
        state.player_upgrade_levels.max_hp = 3;
        state.completed_biomes.push(BiomeId::Forest);

        save_profile(&path, &state).expect("save_profile should succeed");
        let loaded = load_profile(&path);
        assert_eq!(loaded, state);

        fs::write(&corrupt_path, "{ not valid json !!!").unwrap();
        let fallback = load_profile(&corrupt_path);
        assert_eq!(fallback, ProgressionState::default());

        let missing = load_profile(&dir.join("does_not_exist.json"));
        assert_eq!(missing, ProgressionState::default());

        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(&corrupt_path);
        let _ = fs::remove_dir(&dir);
    }
}
