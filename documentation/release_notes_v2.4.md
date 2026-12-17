# MINIGORE 2: ZOMBIES REMASTERED — V2.4 (Stormy Rainy Night Main Menu & Lightning-Revealed Monster Silhouettes)

Transformed the Main Menu 3D diorama into an atmospheric **stormy rainy night** where periodic thunder-synced **lightning strikes** illuminate the sky and expose lurking 3D zombie and boss silhouettes behind John Gore.

## What's New in V2.4

- **Dynamic Thunderstorm Night Diorama (`crates/game/src/app.rs`, `crates/game/src/main.rs`)**:
  - Added `MenuStormState` driving realistic double-flicker lightning strikes every `~2.2–5.0s`, triggering `sfx_thunder` audio on each bolt and smoothly decaying back to dark midnight fog.
  - Overrode `MainMenu` lighting with deep midnight blue-black sky/fog (`fog_density = 0.056`), transitioning on lightning strikes to electric blue-white sky (`sky_color = [0.72, 0.86, 1.0]`, `fog_color = [0.54, 0.70, 0.98]`), rear horizon backlighting, and a focused short-range foreground hero fill light so John Gore stays readable while the treeline stays shrouded in darkness between flashes.
  - Placed **7 lurking 3D monster silhouettes** (`FrankensteinMonstrosity`, `LumberjackTitan`, `GrimReaper`, `ZombieMoose`, `Giant`, `PorkGuard`, `BunnyBeast`) in a swaying semicircle behind the hero (`[0.025, 0.030, 0.042, 1.0]` silhouette tint) that hide in the night and snap into sharp horror silhouettes whenever lightning cracks.
  - Added `--smoke-menu-lightning` CLI smoke flag for deterministic lightning capture.
- **3D + 2D Heavy Storm Rain & Branching Sky Lightning Bolt (`crates/game/src/vfx/mod.rs`, `crates/game/src/ui/mod.rs`)**:
  - Added `VfxSystem::update_menu_storm()` emitting `120` pure diagonal 3D rain streaks (without fireflies) that catch the lightning flash.
  - Updated `draw_main_menu()` to render `115` slanted storm rain streaks, an electric sky wash, and a multi-pass branching jagged lightning bolt in the upper-right sky behind the left tactical menu scrim.

## Screenshots (Live AMD Radeon RX 5700 · Vulkan)

| Stormy Rainy Night — Calm Darkness (`87 FPS`) | Lightning Strike — Monster Silhouettes Revealed (`90 FPS`) |
|---|---|
| ![Main Menu Storm Night V2.4](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.4/documentation/v24_main_menu_storm_night.png) | ![Main Menu Storm Lightning V2.4](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.4/documentation/v24_main_menu_storm_lightning.png) |

## Verified Checks (2026-12-17)
- `cargo test --release -- --test-threads=1`: **All 106 workspace tests passed** (`48` engine tests + `56` game unit tests + `2` integration tests, `0` failures), including `menu_storm_populates_diagonal_rain_streaks` and `menu_storm_lightning_triggers_double_flicker_and_decays_to_zero`.
- `builds\win64\minigore2_remastered.exe --validate-assets`: **155/155** LOD0, **93/93** LOD1, **837** animation clips, **94/94** PNGs, **19/19** WAVs, **120/120** OGGs, **25/25** dialogue voices, and **21/21** `.mgcv` cinematics verified.
- Live **AMD Radeon RX 5700 (Vulkan)** screenshots verified (`v24_main_menu_storm_night.png`, `v24_main_menu_storm_lightning.png`).
