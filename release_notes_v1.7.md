# MINIGORE 2: ZOMBIES REMASTERED — V1.7 (7-Stage 3D In-Engine Story Mode & Cinematics)

Introducing a full **7-Chapter 3D In-Engine Story Mode** built directly atop the custom Rust + Vulkan PBR diorama engine, bringing every iconic Minigore 2 story prefab, boss confrontation, Merchant briefing, and the final helicopter Jenny rescue together in real-time cutscenes.

## What's New in V1.7

- **7-Chapter Narrative Campaign (`GameMode::Story` & `StorySelect`)**:
  - Accessible directly from the Main Menu via the new **STORY MODE** primary button (`v17_story_menu.png`), with sequential chapter unlocks and persistent completion tracking (`story_completed_chapters`).
  - Chapters span all 7 biomes: *Ch.1 The Abduction* (Forest), *Ch.2 Howl of Wormwolf* (Graveyard), *Ch.3 Frost Citadel* (Snowy Wilderness), *Ch.4 Scorched Ambush* (Desert), *Ch.5 The Pit Awakens* (Abandoned Village), *Ch.6 Gate of Shadows* (Dark Forest), and *Ch.7 Final Rescue* (Boss Arena).
- **Real-Time 3D Cutscenes & Cinema Letterbox UI (`GameScreen::Cutscene`)**:
  - **21 Scripted Beats**: Automatic `Intro`, `Boss Encounter`, and `Chapter Cleared` cutscenes triggered before missions, upon boss spawns, and upon collecting the Victory Chest.
  - **Staged 3D Set-Pieces**: Imported **6 unused story prefabs** (`story_metusalem_jenny`, `story_merchant_capture`, `story_merchant_landing`, `story_merchant_takeoff`, `story_helicopter`, `story_pit_monster`) and animated heroes/bosses positioned across the live 3D arenas.
  - **Camera & Dialogue Polish**: Low-angle sweeping diorama cameras, solid top/bottom cinema letterbox bars, **7 newly rendered `192×192` speaker portraits** (`portrait_metusalem`, `portrait_merchant`, `portrait_wormwolf`, `portrait_lumberjack`, `portrait_frankenstein`, `portrait_winter`, `portrait_cossack`) + hero portraits, Unicode-safe `48 chars/s` typewriter subtitles, synced character `Vox`/SFX playback, **`[Space]` / Click** advance, and **`[Esc]` / `ATLA / SKIP`**.

## Verified Checks (2026-12-16)
- `python tools/mesh_validator.py`: **248 / 248 GLBs passed** (`0` failures; `155` logical models)
- `cargo test --release -- --test-threads=1`: **10 workspace crates (`42` game unit + `2` integration tests) passed** (`0` failures)
- `builds\win64\minigore2_remastered.exe --validate-assets`: **155/155** LOD0, **93/93** LOD1, **94** PNGs, **19/19** WAVs, and **95/95** OGGs validated cleanly
- Live **AMD Radeon RX 5700 (Vulkan)** GPU screenshots verified (`v17_story_menu.png` `80 FPS`, `v17_cutscene_intro.png` `92 FPS`, `v17_cutscene_finale.png` `93 FPS`)
