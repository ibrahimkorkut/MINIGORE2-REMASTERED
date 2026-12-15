# MINIGORE 2: ZOMBIES REMASTERED V1.5

Complete **26-Hero Roster**, **Real 3D `*Beast` Transformations**, and **Authentic Biome Music / Character Voice (`Vox`) / Expanded SFX**.

## What's New in V1.5
- **Complete 26-Hero Roster**: Added all remaining 16 authentic Minigore 2 playable heroes (`Grandpa`, `Grandma`, `JerryGore`, `KidGore`, `HookChamp`, `SenseiEvan`, `EnviroBear`, `EasterBunny`, `FlyLord`, `FriendlyFurry`, `UndeadJenny`, `Zombieville`, `WhiteGangsterGore`, `XmasGore`, `EvanHsu`, `MiniPenguin`), each with bespoke stats, passive traits, `[F]` signature active skills, EEVEE 192×192 portraits, and a 6-column scrollable selector UI.
- **Real 3D `*Beast` Forms**: Collecting 3 Clovers (`Clover Rage`) now swaps the active hero mesh dynamically to its real sculpted 3D `*Beast` model (all 26 `*Beast` rigged GLBs with LOD0/LOD1 + 9 animations) and glowing rage aura.
- **Complete Original Audio (95 OGG Tracks + 19 WAVs)**:
  - **5 Biome Music Tracks**: `Menu`, `SunnyLake`, `FrozenPlains`, `Graveyard`, `NightForest` mapped per stage biome.
  - **60 Character Voice Quips (`Vox`)**: Original lines from `JohnGore`, `JerryGore`, `Santa`, `EasterBunny`, and `EnviroBear` wired to run starts, Beast transformations, boss encounters, kill streaks, hits, and deaths with smart cooldown throttling.
  - **30 Expanded SFX**: Authentic Minigore 2 weapon, melee, pickup, Beast roar, boss, and UI OGG sound effects.

## Verification
- `python tools/mesh_validator.py`: `172/172` GLBs passed (`all_passed=True`).
- `cargo test --release -- --test-threads=1`: 100% passed across all 10 workspace crates (`37` unit + `2` integration).
- `builds\win64\minigore2_remastered.exe --validate-assets`: `100/100` LOD0 models, `72/72` LOD1 models, `94` PNG textures, `19/19` WAVs, and `95/95` OGG tracks verified cleanly.
- Verified live Vulkan screenshots on AMD Radeon RX 5700 (`v15_hero_select.png`, `v15_john_beast.png`, `v15_bear_beast.png`).
