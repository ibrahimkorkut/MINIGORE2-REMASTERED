# MINIGORE 2: ZOMBIES REMASTERED

[![License: MIT](https://img.shields.io/badge/License-MIT-gold.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.100%2B-orange.svg)](https://www.rust-lang.org/)
[![Renderer: wgpu 22 Vulkan](https://img.shields.io/badge/Renderer-wgpu%2022%20Vulkan-blueviolet.svg)](https://wgpu.rs/)
[![Co-op: iroh 1.7 P2P](https://img.shields.io/badge/Co--op-iroh%20P2P%20(2--4P)-brightgreen.svg)](https://iroh.computer/)
[![Platform: Windows x64](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)](https://github.com/ibrahimkorkut/MINIGORE2-REMASTERED/releases)

A complete modern 3D top-down twin-stick zombie survival shooter remastered from scratch on a **custom 10-crate Rust game engine** (`wgpu 22` PBR, `Bevy ECS`, `Rapier3D`, `Kira`, `egui-wgpu`, `iroh 1.7` P2P) and a **Blender 5.2** asset pipeline.

<!-- PERMANENT HERO BANNER ANIMATION: DO NOT REPLACE ON FUTURE COMMITS OR RELEASES -->
<p align="center">
  <img src="documentation/hero_banner.webp" alt="Minigore 2: Zombies Remastered" width="100%">
</p>

---

## Key Features

- **Full 10-Language Localization, Multi-Script Fonts & Layout Auto-Fit (`V2.7`)**:
  - Added a dedicated **`LANGUAGE`** tab in Settings (plus a quick link in `AUDIO & GAME`) with live switching across **10 languages**: **Chinese (`中文`)**, **Spanish (`Español`)**, **English**, **Hindi (`हिन्दी`)**, **Portuguese (`Português`)**, **Arabic (`العربية`)**, **German (`Deutsch`)**, **Italian (`Italiano`)**, **Russian (`Русский`)**, and **Turkish (`Türkçe`)**, persisted in `minigore2_config.toml`.
  - Localized all **631 UI keys × 9 translation tables (`5,679` entries)** covering menus, HUD, Settings, Online Co-op, 26 heroes, 15 weapons, 20 stages, 22 passives, 15 weapon evolutions, 4 tactical cards, 6 challenges, 7 story chapters, and voiced cutscene dialogues.
  - Bundled SIL OFL multi-script **Noto Bold** fallback fonts (`NotoSans-Bold.ttf`, `NotoSansDevanagari-Bold.ttf`, `NotoSansArabic-Bold.ttf`, and a compact `1.11 MB` GB2312 + game-text subset `NotoSansSC-Bold.ttf` built via `tools/build_cjk_font.py`).
  - Implemented pure-Rust **Arabic contextual letter joining + BiDi visual reordering + logical word-wrap**, **Hindi Devanagari `ि` matra reordering**, **Turkish-aware uppercasing (`i→İ`/`ı→I`)**, and `fit_font_id` auto-fitting with uniform `gfx_rtx_grid` alignment so every script renders cleanly with zero tofu boxes and zero clipping.
  - Enforced permanent CI/test gates (`every_language_is_complete`, `all_translations_have_font_glyphs`, `biome_display_keys_match_engine_scene`, `graphics_preset_keys_match_engine_core`) plus `AGENTS.md` policy so every future update stays optimized across all 10 languages.
  - Shortened P2P co-op room codes to easy-to-share **5-character codes** (e.g. `K7M9P`).

- **Smooth Storm Silhouettes, RTX Hero Lighting, Beast Claws, 20 Stages & Roguelike Expansion (`V2.6`)**:
  - Upgraded the rainy night Main Menu with mist-dissolved smooth monster silhouette emergence/fading, tightened 3-point RTX hero studio lighting, and balanced color grading so John Gore pops cleanly against the dark stormy backdrop.
  - Expanded Roguelike Level-Up progression to **22 run passives**, **4 instant tactical cards**, active-weapon preference, anti-repeat filtering, weapon rank-up capping, and `[R]` Reroll support.
  - Switched **Werewolf / Beast Mode** to **claws-only melee combat** (hiding guns, blocking weapon switches/reloads, unleashing sweeping claw cleaves, and restoring your previous gun cleanly when Beast Mode expires).
  - Expanded campaign/arena stages from 7 to **20 playable maps** (*Autumn Timberland*, *Plague Mire*, *Frostbite Summit*, *Blood Moon Crypt*, *Red Canyon Outpost*, *Burning Hamlet*, *Emerald Glade*, *Frozen Catacombs*, *Obsidian Wastes*, *Foggy Logging Camp*, *Midnight Briar*, *Glacial Bastion*, *Hellfire Sanctum*).
  - Centered all 26 hero portraits with centered `LOCKED` overlays, stripped filler UI badges/copy, and redesigned the Heroes dossier HUD panel.

- **Sequential Voice Turn-Taking, Chibi Rig Fix, 360° 3D Heroes Showcase & Zombie Survival UI (`V2.1`)**:
  - Upgraded `crates/engine_audio` with an exclusive sequential voice queue (`enqueue_voice` / `is_voice_playing` / `update`), suppressed overlapping gameplay/boss voices during Story Mode cutscenes, and added automatic turn-taking (`StoryCutsceneState::tick_with_voice`).
  - Added real-time `sanitize_chibi_pose()` clamping in `crates/engine_animation` plus `apply_chibi_safe_cinematic_anim()` across all 21 re-rendered Colab L4 Cycles `.mgcv` cinematics so characters stay upright and distortion-free.
  - Redesigned the **Heroes** screen into a giant **360° rotating 3D Turntable Showcase** (auto-spin, drag-to-rotate, Hero/Beast form toggle, `96×96` portraits) and overhauled the **Main Menu** and UI into a modern **Quarantine Crimson & Ash** Zombie Survival theme.

- **Neural Story Mode Voice Acting & 7 Distinct Horror Boss Voices (`V2.0`)**:
  - Added full ElevenLabs-style voiced performances for all **25 Story Mode dialogue lines** (`assets/audio/dialogue/dlg_ch0{1..7}_*.ogg`) across **12 unique character profiles** (`John Gore`, `Merchant`, `Battle Santa`, `Uncle Jerry`, `Jenny Hunter`, plus 7 completely distinct, terrifying boss voices for *Metusalem*, *Lumberjack Titan*, *Wormwolf*, *Winter General*, *Cossack General*, *Frankenstein*, and *Necromancer Lord*) mastered via `tools/generate_story_voices.py`.
  - Upgraded `crates/engine_audio` with non-overlapping `play_voice` / `stop_voice` playback and automatic `0.28×` BGM ducking during Story Mode cutscenes.
- **Clean Rig Blender Cycles Cutscenes & Top-Down Story Camera Restore (`V1.9`)**:
  - Eliminated multi-track glTF NLA stacking in `blender/scripts/build_v18_cinematics.py` (`place_glb()` clears all imported NLA tracks and resets pose bones before grounding and binding a single clean clip), re-staged all 21 cinematics with **elevated 3/4 wide diorama framing**, and re-rendered all 21 `.mgcv` streams (`83.76 MB`) on Colab NVIDIA T4 (`GPU:OPTIX` + GPU `OpenImageDenoise`).
  - Added `restore_gameplay_camera()` in `crates/game/src/app.rs` so exiting any Story Mode cutscene immediately restores classic top-down framing (`pitch_deg = 42.0`, `distance = 11.2`, `yaw_deg = 0.0`).
- **Blender 5.2 Cycles GPU 3D VFX Story Cinematics (`V1.8`)**:
  - Upgraded all **21 Story Mode cutscenes** (`7 Chapters × Intro / Boss / Victory`) into standalone CinemaScope (`1024×384`, 24 fps) **Blender 5.2 Cycles GPU** (`OPTIX` + `OpenImageDenoise` + `AgX` + `Motion Blur` + `Fog Glow`) 3D VFX productions featuring swirling 4D-Noise rift portals, pyroclastic fireballs, branching 3D lightning, bounded volumetric fog, DoF-bokeh snow/rain/embers, and a searchlight rescue helicopter.
  - Streamed cleanly inside the CinemaScope letterbox viewport via a pure-Rust `MGCV0001` background decoder (`crates/game/src/story/cinematic_player.rs`).
- **7-Stage 3D In-Engine Story Mode & Letterbox Cinematics (`V1.7`)**:
  - Added a complete **7-Chapter Story Campaign** (*Ch.1 Whispering Forest* → *Ch.7 Necro Boss Arena*) following John Gore, Battle Santa, Uncle Jerry, and the Merchant on a mission to rescue Jenny from Metusalem.
  - **Low-Angle 3D Cinema Cutscenes**: Automatic `Intro`, `Boss Encounter`, and `Chapter Cleared` cutscenes featuring top/bottom cinema letterbox bars, sweeping camera angles, authentic staged 3D set-pieces (`MetusalemCarryingJenny`, `MerchantJennyCapture`, `MerchantLanding`, `MerchantTakeOff`, `ChallengeHelicopter`, `ChallengePitMonster`), 3D speaker portraits, typewriter subtitles, voiced `Vox`/SFX playback, `[Space]` advance, and `[Esc]` skip.
- **15 Weapons, Dual-Wield Overdrive, 31 Enemies, 10 Bosses, Companions & Arena Merchant (`V1.6`)**:
  - Expanded the arsenal to **15 weapons** (*Dual Pistol*, *Pump Shotgun*, *Super Shotgun*, *Assault Rifle*, *Vulcan Minigun*, *Grenade Launcher*, *Sheep Launcher* with homing hopping sheep, *Penguin Pistol*, *Cossack Bomb*, *Ripper Chainsaw*, *Woodsman Axe*, *Silver Axe*, *War Hammer*, *Pirate Sabre*, *Broad Sword*), complete with **7 real 3D Dual-Wield weapon models** and a scrollable weapon selector + 2-row hotbar.
  - Unleashed **15 new themed enemies** (`31` total) and **6 new giant bosses** (`10` total, including *Metusalem* and multi-segment *Wormwolf* with articulated `WormwolfBody` trail segments).
  - Added **Soul Boxes**, **Mega Loot**, 3 auto-firing orbiting **Companions** (*Guardian Demon*, *Mini Reaper*, *Battle Penguin*), an interactive **`[E]` Arena Merchant Camp**, and bouncing 3D `MeatChunks` gore particles.
- **All 26 Playable Heroes, Real 3D `*Beast` Forms & Authentic Audio (`V1.5`)**:
  - Unlocked the complete **26-hero Minigore 2 roster** (including *Uncle Jerry*, *Grandpa*, *Grandma*, *Kid Gore*, *Hook Champ*, *Sensei Evan*, *Enviro-Bear*, *Easter Bunny*, *Fly Lord*, *Friendly Furry*, *Undead Jenny*, *Zombieville*, *White Suit Gore*, *Xmas John*, *Evan Hsu*, *Baby Penguin*) with 6-column scrollable portrait selection and unique passives/`[F]` active skills.
  - **Authentic 3D Beast Transformations**: Activating 3-Clover Rage swaps your hero's skeleton and mesh into their real sculpted **`*Beast` 3D model** (*JohnGoreBeast*, *EnviroBearBeast*, *SantaBeast*, etc.) with a glowing rage aura instead of merely scaling up.
  - **Complete Original Audio & Character Voices**: Integrated all **5 original OGG biome music tracks** (*Menu*, *SunnyLake*, *FrozenPlains*, *Graveyard*, *NightForest*), **60 character voice lines** (`JohnGore`, `JerryGore`, `Santa`, `EasterBunny`, `EnviroBear`) with smart cooldown throttling, and **30 expanded OGG SFX**.
- **10 Playable Heroes Base + `[F]` Signature Skills (`V1.4`)**:
  - Expanded the hero roster to **10 rigged Minigore 2 archetypes** (*John Gore*, *Shadow Ninja*, *Battle Santa*, *Jenny Hunter*, *Ranger Warden*, *Gangster Gore*, *Sir Paladin*, *Zombie Gore*, *Hex Scarecrow*, *Emperor Penguin*) with `5×2` 3D portrait selection, 3 free starters + 7 gold-unlockable heroes.
  - Each hero brings a distinct **Passive Trait** (armor regen, lifesteal on kill, `-35%` dash CD, `+35%` gold, dread aura, frostbite chill) and a colored **`[F]` Signature Active Skill** with HUD cooldown bar and custom burst VFX.
- **Minigore Perimeter Fences & Continuing Clay Horizons (`V1.3`)**:
  - Continuous tapered double-rail wooden perimeter fences flush with `Rapier3D` arena boundaries and post-move dash safety clamps across all 7 biomes.
  - Expanded `160m × 160m` sculpted terrain and 360-degree exterior diorama forests, bushes, boulders, and hills continuing seamlessly past every fence into fog.
- **Sculpted 3D Clay Diorama Maps & Hybrid RTX Graphics (`V1.2`)**:
  - All 7 arenas rebuilt in Blender 5.2 with sculpted clay embankments, puffy 3D clay bushes, beveled organic river-stone flagstones, silhouette trees, glowing runes, and seamless GPU-forged **Albedo + Normal + ORM** (`AO/Roughness/Metallic`) PBR textures.
  - Real-time **Planar Mirror Reflections** (lakes, ice, rain puddles), **Ray-Marched SSR**, **Ray-Marched SSGI** colored bounce lighting, **Clay Crevice SSAO**, **4K 16-tap Vogel-disk soft shadows**, **Tilt-Shift Diorama DoF**, mipmaps + up to `16×` anisotropic filtering, and a live tabbed **`GRAPHICS & RTX`** Settings menu (`LOW`..`RTX ULTRA`).
- **Roguelike XP, Level-Up & 6 Weapon Evolutions (`V1.1`)**:
  - Enemies and bosses drop glowing cyan **XP Gems** (`XpGem`) pulled cleanly by your loot magnet.
  - Leveling up presents a 3-card upgrade modal (`[1]/[2]/[3]` hotkeys; non-blocking quick-pick bar in P2P Co-op) featuring **10 Run Passives**, weapon rank upgrades, and **6 Weapon Evolutions** (*Silver Twin Magnums*, *Hellfire Flak Cannon*, *Hyper Pulse Carbine*, *Rotary Rail-Shredder*, *Cluster Hellbomb*, *Bloodstorm Sawblade*).
  - Data-driven weapon tuning via `assets/data/weapons.json`, piercing projectiles, 4-way cluster bomblets, and sawblade kill lifesteal.
- **6 Run Challenges & Boss Telegraph Rings (`V1.1`)**:
  - Dedicated **Challenges** screen tracking 6 milestone objectives (*Horde Slayer*, *Untouchable Footwork*, *Apex Engineer*, *Buckshot Virtuoso*, *Giant Killer*, *Relic Scavenger*) with persistent completion flags, gold bonuses, and live HUD completion toasts.
  - Clear pulsing ground telegraph rings on bosses (`BossState::Telegraphing`) before *Leap Shockwave* and cleave/volley attacks.
- **20 Playable Arenas & 7-Chapter Story**: Rescue Jenny across **7 voiced 3D Story Chapters**, fight through **20 distinct stages** in **Campaign**, or survive infinitely scaling **Endless** waves with bosses every 3rd wave.
- **2–4 Player Portless P2P Online Co-op (`iroh 1.7`)**:
  - Instant peer-to-peer rooms using copy-pasteable **`MG2-...` Room Codes** — zero port forwarding or VPN setup required.
  - Host-authoritative simulation (`30 Hz` coalescing snapshots) + smooth local movement prediction + live RTT ping readout.
  - **Downed & Revive System**: Fatal damage puts a teammate into a 20s bleedout state while allies stand; stand within `2.4m` and hold **`[E]`** for `2.5s` to revive them at 50% HP.
  - Dynamic squad HP bars, teammate tactical radar markers, and wave scaling (`1.0 + 0.45 * (players - 1)`).
- **Modern Forward PBR Vulkan Renderer**:
  - Cook-Torrance GGX shading, 2-cascade `2048×2048` PCF shadows, GPU skinning (`64` joints), GPU instancing, frustum culling, LOD0/LOD1 switching, 8 dynamic point lights, HDR bloom, ACES tonemapping, and rain/fog atmosphere effects.
- **26 Playable Heroes**: Complete Minigore 2 hero roster — *John Gore*, *Jenny Hunter*, *Ranger Warden*, *Shadow Ninja*, *Sir Paladin*, *Battle Santa*, *Gangster Gore*, *Zombie Gore*, *Hex Scarecrow*, *Emperor Penguin*, *Grandpa*, *Grandma*, *Uncle Jerry*, *Kid Gore*, *Hook Champ*, *Sensei Evan*, *Enviro-Bear*, *Easter Bunny*, *Fly Lord*, *Friendly Furry*, *Undead Jenny*, *Zombieville*, *White Suit Gore*, *Xmas John*, *Evan Hsu*, and *Baby Penguin* — each with unique stats, passive trait, `[F]` active skill, and real 3D `*Beast` transformation.
- **15 Upgradeable Weapons (Lv. 1–5) & 7 Dual-Wield Models**: *Dual Pistol*, *Pump Shotgun*, *Super Shotgun*, *Assault Rifle*, *Vulcan Minigun*, *Grenade Launcher*, *Sheep Launcher*, *Penguin Pistol*, *Cossack Bomb*, *Ripper Chainsaw*, *Woodsman Axe*, *Silver Axe*, *War Hammer*, *Pirate Sabre*, and *Broad Sword* (plus permanent hero passives in the Armory Shop).
- **31 Enemy Archetypes & 10 Giant Bosses**: Zombie hordes + iconic *Pork Guard*, *Pork Druid*, *Chef Minion*, *Furry Imp*, *Grim Reaper*, *Alligator*, *Vulture*, *Feral Sheep*, *Domovoi*, *Greedy Goblin*, *Evil Guard*, *Blind Walker*, themed heroes-turned-zombies, and 10 bosses (*Lumberjack Titan*, *Necromancer Lord*, *Frankenstein*, *Winter General*, *Metusalem*, *Wormwolf*, *Cossack General*, *Cossack Giant*, *Pork Giant*, *Furry Giant*).
- **3D Tactile Arcade UI**: Embedded Blender 5.2 hero/weapon/passive portraits and live Vulkan stage map thumbnails across every selection and upgrade screen, Clover Rage (`3 Clovers`), explosive barrel chains, spatial 3D audio, tactical radar minimap, and `F3` performance profiler.

---

## Screenshots

### V2.6 Dark RTX Menu, Beast Claws, 20 Stages, Expanded Level-Up & Redesigned Heroes UI
| Dark Night RTX Main Menu | Smooth Storm Silhouettes |
|---|---|
| ![Dark RTX Main Menu V2.6](documentation/v26_main_menu_dark_rtx.png) | ![Smooth Storm Silhouettes V2.6](documentation/v26_main_menu_lightning_smooth.png) |

| Redesigned Heroes UI & Centered Portraits | 20 Playable Stages |
|---|---|
| ![Heroes UI V2.6](documentation/v26_heroes_ui.png) | ![20 Stages V2.6](documentation/v26_stages_20.png) |

| Expanded Level-Up & Reroll | Beast Mode Claws-Only Combat |
|---|---|
| ![Level Up V2.6](documentation/v26_levelup_expanded.png) | ![Beast Claws V2.6](documentation/v26_beast_claws.png) |

### V2.1 Zombie Survival UI, 360° 3D Heroes Showcase & Clean Cutscene Rigs
| Modern Zombie Survival Main Menu (`110 FPS`) | 360° 3D Heroes Showcase (`98 FPS`) |
|---|---|
| ![Main Menu V2.1](documentation/v21_main_menu.png) | ![Heroes 3D Turntable V2.1](documentation/v21_heroes_3d.png) |

| 360° 3D Jenny Hunter Turntable (`153 FPS`) | Ch.7 Finale — Clean Jenny Rig (`99 FPS`) |
|---|---|
| ![Heroes 3D Jenny V2.1](documentation/v21_heroes_3d_spin.png) | ![Story Ch.7 Victory V2.1](documentation/v21_cutscene_ch7_victory.png) |

### V2.0 Neural Story Mode Voices & Scary Boss Encounters
| Ch.1 Intro — Voiced Metusalem Rift Abduction (`68 FPS`) | Ch.5 Boss — Electric Frankenstein Encounter (`70 FPS`) |
|---|---|
| ![Story Ch.1 Intro V2.0](documentation/v20_voiced_ch1_intro.png) | ![Story Ch.5 Boss V2.0](documentation/v20_voiced_ch5_boss.png) |

### V1.9 Clean Blender Rigs & Elevated 3/4 Framing
| Ch.1 Boss — Upright Lumberjack Titan (`63 FPS`) | Ch.2 Boss — Clean Wormwolf & Pentagram (`69 FPS`) |
|---|---|
| ![Story Ch.1 Boss V1.9](documentation/v19_cutscene_ch1_boss.png) | ![Story Ch.2 Boss V1.9](documentation/v19_cutscene_ch2_boss.png) |

| Ch.7 Finale — Jenny Rescue Overhead Framing (`73 FPS`) |
|---|
| ![Story Ch.7 Victory V1.9](documentation/v19_cutscene_ch7_victory.png) |

### V1.8 Blender 5.2 Cycles GPU 3D VFX Story Cinematics
| Ch.1 Intro — Rift Portal & Abduction | Ch.5 Boss — Electric Storm & Frankenstein |
|---|---|
| ![Story Ch.1 Intro V1.8](documentation/v18_cutscene_ch1_intro.png) | ![Story Ch.5 Boss V1.8](documentation/v18_cutscene_ch5_boss.png) |

| Ch.7 Finale — Helicopter Searchlight Rescue |
|---|
| ![Story Ch.7 Victory V1.8](documentation/v18_cutscene_ch7_victory.png) |

### V1.7 7-Stage 3D In-Engine Story Mode & Cinematics
| 7-Chapter Story Selector | Ch.1 Intro — Metusalem Kidnaps Jenny (`92 FPS`) |
|---|---|
| ![Story Mode Chapters V1.7](documentation/v17_story_menu.png) | ![Story Intro Cutscene V1.7](documentation/v17_cutscene_intro.png) |

| Ch.7 Finale — Helicopter Rescue Over Necro Pentagram (`93 FPS`) |
|---|
| ![Story Finale Cutscene V1.7](documentation/v17_cutscene_finale.png) |

### V1.6 15-Weapon Arsenal, Dual-Wield Overdrive, 10 Bosses & Companions
| 15-Weapon Scrollable Arsenal & 3D Icons | Metusalem, Wormwolf, Companions & 15-Slot HUD |
|---|---|
| ![15 Weapons V1.6](documentation/v16_weapons.png) | ![V1.6 Combat Showcase](documentation/v16_combat_showcase.png) |

### V1.5 Complete 26-Hero Roster & Real 3D `*Beast` Forms
| 26-Hero Scrollable Roster & Portraits | John Gore Beast Form (`JohnGoreBeast`) |
|---|---|
| ![26-Hero Select V1.5](documentation/v15_hero_select.png) | ![JohnGoreBeast V1.5](documentation/v15_john_beast.png) |

| Enviro-Bear Beast Form (`EnviroBearBeast`, Snowy Wilderness) |
|---|
| ![EnviroBearBeast V1.5](documentation/v15_bear_beast.png) |

### V1.4 10-Hero Roster & `[F]` Signature Skills
| 5×2 Hero Select & Trait Inspector | Shadow Ninja — `[F] Shadow Slash` (Dark Forest RTX) |
|---|---|
| ![10-Hero Select V1.4](documentation/v14_hero_select.png) | ![Shadow Ninja Ability V1.4](documentation/v14_ninja_ability.png) |

| Emperor Penguin — `[F] Glacial Burst` (Snow RTX) |
|---|
| ![Emperor Penguin Ability V1.4](documentation/v14_penguin_ability.png) |

### V1.3 Perimeter Fences & Extended Clay Horizons
| Whispering Forest — Tapered Fence & Outer Pines | Dark Forest — Fenced Puddle Reflections & Mist |
|---|---|
| ![Forest Fence V1.3](documentation/v13_fence_forest.png) | ![Dark Forest Fence V1.3](documentation/v13_fence_dark_forest.png) |

| Snowy Wilderness — Warm Timber Fence & Frost Hills |
|---|
| ![Snow Fence V1.3](documentation/v13_fence_snow.png) |

### V1.2 Clay Diorama & Hybrid RTX Showcase
| Dark Forest — Planar Reflections, Rain & Fireflies | Whispering Forest — Sculpted Clay & Flagstones |
|---|---|
| ![Dark Forest RTX](documentation/v12_dark_forest_rtx.png) | ![Forest RTX](documentation/v12_forest_rtx.png) |

| Snowy Wilderness — Clay Snow & Ice Reflections | Tabbed Graphics & RTX Settings |
|---|---|
| ![Snow RTX](documentation/v12_snow_rtx.png) | ![Graphics & RTX Settings](documentation/v12_settings_rtx.png) |

### Combat Showcase — Day & Night/Rain
| Whispering Forest Combat | Dark Forest Night & Rain |
|---|---|
| ![Forest Combat](documentation/ingame_combat.png) | ![Night Combat](documentation/ingame_night_combat.png) |

### 3D UI Thumbnails, Sequential Stages & P2P Online Co-op
| Hero Selection | Starting Weapon |
|---|---|
| ![Hero Selection](documentation/ingame_heroes.png) | ![Weapon Selection](documentation/ingame_weapons.png) |

| Stage 1→7 Progression | Armory & Upgrades Shop |
|---|---|
| ![Stage Selection](documentation/ingame_stages.png) | ![Armory Shop](documentation/ingame_shop.png) |

| 2–4 Player P2P Co-op Lobby | 20 Blender & Vulkan UI Thumbnails |
|---|---|
| ![Online Co-op Lobby](documentation/ingame_online_lobby.png) | ![UI Thumbnails Contact Sheet](documentation/ui_thumbs_sheet.png) |

### V1.1 Roguelike Level-Up & Challenges
| Level-Up Card Selection & Evolutions | Run Challenges Tracker |
|---|---|
| ![Level-Up Modal](documentation/ingame_levelup.png) | ![Challenges Screen](documentation/ingame_challenges.png) |

---

## Controls

| Input | Action |
|---|---|
| `W` `A` `S` `D` / Left Stick | Move |
| Mouse / Right Stick | Aim |
| `Left Click` / Right Trigger | Fire Active Weapon |
| `R` | Reload |
| `Shift` / `Space` | Combat Dash (brief i-frames) |
| `F` | Hero Signature Active Skill |
| `Q` / `Space` | Activate 10s **Clover Rage** (at 3/3 Clovers) |
| Hold `E` (2.5s) | Revive Downed Co-op Teammate |
| `1`–`3` (on Level Up) | Pick Roguelike Upgrade / Evolution Card |
| `1`–`6` / Mouse Wheel | Switch Unlocked Weapons |
| `Ctrl` + Mouse Wheel | Zoom Top-Down Camera |
| `Esc` | Pause / Resume |
| `F3` | Toggle Telemetry & GPU Profiler |

---

## Quick Start

### Option 1: Portable Windows x64 Release (Recommended)
1. Download the latest `MINIGORE2-REMASTERED-v*-win64.zip` from [**GitHub Releases**](https://github.com/ibrahimkorkut/MINIGORE2-REMASTERED/releases).
2. Extract anywhere and run `launch.bat` or `minigore2_remastered.exe`.

### Option 2: Build From Source (Rust GNU Toolchain)
Requires Windows 10/11 x64, Vulkan-capable GPU, and Rust (`x86_64-pc-windows-gnu` with `link-self-contained=yes` configured in `.cargo/config.toml`):

```powershell
git clone https://github.com/ibrahimkorkut/MINIGORE2-REMASTERED.git
cd MINIGORE2-REMASTERED
cargo test --release --workspace -- --test-threads=1
cargo build --release
.\target\x86_64-pc-windows-gnu\release\minigore2_remastered.exe --validate-assets
.\target\x86_64-pc-windows-gnu\release\minigore2_remastered.exe
```

---

## Architecture (Custom Rust Workspace)

```text
crates/
├── engine_core/       # winit 0.30 window loop, 60Hz fixed step, input latching, TOML config
├── engine_ecs/        # Bevy ECS world, spatial transforms & telemetry metrics
├── engine_assets/     # glTF/GLB rigged mesh, skeleton, clip, texture & LOD0/LOD1 loader
├── engine_animation/  # Hierarchical skeletal solver, slerp blending & 64-joint GPU skinning
├── engine_physics/    # Rapier3D arena colliders, raycasts & O(1) SpatialGrid crowd queries
├── engine_audio/      # Kira 0.9 audio mixer with 3D distance attenuation & stereo panning
├── engine_scene/      # 7 biome definitions, deterministic prop placement & frustum culling
├── engine_renderer/   # wgpu 22 PBR, cascaded PCF shadows, instancing, bloom & egui overlay
├── engine_net/        # iroh 1.7 + tokio + bincode P2P Room Code co-op session & snapshots
└── game/              # Heroes, weapons, swarm AI, bosses, Campaign/Endless, revive & arcade UI
```

---

## License

Licensed under the [MIT License](LICENSE).
*,
**MINIGORE 2: ZOMBIES REMASTERED** — Built with Rust, wgpu, Bevy ECS, Rapier3D, iroh, and Blender 5.2.
