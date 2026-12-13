#!/usr/bin/env python3
"""AI asset prompt orchestrator with automatic local procedural fallback.

Reads concept and texture prompt specifications from JSON (or uses built-in
Minigore 2 specs), checks compute availability via `cloud_compute_manager`, and
falls back to local procedural texture generation when cloud/local AI GPUs are
offline. Zero external dependencies.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

from cloud_compute_manager import collect_compute_status
from texture_generator import BIOME_PALETTES, SURFACE_SPECS, generate_all

DEFAULT_SPEC: dict[str, object] = {
    "project": "minigore2_remastered",
    "style_prefix": "stylized dark-action arcade 3D game art, crisp silhouette, high contrast",
    "biomes": [
        {"id": biome, "prompt": f"seamless top-down ground texture for {biome.replace('_', ' ')} biome"}
        for biome in BIOME_PALETTES
    ],
    "surfaces": [
        {"id": surf, "prompt": f"seamless tileable {surf} material PBR albedo"}
        for surf in SURFACE_SPECS
    ],
    "characters": [
        {"id": "john_gore", "prompt": "blocky lumberjack action hero John Gore T-pose sheet"},
        {"id": "johnson", "prompt": "stylized tactical ranger survivor Johnson T-pose sheet"},
        {"id": "kid_gore", "prompt": "stylized energetic kid survivor Kid Gore T-pose sheet"},
    ],
}


def load_spec(spec_path: Path | None) -> dict[str, object]:
    if spec_path and spec_path.exists():
        return json.loads(spec_path.read_text(encoding="utf-8"))
    return DEFAULT_SPEC


def run_orchestration(project_root: Path, spec_path: Path | None, dry_run: bool) -> dict[str, object]:
    spec = load_spec(spec_path)
    compute = collect_compute_status(dry_run=dry_run)
    mode = compute["recommended_mode"]

    summary: dict[str, object] = {
        "recommended_mode": mode,
        "dry_run": dry_run,
        "spec_biomes": len(spec.get("biomes", [])),  # type: ignore[arg-type]
        "spec_surfaces": len(spec.get("surfaces", [])),  # type: ignore[arg-type]
        "spec_characters": len(spec.get("characters", [])),  # type: ignore[arg-type]
        "fallback_executed": False,
    }

    if dry_run:
        return summary

    # Offline/CPU fallback executes local procedural texture & VFX synthesis directly.
    if mode == "local_procedural":
        gen_result = generate_all(project_root)
        summary["fallback_executed"] = True
        summary["generated_textures"] = len(gen_result["textures"])
        summary["generated_vfx"] = len(gen_result["vfx"])
    else:
        # Even when GPU/cloud is detected, ensure local procedural textures exist unless AI outputs already populate them.
        tex_dir = project_root / "assets" / "textures"
        if not list(tex_dir.glob("*_albedo.png")):
            gen_result = generate_all(project_root)
            summary["fallback_executed"] = True
            summary["generated_textures"] = len(gen_result["textures"])
            summary["generated_vfx"] = len(gen_result["vfx"])

    return summary


def main() -> int:
    parser = argparse.ArgumentParser(description="Orchestrate AI asset prompt specs with procedural fallback.")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="Project root directory.",
    )
    parser.add_argument("--spec", type=Path, default=None, help="Optional JSON prompt specification path.")
    parser.add_argument("--write-spec", type=Path, default=None, help="Write built-in prompt spec JSON to path.")
    parser.add_argument("--dry-run", action="store_true", help="Plan asset generation without writing textures.")
    args = parser.parse_args()

    if args.write_spec:
        args.write_spec.parent.mkdir(parents=True, exist_ok=True)
        args.write_spec.write_text(json.dumps(DEFAULT_SPEC, indent=2), encoding="utf-8")
        print(f"[ai_asset_generator] wrote default spec to {args.write_spec}")

    result = run_orchestration(args.root, args.spec, dry_run=args.dry_run)
    print(f"[ai_asset_generator] {json.dumps(result)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
