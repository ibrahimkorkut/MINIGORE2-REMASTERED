# MINIGORE 2: ZOMBIES REMASTERED — V2.2 (Dead Hero Ground Collapse & Game Over Framing)

A focused gameplay & visual polish update ensuring that when the player dies and the **GAME OVER** screen appears, the fallen hero collapses naturally onto the ground in a pool of blood with their dropped weapon beside them instead of remaining frozen upright behind the summary card.

## What's New in V2.2

- **Corpse Ground Collapse & Death Animation Playback (`crates/game/src/player/mod.rs`, `crates/game/src/app.rs`)**:
  - Added `PlayerState::death_elapsed`, `DEATH_FALL_DURATION_SECS`, `is_dead()`, `death_fall_progress()`, and `tick_dead()` to drive a smooth eased collapse onto the arena floor.
  - Added `compute_hero_render_transform()` combining the sanitized `"Death"` skeletal clip with a `-0.68 rad` backward ground tilt and `0.18` vertical clearance so all chibi heroes rest cleanly on their back without clipping into the floor or flipping upside down.
  - Kept `tick_game_over()`, `update_animations()`, and `vfx.update()` advancing while on `GameScreen::GameOver`, and rendered the player's equipped weapon settling onto the ground beside the fallen body.
  - Kept dead remote co-op teammates rendered lying on the ground instead of vanishing.
- **Game Over Presentation & Camera Framing (`crates/game/src/simulation.rs`, `crates/game/src/app.rs`, `crates/game/src/main.rs`)**:
  - Spawned a blood burst and multi-decal blood pool beneath the fallen hero on team wipe, cleared frozen mid-air projectiles, and finalized downed co-op states cleanly.
  - Smoothly panned and zoomed the Game Over camera (`death_focus` offset) so the fallen hero, blood pool, and dropped weapon remain clearly visible to the left of the centered `GAME OVER` card.
  - Added `--screen gameover` CLI smoke-test support and `GameSimulation::setup_gameover_showcase()`.

## Screenshots (Live AMD Radeon RX 5700 · Vulkan)

| John Gore Fallen on Ground (`83 FPS`) | Battle Santa Fallen in Graveyard (`78 FPS`) |
|---|---|
| ![Game Over Dead John Gore V2.2](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.2/documentation/v22_gameover_dead_hero.png) | ![Game Over Dead Battle Santa V2.2](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.2/documentation/v22_gameover_dead_santa.png) |

## Verified Checks (2026-12-17)
- `cargo test --release -p game -- --test-threads=1`: **53 unit tests + 2 integration tests passed** (`0` failures), including new tests for `PlayerState` death collapse (`fatal_damage_sets_dead_state_and_ticks_fall_progress`), Game Over simulation cleanup (`solo_fatal_damage_enters_gameover_clears_projectiles_and_collapses_hero`), dead render transform (`dead_hero_render_transform_tilts_flat_onto_ground`), and Game Over animation ticking (`gameover_screen_ticks_death_collapse_and_death_animation`).
- `builds\win64\minigore2_remastered.exe --validate-assets`: **155/155** LOD0, **93/93** LOD1, **837** animation clips, **94/94** PNGs, **19/19** WAVs, **120/120** OGGs, **25/25** dialogue voices, and **21/21** `.mgcv` cinematics verified.
- Live **AMD Radeon RX 5700 (Vulkan)** Game Over screenshots verified (`v22_gameover_dead_hero.png`, `v22_gameover_dead_santa.png`).
