#!/usr/bin/env python3
"""Asset scanner and PBR material catalog exporter for Minigore 2.

Scans `assets/textures/`, `assets/audio/`, and `assets/vfx/`, verifies file
presence, and generates `assets/materials/materials.json` containing PBR
material definitions for all 7 biomes, shared surfaces, weapons, characters,
zombies, bosses, and VFX sprites. Zero external dependencies.
"""

from __future__ import annotations

import argparse
import json
from datetime import datetime, timezone
from pathlib import Path

BIOME_MATERIAL_SETTINGS: dict[str, dict[str, object]] = {
    "forest": {"base_color_factor": [1.0, 1.0, 1.0, 1.0], "metallic": 0.0, "roughness": 0.85, "uv_scale": [8.0, 8.0]},
    "graveyard": {"base_color_factor": [0.95, 0.98, 1.0, 1.0], "metallic": 0.0, "roughness": 0.88, "uv_scale": [8.0, 8.0]},
    "snowy_wilderness": {"base_color_factor": [1.0, 1.0, 1.0, 1.0], "metallic": 0.0, "roughness": 0.68, "uv_scale": [10.0, 10.0]},
    "desert": {"base_color_factor": [1.0, 0.96, 0.90, 1.0], "metallic": 0.0, "roughness": 0.82, "uv_scale": [10.0, 10.0]},
    "abandoned_village": {"base_color_factor": [1.0, 0.98, 0.95, 1.0], "metallic": 0.04, "roughness": 0.86, "uv_scale": [8.0, 8.0]},
    "dark_forest": {"base_color_factor": [0.88, 0.85, 0.95, 1.0], "metallic": 0.0, "roughness": 0.80, "uv_scale": [8.0, 8.0]},
    "boss_arena": {
        "base_color_factor": [0.95, 0.90, 0.90, 1.0],
        "metallic": 0.12,
        "roughness": 0.72,
        "emissive_factor": [0.35, 0.08, 0.02],
        "uv_scale": [8.0, 8.0],
    },
}

SURFACE_SETTINGS: dict[str, dict[str, object]] = {
    "wood": {"base_color_factor": [1.0, 1.0, 1.0, 1.0], "metallic": 0.0, "roughness": 0.76, "uv_scale": [1.0, 1.0]},
    "metal": {"base_color_factor": [1.0, 1.0, 1.0, 1.0], "metallic": 0.88, "roughness": 0.34, "uv_scale": [1.0, 1.0]},
    "stone": {"base_color_factor": [1.0, 1.0, 1.0, 1.0], "metallic": 0.0, "roughness": 0.85, "uv_scale": [2.0, 2.0]},
    "crate": {"base_color_factor": [1.0, 1.0, 1.0, 1.0], "metallic": 0.05, "roughness": 0.78, "uv_scale": [1.0, 1.0]},
}


def _rel_if_exists(assets_root: Path, rel_path: str) -> str | None:
    return rel_path if (assets_root / rel_path).is_file() else None


def build_materials_catalog(project_root: Path) -> dict[str, object]:
    assets_root = project_root / "assets"
    tex_dir = assets_root / "textures"
    vfx_dir = assets_root / "vfx"
    audio_dir = assets_root / "audio"

    textures = sorted(p.relative_to(assets_root).as_posix() for p in tex_dir.glob("*.png")) if tex_dir.exists() else []
    vfx_files = sorted(p.relative_to(assets_root).as_posix() for p in vfx_dir.glob("*.png")) if vfx_dir.exists() else []
    audio_files = sorted(p.relative_to(assets_root).as_posix() for p in audio_dir.glob("*.wav")) if audio_dir.exists() else []

    materials: dict[str, dict[str, object]] = {}

    # 1. Biomes & shared surfaces (bound to generated PBR maps when present)
    for group_name, specs in (("biome", BIOME_MATERIAL_SETTINGS), ("surface", SURFACE_SETTINGS)):
        for mat_id, cfg in specs.items():
            mat_key = f"{group_name}_{mat_id}" if group_name == "biome" else mat_id
            materials[mat_key] = {
                "category": group_name,
                "albedo_texture": _rel_if_exists(assets_root, f"textures/{mat_id}_albedo.png"),
                "normal_texture": _rel_if_exists(assets_root, f"textures/{mat_id}_normal.png"),
                "roughness_texture": _rel_if_exists(assets_root, f"textures/{mat_id}_roughness.png"),
                "base_color_factor": cfg["base_color_factor"],
                "metallic": cfg["metallic"],
                "roughness": cfg["roughness"],
                "emissive_factor": cfg.get("emissive_factor", [0.0, 0.0, 0.0]),
                "uv_scale": cfg["uv_scale"],
                "alpha_mode": "OPAQUE",
                "double_sided": False,
            }

    # 2. Weapons
    weapon_defs = {
        "weapon_pistol": ([0.28, 0.30, 0.34, 1.0], 0.85, 0.32, "textures/metal_albedo.png"),
        "weapon_shotgun": ([0.42, 0.28, 0.18, 1.0], 0.45, 0.55, "textures/wood_albedo.png"),
        "weapon_rifle": ([0.22, 0.25, 0.24, 1.0], 0.80, 0.36, "textures/metal_albedo.png"),
        "weapon_minigun": ([0.34, 0.36, 0.40, 1.0], 0.92, 0.28, "textures/metal_albedo.png"),
        "weapon_grenade_launcher": ([0.28, 0.36, 0.22, 1.0], 0.72, 0.42, "textures/metal_albedo.png"),
        "weapon_chainsaw": ([0.82, 0.24, 0.12, 1.0], 0.65, 0.38, "textures/metal_albedo.png"),
    }
    for mat_id, (color, metal, rough, tex) in weapon_defs.items():
        materials[mat_id] = {
            "category": "weapon",
            "albedo_texture": _rel_if_exists(assets_root, tex),
            "normal_texture": _rel_if_exists(assets_root, "textures/metal_normal.png"),
            "roughness_texture": _rel_if_exists(assets_root, "textures/metal_roughness.png"),
            "base_color_factor": color,
            "metallic": metal,
            "roughness": rough,
            "emissive_factor": [0.0, 0.0, 0.0],
            "uv_scale": [1.0, 1.0],
            "alpha_mode": "OPAQUE",
            "double_sided": False,
        }

    # 3. Characters
    character_defs = {
        "char_john_gore": ([0.85, 0.22, 0.20, 1.0], 0.05, 0.72),
        "char_johnson": ([0.30, 0.46, 0.34, 1.0], 0.08, 0.70),
        "char_kid_gore": ([0.26, 0.44, 0.82, 1.0], 0.04, 0.68),
    }
    for mat_id, (color, metal, rough) in character_defs.items():
        materials[mat_id] = {
            "category": "character",
            "albedo_texture": None,
            "normal_texture": None,
            "roughness_texture": None,
            "base_color_factor": color,
            "metallic": metal,
            "roughness": rough,
            "emissive_factor": [0.0, 0.0, 0.0],
            "uv_scale": [1.0, 1.0],
            "alpha_mode": "OPAQUE",
            "double_sided": False,
        }

    # 4. Zombies & Bosses
    zombie_defs = {
        "zombie_normal": ([0.42, 0.56, 0.36, 1.0], 0.0, 0.82, [0.0, 0.0, 0.0]),
        "zombie_runner": ([0.52, 0.62, 0.34, 1.0], 0.0, 0.76, [0.08, 0.02, 0.0]),
        "zombie_brute": ([0.36, 0.44, 0.34, 1.0], 0.05, 0.86, [0.0, 0.0, 0.0]),
        "zombie_exploder": ([0.62, 0.34, 0.24, 1.0], 0.0, 0.72, [0.45, 0.14, 0.02]),
        "zombie_frost": ([0.58, 0.76, 0.90, 1.0], 0.1, 0.45, [0.06, 0.14, 0.24]),
        "zombie_toxic": ([0.38, 0.68, 0.26, 1.0], 0.0, 0.65, [0.12, 0.32, 0.04]),
        "boss_furry": ([0.24, 0.18, 0.26, 1.0], 0.12, 0.78, [0.35, 0.04, 0.08]),
    }
    for mat_id, (color, metal, rough, emissive) in zombie_defs.items():
        materials[mat_id] = {
            "category": "zombie",
            "albedo_texture": None,
            "normal_texture": None,
            "roughness_texture": None,
            "base_color_factor": color,
            "metallic": metal,
            "roughness": rough,
            "emissive_factor": emissive,
            "uv_scale": [1.0, 1.0],
            "alpha_mode": "OPAQUE",
            "double_sided": False,
        }

    # 5. VFX sprites
    vfx_defs = {
        "vfx_blood_decal": ("vfx/blood_decal.png", "BLEND", [0.0, 0.0, 0.0], True),
        "vfx_muzzle_sprite": ("vfx/muzzle_sprite.png", "BLEND", [1.0, 0.72, 0.28], True),
        "vfx_particle_soft": ("vfx/particle_soft.png", "BLEND", [0.2, 0.2, 0.2], True),
    }
    for mat_id, (tex, alpha_mode, emissive, double_sided) in vfx_defs.items():
        materials[mat_id] = {
            "category": "vfx",
            "albedo_texture": _rel_if_exists(assets_root, tex),
            "normal_texture": None,
            "roughness_texture": None,
            "base_color_factor": [1.0, 1.0, 1.0, 1.0],
            "metallic": 0.0,
            "roughness": 1.0,
            "emissive_factor": emissive,
            "uv_scale": [1.0, 1.0],
            "alpha_mode": alpha_mode,
            "double_sided": double_sided,
        }

    return {
        "schema_version": 1,
        "generated_utc": datetime.now(timezone.utc).isoformat(),
        "inventory": {
            "textures_count": len(textures),
            "vfx_count": len(vfx_files),
            "audio_count": len(audio_files),
            "textures": textures,
            "vfx": vfx_files,
            "audio": audio_files,
        },
        "materials": materials,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Export PBR materials.json from generated textures, VFX, and audio.")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="Project root directory.",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="Output JSON path (default: assets/materials/materials.json).",
    )
    args = parser.parse_args()

    out_path = args.output or (args.root / "assets" / "materials" / "materials.json")
    catalog = build_materials_catalog(args.root)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(catalog, indent=2), encoding="utf-8")

    inv = catalog["inventory"]
    print(
        f"[asset_exporter] materials={len(catalog['materials'])} "  # type: ignore[arg-type]
        f"textures={inv['textures_count']} vfx={inv['vfx_count']} "  # type: ignore[index]
        f"audio={inv['audio_count']} output={out_path}"  # type: ignore[index]
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
