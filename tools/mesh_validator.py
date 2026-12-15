#!/usr/bin/env python3
"""Pure-Python GLB 2.0 binary validator for Minigore 2: Zombies Remastered.

Scans `assets/{characters,zombies,bosses,weapons,environments}/**/*.glb`,
validates GLB 2.0 headers/chunks, mesh attributes (`POSITION`, `NORMAL`,
`TEXCOORD_0`), skeletal rig + animation requirements for `characters`,
`zombies`, and `bosses`, LOD0/LOD1 pairing, and triangle budgets.
Writes `documentation/ASSET_VALIDATION_REPORT.json` and exits 0 only if all pass.
"""

from __future__ import annotations

import argparse
import json
import struct
from datetime import datetime, timezone
from pathlib import Path

GLB_MAGIC = b"glTF"
GLB_VERSION = 2
CHUNK_TYPE_JSON = 0x4E4F534A
CHUNK_TYPE_BIN = 0x004E4942

CATEGORIES = ("characters", "zombies", "bosses", "weapons", "environments")
RIGGED_CATEGORIES = {"characters", "zombies", "bosses"}

TRIANGLE_BUDGETS: dict[str, dict[str, int]] = {
    "characters": {"lod0": 12000, "lod1": 6000},
    "zombies": {"lod0": 8000, "lod1": 4000},
    "bosses": {"lod0": 20000, "lod1": 10000},
    "weapons": {"lod0": 5000, "lod1": 2500},
    "environments": {"lod0": 32000, "lod1": 16000},
}


def parse_glb(path: Path) -> tuple[dict[str, object], int]:
    """Parse GLB 2.0 header and JSON chunk using pure Python."""
    data = path.read_bytes()
    if len(data) < 20:
        raise ValueError(f"File too small ({len(data)} bytes) for GLB header")

    magic, version, total_len = struct.unpack("<4sII", data[:12])
    if magic != GLB_MAGIC:
        raise ValueError(f"Invalid GLB magic {magic!r}; expected b'glTF'")
    if version != GLB_VERSION:
        raise ValueError(f"Unsupported GLB version {version}; expected 2")
    if total_len != len(data):
        raise ValueError(f"Header length {total_len} != actual file size {len(data)}")

    offset = 12
    json_doc: dict[str, object] | None = None
    bin_bytes = 0

    while offset < total_len:
        if offset + 8 > total_len:
            raise ValueError(f"Truncated chunk header at offset {offset}")
        chunk_len, chunk_type = struct.unpack("<II", data[offset : offset + 8])
        offset += 8
        if offset + chunk_len > total_len:
            raise ValueError(f"Chunk extends past EOF at offset {offset}")
        chunk_payload = data[offset : offset + chunk_len]
        offset += chunk_len

        if chunk_type == CHUNK_TYPE_JSON and json_doc is None:
            json_text = chunk_payload.decode("utf-8").rstrip("\x00 ")
            json_doc = json.loads(json_text)
        elif chunk_type == CHUNK_TYPE_BIN:
            bin_bytes += chunk_len

    if json_doc is None:
        raise ValueError("Missing GLB JSON chunk")
    return json_doc, bin_bytes


def _primitive_triangles(gltf: dict[str, object], prim: dict[str, object]) -> int:
    accessors = gltf.get("accessors", [])
    if not isinstance(accessors, list):
        return 0
    mode = int(prim.get("mode", 4))  # 4 == TRIANGLES
    if "indices" in prim:
        idx = int(prim["indices"])  # type: ignore[arg-type]
        if 0 <= idx < len(accessors):
            count = int(accessors[idx].get("count", 0))
            if mode == 4:
                return count // 3
            if mode in (5, 6):
                return max(0, count - 2)
    attrs = prim.get("attributes", {})
    if isinstance(attrs, dict) and "POSITION" in attrs:
        pos_idx = int(attrs["POSITION"])
        if 0 <= pos_idx < len(accessors):
            count = int(accessors[pos_idx].get("count", 0))
            return count // 3 if mode == 4 else max(0, count - 2)
    return 0


def _lod_role(stem: str) -> tuple[str, str]:
    low = stem.lower()
    if low.endswith("_lod0"):
        return stem[:-5], "lod0"
    if low.endswith("_lod1"):
        return stem[:-5], "lod1"
    return stem, "lod0_or_single"


def validate_glb_file(path: Path, category: str) -> dict[str, object]:
    errors: list[str] = []
    warnings: list[str] = []
    triangles = 0
    mesh_count = 0
    skin_count = 0
    anim_count = 0
    bin_bytes = 0

    try:
        gltf, bin_bytes = parse_glb(path)
    except Exception as exc:
        return {
            "file": str(path),
            "category": category,
            "passed": False,
            "errors": [str(exc)],
            "warnings": [],
            "triangles": 0,
            "meshes": 0,
            "skins": 0,
            "animations": 0,
        }

    meshes = gltf.get("meshes", [])
    accessors = gltf.get("accessors", [])
    skins = gltf.get("skins", [])
    animations = gltf.get("animations", [])

    mesh_count = len(meshes) if isinstance(meshes, list) else 0
    skin_count = len(skins) if isinstance(skins, list) else 0
    anim_count = len(animations) if isinstance(animations, list) else 0

    if mesh_count == 0:
        errors.append("No meshes found in GLB")

    has_joints = False
    has_weights = False
    if isinstance(meshes, list):
        for m_idx, mesh in enumerate(meshes):
            prims = mesh.get("primitives", []) if isinstance(mesh, dict) else []
            if not prims:
                errors.append(f"Mesh[{m_idx}] has no primitives")
                continue
            for p_idx, prim in enumerate(prims):
                attrs = prim.get("attributes", {}) if isinstance(prim, dict) else {}
                for req_attr in ("POSITION", "NORMAL", "TEXCOORD_0"):
                    if req_attr not in attrs:
                        errors.append(f"Mesh[{m_idx}].primitive[{p_idx}] missing {req_attr}")
                    else:
                        acc_idx = int(attrs[req_attr])
                        if not isinstance(accessors, list) or not (0 <= acc_idx < len(accessors)):
                            errors.append(f"Mesh[{m_idx}].primitive[{p_idx}] invalid accessor for {req_attr}")
                if "JOINTS_0" in attrs:
                    has_joints = True
                if "WEIGHTS_0" in attrs:
                    has_weights = True
                triangles += _primitive_triangles(gltf, prim)

    if triangles <= 0:
        errors.append("Total triangle count is 0")

    if category in RIGGED_CATEGORIES:
        if skin_count == 0:
            errors.append(f"Rigged category '{category}' missing glTF skins")
        if not has_joints:
            errors.append(f"Rigged category '{category}' missing JOINTS_0 vertex attribute")
        if not has_weights:
            errors.append(f"Rigged category '{category}' missing WEIGHTS_0 vertex attribute")
        if anim_count == 0:
            errors.append(f"Rigged category '{category}' missing glTF animations")

    base_name, role = _lod_role(path.stem)
    budget_key = "lod1" if role == "lod1" else "lod0"
    budget = TRIANGLE_BUDGETS[category][budget_key]
    if triangles > budget:
        errors.append(f"Triangle count {triangles} exceeds {category} {budget_key} budget ({budget})")

    return {
        "file": str(path),
        "category": category,
        "asset_base": base_name,
        "lod_role": role,
        "passed": len(errors) == 0,
        "errors": errors,
        "warnings": warnings,
        "triangles": triangles,
        "triangle_budget": budget,
        "meshes": mesh_count,
        "skins": skin_count,
        "animations": anim_count,
        "bin_bytes": bin_bytes,
    }


def validate_assets(project_root: Path, require_lod_pairs: bool = True) -> dict[str, object]:
    assets_root = project_root / "assets"
    results: list[dict[str, object]] = []
    lod_groups: dict[tuple[str, str], dict[str, dict[str, object]]] = {}

    for category in CATEGORIES:
        cat_dir = assets_root / category
        if not cat_dir.exists():
            continue
        for glb_path in sorted(cat_dir.rglob("*.glb")):
            res = validate_glb_file(glb_path, category)
            results.append(res)
            key = (category, str(res["asset_base"]))
            lod_groups.setdefault(key, {})[str(res["lod_role"])] = res

    lod_pair_errors: list[str] = []
    if require_lod_pairs:
        for (category, base_name), roles in sorted(lod_groups.items()):
            lod0 = roles.get("lod0") or roles.get("lod0_or_single")
            lod1 = roles.get("lod1")
            if lod0 is None:
                msg = f"{category}/{base_name}: missing LOD0 GLB for LOD1 pair"
                lod_pair_errors.append(msg)
                if lod1 is not None:
                    lod1["errors"].append(msg)  # type: ignore[union-attr]
                    lod1["passed"] = False
            elif lod1 is None:
                if category in RIGGED_CATEGORIES:
                    msg = f"{category}/{base_name}: missing LOD1 GLB pair"
                    lod_pair_errors.append(msg)
                    lod0["errors"].append(msg)  # type: ignore[union-attr]
                    lod0["passed"] = False
            else:
                t0 = int(lod0["triangles"])  # type: ignore[arg-type]
                t1 = int(lod1["triangles"])  # type: ignore[arg-type]
                if t1 > t0:
                    msg = f"{category}/{base_name}: LOD1 triangles ({t1}) > LOD0 triangles ({t0})"
                    lod_pair_errors.append(msg)
                    lod1["errors"].append(msg)  # type: ignore[union-attr]
                    lod1["passed"] = False

    passed_count = sum(1 for r in results if r["passed"])
    failed_count = len(results) - passed_count
    all_passed = len(results) > 0 and failed_count == 0 and len(lod_pair_errors) == 0

    return {
        "timestamp_utc": datetime.now(timezone.utc).isoformat(),
        "total_glb_files": len(results),
        "passed": passed_count,
        "failed": failed_count,
        "lod_pair_errors": lod_pair_errors,
        "all_passed": all_passed,
        "triangle_budgets": TRIANGLE_BUDGETS,
        "files": results,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate GLB 2.0 assets, rigs, LODs, and triangle budgets.")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="Project root directory.",
    )
    parser.add_argument(
        "--report",
        type=Path,
        default=None,
        help="Output report path (default: documentation/ASSET_VALIDATION_REPORT.json).",
    )
    parser.add_argument(
        "--no-lod-pair-check",
        action="store_true",
        help="Disable strict LOD0/LOD1 pair requirement.",
    )
    args = parser.parse_args()

    report_path = args.report or (args.root / "documentation" / "ASSET_VALIDATION_REPORT.json")
    report = validate_assets(args.root, require_lod_pairs=not args.no_lod_pair_check)
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(json.dumps(report, indent=2), encoding="utf-8")

    print(
        f"[mesh_validator] total={report['total_glb_files']} "
        f"passed={report['passed']} failed={report['failed']} "
        f"all_passed={report['all_passed']} report={report_path}"
    )
    return 0 if report["all_passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
