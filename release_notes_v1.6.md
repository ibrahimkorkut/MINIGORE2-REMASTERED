# MINIGORE 2: ZOMBIES REMASTERED — V1.6 (Full Arsenal, 31 Enemies, 10 Bosses, Companions & Arena Merchant)

A massive content expansion bringing every remaining weapon, dual-wield overdrive, melee weapon class, companion summoner, gore physics chunk, elite boss, and themed enemy archetype from Minigore 2 into the custom Rust + Vulkan PBR engine.

## What's New in V1.6

- **15 Weapons & 5 Distinct Melee Classes**:
  - Added **9 new weapons** alongside the original 6: *Super Shotgun* (`10` pellets), *Sheep Launcher* (homing hopping explosive sheep), *Penguin Pistol* (cryo chilling rounds), *Cossack Bomb* (bouncing high-explosive), *Woodsman Axe*, *Silver Axe* (`+50%` boss bonus), *War Hammer* (360° stun slam), *Pirate Sabre* (`+22%` crit chance), and *Broad Sword* (extended wide cleave).
  - Rendered **9 new clay-lit UI thumbnails** and updated `Draw Weapon Select` to a crisp scrollable 3-column arsenal alongside a 2-row 15-slot HUD hotbar (`1–9`, `0`, click, or mouse wheel).
- **Real 3D Dual-Wield Weapons & Overdrive**:
  - Reaching Lv.5 weapon mastery, evolving a weapon, or looting a **Soul Box** / **Mega Loot** swaps your equipped 3D weapon model to its authentic dual-wield GLB variant (`WeaponDwShotgun`, `WeaponDwSuperShotgun`, `WeaponDwMachineGun`, `WeaponDwM60`, `WeaponDwMinigun`, `WeaponDwGrenadeLauncher`, `WeaponDwSheepLauncher`) with `+30%` fire rate and extra projectiles.
- **31 Enemy Archetypes & 10 Giant Bosses**:
  - Added **15 themed enemies** (*Alligator*, *Vulture*, *Feral Sheep*, *Domovoi*, *Greedy Goblin*, *Evil Guard*, *Blind Walker*, *Undead Elf*, *Cursed Jester*, *Zombie Grandpa*, *Zombie Grandma*, *Zombie Jenny*, *Zombie Jerry*, *Undead Bear*, *Zombieville Mob*) distributed dynamically across all 7 biomes.
  - Added **6 massive bosses** (*Metusalem* — final Boss Arena ruler, *Wormwolf* — articulated multi-segment `WormwolfBody` trail beast, *Cossack General*, *Cossack Giant*, *Pork Giant*, *Furry Giant*).
- **Allied Companions, Arena Merchant Camp & Flying Meat Chunks**:
  - **Soul Boxes** & **Mega Loot** drops summon orbiting auto-firing **Companions** (*Guardian Demon*, *Mini Reaper*, *Battle Penguin*).
  - Every arena features an interactive **Merchant Camp** (`prop_merchant_store`, `prop_merchant_wagon`, `prop_merchant_idle`) — press **`[E]`** nearby with `100G` for instant HP heal, `+50%` ammo refill, and a 24s *Guardian Demon* escort.
  - Explosive and melee kills now eject bouncing 3D `vfx_meat_chunks` gib particles across the clay arenas.

## Verified Checks (2026-12-15)
- `python tools/mesh_validator.py`: **242 / 242 GLBs passed** (`0` failures; `149` logical models)
- `cargo test --release -- --test-threads=1`: **10 workspace crates (`39` game unit + `2` integration tests) passed** (`0` failures)
- `builds\win64\minigore2_remastered.exe --validate-assets`: **149/149** LOD0, **93/93** LOD1, **94** PNGs, **19/19** WAVs, and **95/95** OGGs validated cleanly
- Live **AMD Radeon RX 5700 (Vulkan)** GPU screenshots verified (`v16_weapons.png`, `v16_combat_showcase.png`)
