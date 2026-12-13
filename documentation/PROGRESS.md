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
| Stylized Textures & Audio | `python tools/stylized_textures.py` / `import_unity_audio.py` | `61` PNG textures, `3` VFX sprites, `19` 44.1 kHz 16-bit WAVs |
| Workspace Test Suite | `cargo test --workspace` | `66/66` passed (`40` engine + `24` game unit + `2` integration) |
| Release Asset Check | `minigore2_remastered.exe --validate-assets` | `41/41` LOD0, `13/13` LOD1, `117` animation clips, `61/61` PNGs, `19/19` WAVs |
| 250-Zombie Swarm Benchmark | `minigore2_remastered.exe --benchmark-swarm 250` | `avg_tick_ms=0.0712`, `max_tick_ms=0.1945`, `projected_fps=14049.8` |
| Live Combat GPU Smoke Test | `minigore2_remastered.exe --smoke-test-frames 12 --screen combat --screenshot documentation/ingame_combat.png` | `AMD Radeon RX 5700` (`Vulkan`), `12/12` frames, `75.8 FPS`, `57` draw calls, `8,038` tris |
| Live Menu Diorama GPU Smoke | `minigore2_remastered.exe --smoke-test-frames 12 --screen menu --screenshot documentation/ingame_menu.png` | `AMD Radeon RX 5700` (`Vulkan`), `12/12` frames, `72.2 FPS`, `39` draw calls, `10,078` tris |
| Live Weapons Menu GPU Smoke | `minigore2_remastered.exe --smoke-test-frames 12 --screen weapons --screenshot documentation/ingame_weapons.png` | `AMD Radeon RX 5700` (`Vulkan`), `12/12` frames, `74.0 FPS`, `39` draw calls, `10,078` tris |
| Arcade UI & Weapons Menu Fix | `crates/game/src/ui/mod.rs` + `assets/fonts/` | Fixed 3x2 `Starting Weapon` card clipping (`ui.columns(3)` + `ui.vertical`), added `--screen` smoke flag |
| Packaged Win64 Build | `builds\win64\minigore2_remastered.exe --validate-assets` | Exit `0`, all assets verified inside `builds/win64/assets/` |
