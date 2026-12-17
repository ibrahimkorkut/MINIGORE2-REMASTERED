# MINIGORE 2: ZOMBIES REMASTERED — V2.1 (Sequential Dialogue Turn-Taking, Chibi Rig Fix, 360° 3D Heroes Turntable & Zombie Survival UI)

A major visual, animation, and audio polish update bringing **non-overlapping sequential dialogue & boss/hero turn-taking**, **dual-layer chibi rig & Blender animation fixes**, an interactive **360° 3D rotating Heroes showcase**, and a cohesive **Quarantine Crimson & Ash Zombie Survival UI** across the menus.

## What's New in V2.1

- **Non-Overlapping Voice Channel & Cutscene Turn-Taking (`crates/engine_audio`, `crates/game`)**:
  - Added an exclusive sequential voice queue (`AudioManager::enqueue_voice`, `is_voice_playing`, `update`, `stop_voice` using Kira `PlaybackState`) so hero combat/boss barks (`AudioTrigger::VoiceLine`) and boss voice triggers (`sfx_metusalem_voice`) never talk over each other.
  - Suppressed gameplay `VoiceEvent::Start` / `BossRoar` / `VoiceLine` triggers whenever Story Mode transitions into a `Cutscene`, and added `StoryCutsceneState::tick_with_voice()` (`0.55s` natural pause after both typewriter reveal and active voice completion) plus a `LIVE · SPEAKING` / `READY · NEXT TURN` status badge for clean sequential turn-taking.
- **Chibi Rig & Animation Distortion Fix (Live Engine + Blender Cycles Cinematics)**:
  - **Real-time Engine Pose Sanitizer (`crates/engine_animation/src/clip.rs`)**: Added `sanitize_chibi_pose()` for 14-bone humanoid chibi rigs (`Pelvis` + `Head`), clamping exaggerated `Special`/`Shoot`/`Attack`/`Hit` joint rotations (`Head <= 13°`, `Spine/Chest <= 11°`, `Arm <= 20°`, `Forearm <= 16°`, `Thigh/Shin <= 18°`) and translation/scale deltas so single-shell rigs never tear or fold. Live 3D cutscene actors now evaluate clean dedicated `Idle` poses instead of bleeding combat animation state.
  - **Blender Pipeline & Re-Rendered 21 `.mgcv` Cinematics**: Updated `generate_character_animations()` in `blender/scripts/common_lib.py` and added `apply_chibi_safe_cinematic_anim()` in `blender/scripts/build_v18_cinematics.py` so characters like Jenny in *Ch.7 Victory* stay upright and clean. Rebuilt all 7 `.blend` files and re-rendered all **21 CinemaScope `.mgcv` streams** on Google Colab NVIDIA L4 (`GPU:OPTIX` + GPU `OpenImageDenoise` + `AgX` + `Fog Glow` + `Motion Blur`), synced into both `assets/cinematics/` and `builds/win64/assets/cinematics/`.
- **Giant 360° Rotating 3D Heroes Showcase (`crates/game/src/app.rs`, `ui/mod.rs`)**:
  - Replaced the small centered hero grid modal with a **split-screen 3D Turntable Showcase**: clicking any of the 26 heroes immediately renders them large and front-and-center on a glowing signature pedestal in live 3D Vulkan, continuously spinning 360° around their vertical axis.
  - Added interactive **drag-to-rotate** mouse control over the 3D stage, **`SPIN: AUTO / MANUAL`** toggle, **`FORM: HERO / BEAST`** toggle to inspect every hero's 3D `*Beast` transformation, a bottom-left Survivor Dossier with visual HP/Speed/Damage stat bars, and a 3-column right roster drawer with **large `96×96` portraits**.
- **Modern Zombie Survival UI Redesign (`Quarantine Crimson & Ash`)**:
  - Replaced the rounded cartoon-arcade look with a sharp, cohesive **chamfered dark obsidian & gunmetal** tactical survival aesthetic (`MINIGORE 2 · ZOMBIES REMASTERED` asymmetrical left command column, smooth left dark gradient scrim, blood crimson primary CTA, hazard amber Story Mode highlight, compact 2×3 armory grid, and bottom-right active Survivor Loadout card).

## Screenshots (Live AMD Radeon RX 5700 · Vulkan)

| Modern Zombie Survival Main Menu (`110 FPS`) | 360° 3D Heroes Showcase — John Gore (`98 FPS`) |
|---|---|
| ![Main Menu V2.1](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.1/documentation/v21_main_menu.png) | ![Heroes 3D Turntable V2.1](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.1/documentation/v21_heroes_3d.png) |

| 360° 3D Heroes Showcase — Jenny Hunter (`153 FPS`) | Ch.7 Finale — Clean Jenny Rig & Sequential Voice (`99 FPS`) |
|---|---|
| ![Heroes 3D Jenny V2.1](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.1/documentation/v21_heroes_3d_spin.png) | ![Ch.7 Finale Clean Rig V2.1](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.1/documentation/v21_cutscene_ch7_victory.png) |

| Ch.1 Boss — Upright Lumberjack Titan & Sequential Cutscene (`94 FPS`) |
|---|
| ![Ch.1 Boss Clean Rig V2.1](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.1/documentation/v21_cutscene_ch1_boss.png) |

## Verified Checks (2026-12-17)
- `cargo test --release -- --test-threads=1`: **All 10 workspace crates (`49` game unit + `2` integration + `47` engine tests = `98` total) passed** (`0` failures), including new unit tests for sequential voice queueing, cutscene turn-taking, Story Mode overlap suppression, and chibi pose clamping.
- `builds\win64\minigore2_remastered.exe --validate-assets`: **155/155** LOD0, **93/93** LOD1, **837** animation clips, **94/94** PNGs, **19/19** WAVs, **120/120** OGGs, **25/25** dialogue voices, and **21/21** `.mgcv` cinematics verified.
- Live **AMD Radeon RX 5700 (Vulkan)** GPU screenshots verified (`v21_main_menu.png`, `v21_heroes_3d.png`, `v21_heroes_3d_spin.png`, `v21_cutscene_ch7_victory.png`, `v21_cutscene_ch1_boss.png`).
