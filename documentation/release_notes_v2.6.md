# MINIGORE 2: ZOMBIES REMASTERED — V2.6

## What's New

### 1. Smooth Storm Silhouettes & Dark RTX Hero Lighting
- Replaced abrupt monster pop-in/pop-out in the rainy Main Menu with smooth mist-dissolved emergence and fade-out (`MenuStormState::silhouette_visibility()` + WGSL `shade_surface` mist-blend & stochastic dissolve tail).
- Darkened the Main Menu rainy night environment and replaced broad lighting with a tightly scoped **3-point RTX hero studio rig** + balanced color grading (`contrast = 1.02`) and softened SSAO clamping so John Gore's face and silhouette pop cleanly without crushed curves.

### 2. Expanded Level-Up Progression (22 Passives, 4 Tactical Cards & Reroll)
- Expanded `RunPassiveKind` from 10 to **22 gameplay-wired passives** (*Executioner Sight*, *Tungsten Core*, *Blood Leech*, *Cryo Payload*, *Thermobaric Charge*, *Tesla Coil*, *Volatile Gore*, *Phantom Reflexes*, *Four-Leaf Fortune*, *Combat Scholar*, *Barbed Chassis*, *Last Stand Fury*).
- Added **4 instant Tactical cards** (*Deploy Battle Companion*, *Dual-Wield Overdrive*, *Clover Adrenaline*, *Tactical Supply Drop*).
- Eliminated repetitive level-up rolls with `last_offered` anti-repeat filtering, a 1-weapon-card cap per roll, active-weapon preference, and **`[R] REROLL`**.

### 3. Beast Mode Claws-Only Combat & Clean Weapon Restore
- Entering Werewolf / Beast Mode now hides held guns, blocks weapon switching/reloading, and unleashes sweeping **Beast Claws** melee cleaves (`BEAST CLAWS · MELEE` HUD).
- Exiting Beast Mode automatically restores the exact weapon you were holding beforehand.

### 4. 20 Playable Stages
- Expanded the arena roster from 7 to **20 playable maps** (*Autumn Timberland*, *Plague Mire*, *Frostbite Summit*, *Blood Moon Crypt*, *Red Canyon Outpost*, *Burning Hamlet*, *Emerald Glade*, *Frozen Catacombs*, *Obsidian Wastes*, *Foggy Logging Camp*, *Midnight Briar*, *Glacial Bastion*, *Hellfire Sanctum*) with distinct lighting, props, bosses, weather, and live Vulkan stage thumbnails.

### 5. Heroes UI Redesign, Centered Portraits & Cleaner Copy
- Re-centered all **26 hero portraits** (`assets/ui/thumbs/hero_*.png`) and overlaid the `LOCKED` banner centered directly over locked characters.
- Removed filler helper badges (e.g., `360° 3D STAGE · DRAG TO SPIN`) and AI-style marketing copy across menus and modals.
- Redesigned the Hero Dossier HUD card into a cohesive chamfered obsidian tactical panel with status pills, 3-column stat gauges, and stacked `PASSIVE` / `[F]` ability plates.
- Added a permanent looping hero GIF (`documentation/hero_banner.gif`) to `README.md`.

---

## Screenshots

| Dark Night RTX Main Menu | Smooth Storm Silhouettes |
|---|---|
| ![Dark RTX Main Menu](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.6/documentation/v26_main_menu_dark_rtx.png) | ![Smooth Storm Silhouettes](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.6/documentation/v26_main_menu_lightning_smooth.png) |

| Redesigned Heroes UI & Centered Portraits | 20 Playable Stages |
|---|---|
| ![Heroes UI](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.6/documentation/v26_heroes_ui.png) | ![20 Stages](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.6/documentation/v26_stages_20.png) |

| Expanded Level-Up & Reroll | Beast Mode Claws-Only Combat |
|---|---|
| ![Expanded Level-Up](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.6/documentation/v26_levelup_expanded.png) | ![Beast Claws](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v2.6/documentation/v26_beast_claws.png) |

---

## Verification
- `cargo test --release --workspace -- --test-threads=1` — 100% passed across all workspace crates (`58` `game` unit tests, `2` integration tests, `12` `engine_renderer` tests including `headless_wgpu_pipelines_compile_and_validate`).
- `cargo build --release` & `--validate-assets` — passed (`155/155` LOD0, `93/93` LOD1, `837` clips, `94` textures, `19` WAV, `120` OGG, `25` dialogue, `21` `.mgcv`).
