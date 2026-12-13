# MINIGORE2-REMASTERED V1.1

Roguelike Run Progression, Weapon Evolutions, Challenges & Boss Telegraph Rings — built on top of Minigore 2's twin-stick shooter combat and P2P Co-op!

## What's New in V1.1

### 1. Roguelike XP, Level-Up & 10 Passive Upgrades
- **Cyan XP Gems (`LootKind::XpGem`)**: Slain zombies (`12 XP`), elites/giants (`28 XP`), and bosses (`80 XP`) drop glowing rotating crystal XP gems pulled by your loot magnet.
- **Level-Up Selection (`GameScreen::LevelUp`)**: Reaching the XP threshold opens a 3-card arcade modal (with `[1]`, `[2]`, `[3]` keyboard shortcuts or card click; uses a non-pausing quick-pick strip in Online Co-op so sessions never desync).
- **10 Run-Scoped Passives (`RunPassiveKind`)**: *Hollow-Point Rounds* (`DMG`), *Hair-Trigger Spring* (`SPD`), *Sleight of Hand* (`RLD`), *Hyper Velocity Barrel* (`VEL`), *Split-Shot Chamber* (`CNT`), *Eagle-Eye Optics* (`CRT`), *Magnetic Vacuum* (`MAG`), *Adrenaline Stride* (`MOV`), *Combat Vitality* (`HP`), and *Ballistic Plating* (`ARM`).
- **HUD Build Visibility**: Top-center cyan XP bar (`LV. N · XP X/Y`), compact top-left **Active Build Strip**, cyan XP dots on the tactical radar, and Run Level / Evolved count on end-of-run screens.

![Level-Up Upgrade Modal](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.1/documentation/ingame_levelup.png)

### 2. 6 Weapon Evolutions & Data-Driven Balance (`assets/data/weapons.json`)
Pairing a **Rank 3+** weapon during a run with its catalyst passive unlocks a signature weapon evolution:
- **Dual Pistol + Eagle-Eye Optics** → **Silver Twin Magnums** (+2 pierce, +45% damage)
- **Pump Shotgun + Split-Shot Chamber** → **Hellfire Flak Cannon** (+4 pellets, heavy knockback, +35% damage)
- **Assault Rifle + Hair-Trigger Spring** → **Hyper Pulse Carbine** (twin parallel pulse rounds, +35% fire rate)
- **Vulcan Minigun + Hyper Velocity Barrel** → **Rotary Rail-Shredder** (high-velocity cyan rail slugs piercing up to 3 enemies)
- **Grenade Launcher + Hollow-Point Rounds** → **Cluster Hellbomb** (+45% blast radius, splits into 4 cluster bomblets)
- **Ripper Chainsaw + Adrenaline Stride** → **Bloodstorm Sawblade** (wide 270° extended arc & +3 HP lifesteal per kill)

### 3. Challenges System (`GameScreen::Challenges`)
- Dedicated **CHALLENGES** menu screen accessible from the 6-button main menu navigation dock.
- 6 persistent challenges with gold rewards and live in-match completion toasts:
  - *Horde Slayer* (`+150G`), *Untouchable Footwork* (`+200G`), *Apex Engineer* (`+250G`), *Buckshot Virtuoso* (`+175G`), *Giant Killer* (`+225G`), and *Relic Scavenger* (`+150G`).

![Challenges Screen](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.1/documentation/ingame_challenges.png)

### 4. Boss Attack Telegraph Rings & Visual Polish
- Bosses in `BossState::Telegraphing` emit pulsing orange/crimson ground warning rings at `leap_target` (for *Leap Shockwave*) or around the boss before attacks execute.

![Combat & Menu Showcase](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.1/documentation/ingame_combat.png)
![Main Menu Dock](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.1/documentation/ingame_menu.png)

## Verification (`AMD Radeon RX 5700`, Vulkan)
- `cargo test --release -p game -- --test-threads=1`: **35 unit + 2 integration tests passed** (`0 failed`).
- `builds\win64\minigore2_remastered.exe --validate-assets`: **51/51** LOD0 models, **23/23** LOD1 variants, **207** animation clips, **67/67** textures, **19/19** WAVs verified.
- Live GPU Smoke Tests (`1280×720` Vulkan): LevelUp modal (`81.9 FPS`), Forest combat (`98.7 FPS`), Main Menu (`94.4 FPS`).

## Download & Run
Download `MINIGORE2-REMASTERED-v1.1-win64.zip` below, extract anywhere on Windows 10/11 x64, and run `launch.bat` or `minigore2_remastered.exe`.
