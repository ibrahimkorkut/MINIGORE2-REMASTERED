# MINIGORE2-REMASTERED V1.2 — Clay Diorama Arenas & Hybrid RTX Graphics Engine

All 7 campaign arenas have been rebuilt from the ground up into sculpted **"oyun hamuru" (play-doh clay diorama)** 3D worlds, paired with a brand-new **Hybrid RTX Graphics Engine** (`wgpu 22` Vulkan) and a live tabbed **Graphics & RTX Settings** menu!

---

## What's New in V1.2

### 1. Sculpted 3D Clay Diorama Maps (All 7 Biomes)
- **Cloud-Forged PBR Clay Textures (Colab Tesla T4)**: Seamless multi-scale sculpted clay **Albedo**, **Tangent-Space Normal**, and packed **ORM** (`AO / Roughness / Metallic-Wetness`) maps for all 7 biomes (*Whispering Forest*, *Dark Forest*, *Cursed Graveyard*, *Snowy Wilderness*, *Scorched Desert*, *Abandoned Village*, *Boss Arena*) and shared clay props (`clay_bush`, `clay_night_bush`, `clay_snow_bush`, `clay_stone`, `clay_sandstone`, `clay_wood`, `clay_water_normal`).
- **Blender 5.2 3D Diorama Geometry**:
  - Sculpted flat-arena ground meshes with rising clay outer embankments and crisp `8×8` tiled UVs (zero stretched mobile textures).
  - Puffy layered 3D clay bush clusters, rounded organic beveled river-stone flagstones, sculpted perimeter clay boulders, gnarled dark foreground silhouette dead trees, and glowing ground runes / fiery pentagrams.
  - Dedicated mirror-reflective lakes, frozen ice ponds, and twilight rain puddles.
- **Atmosphere & Lighting**: Diagonal twilight rain streaks, glowing lime-green/gold bioluminescent fireflies, and 16 dynamic point lights illuminating puddles, bushes, and characters.

![Dark Forest Clay Diorama & Planar Reflections](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.2/documentation/v12_dark_forest_rtx.png)
![Whispering Forest Clay Diorama](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.2/documentation/v12_forest_rtx.png)

---

### 2. Hybrid RTX & Full PBR Graphics Pipeline (`engine_renderer`)
- **Real-Time Planar Mirror Reflections**: Dedicated half-resolution mirrored camera pass with clipping plane & animated dual-layer wave ripple normal distortion for lakes, frozen ice, and rain puddles.
- **Screen-Space Ray-Marched Reflections (`SSR`)**: 20-step ray march with 3-step binary refinement on glossy puddles, wet ground pockets, ice, and metallic surfaces.
- **Screen-Space Global Illumination (`SSGI`)**: Clamped 12-tap golden-spiral indirect colored light bounce from muzzle flashes, glowing runes, fireflies, and explosions onto surrounding clay terrain.
- **Clay Crevice `SSAO` & Full PBR**: 10-tap hemisphere contact occlusion, `dpdx`/`dpdy` tangent-space normal mapping, ORM AO/Roughness/Metallic, CPU mipmap chains with up to `16×` anisotropic filtering, and soft clay subsurface wrap shading.
- **4K Vogel-Disk Soft Shadows & Miniature Tilt-Shift DoF**: Configurable shadow map resolution (`512`–`4096`) with 16-tap interleaved-gradient-noise Vogel-disk soft penumbras, plus optional miniature diorama Tilt-Shift depth of field and volumetric mist.

![Snowy Wilderness Clay Diorama](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.2/documentation/v12_snow_rtx.png)

---

### 3. Live Tabbed Settings Menu (`GRAPHICS & RTX` + `AUDIO & GAME`)
- **5 Instant Quality Presets**: **`LOW`**, **`MEDIUM`**, **`HIGH`**, **`ULTRA`**, **`RTX ULTRA`**.
- **10 Live Per-Feature Controls** (no restart required, persisted to `minigore2_config.toml`):
  - *Shadow Quality* (`OFF` / `LOW 1K` / `HIGH 2K` / `4K SOFT`)
  - *Reflections* (`OFF` / `PLANAR` / `RTX SSR`)
  - *RTX GI Light Bounce*, *Clay Crevice SSAO*, *Clay PBR & Normals*
  - *Water & Puddles* (`SIMPLE` / `RIPPLES` / `MIRROR`)
  - *Diorama Tilt-Shift DoF*, *Volumetric Mist*, *HDR Bloom*, *Anisotropic Filter* (`1x`–`16x`)
- Live GPU & FPS readout (`AMD Radeon RX 5700 • Vulkan`) inside the Settings header.

![Tabbed Graphics & RTX Settings](https://raw.githubusercontent.com/ibrahimkorkut/MINIGORE2-REMASTERED/v1.2/documentation/v12_settings_rtx.png)

---

## Verification (`AMD Radeon RX 5700`, Vulkan)
- `python tools/mesh_validator.py`: **74/74** GLBs passed (`0` errors).
- `cargo test --release -- --test-threads=1`: **100% passed across all 10 crates** (`engine_animation` 3, `engine_assets` 5, `engine_audio` 3, `engine_core` 11, `engine_ecs` 2, `engine_net` 3, `engine_physics` 3, `engine_renderer` 11, `engine_scene` 3, `game` 35 unit + 2 integration).
- `builds\win64\minigore2_remastered.exe --validate-assets`: **51/51** LOD0 models, **23/23** LOD1 variants, **207** animation clips, **93/93** textures, **19/19** WAVs verified.
- Live GPU Smoke Tests (`1280×720` Vulkan, `RTX ULTRA`): Dark Forest combat (`65 FPS` HUD), Whispering Forest combat (`46 FPS` HUD), Settings (`51 FPS` HUD).

## Download & Run
Download `MINIGORE2-REMASTERED-v1.2-win64.zip` below, extract anywhere on Windows 10/11 x64, and run `launch.bat` or `minigore2_remastered.exe`.
