# Minigore 2: Zombies Remastered — V1.3 (Perimeter Fences & Extended Clay Horizons)

Release **V1.3** adds iconic stylized Minigore 2 wooden perimeter fences matching the playable arena boundaries in every biome, hard physics/dash containment so nothing escapes the fenced yard, and a vastly expanded `160m × 160m` sculptural clay diorama landscape continuing seamlessly past the fence into atmospheric horizon fog.

---

## What's New in V1.3

### 1. Iconic Tapered Double-Rail Wooden Fences (All 7 Biomes)
- **Authentic Silhouette**: Built `add_minigore_fence_perimeter` in `blender/scripts/common_lib.py` featuring upward-flaring flat trapezoidal wooden posts and dual chunky beveled horizontal rails with diagonal protruding ends.
- **Warm Honey-Timber PBR Look**: Generated seamless `clay_fence_wood_albedo.png` paired with clay normal & ORM maps so fence planks stand out clearly across bright snow, dark rain puddles, sunny grass, and desert sand.
- **Clean Indoor Reflections**: Dark Forest puddles and Forest lakes now reflect the surrounding wooden fence line in real time under `HIGH` / `ULTRA` / `RTX ULTRA` graphics presets.

### 2. Exact Visual Fence <-> Rapier3D Containment Sync
- Synchronized `arena_half_extents` and spawn portals across `crates/engine_scene/src/scene_loader.rs` and `blender/scripts/build_environments.py` (`Forest` `28.0m`, `Graveyard` `27.0m`, `SnowyWilderness` `29.0m`, `Desert` `30.0m`, `AbandonedVillage` `28.0m`, `DarkForest` `28.0m`, `BossArena` `26.0m`).
- Positioned the fence inner face flush with `PhysicsWorld::add_arena_bounds` and added an explicit post-move safety clamp (`clamp_player_to_fence`) in `crates/game/src/simulation.rs` for solo players and co-op peers so walking, sliding, or dashing can never cross outside the fence.
- Added automated test `player_cannot_escape_fence_bounds_in_any_biome` verifying containment and in-bounds portals/props across all 7 biomes.

### 3. `160m × 160m` Continuing Outer Clay Diorama Horizon
- Expanded ground meshes across all 7 arenas from `~66m` to **`160m × 160m`** (`44×44` grid, flat `z = 0` inside the fence, rolling clay hills beyond `±(half + 1.4m)`, forced upward normals `ny > +0.97`).
- Populated dense 360-degree exterior scenery outside every fence wall (`OuterPine` trees, `OuterDeadTree` silhouettes, puffy clay bushes, boulders/mesas, and glowing forest spores / magma embers) anchored directly to `sample_outer_ground_height`, eliminating hard horizon cutoffs.

### 4. Verification Showcase & CLI Flag
- Added `--smoke-near-fence` CLI option to `minigore2_remastered.exe` for automated edge-camera GPU capture.
- Verified on **AMD Radeon RX 5700 (Vulkan)** (`RTX ULTRA`):
  - **Whispering Forest (`v13_fence_forest.png`)**: `88 FPS`
  - **Dark Forest (`v13_fence_dark_forest.png`)**: `78 FPS`
  - **Snowy Wilderness (`v13_fence_snow.png`)**: `117 FPS`
- Full asset & binary validation passed (`74/74` GLBs in `mesh_validator.py`; `51/51` LOD0, `23/23` LOD1, `207` animation clips, `94/94` PNGs, `19/19` WAVs via `minigore2_remastered.exe --validate-assets`).
