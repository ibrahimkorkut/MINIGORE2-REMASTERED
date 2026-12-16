# MINIGORE 2: ZOMBIES REMASTERED — V1.9 (Clean Blender Character Rigs & Top-Down Story Camera Restore)

Hotfix & visual upgrade on top of V1.8 addressing broken/folded character animations in Blender Cycles cutscenes and restoring the classic top-down gameplay camera when exiting Story Mode cutscenes.

## What's Fixed in V1.9

- **Clean Single-Clip Character Animation in All 21 Blender Cycles Cutscenes (`blender/scripts/build_v18_cinematics.py`)**:
  - **Root Cause Fixed**: `bpy.ops.import_scene.gltf` imported all 9 character NLA tracks (`Idle`, `Walk`, `Attack`, `Death`, `Hit`, etc.) active and unmuted simultaneously, stacking `Death`/`Hit` tracks on top of active poses and folding characters (e.g., *Lumberjack Titan*, *Wormwolf*, bosses, heroes) in half.
  - Updated `place_glb()` to remove all imported `nla_tracks`, clear active actions, and reset all `pose.bones` transforms BEFORE world-bounds grounding (`mesh_world_bounds`) and binding strictly the single target animation clip cleanly onto one NLA track.
  - Re-staged all 21 cutscene cameras (`ch01..ch07` × `intro`, `boss`, `victory`) to **elevated 3/4 wide diorama framing** (`z = 4.4..5.2`, `y = -10.1..-11.6`, heroes cleanly framed left facing bosses right) instead of low over-the-shoulder closeups.
  - Re-rendered all 21 CinemaScope (`1024×384`, 24 fps) `.mgcv` streams on **Colab NVIDIA Tesla T4** (`GPU:OPTIX` + GPU-accelerated `OpenImageDenoise` + `AgX` + `Motion Blur` + `Fog Glow`, `83.76 MB` total across `assets/cinematics/*.mgcv`).
- **Story Mode Gameplay Camera Restore (`crates/game/src/app.rs`)**:
  - Added `MinigoreApp::restore_gameplay_camera()` (`target = player.pos`, `distance = 11.2`, `pitch_deg = 42.0`, `yaw_deg = 0.0`, `trauma = 0.0`) invoked on `CutsceneNext`/`CutsceneSkip`, `Space`/`Enter`/`Escape` exits, and every transition from `GameScreen::Cutscene` back to `GameScreen::Playing` so Story Mode gameplay immediately snaps back to the classic top-down view instead of keeping the low-angle cutscene camera.
  - Covered by new unit test `story_mode_cutscene_exit_restores_top_down_gameplay_camera`.

## Screenshots (Live AMD Radeon RX 5700 · Vulkan)

| Ch.1 Boss — Upright Lumberjack Titan & Elevated 3/4 Framing (`63 FPS` HUD) | Ch.2 Boss — Clean Wormwolf on Summon Pentagram (`69 FPS` HUD) |
|---|---|
| ![Ch.1 Boss Clean Rig V1.9](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.9/documentation/v19_cutscene_ch1_boss.png) | ![Ch.2 Boss Clean Rig V1.9](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.9/documentation/v19_cutscene_ch2_boss.png) |

| Ch.7 Finale — Jenny Rescue Overhead Framing (`73 FPS` HUD) |
|---|
| ![Ch.7 Victory Elevated Framing V1.9](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.9/documentation/v19_cutscene_ch7_victory.png) |

## Verified Checks (2026-12-17)
- `cargo test --release --workspace -- --test-threads=1`: **10 workspace crates (`45` game unit + `2` integration + `44` engine tests = `91` total) passed** (`0` failures)
- `minigore2_remastered.exe --validate-assets` (root & `builds/win64/`): **155/155** LOD0, **93/93** LOD1, **837** animation clips, **94/94** PNGs, **19/19** WAVs, **95/95** OGGs, and **21/21** `.mgcv` cinematics (`83.76 MB`) passed
- Live **AMD Radeon RX 5700 (Vulkan)** GPU screenshots verified (`v19_cutscene_ch1_boss.png`, `v19_cutscene_ch2_boss.png`, `v19_cutscene_ch7_victory.png`)
