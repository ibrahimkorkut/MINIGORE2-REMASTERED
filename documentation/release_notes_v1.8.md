# MINIGORE 2: ZOMBIES REMASTERED — V1.8 (Blender 5.2 Cycles GPU 3D VFX Cinematics)

Upgraded all **21 Story Mode cutscenes** (`7 Chapters × Intro / Boss Encounter / Chapter Cleared`) from static in-engine snapshots to **Blender 5.2 Cycles GPU 3D VFX Cinematics**, rendered on NVIDIA L4 (`OPTIX` + `OpenImageDenoise` + `AgX` + `Motion Blur` + `Fog Glow`) and streamed at zero hitch via a new pure-Rust `MGCV0001` playback engine.

## What's New in V1.8

- **7 Blender 5.2 3D VFX Master Scenes & 21 Cycles GPU Cutscenes (`blender/scripts/build_v18_cinematics.py`)**:
  - Authored 7 standalone CinemaScope (`1024×384`, 24 fps, `2.67:1`) `.blend` scenes across all 7 biomes (*Whispering Forest*, *Cursed Graveyard*, *Snowy Wilderness*, *Scorched Desert*, *Abandoned Village*, *Dark Forest*, *Necro Boss Arena*).
  - **Procedural 3D VFX**: Spinning 4D-Noise Rift Portals with orbiting rune shards, pyroclastic fireballs + shockwave rings + flying sparks, branching 3D lightning bolts with synchronized flash lights, bounded volumetric fog domains, 3D DoF-bokeh weather particles (snow, rain, embers, fireflies, wisps, sand), muzzle flashes + tracers, crystalline ice spikes, cursed magma pit, and the Final Rescue helicopter with motion-blurred spinning rotors + volumetric searchlight cone.
  - **Cloud GPU Pipeline (`tools/colab_render_worker.py` & `tools/pack_mgcv.py`)**: Batch rendered `1,560` frames on Colab NVIDIA L4 (`GPU:OPTIX`), baked seamless tail crossfades into `21` `.mgcv` streams (`assets/cinematics/ch0{1..7}_{intro,boss,victory}.mgcv`, `79.21 MB` total), and exported `21` H.264 `.mp4` clips + `minigore2_v18_vfx_reel.mp4`.
- **Pure-Rust `MGCV0001` Streaming Player (`crates/game/src/story/cinematic_player.rs`)**:
  - Indexed MJPEG reader with synchronous initial-frame decode (zero blank frames), coalescing background worker thread, and single reusable `egui::TextureHandle` updated in-place.
  - **CinemaScope Letterbox Integration (`crates/game/src/ui/mod.rs`)**: Full-bleed aspect-preserving cover viewport between the top/bottom cinema letterbox bars with subtle edge feathering and a `BLENDER CYCLES 3D VFX` badge while keeping 3D speaker portraits, typewriter subtitles, voice playback, `[Space]` advance, and `[Esc]` skip intact.
  - **Asset & Smoke CLI Verification (`crates/game/src/main.rs`)**: Added `--validate-assets` checks for all `21/21` `.mgcv` streams and `--smoke-story-beat <intro|boss|victory>`.

## Screenshots (Live AMD Radeon RX 5700 · Vulkan)

| Ch.1 Intro — Rift Portal & Abduction (`27.9 FPS` smoke / `35 FPS` HUD) | Ch.5 Boss — Electric Storm & Frankenstein (`48 FPS` HUD) |
|---|---|
| ![Ch.1 Intro Blender Cycles VFX](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.8/documentation/v18_cutscene_ch1_intro.png) | ![Ch.5 Boss Blender Cycles VFX](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.8/documentation/v18_cutscene_ch5_boss.png) |

| Ch.7 Finale — Helicopter Searchlight Rescue (`34.9 FPS` smoke / `57 FPS` HUD) |
|---|
| ![Ch.7 Victory Blender Cycles VFX](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.8/documentation/v18_cutscene_ch7_victory.png) |

## Verified Checks (2026-12-16)
- `cargo test --release -- --test-threads=1`: **10 workspace crates (`44` game unit + `2` integration + `42` engine tests) passed** (`0` failures)
- `minigore2_remastered.exe --validate-assets` (root & `builds/win64/`): **155/155** LOD0, **93/93** LOD1, **837** animation clips, **94/94** PNGs, **19/19** WAVs, **95/95** OGGs, and **21/21** `.mgcv` cinematics passed
- Live **AMD Radeon RX 5700 (Vulkan)** GPU screenshots verified (`v18_cutscene_ch1_intro.png`, `v18_cutscene_ch5_boss.png`, `v18_cutscene_ch7_victory.png`)
