# MINIGORE 2: REMASTERED — V2.5

**Readable Moonlit Rainy Main Menu & Lightning-Gated Monster Silhouettes**

## What Changed

- **Readable Moonlit Rain Atmosphere (Calm State)**:
  - Decoupled Main Menu night lighting from hiding background monsters (`crates/game/src/app.rs`), replacing V2.4's crushed near-black darkness with an atmospheric moonlit indigo palette (`sky_color = [0.045, 0.082, 0.175]`, `fog_color = [0.035, 0.065, 0.145]`, `fog_density = 0.016`).
  - Added a balanced warm foreground key light (`[1.0, 0.68, 0.34]`) and cool moonlit side fill (`[0.48, 0.72, 1.0]`) so John Gore, wet ground puddles, barrels, fences, bushes, and pine trees stay clearly readable in the rain.
- **Lightning-Gated Monster Silhouettes**:
  - Gated the 7 lurking 3D monster silhouettes (`FrankensteinMonstrosity`, `LumberjackTitan`, `GrimReaper`, `ZombieMoose`, `Giant`, `PorkGuard`, `BunnyBeast`) strictly on active lightning (`MenuStormState::shows_silhouettes()` when `flash > 0.04`).
  - During calm rainy moonlight the treeline looks empty; when lightning strikes with a rear electric backlight, all 7 silhouettes sharply emerge across the horizon before vanishing back into the storm.
- **Clean Foreground Rain & Overlays**:
  - Constrained 3D storm rain streaks (`crates/game/src/vfx/mod.rs`) behind the hero (`offset_z: -14.0..-1.2`, thinner `0.011` width, restrained `hit_flash`) so thick white streaks never cross John Gore's face near the camera lens.
  - Tuned 2D screen rain and sky flash alpha (`crates/game/src/ui/mod.rs`) for crisp contrast during both calm night and lightning strikes.

## Screenshots

### Calm Moonlit Night & Rain
![Main Menu Moonlit Rain](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.5/documentation/v25_main_menu_moonlit_rain.png)

### Lightning Flash Revealing Monster Silhouettes
![Main Menu Lightning Silhouettes](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.5/documentation/v25_main_menu_lightning_silhouettes.png)

## Verification

- `cargo test --release -- --test-threads=1` — **106 passed, 0 failed** (including `menu_storm_lightning_triggers_double_flicker_and_decays_to_zero` with silhouette gating assertions).
- `cargo build --release` + `minigore2_remastered.exe --validate-assets` — **155/155 LOD0**, **93/93 LOD1**, **837 clips**, **94 textures**, **19 WAV + 120 OGG**, **25 voices**, **21 cinematics** verified.
- Live Vulkan smoke screenshots on **AMD Radeon RX 5700** (`83 FPS` calm / `72 FPS` lightning).
