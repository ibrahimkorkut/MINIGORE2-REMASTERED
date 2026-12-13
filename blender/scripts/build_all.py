"""Master orchestrator building all 41 original 3D assets and generating manifests."""

import json
import os
import sys
import time

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl
import build_characters
import build_zombies
import build_bosses
import build_weapons
import build_props
import build_environments


def main():
    t0 = time.time()
    all_entries = []
    builders = [
        ("characters", build_characters.build_all),
        ("zombies", build_zombies.build_all),
        ("bosses", build_bosses.build_all),
        ("weapons", build_weapons.build_all),
        ("props", build_props.build_all),
        ("environments", build_environments.build_all),
    ]

    summary = {}
    for group_name, fn in builders:
        gt0 = time.time()
        items = fn()
        all_entries.extend(items)
        summary[group_name] = {
            "count": len(items),
            "elapsed_sec": round(time.time() - gt0, 3),
        }

    total_elapsed = round(time.time() - t0, 3)

    manifest = {
        "schema_version": 1,
        "blender_version": "5.2",
        "total_assets": len(all_entries),
        "assets": [
            {
                "id": e["id"],
                "category": e["category"],
                "lod0": e["lod0"],
                "lod1": e["lod1"],
                "poly_count": e["poly_count"],
                "poly_count_lod0": e["poly_count_lod0"],
                "poly_count_lod1": e["poly_count_lod1"],
                "bones": e["bones"],
                "animations": e["animations"],
            }
            for e in all_entries
        ],
    }

    manifest_path = os.path.join(cl.ASSETS_DIR, "asset_manifest.json")
    cl.ensure_dir(os.path.dirname(manifest_path))
    with open(manifest_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2)

    report = {
        "total_assets": len(all_entries),
        "total_elapsed_sec": total_elapsed,
        "groups": summary,
        "manifest_path": cl.rel_asset_path(manifest_path),
        "entries": all_entries,
    }

    report_path = os.path.join(cl.EXPORTS_DIR, "export_report.json")
    cl.ensure_dir(os.path.dirname(report_path))
    with open(report_path, "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2)

    print(f"BUILD_ALL COMPLETE: {len(all_entries)} assets in {total_elapsed}s")
    print(f"Manifest: {manifest_path}")
    print(f"Report: {report_path}")


if __name__ == "__main__":
    main()
