#!/usr/bin/env python3
"""GPU-accelerated seamless tileable 'oyun hamuru' (sculpted play-doh / clay diorama) PBR texture forge.
Generates 2048x2048 Albedo, Tangent-Space Normal, and ORM (R=AO, G=Roughness, B=Metallic/Wetness)
for all 7 Minigore 2 Remastered biomes, plus 1024x1024 shared clay prop/water textures.
Runs on PyTorch CUDA (Kaggle GPU / Colab GPU) and falls back cleanly if CPU-only.
"""

import math
import os
import time
import numpy as np
from PIL import Image
import torch
import torch.nn.functional as F

OUT_DIR = os.environ.get("CLAY_OUT_DIR", ".")
os.makedirs(OUT_DIR, exist_ok=True)

DEVICE = torch.device("cuda" if torch.cuda.is_available() else "cpu")
print(f"[ClayForge] Device: {DEVICE}" + (f" ({torch.cuda.get_device_name(0)})" if torch.cuda.is_available() else ""))


def _hash2(ix: torch.Tensor, iy: torch.Tensor, seed: int) -> torch.Tensor:
    """Deterministic periodic integer lattice hash -> [0, 1)."""
    n = (ix * 374761393 + iy * 668265263 + seed * 1442695041) & 0x7FFFFFFF
    n = (n ^ (n >> 13)) * 1274126177
    n = (n ^ (n >> 16)) & 0x7FFFFFFF
    return n.float() / 2147483647.0


def _fade(t: torch.Tensor) -> torch.Tensor:
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0)


def tileable_value_noise(size: int, freq: int, seed: int, device=DEVICE) -> torch.Tensor:
    """Seamless periodic 2D value noise in [0, 1] of shape (size, size)."""
    coords = torch.arange(size, device=device, dtype=torch.float32) / float(size) * float(freq)
    gy, gx = torch.meshgrid(coords, coords, indexing="ij")
    ix0 = torch.floor(gx).long() % freq
    iy0 = torch.floor(gy).long() % freq
    ix1 = (ix0 + 1) % freq
    iy1 = (iy0 + 1) % freq

    fx = _fade(gx - torch.floor(gx))
    fy = _fade(gy - torch.floor(gy))

    v00 = _hash2(ix0, iy0, seed)
    v10 = _hash2(ix1, iy0, seed)
    v01 = _hash2(ix0, iy1, seed)
    v11 = _hash2(ix1, iy1, seed)

    nx0 = v00 * (1.0 - fx) + v10 * fx
    nx1 = v01 * (1.0 - fx) + v11 * fx
    return nx0 * (1.0 - fy) + nx1 * fy


def tileable_fbm(size: int, base_freq: int, octaves: int, seed: int, persistence: float = 0.5) -> torch.Tensor:
    """Periodic multi-octave FBM normalized roughly to [0, 1]."""
    acc = torch.zeros((size, size), device=DEVICE, dtype=torch.float32)
    amp = 1.0
    norm = 0.0
    freq = base_freq
    for o in range(octaves):
        acc = acc + tileable_value_noise(size, freq, seed + o * 131) * amp
        norm += amp
        amp *= persistence
        freq = min(freq * 2, size // 2)
    return acc / max(norm, 1e-6)


def tileable_worley(size: int, cells: int, seed: int, jitter: float = 0.85) -> tuple[torch.Tensor, torch.Tensor]:
    """Seamless periodic Worley cellular distance (F1, F2-F1) in [0, 1] for clay pebbles/clumps."""
    coords = torch.arange(size, device=DEVICE, dtype=torch.float32) / float(size) * float(cells)
    gy, gx = torch.meshgrid(coords, coords, indexing="ij")
    ix = torch.floor(gx).long()
    iy = torch.floor(gy).long()
    fx = gx - ix.float()
    fy = gy - iy.float()

    f1 = torch.full((size, size), 10.0, device=DEVICE, dtype=torch.float32)
    f2 = torch.full((size, size), 10.0, device=DEVICE, dtype=torch.float32)

    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            cx = (ix + dx) % cells
            cy = (iy + dy) % cells
            ox = 0.5 + (_hash2(cx, cy, seed) - 0.5) * jitter
            oy = 0.5 + (_hash2(cx, cy, seed + 97) - 0.5) * jitter
            px = float(dx) + ox - fx
            py = float(dy) + oy - fy
            d = torch.sqrt(px * px + py * py + 1e-7)
            f2 = torch.minimum(f2, torch.maximum(f1, d))
            f1 = torch.minimum(f1, d)

    return torch.clamp(f1, 0.0, 1.4), torch.clamp(f2 - f1, 0.0, 1.4)


def domain_warp(field: torch.Tensor, strength_px: float, seed: int) -> torch.Tensor:
    """Seamless periodic UV domain warp for organic sculpted clay swirls."""
    size = field.shape[0]
    wx = (tileable_fbm(size, 6, 3, seed) - 0.5) * 2.0 * strength_px
    wy = (tileable_fbm(size, 6, 3, seed + 503) - 0.5) * 2.0 * strength_px

    idx = torch.arange(size, device=DEVICE, dtype=torch.float32)
    gy, gx = torch.meshgrid(idx, idx, indexing="ij")
    sx = torch.remainder(gx + wx, float(size))
    sy = torch.remainder(gy + wy, float(size))

    x0 = torch.floor(sx).long() % size
    y0 = torch.floor(sy).long() % size
    x1 = (x0 + 1) % size
    y1 = (y0 + 1) % size
    tx = sx - torch.floor(sx)
    ty = sy - torch.floor(sy)

    v00 = field[y0, x0]
    v10 = field[y0, x1]
    v01 = field[y1, x0]
    v11 = field[y1, x1]
    return (v00 * (1.0 - tx) + v10 * tx) * (1.0 - ty) + (v01 * (1.0 - tx) + v11 * tx) * ty


def height_to_normal_and_ao(height: torch.Tensor, strength: float = 6.5, ao_power: float = 1.25) -> tuple[torch.Tensor, torch.Tensor]:
    """Computes multi-scale seamless Sobel tangent-space normal map (H,W,3 in [0,1]) and cavity AO."""
    h = height.unsqueeze(0).unsqueeze(0)  # (1, 1, H, W)
    kx = torch.tensor([[-1.0, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]], device=DEVICE).view(1, 1, 3, 3) / 8.0
    ky = torch.tensor([[-1.0, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]], device=DEVICE).view(1, 1, 3, 3) / 8.0

    def _sobel(field_4d: torch.Tensor, mult: float):
        fp = F.pad(field_4d, (1, 1, 1, 1), mode="circular")
        return F.conv2d(fp, kx) * mult, F.conv2d(fp, ky) * mult

    dx_fine, dy_fine = _sobel(h, strength)

    # 4x downsampled macro Sobel upsampled back so broad clay mounds produce rich relief!
    h_macro = F.avg_pool2d(h, kernel_size=4, stride=4)
    dx_m, dy_m = _sobel(h_macro, strength * 2.6)
    dx_macro = F.interpolate(dx_m, size=height.shape, mode="bilinear", align_corners=False)
    dy_macro = F.interpolate(dy_m, size=height.shape, mode="bilinear", align_corners=False)

    dx = (dx_fine * 0.55 + dx_macro * 0.85).squeeze(0).squeeze(0)
    dy = (dy_fine * 0.55 + dy_macro * 0.85).squeeze(0).squeeze(0)
    nz = torch.ones_like(dx)

    # OpenGL/glTF tangent space (+X right, +Y up -> flip dy)
    nx = -dx
    ny = dy
    inv_len = torch.rsqrt(nx * nx + ny * ny + nz * nz + 1e-8)
    normal = torch.stack([nx * inv_len * 0.5 + 0.5, ny * inv_len * 0.5 + 0.5, nz * inv_len * 0.5 + 0.5], dim=-1)

    # Multi-radius cavity AO via blurred height difference
    h_blur = F.avg_pool2d(F.pad(h, (8, 8, 8, 8), mode="circular"), kernel_size=17, stride=1).squeeze(0).squeeze(0)
    cavity = torch.clamp((h_blur - height) * 4.2, 0.0, 1.0)
    ao = torch.clamp(1.0 - torch.pow(cavity, ao_power) * 0.62, 0.35, 1.0)
    return torch.clamp(normal, 0.0, 1.0), ao


def save_rgb(tensor_hw3: torch.Tensor, filename: str):
    arr = (torch.clamp(tensor_hw3, 0.0, 1.0) * 255.0).byte().cpu().numpy()
    Image.fromarray(arr, mode="RGB").save(os.path.join(OUT_DIR, filename), optimize=True)


def lerp_color(c0: tuple[float, float, float], c1: tuple[float, float, float], t: torch.Tensor) -> torch.Tensor:
    t3 = torch.clamp(t, 0.0, 1.0).unsqueeze(-1)
    a = torch.tensor(c0, device=DEVICE, dtype=torch.float32).view(1, 1, 3)
    b = torch.tensor(c1, device=DEVICE, dtype=torch.float32).view(1, 1, 3)
    return a * (1.0 - t3) + b * t3


def generate_biome_pbr(
    name: str,
    size: int,
    seed: int,
    base_dark: tuple[float, float, float],
    base_mid: tuple[float, float, float],
    accent_color: tuple[float, float, float],
    wet_tint: tuple[float, float, float],
    dry_roughness: float,
    wet_roughness: float,
    puddle_threshold: float,
    clay_bump_strength: float,
    cell_scale: int = 18,
):
    t0 = time.time()
    macro = domain_warp(tileable_fbm(size, 4, 4, seed), size * 0.035, seed + 17)
    mid = domain_warp(tileable_fbm(size, 10, 3, seed + 201), size * 0.018, seed + 233)
    painterly_patch = domain_warp(tileable_fbm(size, 7, 3, seed + 331), size * 0.028, seed + 373)
    micro_thumb = tileable_fbm(size, 48, 3, seed + 409)  # Soft sculpted play-doh thumbprint micro texture

    f1, _ = tileable_worley(size, cell_scale, seed + 613, jitter=0.92)
    # Very gentle rounded clay mounds (no sharp polygonal web borders!)
    clay_mounds = torch.clamp(1.0 - (f1 * 1.1) ** 1.4, 0.0, 1.0)

    # Wetness / puddle pockets
    wet_noise = domain_warp(tileable_fbm(size, 4, 3, seed + 887), size * 0.03, seed + 911)
    puddle_mask = torch.sigmoid((wet_noise - puddle_threshold) * 24.0)

    # Smooth painterly clay heightfield (broad swells + gentle clay lumps + thumbprint micro)
    dry_height = macro * 0.48 + mid * 0.34 + clay_mounds * 0.10 + micro_thumb * 0.08
    height = dry_height * (1.0 - puddle_mask * 0.90) + 0.28 * puddle_mask

    normal, ao = height_to_normal_and_ao(height, strength=clay_bump_strength * 2.2)

    # Smooth hand-painted play-doh color layering (zero Voronoi webs!)
    col = lerp_color(base_dark, base_mid, torch.clamp(macro * 0.72 + mid * 0.28, 0.0, 1.0))
    accent_mask = torch.sigmoid((painterly_patch - 0.56) * 9.0) * 0.85
    col = col * (1.0 - accent_mask.unsqueeze(-1)) + torch.tensor(accent_color, device=DEVICE).view(1, 1, 3) * accent_mask.unsqueeze(-1)

    # Subtle ambient crevice tint + warm/wet darkening in puddles
    col = col * (0.82 + 0.22 * ao.unsqueeze(-1))
    wet_rgb = torch.tensor(wet_tint, device=DEVICE).view(1, 1, 3)
    col = col * (1.0 - puddle_mask.unsqueeze(-1) * 0.40) + wet_rgb * (puddle_mask.unsqueeze(-1) * 0.40)

    # Roughness: dry sculpted clay (0.60-0.84) vs glossy reflective puddles (0.06-0.12)
    rough = dry_roughness + (micro_thumb - 0.5) * 0.10 - clay_mounds * 0.05
    rough = torch.clamp(rough, 0.45, 0.94)
    rough = rough * (1.0 - puddle_mask) + wet_roughness * puddle_mask

    metallic = torch.clamp(puddle_mask * 0.14, 0.0, 0.20)
    orm = torch.stack([ao, rough, metallic], dim=-1)

    save_rgb(col, f"{name}_albedo.png")
    save_rgb(normal, f"{name}_normal.png")
    save_rgb(orm, f"{name}_orm.png")
    print(f"[ClayForge] {name} ({size}x{size}) done in {time.time() - t0:.2f}s")


def generate_prop_pbr(name: str, size: int, seed: int, c0, c1, c_hi, roughness_base: float, cell_scale: int, bump: float):
    macro = domain_warp(tileable_fbm(size, 5, 4, seed), size * 0.03, seed + 19)
    mid = domain_warp(tileable_fbm(size, 10, 3, seed + 307), size * 0.018, seed + 353)
    micro = tileable_fbm(size, 36, 2, seed + 701)

    height = macro * 0.55 + mid * 0.35 + micro * 0.10
    normal, ao = height_to_normal_and_ao(height, strength=bump * 1.45)

    # Smooth matte painterly play-doh shading (zero polka dots)
    col = lerp_color(c0, c1, torch.clamp(macro * 0.72 + mid * 0.28, 0.0, 1.0))
    hi_mask = torch.sigmoid((mid - 0.58) * 8.0) * 0.70
    col = col * (1.0 - hi_mask.unsqueeze(-1)) + torch.tensor(c_hi, device=DEVICE).view(1, 1, 3) * hi_mask.unsqueeze(-1)
    col = col * (0.84 + 0.18 * ao.unsqueeze(-1))

    rough = torch.clamp(roughness_base + (micro - 0.5) * 0.08 - mid * 0.05, 0.35, 0.90)
    metallic = torch.zeros_like(rough)
    orm = torch.stack([ao, rough, metallic], dim=-1)

    save_rgb(col, f"{name}_albedo.png")
    save_rgb(normal, f"{name}_normal.png")
    save_rgb(orm, f"{name}_orm.png")
    print(f"[ClayForge] prop {name} ({size}x{size}) done")


def generate_water_normal(filename: str, size: int, seed: int):
    w1 = domain_warp(tileable_fbm(size, 10, 4, seed), size * 0.022, seed + 41)
    w2 = tileable_fbm(size, 22, 3, seed + 179)
    height = w1 * 0.65 + w2 * 0.35
    normal, _ = height_to_normal_and_ao(height, strength=2.6)
    save_rgb(normal, filename)


def main():
    # 1. All 7 Biome 2048x2048 Sculpted Clay Diorama Grounds
    biomes = [
        dict(
            name="forest",
            size=1024,
            seed=101,
            base_dark=(0.14, 0.32, 0.14),
            base_mid=(0.24, 0.52, 0.20),
            accent_color=(0.36, 0.64, 0.24),
            wet_tint=(0.11, 0.26, 0.22),
            dry_roughness=0.72,
            wet_roughness=0.07,
            puddle_threshold=0.63,
            clay_bump_strength=5.6,
            cell_scale=18,
        ),
        dict(
            name="dark_forest",
            size=1024,
            seed=202,
            base_dark=(0.08, 0.13, 0.20),
            base_mid=(0.14, 0.22, 0.29),
            accent_color=(0.16, 0.33, 0.22),
            wet_tint=(0.06, 0.11, 0.18),
            dry_roughness=0.66,
            wet_roughness=0.06,
            puddle_threshold=0.56,
            clay_bump_strength=6.0,
            cell_scale=16,
        ),
        dict(
            name="graveyard",
            size=1024,
            seed=303,
            base_dark=(0.12, 0.15, 0.21),
            base_mid=(0.20, 0.25, 0.30),
            accent_color=(0.18, 0.31, 0.25),
            wet_tint=(0.09, 0.14, 0.20),
            dry_roughness=0.70,
            wet_roughness=0.07,
            puddle_threshold=0.58,
            clay_bump_strength=5.6,
            cell_scale=20,
        ),
        dict(
            name="snowy_wilderness",
            size=1024,
            seed=404,
            base_dark=(0.58, 0.72, 0.86),
            base_mid=(0.80, 0.90, 0.98),
            accent_color=(0.94, 0.97, 1.00),
            wet_tint=(0.38, 0.62, 0.82),
            dry_roughness=0.58,
            wet_roughness=0.06,
            puddle_threshold=0.61,
            clay_bump_strength=4.8,
            cell_scale=14,
        ),
        dict(
            name="desert",
            size=1024,
            seed=505,
            base_dark=(0.64, 0.44, 0.24),
            base_mid=(0.84, 0.62, 0.34),
            accent_color=(0.92, 0.72, 0.42),
            wet_tint=(0.54, 0.38, 0.22),
            dry_roughness=0.78,
            wet_roughness=0.14,
            puddle_threshold=0.74,
            clay_bump_strength=5.0,
            cell_scale=16,
        ),
        dict(
            name="abandoned_village",
            size=1024,
            seed=606,
            base_dark=(0.20, 0.20, 0.18),
            base_mid=(0.34, 0.31, 0.26),
            accent_color=(0.24, 0.36, 0.22),
            wet_tint=(0.14, 0.16, 0.17),
            dry_roughness=0.72,
            wet_roughness=0.07,
            puddle_threshold=0.59,
            clay_bump_strength=5.8,
            cell_scale=20,
        ),
        dict(
            name="boss_arena",
            size=1024,
            seed=707,
            base_dark=(0.10, 0.08, 0.10),
            base_mid=(0.19, 0.14, 0.16),
            accent_color=(0.38, 0.14, 0.10),
            wet_tint=(0.12, 0.09, 0.12),
            dry_roughness=0.62,
            wet_roughness=0.07,
            puddle_threshold=0.57,
            clay_bump_strength=6.2,
            cell_scale=18,
        ),
    ]

    import sys
    props_only = "--props-only" in sys.argv
    if not props_only:
        for b in biomes:
            generate_biome_pbr(**b)

    # 2. Shared 1024x1024 Sculpted Clay Prop Textures
    generate_prop_pbr("clay_bush", 1024, 801, (0.14, 0.38, 0.14), (0.26, 0.58, 0.20), (0.42, 0.74, 0.26), 0.68, 12, 5.2)
    generate_prop_pbr("clay_night_bush", 1024, 802, (0.09, 0.22, 0.16), (0.16, 0.36, 0.22), (0.26, 0.52, 0.26), 0.64, 12, 5.2)
    generate_prop_pbr("clay_snow_bush", 1024, 803, (0.50, 0.68, 0.82), (0.74, 0.88, 0.96), (0.94, 0.98, 1.00), 0.55, 10, 4.4)
    generate_prop_pbr("clay_stone", 1024, 804, (0.25, 0.29, 0.34), (0.38, 0.44, 0.50), (0.52, 0.58, 0.64), 0.64, 10, 5.0)
    generate_prop_pbr("clay_sandstone", 1024, 805, (0.52, 0.36, 0.22), (0.74, 0.54, 0.32), (0.86, 0.68, 0.44), 0.74, 10, 4.8)
    generate_prop_pbr("clay_wood", 1024, 806, (0.26, 0.17, 0.10), (0.42, 0.28, 0.17), (0.54, 0.38, 0.24), 0.68, 14, 4.2)

    generate_water_normal("clay_water_normal.png", 1024, 901)

    import zipfile
    zip_path = os.path.join(OUT_DIR, "clay_pbr_textures.zip")
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for fn in sorted(os.listdir(OUT_DIR)):
            if fn.endswith(".png"):
                zf.write(os.path.join(OUT_DIR, fn), arcname=fn)
    print("[ClayForge] Packaged", zip_path)
    print("[ClayForge] All textures generated successfully in", OUT_DIR)


if __name__ == "__main__":
    main()
