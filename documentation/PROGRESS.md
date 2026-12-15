# Project Progress — Minigore 2: Zombies Remastered

**Date**: 2026-12-13  
**Status**: Complete, Visually Remastered, Verified, and Packaged (`builds/win64/minigore2_remastered.exe`)

## Completed & Verified Metrics
| Check / Metric | Command | Verified Result |
|---|---|---|
| Rust Toolchain | `rustc --version` / `cargo --version` | `rustc 1.100.1`, `cargo 1.100.1` (`x86_64-pc-windows-gnu`, `link-self-contained=yes`) |
| Unity Asset Import (`Junk-Archive/Minigore-2-Remastered`) | `blender.exe --background --python blender/scripts/import_unity_assets.py` | `41` authentic assets imported & rigged (`54` GLBs, `17.7s`), `10` synced Unity terrain/prop textures (`1:1` arena UVs) |
| Unity OGG -> WAV Audio | `python tools/import_unity_audio.py` | `19/19` authentic `44.1 kHz` 16-bit stereo WAVs (`ffmpeg`) |
| GLB Binary Validator | `python tools/mesh_validator.py` | `54/54` passed, `0` failed (`ASSET_VALIDATION_REPORT.json`) |
| Stylized Textures & Audio | `python tools/stylized_textures.py` / `import_unity_audio.py` | `67` PNG textures (incl. authentic `vfx_blood_splat`, `vfx_muzzle_flash`, `vfx_glow_green`, foliage), `19` 44.1 kHz 16-bit WAVs |
| Workspace Test Suite | `cargo test --workspace` | `68/68` passed (`40` engine + `26` game unit + `2` integration, incl. high-FPS reload latch) |
| Release Asset Check | `minigore2_remastered.exe --validate-assets` | `41/41` LOD0, `13/13` LOD1, `117` animation clips, `67/67` PNGs, `19/19` WAVs |
| 250-Zombie Swarm Benchmark | `minigore2_remastered.exe --benchmark-swarm 250` | `avg_tick_ms=0.0712`, `max_tick_ms=0.1945`, `projected_fps=14049.8` |
| Live Combat GPU Smoke Test | `minigore2_remastered.exe --smoke-test-frames 12 --screen combat --biome forest --screenshot documentation/ingame_combat.png` | `AMD Radeon RX 5700` (`Vulkan`), `12/12` frames, `75` draw calls, `13,480` tris, `47 FPS` (cold frame window) |
| Live Night Combat GPU Smoke | `minigore2_remastered.exe --smoke-test-frames 12 --screen combat --biome dark_forest --screenshot documentation/ingame_night_combat.png` | `AMD Radeon RX 5700` (`Vulkan`), `12/12` frames, `73.3 FPS` (`104 FPS` badge), `96` draw calls, `11,922` tris |
| Live Menu Diorama GPU Smoke | `minigore2_remastered.exe --smoke-test-frames 12 --screen menu --screenshot documentation/ingame_menu.png` | `AMD Radeon RX 5700` (`Vulkan`), `12/12` frames, `57.1 FPS`, `42` draw calls, `13,918` tris |
| Live Weapons Menu GPU Smoke | `minigore2_remastered.exe --smoke-test-frames 12 --screen weapons --screenshot documentation/ingame_weapons.png` | `AMD Radeon RX 5700` (`Vulkan`), `12/12` frames, `74.0 FPS`, `39` draw calls, `10,078` tris |
| Arcade UI & Weapons Menu Fix | `crates/game/src/ui/mod.rs` + `assets/fonts/` | Fixed 3x2 `Starting Weapon` card clipping (`ui.columns(3)` + `ui.vertical`), added `--screen` smoke flag |
| Packaged Win64 Build | `builds\win64\minigore2_remastered.exe --validate-assets` | Exit `0`, `51/51` LOD0, `23/23` LOD1, `207` animation clips, `67/67` PNGs, `19/19` WAVs verified inside `builds/win64/assets/` |
| P2P Online Co-op & Endless Mode (`engine_net` + `game`) | `cargo test --release --workspace` & `cargo test --release -p engine_renderer -- --test-threads=1` | `74/74` passed (`engine_animation` 3, `engine_assets` 5, `engine_audio` 3, `engine_core` 10, `engine_ecs` 2, `engine_net` 3 `iroh 1.7` P2P + Room Codes, `engine_physics` 3, `engine_renderer` 11, `engine_scene` 3, `game` 29 unit incl. Co-op Downed/Revive & Endless, `game` 2 integration) |
| Live Menu & Online Co-op Lobby GPU Smoke | `--smoke-test-frames 20 --menu` & `--screen online` | `AMD Radeon RX 5700` (`Vulkan`), `documentation/ingame_menu.png` (`71.6 FPS`, `42` draw calls, `13,918` tris) & `documentation/ingame_online_lobby.png` (`98.6 FPS`, `42` draw calls, `13,918` tris) |
| 3D UI Thumbnails & Sequential Stages | `blender/scripts/render_ui_thumbs.py` + `tools/render_stage_thumbs.py` + `cargo test --release -p game -- --test-threads=1` | `20` UI thumbnails (`3` heroes, `6` weapons, `4` passives in Blender 5.2 EEVEE; `7` stages via Vulkan), Stage 1->7 sequential unlock (`30` game unit + `2` integration passed), live screenshots `ingame_heroes/weapons/stages/shop.png` verified on RX 5700 |
| **V1.1 Roguelike Progression, Challenges & Boss Telegraphs** | `cargo test --release -p game -- --test-threads=1` & Vulkan `--smoke-test-frames 16` | `35` game unit + `2` integration passed (`0` failed); `weapons.json`, `XpGem` loot, `GameScreen::LevelUp` 3-card modal & 6 evolutions, `GameScreen::Challenges`, boss telegraph ground rings; verified `ingame_levelup.png` (`81.9 FPS`), `ingame_challenges.png`, `ingame_combat.png` (`98.7 FPS`), `ingame_menu.png` (`94.4 FPS`) on `AMD Radeon RX 5700` |
| **V1.2 Clay Diorama Maps & Hybrid RTX Graphics Engine** | `cargo test --release -- --test-threads=1`, `mesh_validator.py`, Vulkan `--graphics-preset rtx` | All 7 biome maps rebuilt in Blender 5.2 (`6,948`–`13,684` tris, `74/74` GLB passed); Colab T4 PBR sets (`Albedo`/`Normal`/`ORM`, `93/93` PNGs); `wgpu 22` MRT G-Buffer, Planar Mirror Reflections, Ray-Marched SSR + SSGI + SSAO, 4K Vogel-disk shadows, Tilt-Shift DoF, 16x Anisotropy, tabbed `GRAPHICS & RTX` Settings (`LOW`..`RTX ULTRA`); full workspace test suite passed (`0` failed); live RX 5700 Vulkan screenshots `v12_dark_forest_rtx.png`, `v12_forest_rtx.png`, `v12_snow_rtx.png`, `v12_settings_rtx.png` verified |
