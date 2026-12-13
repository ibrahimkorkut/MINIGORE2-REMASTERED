# Agent Responsibilities — Minigore 2: Zombies Remastered

| Agent | Role | Owned Paths | Key Deliverables |
|---|---|---|---|
| Agent 1 | Technical Director | `Cargo.toml`, `.cargo/config.toml`, `documentation/**` | Workspace integration, architecture, roadmap, build & progress tracking |
| Agent 2 | Rust Engine Architect | `crates/engine_core/**`, `crates/engine_ecs/**`, `crates/engine_assets/**`, `crates/engine_animation/**`, `crates/engine_physics/**`, `crates/engine_audio/**`, `crates/engine_scene/**` | Core loop, Bevy ECS integration, glTF/GLB & texture loader, skeletal skinning, Rapier3D + SpatialGrid, Kira 3D audio, biome scenes |
| Agent 3 | Graphics & Rendering Engineer | `crates/engine_renderer/**` | wgpu 22 PBR pipeline, 2-cascade shadow maps, GPU instancing, GPU skinning, HDR bloom + ACES tone mapping, egui-wgpu UI pass |
| Agent 4 | Blender Character Artist | `blender/scripts/common_lib.py`, `build_characters.py`, `build_zombies.py`, `build_bosses.py`, `assets/{characters,zombies,bosses}/**` | 3 heroes, 8 zombie classes, 2 bosses (rigged, UV-mapped, animated, LOD0/LOD1 GLBs) |
| Agent 5 | Blender Environment Artist | `blender/scripts/build_props.py`, `build_environments.py`, `assets/environments/**`, `notebooks/**`, `tools/**` | 10 modular props, 7 biome arenas, Colab/Kaggle notebooks, Python texture/validation tools |
| Agent 6 | Weapon & Prop Artist | `blender/scripts/build_weapons.py`, `assets/weapons/**` | 6 weapons + 5 loot pickups (UV-mapped, materials, LODs, GLBs) |
| Agent 7 | Gameplay Programmer | `crates/game/src/{player,weapons,combat,loot,progression,missions,save}/**` | Twin-stick controls, 6 weapons + upgrades, Clover Rage, loot, missions, JSON save/load |
| Agent 8 | Enemy AI Engineer | `crates/game/src/{enemies,bosses}/**` | 8 zombie AI behaviors, 2 boss state machines, distance-tiered swarm AI, wave director |
| Agent 9 | Audio, VFX & UI Specialist | `crates/game/src/{vfx,ui}/**`, `assets/audio/**`, `tools/audio_generator.py` | Layered SFX & BGM, pooled VFX/particles/decals, stylized dark-action HUD/menus/F3 debug |
| Agent 10 | QA & Build Engineer | `tests/**`, `tools/mesh_validator.py`, `builds/win64/**` | Automated Rust/Python test suite, GLB validation, 250+ zombie benchmark, Windows release |
