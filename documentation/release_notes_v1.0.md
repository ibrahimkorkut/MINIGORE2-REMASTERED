# MINIGORE2-REMASTERED V1.0

Inaugural full release of **MINIGORE 2: ZOMBIES REMASTERED** — a modern 3D top-down twin-stick shooter built on a custom **10-crate Rust engine** (`wgpu 22`, `Bevy ECS`, `Rapier3D`, `Kira`, `egui-wgpu`, `iroh 1.7`) with **Blender 5.2** assets.

![Main Menu Diorama](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_menu.png)

## What's Inside V1.0

### Custom Rust Engine & Vulkan PBR Graphics
- **Forward PBR Pipeline (`wgpu 22`)**: Cook-Torrance GGX shading, 2-cascade `2048×2048` PCF shadows, GPU skinning (`64` joints), GPU instancing, LOD0/LOD1 mesh switching, frustum culling, HDR bloom, ACES tonemapping, weather particles & dynamic point lights.
- **High-FPS Input Latch & Telemetry**: Reliable `R` reload, `Shift` dash, `Q`/`Space` Clover Rage, and `1–6` weapon hotkeys even at `140+ FPS`, plus an `F3` live profiler.

| Daytime Forest Combat | Night & Rain Dark Forest |
|---|---|
| ![Forest Combat](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_combat.png) | ![Night Combat](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_night_combat.png) |

### Campaign (Stage 1 → Stage 7) & Endless Survival
- **Sequential Campaign Unlocking**: Start on **Stage 1 · Whispering Forest** and defeat each stage's boss & mission objectives to sequentially unlock all 7 arenas (*Cursed Graveyard*, *Snowy Wilderness*, *Scorched Desert*, *Abandoned Village*, *Dark Forest*, *Necro Boss Arena*).
- **Endless Mode**: Continuous wave scaling with boss encounters every 3rd wave.

![Stage 1 to 7 Progression](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_stages.png)

### 2–4 Player Portless P2P Online Co-op (`iroh 1.7`)
- **Zero Port Forwarding**: Host creates an **`MG2-...` Room Code**; friends join directly from **ONLINE CO-OP -> JOIN ROOM**.
- **Campaign & Endless in Co-op**: Host-authoritative simulation (`30 Hz` snapshots), client movement prediction, RTT ping readout, shared loot, and player-count wave scaling.
- **Downed & `[E]` Revive**: Downed players enter a `20s` bleedout timer; teammates stand within `2.4m` and hold **`[E]`** (`2.5s`) to revive at 50% HP.

![Online Co-op Lobby](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_online_lobby.png)

### Heroes, Arsenal, Armory Shop & 3D UI Thumbnails
- **3 Playable Heroes**: *John Gore*, *Jenny Hunter*, *Ranger Warden*.
- **6 Upgradeable Weapons (Lv. 1–5)**: *Dual Pistol*, *Pump Shotgun*, *Assault Rifle*, *Vulcan Minigun*, *Grenade Launcher*, *Ripper Chainsaw*.
- **20 Studio 3D Thumbnails**: Blender 5.2 rendered hero portraits, weapon silhouettes, passive icons (Medkit, Agility Boots, Armor Shield, Loot Magnet), and live Vulkan stage map previews.

| Hero Select | Starting Weapon | Armory Shop |
|---|---|---|
| ![Hero Select](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_heroes.png) | ![Weapon Select](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_weapons.png) | ![Armory Shop](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.0/documentation/ingame_shop.png) |

---

## Portable Windows x64 Download
1. Download **`MINIGORE2-REMASTERED-v1.0-win64.zip`** below.
2. Extract and double-click `launch.bat` or `minigore2_remastered.exe`.
