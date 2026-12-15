"""Import 7 additional authentic Minigore 2 heroes from Unity YAML assets into Blender 5.2 GLBs
and merge them into assets/asset_manifest.json without touching V1.3 environments or existing assets.
"""

import json
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl
from import_unity_assets import VENDOR_ASSETS, build_guid_index, import_rigged_character


EXTRA_HERO_SPECS = [
    ("ninja_hero", "Models/Ninja1st/Ninja1st.prefab", 1.72),
    ("knight_hero", "Models/Knight1st/Knight1st.prefab", 1.88),
    ("santa_hero", "Models/Santa1st/Santa1st.prefab", 1.82),
    ("gangster_hero", "Models/GangsterGore1st/GangsterGore1st.prefab", 1.78),
    ("zombie_hero", "Models/ZombieGore1st/ZombieGore1st.prefab", 1.78),
    ("scarecrow_hero", "Models/Scarecrow1st/Scarecrow1st.prefab", 1.82),
    ("penguin_hero", "Models/EmperorPenguin1st/EmperorPenguin1st.prefab", 1.62),
]


def main():
    if not os.path.isdir(VENDOR_ASSETS):
        raise FileNotFoundError(f"Vendor assets missing: {VENDOR_ASSETS}")

    guids = build_guid_index(VENDOR_ASSETS)
    manifest_path = os.path.join(cl.ASSETS_DIR, "asset_manifest.json")
    with open(manifest_path, "r", encoding="utf-8") as fp:
        manifest = json.load(fp)

    new_entries = []
    for asset_id, prefab_rel, target_h in EXTRA_HERO_SPECS:
        e = import_rigged_character(asset_id, "characters", prefab_rel, target_h, "hero", guids)
        new_entries.append(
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
        )
        print(f"Exported {e['id']}: lod0={e['poly_count_lod0']} tris, lod1={e['poly_count_lod1']} tris")

    # Upsert right after ranger_warden cleanly
    new_ids = {e["id"] for e in new_entries}
    existing = [a for a in manifest["assets"] if a["id"] not in new_ids]
    insert_at = next(
        (i + 1 for i, a in enumerate(existing) if a["id"] == "ranger_warden"),
        3,
    )
    manifest["assets"] = existing[:insert_at] + new_entries + existing[insert_at:]
    manifest["total_assets"] = len(manifest["assets"])

    with open(manifest_path, "w", encoding="utf-8") as fp:
        json.dump(manifest, fp, indent=2)
    print(f"Updated {manifest_path}: total_assets={manifest['total_assets']}")


if __name__ == "__main__":
    main()
