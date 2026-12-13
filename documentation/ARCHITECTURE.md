# Engine & Game Architecture — Minigore 2: Zombies Remastered

## Overview
A custom modular Rust game engine built as a Cargo workspace around `bevy_ecs`, `wgpu 22`, `rapier3d`, `winit 0.30`, `kira`, `gltf`, and `egui 0.29`, paired with a 100% original Blender 5.2 procedural 3D asset studio and optional Colab/Kaggle AI texture/mesh notebooks.

## Crate Dependency Graph
```text
game
 ├── engine_core        (winit 0.30 window, game loop, fixed timestep, gilrs + kbm input, config, tracing)
 ├── engine_ecs         (bevy_ecs 0.14 world, schedules, Transform/Velocity/RenderMesh/AnimatedRig, DebugMetrics)
 ├── engine_assets      (gltf 1.4 GLB mesh/skin/clip loader, image 0.25 textures, LOD manifest registry)
 ├── engine_animation   (skeletal hierarchy evaluation, cross-fade clip blending, Mat4x64 GPU skinning palette)
 ├── engine_physics     (rapier3d 0.22 rigidbody/colliders/raycasts/overlap + 2D SpatialGrid for O(1) swarm separation)
 ├── engine_audio       (kira 0.9 sound cache, 3D distance attenuation & stereo panning, graceful headless fallback)
 ├── engine_scene       (7 BiomeId definitions, fog/lighting/grading, prop scatter, frustum & LOD helpers)
 └── engine_renderer    (wgpu 22 PBR, 2-cascade PCF shadows, GPU instancing + skinning, HDR bloom + ACES, egui-wgpu)
```

## Rendering Pipeline (wgpu 22)
1. **Shadow Pass (`Depth32Float`, 2048x2048 x 2 cascades)**: Directional sun/moon shadow maps updated per frame with frustum-fit orthographic projections.
2. **HDR Geometry Pass (`Rgba16Float` + `Depth32Float`)**:
   - Instanced static & dynamic meshes (`InstanceRaw`: 4x4 model matrix, RGBA tint, hit_flash).
   - Skinned rigged characters/zombies/bosses (`JointPalette`: up to 64 bone matrices per rig).
   - Cook-Torrance PBR + 3x3 PCF cascaded shadow sampling + exponential distance fog + up to 8 dynamic point lights (muzzle flashes, explosions, lanterns).
3. **Post-Processing Pass**:
   - Threshold bright-pass + separable Gaussian bloom blur.
   - ACES filmic tone mapping + per-biome color grading + subtle combat vignette to swapchain surface.
4. **UI Overlay Pass**:
   - `egui-wgpu 0.29` (`rpass.forget_lifetime()`) rendering stylized dark-action menus, HUD, tactical radar, and F3 performance profiler.
