#!/usr/bin/env python3
"""Procedural seamless PBR texture and alpha-masked VFX sprite generator.

Generates 512x512 seamless tileable albedo/normal/roughness PNG sets for all
7 Minigore 2 biomes and shared material surfaces into `assets/textures/`, plus
RGBA alpha-masked VFX sprites into `assets/vfx/`.

Uses NumPy when installed for fast vectorized synthesis and automatically falls
back to pure Python (`math`, `struct`, `zlib`) when zero third-party packages
are present.
"""

from __future__ import annotations

import argparse
import math
import struct
import zlib
from pathlib import Path

try:
    import numpy as np  # type: ignore

    HAS_NUMPY = True
except ImportError:
    np = None  # type: ignore
    HAS_NUMPY = False

SIZE = 512

BIOME_PALETTES: dict[str, dict[str, object]] = {
    "forest": {
        "low": (38, 62, 32),
        "mid": (62, 96, 46),
        "high": (98, 128, 64),
        "accent": (74, 58, 40),
        "roughness": 0.84,
        "style": "organic_moss",
        "seed": 101,
    },
    "graveyard": {
        "low": (36, 42, 46),
        "mid": (58, 68, 64),
        "high": (92, 106, 98),
        "accent": (46, 72, 56),
        "roughness": 0.88,
        "style": "cobble_moss",
        "seed": 202,
    },
    "snowy_wilderness": {
        "low": (152, 178, 206),
        "mid": (205, 222, 238),
        "high": (240, 247, 255),
        "accent": (118, 146, 176),
        "roughness": 0.68,
        "style": "wind_snow",
        "seed": 303,
    },
    "desert": {
        "low": (148, 106, 62),
        "mid": (196, 152, 96),
        "high": (228, 190, 132),
        "accent": (122, 82, 48),
        "roughness": 0.82,
        "style": "sand_ripples",
        "seed": 404,
    },
    "abandoned_village": {
        "low": (64, 56, 50),
        "mid": (102, 92, 82),
        "high": (138, 126, 112),
        "accent": (78, 62, 46),
        "roughness": 0.86,
        "style": "cobble_dirt",
        "seed": 505,
    },
    "dark_forest": {
        "low": (22, 24, 34),
        "mid": (38, 40, 56),
        "high": (64, 56, 86),
        "accent": (96, 52, 124),
        "roughness": 0.80,
        "style": "cursed_roots",
        "seed": 606,
    },
    "boss_arena": {
        "low": (26, 20, 24),
        "mid": (52, 40, 44),
        "high": (88, 64, 62),
        "accent": (212, 74, 28),
        "roughness": 0.72,
        "style": "obsidian_cracks",
        "seed": 707,
    },
}

SURFACE_SPECS: dict[str, dict[str, object]] = {
    "wood": {
        "low": (74, 46, 26),
        "mid": (116, 74, 42),
        "high": (152, 102, 60),
        "accent": (54, 32, 18),
        "roughness": 0.76,
        "style": "wood_grain",
        "seed": 808,
    },
    "metal": {
        "low": (78, 86, 96),
        "mid": (124, 134, 146),
        "high": (176, 186, 198),
        "accent": (56, 62, 70),
        "roughness": 0.34,
        "style": "brushed_metal",
        "seed": 909,
    },
    "stone": {
        "low": (78, 82, 86),
        "mid": (116, 120, 124),
        "high": (156, 160, 164),
        "accent": (54, 58, 62),
        "roughness": 0.85,
        "style": "stone_block",
        "seed": 1010,
    },
    "crate": {
        "low": (86, 56, 30),
        "mid": (134, 90, 48),
        "high": (168, 120, 68),
        "accent": (52, 34, 18),
        "roughness": 0.78,
        "style": "crate_planks",
        "seed": 1111,
    },
}


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def write_png(path: Path, width: int, height: int, rgba_or_rgb_bytes: bytes, channels: int) -> None:
    """Write an RGB (channels=3) or RGBA (channels=4) PNG with pure-Python zlib."""
    path.parent.mkdir(parents=True, exist_ok=True)
    color_type = 6 if channels == 4 else 2
    stride = width * channels
    raw = bytearray((stride + 1) * height)
    for y in range(height):
        dst_row = y * (stride + 1)
        src_row = y * stride
        raw[dst_row] = 0  # filter type None
        raw[dst_row + 1 : dst_row + 1 + stride] = rgba_or_rgb_bytes[src_row : src_row + stride]

    ihdr = struct.pack(">IIBBBBB", width, height, 8, color_type, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=6)
    png_data = (
        b"\x89PNG\r\n\x1a\n"
        + _png_chunk(b"IHDR", ihdr)
        + _png_chunk(b"IDAT", idat)
        + _png_chunk(b"IEND", b"")
    )
    path.write_bytes(png_data)


def _hash2(ix: int, iy: int, seed: int) -> float:
    n = (ix * 374761393 + iy * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = (n ^ (n >> 13)) * 1274126177 & 0xFFFFFFFF
    n = n ^ (n >> 16)
    return n / 4294967295.0


def _fade(t: float) -> float:
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0)


def _lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def _clamp01(v: float) -> float:
    return 0.0 if v < 0.0 else (1.0 if v > 1.0 else v)


if HAS_NUMPY:

    def _periodic_grid_noise_np(size: int, period: int, seed: int) -> np.ndarray:
        gx = np.arange(period, dtype=np.int64)[:, None]
        gy = np.arange(period, dtype=np.int64)[None, :]
        n = (gx * 374761393 + gy * 668265263 + seed * 1442695041) & 0xFFFFFFFF
        n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
        n = n ^ (n >> 16)
        grid = n.astype(np.float64) / 4294967295.0

        coords = np.linspace(0.0, float(period), size, endpoint=False)
        ix = np.floor(coords).astype(np.int64) % period
        fx = coords - np.floor(coords)
        ux = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0)
        ix1 = (ix + 1) % period

        c00 = grid[ix[:, None], ix[None, :]]
        c10 = grid[ix1[:, None], ix[None, :]]
        c01 = grid[ix[:, None], ix1[None, :]]
        c11 = grid[ix1[:, None], ix1[None, :]]

        nx0 = c00 + (c10 - c00) * ux[:, None]
        nx1 = c01 + (c11 - c01) * ux[:, None]
        return nx0 + (nx1 - nx0) * ux[None, :]

    def _fbm_np(size: int, seed: int, octaves: tuple[int, ...] = (8, 16, 32, 64)) -> np.ndarray:
        total = np.zeros((size, size), dtype=np.float64)
        amp = 1.0
        norm = 0.0
        for idx, p in enumerate(octaves):
            total += amp * _periodic_grid_noise_np(size, p, seed + idx * 31)
            norm += amp
            amp *= 0.5
        return total / norm

    def _toroidal_voronoi_np(size: int, count: int, seed: int) -> tuple[np.ndarray, np.ndarray]:
        rng = np.random.default_rng(seed)
        pts = rng.random((count, 2))
        u = np.linspace(0.0, 1.0, size, endpoint=False)
        v = np.linspace(0.0, 1.0, size, endpoint=False)
        uu, vv = np.meshgrid(u, v, indexing="ij")

        d1 = np.full((size, size), 10.0, dtype=np.float64)
        d2 = np.full((size, size), 10.0, dtype=np.float64)
        cell_id = np.zeros((size, size), dtype=np.float64)
        for i, (px, py) in enumerate(pts):
            dx = np.abs(uu - px)
            dx = np.minimum(dx, 1.0 - dx)
            dy = np.abs(vv - py)
            dy = np.minimum(dy, 1.0 - dy)
            d = np.sqrt(dx * dx + dy * dy)
            closer1 = d < d1
            d2 = np.where(closer1, d1, np.minimum(d2, d))
            cell_id = np.where(closer1, (i % 7) / 6.0, cell_id)
            d1 = np.where(closer1, d, d1)
        edge = np.clip((d2 - d1) * 26.0, 0.0, 1.0)
        return edge, cell_id

    def _build_surface_np(size: int, spec: dict[str, object]) -> tuple[bytes, bytes, bytes]:
        seed = int(spec["seed"])
        style = str(spec["style"])
        low = np.array(spec["low"], dtype=np.float64)
        mid = np.array(spec["mid"], dtype=np.float64)
        high = np.array(spec["high"], dtype=np.float64)
        accent = np.array(spec["accent"], dtype=np.float64)
        base_rough = float(spec["roughness"])

        u = np.linspace(0.0, 1.0, size, endpoint=False)[:, None]
        v = np.linspace(0.0, 1.0, size, endpoint=False)[None, :]
        fbm = _fbm_np(size, seed, (8, 16, 32, 64, 128))
        detail = _fbm_np(size, seed + 500, (16, 32, 64))
        accent_mask = np.clip((detail - 0.52) * 3.0, 0.0, 1.0)
        height = fbm.copy()

        if style == "wind_snow":
            ripple = 0.5 + 0.5 * np.sin(2.0 * math.pi * (3.0 * u + 1.0 * v + 0.45 * fbm))
            height = 0.65 * fbm + 0.35 * ripple
        elif style == "sand_ripples":
            ripple = 0.5 + 0.5 * np.sin(2.0 * math.pi * (14.0 * u + 2.0 * v + 0.7 * detail))
            height = 0.55 * ripple + 0.45 * fbm
        elif style in ("cobble_moss", "cobble_dirt", "stone_block"):
            edge, cid = _toroidal_voronoi_np(size, 34, seed)
            height = edge * (0.55 + 0.3 * cid + 0.15 * fbm)
            accent_mask = np.clip((1.0 - edge) * 1.4, 0.0, 1.0)
        elif style == "cursed_roots":
            veins = np.abs(np.sin(2.0 * math.pi * (4.0 * u + 3.0 * v + 1.4 * fbm)))
            root_line = np.clip(1.0 - veins * 4.5, 0.0, 1.0)
            height = 0.72 * fbm + 0.28 * (1.0 - root_line)
            accent_mask = root_line * 0.85
        elif style == "obsidian_cracks":
            edge, _ = _toroidal_voronoi_np(size, 22, seed)
            crack = np.clip(1.0 - edge * 3.2, 0.0, 1.0)
            height = np.clip(0.35 + 0.65 * fbm - 0.55 * crack, 0.0, 1.0)
            accent_mask = crack
        elif style == "wood_grain":
            grain = 0.5 + 0.5 * np.sin(2.0 * math.pi * (18.0 * v + 0.55 * detail))
            planks = np.where((np.floor(u * 4.0) * 0.0 + ((u * 4.0) % 1.0)) < 0.03, 0.12, 1.0)
            height = (0.65 * grain + 0.35 * fbm) * planks
            accent_mask = 1.0 - planks
        elif style == "brushed_metal":
            streaks = _periodic_grid_noise_np(size, 128, seed) * 0.25 + 0.75 * np.broadcast_to(
                _fbm_np(size, seed + 17, (8, 32))[:, :1], (size, size)
            )
            rivets = ((np.abs(((u * 4.0) % 1.0) - 0.5) > 0.43) & (np.abs(((v * 4.0) % 1.0) - 0.5) > 0.43)).astype(np.float64)
            height = np.clip(0.75 * streaks + 0.25 * fbm - 0.2 * rivets, 0.0, 1.0)
            accent_mask = rivets * 0.8
        elif style == "crate_planks":
            pu = (u * 1.0) % 1.0
            pv = (v * 1.0) % 1.0
            border = ((pu < 0.11) | (pu > 0.89) | (pv < 0.11) | (pv > 0.89)).astype(np.float64)
            diag = (np.abs(pu - pv) < 0.07).astype(np.float64)
            frame = np.maximum(border, diag)
            plank_seam = (((pv * 6.0) % 1.0) < 0.04).astype(np.float64) * (1.0 - frame)
            grain = 0.5 + 0.5 * np.sin(2.0 * math.pi * (16.0 * pv + 0.4 * detail))
            height = np.clip(0.42 + 0.30 * grain + 0.28 * frame - 0.35 * plank_seam, 0.0, 1.0)
            accent_mask = np.clip(plank_seam + frame * 0.25, 0.0, 1.0)

        t = np.clip(height, 0.0, 1.0)
        rgb = np.where(
            t[..., None] < 0.5,
            low + (mid - low) * (t[..., None] * 2.0),
            mid + (high - mid) * ((t[..., None] - 0.5) * 2.0),
        )
        rgb = rgb * (1.0 - accent_mask[..., None] * 0.7) + accent * (accent_mask[..., None] * 0.7)
        albedo_u8 = np.clip(rgb, 0.0, 255.0).astype(np.uint8)

        dx = np.roll(height, -1, axis=1) - np.roll(height, 1, axis=1)
        dy = np.roll(height, -1, axis=0) - np.roll(height, 1, axis=0)
        strength = 4.5
        nx, ny, nz = -dx * strength, -dy * strength, np.ones_like(height)
        inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
        normal = np.stack([(nx * inv_len) * 0.5 + 0.5, (ny * inv_len) * 0.5 + 0.5, (nz * inv_len) * 0.5 + 0.5], axis=-1)
        normal_u8 = np.clip(normal * 255.0, 0.0, 255.0).astype(np.uint8)

        rough = np.clip(base_rough + (0.5 - height) * 0.24 - accent_mask * 0.08, 0.08, 0.98)
        rough_u8 = np.clip(np.stack([rough, rough, rough], axis=-1) * 255.0, 0.0, 255.0).astype(np.uint8)

        return albedo_u8.tobytes(), normal_u8.tobytes(), rough_u8.tobytes()

    def _build_vfx_np(size: int) -> dict[str, bytes]:
        y, x = np.mgrid[0:size, 0:size].astype(np.float64)
        cx = (x - size * 0.5) / (size * 0.5)
        cy = (y - size * 0.5) / (size * 0.5)
        r = np.sqrt(cx * cx + cy * cy)
        theta = np.arctan2(cy, cx)

        # 1. Blood decal (alpha-masked organic splatter)
        lobe = (
            0.46
            + 0.16 * np.sin(5.0 * theta + 0.4)
            + 0.10 * np.cos(9.0 * theta - 0.8)
            + 0.08 * np.sin(13.0 * theta + 1.7)
            + 0.14 * (_fbm_np(size, 4242, (8, 16, 32)) - 0.5)
        )
        main_mask = np.clip((lobe - r) * 18.0, 0.0, 1.0)
        rng = np.random.default_rng(4242)
        drops = np.zeros_like(r)
        for _ in range(28):
            ang = rng.uniform(0.0, 2.0 * math.pi)
            dist = rng.uniform(0.32, 0.82)
            rad = rng.uniform(0.02, 0.065)
            dx = cx - math.cos(ang) * dist
            dy = cy - math.sin(ang) * dist
            d = np.sqrt(dx * dx + dy * dy)
            drops = np.maximum(drops, np.clip((rad - d) * 45.0, 0.0, 1.0))
        blood_alpha = np.clip(np.maximum(main_mask, drops), 0.0, 1.0)
        core = np.clip(1.0 - r * 1.4, 0.0, 1.0)
        blood_rgba = np.zeros((size, size, 4), dtype=np.uint8)
        blood_rgba[..., 0] = np.clip(115 + 95 * core, 0, 255).astype(np.uint8)
        blood_rgba[..., 1] = np.clip(8 + 18 * (1.0 - core), 0, 255).astype(np.uint8)
        blood_rgba[..., 2] = np.clip(10 + 12 * (1.0 - core), 0, 255).astype(np.uint8)
        blood_rgba[..., 3] = np.clip(blood_alpha * 255.0, 0, 255).astype(np.uint8)

        # 2. Muzzle sprite (starburst plasma flash)
        rays = np.power(np.abs(np.cos(theta * 4.0)), 6.0) * 0.55 + np.power(np.abs(np.cos(theta * 8.0 + 0.4)), 10.0) * 0.35
        flash = np.clip(np.exp(-r * 3.8) * (0.65 + rays * 1.35) * np.clip(1.0 - r, 0.0, 1.0) * 1.6, 0.0, 1.0)
        hot = np.clip(np.exp(-r * 6.5) * 1.4, 0.0, 1.0)
        muzzle_rgba = np.zeros((size, size, 4), dtype=np.uint8)
        muzzle_rgba[..., 0] = 255
        muzzle_rgba[..., 1] = np.clip(120 + 135 * hot, 0, 255).astype(np.uint8)
        muzzle_rgba[..., 2] = np.clip(24 + 215 * np.power(hot, 1.6), 0, 255).astype(np.uint8)
        muzzle_rgba[..., 3] = np.clip(flash * 255.0, 0, 255).astype(np.uint8)

        # 3. Soft radial particle sprite
        edge_fade = np.clip(1.0 - r, 0.0, 1.0)
        soft_alpha = np.exp(-r * r * 5.2) * edge_fade * edge_fade
        soft_rgba = np.full((size, size, 4), 255, dtype=np.uint8)
        soft_rgba[..., 3] = np.clip(soft_alpha * 255.0, 0, 255).astype(np.uint8)

        return {
            "blood_decal.png": blood_rgba.tobytes(),
            "muzzle_sprite.png": muzzle_rgba.tobytes(),
            "particle_soft.png": soft_rgba.tobytes(),
        }

else:

    def _periodic_noise_py(u: float, v: float, period: int, seed: int) -> float:
        x = u * period
        y = v * period
        ix = int(math.floor(x)) % period
        iy = int(math.floor(y)) % period
        fx = x - math.floor(x)
        fy = y - math.floor(y)
        ux = _fade(fx)
        uy = _fade(fy)
        ix1 = (ix + 1) % period
        iy1 = (iy + 1) % period
        c00 = _hash2(ix, iy, seed)
        c10 = _hash2(ix1, iy, seed)
        c01 = _hash2(ix, iy1, seed)
        c11 = _hash2(ix1, iy1, seed)
        return _lerp(_lerp(c00, c10, ux), _lerp(c01, c11, ux), uy)

    def _build_surface_py(size: int, spec: dict[str, object]) -> tuple[bytes, bytes, bytes]:
        seed = int(spec["seed"])
        low = spec["low"]  # type: ignore[index]
        mid = spec["mid"]  # type: ignore[index]
        high = spec["high"]  # type: ignore[index]
        base_rough = float(spec["roughness"])

        heights = [0.0] * (size * size)
        albedo = bytearray(size * size * 3)
        for y in range(size):
            v = y / size
            for x in range(size):
                u = x / size
                h = (
                    0.5 * _periodic_noise_py(u, v, 8, seed)
                    + 0.25 * _periodic_noise_py(u, v, 16, seed + 31)
                    + 0.15 * _periodic_noise_py(u, v, 32, seed + 62)
                    + 0.10 * _periodic_noise_py(u, v, 64, seed + 93)
                )
                heights[y * size + x] = h
                idx = (y * size + x) * 3
                for c in range(3):
                    val = _lerp(low[c], mid[c], h * 2.0) if h < 0.5 else _lerp(mid[c], high[c], (h - 0.5) * 2.0)  # type: ignore[index]
                    albedo[idx + c] = max(0, min(255, int(val)))

        normal = bytearray(size * size * 3)
        rough = bytearray(size * size * 3)
        for y in range(size):
            ym = (y - 1) % size
            yp = (y + 1) % size
            for x in range(size):
                xm = (x - 1) % size
                xp = (x + 1) % size
                dx = (heights[y * size + xp] - heights[y * size + xm]) * 4.5
                dy = (heights[yp * size + x] - heights[ym * size + x]) * 4.5
                nx, ny, nz = -dx, -dy, 1.0
                inv = 1.0 / math.sqrt(nx * nx + ny * ny + nz * nz)
                idx = (y * size + x) * 3
                normal[idx] = max(0, min(255, int(((nx * inv) * 0.5 + 0.5) * 255)))
                normal[idx + 1] = max(0, min(255, int(((ny * inv) * 0.5 + 0.5) * 255)))
                normal[idx + 2] = max(0, min(255, int(((nz * inv) * 0.5 + 0.5) * 255)))
                rv = max(0, min(255, int(_clamp01(base_rough + (0.5 - heights[y * size + x]) * 0.24) * 255)))
                rough[idx] = rough[idx + 1] = rough[idx + 2] = rv

        return bytes(albedo), bytes(normal), bytes(rough)

    def _build_vfx_py(size: int) -> dict[str, bytes]:
        blood = bytearray(size * size * 4)
        muzzle = bytearray(size * size * 4)
        soft = bytearray(size * size * 4)
        for y in range(size):
            cy = (y - size * 0.5) / (size * 0.5)
            for x in range(size):
                cx = (x - size * 0.5) / (size * 0.5)
                r = math.sqrt(cx * cx + cy * cy)
                theta = math.atan2(cy, cx)
                idx = (y * size + x) * 4

                lobe = 0.46 + 0.16 * math.sin(5.0 * theta) + 0.10 * math.cos(9.0 * theta)
                ba = _clamp01((lobe - r) * 18.0)
                blood[idx : idx + 4] = bytes([165, 14, 14, int(ba * 255)])

                rays = (abs(math.cos(theta * 4.0)) ** 6) * 0.55
                fa = _clamp01(math.exp(-r * 3.8) * (0.65 + rays) * _clamp01(1.0 - r) * 1.6)
                hot = _clamp01(math.exp(-r * 6.5) * 1.4)
                muzzle[idx : idx + 4] = bytes([255, int(120 + 135 * hot), int(24 + 200 * hot), int(fa * 255)])

                ef = _clamp01(1.0 - r)
                sa = math.exp(-r * r * 5.2) * ef * ef
                soft[idx : idx + 4] = bytes([255, 255, 255, int(sa * 255)])
        return {"blood_decal.png": bytes(blood), "muzzle_sprite.png": bytes(muzzle), "particle_soft.png": bytes(soft)}


def generate_all(project_root: Path, size: int = SIZE) -> dict[str, list[str]]:
    tex_dir = project_root / "assets" / "textures"
    vfx_dir = project_root / "assets" / "vfx"
    tex_dir.mkdir(parents=True, exist_ok=True)
    vfx_dir.mkdir(parents=True, exist_ok=True)

    generated_textures: list[str] = []
    all_specs = {**BIOME_PALETTES, **SURFACE_SPECS}
    for name, spec in all_specs.items():
        albedo, normal, rough = (
            _build_surface_np(size, spec) if HAS_NUMPY else _build_surface_py(size, spec)
        )
        for suffix, buf in (("albedo", albedo), ("normal", normal), ("roughness", rough)):
            out_path = tex_dir / f"{name}_{suffix}.png"
            write_png(out_path, size, size, buf, channels=3)
            generated_textures.append(str(out_path))

    vfx_buffers = _build_vfx_np(size) if HAS_NUMPY else _build_vfx_py(size)
    generated_vfx: list[str] = []
    for filename, buf in vfx_buffers.items():
        out_path = vfx_dir / filename
        write_png(out_path, size, size, buf, channels=4)
        generated_vfx.append(str(out_path))

    return {"textures": generated_textures, "vfx": generated_vfx}


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate seamless 512x512 PBR textures and VFX sprites.")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="Project root directory (defaults to repository root).",
    )
    parser.add_argument("--size", type=int, default=SIZE, help="Square texture resolution (default: 512).")
    args = parser.parse_args()

    result = generate_all(args.root, size=args.size)
    backend = "numpy" if HAS_NUMPY else "pure-python"
    print(
        f"[texture_generator] backend={backend} size={args.size}x{args.size} "
        f"textures={len(result['textures'])} vfx={len(result['vfx'])}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
