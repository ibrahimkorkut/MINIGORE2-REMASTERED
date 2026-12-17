# MINIGORE 2: ZOMBIES REMASTERED — V2.3 (Red `!` Story Cutscene Trigger Zones)

Replaced abrupt Story Mode cutscene interruptions with glowing **Red `!` Trigger Zones** (`CutsceneTriggerZone`) inside the arena so players enter Story Intro, Boss Encounter, and Chapter Finale cutscenes intentionally on their own terms.

## What's New in V2.3

- **Intentional Red `!` Cutscene Trigger Zones (`crates/game/src/story/mod.rs`, `crates/game/src/simulation.rs`)**:
  - Added `CutsceneTriggerZone` (`DEFAULT_RADIUS = 2.3m`) for all three Story Mode beats (`StoryBeat::Intro`, `StoryBeat::BossIntro`, `StoryBeat::Victory`).
  - `start_story_chapter()`, Boss wave spawning, and Boss defeat now place a red trigger zone safely away from the player (`>= 5.8m` for boss/finale zones, `>= 4.5m` for intro) instead of abruptly hijacking gameplay.
  - Walking into the zone triggers the cutscene cleanly: `BossIntro` spawns the deferred boss at a safe distance (`>= 6.5m`) before starting dialogue, `Victory` marks chapter completion and launches the finale, and `WaveDirector` pauses new wave spawns while a trigger zone awaits entry.
  - Campaign and Endless modes remain completely unchanged.
- **4-Layer Visual Readability (`crates/game/src/vfx/mod.rs`, `crates/game/src/app.rs`, `crates/game/src/ui/mod.rs`, `crates/engine_renderer/src/camera.rs`)**:
  - **3D Arena Beacon & Rings**: Added dedicated crimson emissive procedural meshes (`MESH_VFX_RED_RING`, `MESH_VFX_RED_CUBE`) with `hit_flash = 0.0` (avoiding white bloom washout) to render 3 rotating crimson rings, a bobbing/spinning 3D `!`, and a pulsing crimson `PointLightGpu`.
  - **World-to-Screen `!` Marker & Off-Screen Edge Pointer**: Added `TopDownCamera::world_to_screen()` with DPI-aware (`pixels_per_point`) projection to draw a floating `!` badge + label over the zone, or a clamped screen-edge directional arrow when off-screen.
  - **HUD Alert & Tactical Radar**: Added a top-center `! ... · ENTER RED ZONE (Xm)` objective pill and a pulsing crimson `!` icon on the top-right radar minimap.
  - Added `--screen story_zone` CLI showcase support (`crates/game/src/main.rs`, `GameSimulation::setup_story_zone_showcase()`).

## Screenshots (Live AMD Radeon RX 5700 · Vulkan)

| Boss Encounter Red `!` Zone — Graveyard (`85 FPS`) | Story Intro Red `!` Zone — Whispering Forest (`89 FPS`) |
|---|---|
| ![Boss Encounter Red Zone V2.3](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.3/documentation/v23_story_zone_boss.png) | ![Story Intro Red Zone V2.3](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.3/documentation/v23_story_zone_intro.png) |

## Verified Checks (2026-12-17)
- `cargo test --release -- --test-threads=1`: **All 104 workspace tests passed** (`48` engine tests + `54` game unit tests + `2` integration tests, `0` failures), including `world_to_screen_projects_target_to_viewport_center`, `story_boss_defeat_spawns_victory_zone_instead_of_abrupt_cutscene`, and updated Story Mode zone tests.
- `builds\win64\minigore2_remastered.exe --validate-assets`: **155/155** LOD0, **93/93** LOD1, **837** animation clips, **94/94** PNGs, **19/19** WAVs, **120/120** OGGs, **25/25** dialogue voices, and **21/21** `.mgcv` cinematics verified.
- Live **AMD Radeon RX 5700 (Vulkan)** screenshots verified (`v23_story_zone_boss.png`, `v23_story_zone_intro.png`).
