# Build & Run Guide — Minigore 2: Zombies Remastered

## Prerequisites (Windows 10/11 x64)
- **Rust**: `stable-x86_64-pc-windows-gnu` (verified on `rustc 1.100.1` / `cargo 1.100.1`) with `.cargo/config.toml` configured for `link-self-contained=yes`.
- **Blender**: Blender 5.2.3 LTS (`C:\Program Files\Blender Foundation\Blender 5.2\blender.exe`) for rebuilding `.blend` -> `.glb` assets.
- **Python**: Python 3.13+ for workflow/validation/texture/audio tools.
- **GPU**: Vulkan / DX12 compatible GPU (verified on AMD Radeon RX 5700 via Vulkan).

## Build & Test Commands (PowerShell 5.1)
```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;" + $env:PATH
Set-Location "C:\Users\ibrahim\Desktop\minigore2_remastered"

# Run full workspace unit + integration tests
cargo test --workspace

# Build optimized release binary
cargo build --release
```

## CLI Verification Modes
```powershell
# Verify all 41 GLB models, 13 LOD1s, 117 animation clips, 33 textures, and 19 WAV files
.\target\release\minigore2_remastered.exe --validate-assets

# Run 250-zombie swarm headless benchmark (300 ticks)
.\target\release\minigore2_remastered.exe --benchmark-swarm 250

# Run live GPU window smoke test (10 rendered frames with shadows, bloom, skinning, HUD)
.\target\release\minigore2_remastered.exe --smoke-test-frames 10
```

## Running the Packaged Game
Launch `builds\win64\launch.bat` or `builds\win64\minigore2_remastered.exe` directly from `builds\win64\` (which contains `assets/`).

## Controls
- **WASD / Arrow Keys / Left Stick**: Move
- **Mouse / Right Stick**: Twin-stick Aim
- **Left Click / Right Trigger**: Fire Weapon
- **1–6 / Mouse Wheel**: Switch Weapon
- **R**: Reload
- **Space / Left Shift**: Dash (with brief invulnerability frames)
- **Q / E**: Activate Clover Rage (at 3 Clovers)
- **Ctrl + Mouse Wheel**: Camera Zoom
- **F3**: Toggle Performance & GPU Debug Profiler
- **Esc**: Pause / Resume
