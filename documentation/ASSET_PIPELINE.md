# Asset Pipeline — Minigore 2: Zombies Remastered

## Overview
All 3D models, rigs, animations, LODs, textures, and audio assets are 100% original creations produced locally via Blender 5.2.3 LTS Python automation and Python PBR/audio generators, with optional Google Colab and Kaggle GPU/TPU notebooks for AI-assisted concept and texture expansion.

## Blender 5.2 Studio (`blender/scripts/`)
- `common_lib.py`: Clean factory scene reset, beveled bmesh geometry, deterministic box UV mapping, Principled BSDF materials, 14-bone humanoid/creature skeleton, rigid-group vertex weighting, 9 NLA-pushed animation clips (`Idle`, `Walk`, `Run`, `Shoot`, `Reload`, `Attack`, `Hit`, `Death`, `Special`), LOD0 + LOD1 (`Decimate` 0.45 ratio) GLB 2.0 export, and `.blend` project saving.
- `build_characters.py`: `john_hero`, `jenny_hunter`, `ranger_warden` (LOD0 + LOD1 + 14 joints + 9 animations).
- `build_zombies.py`: `zombie_basic`, `zombie_fast`, `zombie_heavy`, `zombie_ranged`, `zombie_explosive`, `zombie_armored`, `zombie_elite`, `zombie_giant` (LOD0 + LOD1 + 14 joints + 9 animations).
- `build_bosses.py`: `boss_lumberjack_titan`, `boss_necromancer_lord` (LOD0 + LOD1 + 14 joints + 9 animations).
- `build_weapons.py`: 6 weapons (`weapon_pistol`, `weapon_shotgun`, `weapon_assault_rifle`, `weapon_minigun`, `weapon_grenade_launcher`, `weapon_chainsaw`) + 5 loot pickups (`loot_coin`, `loot_medkit`, `loot_ammo_crate`, `loot_clover_powerup`, `loot_chest`).
- `build_props.py` & `build_environments.py`: 10 modular props + 7 biome arena terrains (`env_forest`, `env_graveyard`, `env_snowy_wilderness`, `env_desert`, `env_abandoned_village`, `env_dark_forest`, `env_boss_arena`).
- `build_all.py` & `render_previews.py`: Generates all 41 `.blend` files, 54 `.glb` files, `assets/asset_manifest.json`, `blender/exports/export_report.json`, and `blender/exports/previews/showcase_preview.png`.

## Google Colab & Kaggle AI Pipeline (`notebooks/` & `tools/`)
- 7 nbformat v4 notebooks (`01_character_generation.ipynb` .. `07_asset_export.ipynb`) featuring CUDA/TPU/CPU auto-detection, VRAM/license verification (TripoSR, InstantMesh, SDXL, Real-ESRGAN), persistent Drive/Kaggle storage, and zero embedded secrets.
- `tools/texture_generator.py`: Generates 33 seamless 512x512 RGB PBR maps (albedo, normal, roughness) + 3 RGBA VFX sprites.
- `tools/audio_generator.py`: Generates 19 44.1 kHz 16-bit PCM WAV files (weapon fire, reload, explosion, zombie vocal/hit/death, UI, Clover Rage, boss roar, menu & combat BGM).
- `tools/mesh_validator.py`: Binary GLB 2.0 validator checking headers, attributes (`POSITION`, `NORMAL`, `TEXCOORD_0`, `JOINTS_0`, `WEIGHTS_0`), skins, animations, LOD0/LOD1 pairs, and triangle budgets -> `documentation/ASSET_VALIDATION_REPORT.json`.

## Rebuilding Assets Locally
```powershell
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" --background --python blender/scripts/build_all.py
python tools/texture_generator.py
python tools/audio_generator.py
python tools/asset_exporter.py
python tools/mesh_validator.py
```
