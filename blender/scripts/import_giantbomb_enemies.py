"""Export 10 iconic Minigore 2 enemies & bosses from the Giant Bomb gallery
using authentic Unity prefabs in vendor/minigore2_unity_assets/Assets/Models/.

Exports LOD0/LOD1 GLBs, .blend files, and merges all 10 entries into
assets/asset_manifest.json (total_assets = 52).
"""

import json
import os
import sys
import time

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl
import import_unity_assets as iua

GIANTBOMB_ZOMBIES = [
    ("zombie_chef_minion", "zombies", "Models/ChefGuard1st/ChefGuard1st.prefab", 1.58, "zombie_walker"),
    ("zombie_pork_guard", "zombies", "Models/PorkGuard1st/PorkGuard1st.prefab", 1.38, "zombie_runner"),
    ("zombie_pork_druid", "zombies", "Models/PorkDruid1st/PorkDruid1st.prefab", 1.62, "zombie_walker"),
    ("zombie_moose", "zombies", "Models/Moose1st/Moose1st.prefab", 1.88, "zombie_runner"),
    ("zombie_furry_imp", "zombies", "Models/FurrySmall1st/FurrySmall1st.prefab", 1.12, "zombie_runner"),
    ("zombie_penguin", "zombies", "Models/Penguin1st/Penguin1st.prefab", 1.22, "zombie_walker"),
    ("zombie_bunny_beast", "zombies", "Models/BunnyGiant1st/BunnyGiant1st.prefab", 2.45, "zombie_brute"),
    ("zombie_grim_reaper", "zombies", "Models/GrimReaper1st/GrimReaper1st.prefab", 2.05, "zombie_walker"),
]

GIANTBOMB_BOSSES = [
    ("boss_frankenstein", "bosses", "Models/Monstrosity1st/Monstrosity1st.prefab", 3.20, "boss"),
    ("boss_winter_general", "bosses", "Models/CossackGeneral1st/CossackGeneral1st.prefab", 3.15, "boss"),
]


def _manifest_clean(entry):
    return {
        "id": entry["id"],
        "category": entry["category"],
        "lod0": entry["lod0"],
        "lod1": entry["lod1"],
        "poly_count": entry["poly_count"],
        "poly_count_lod0": entry["poly_count_lod0"],
        "poly_count_lod1": entry["poly_count_lod1"],
        "bones": entry["bones"],
        "animations": entry["animations"],
    }


def merge_manifest_entries(zombie_entries, boss_entries):
    manifest_path = os.path.join(cl.ASSETS_DIR, "asset_manifest.json")
    with open(manifest_path, "r", encoding="utf-8") as fp:
        manifest = json.load(fp)

    new_ids = {e["id"] for e in zombie_entries + boss_entries}
    assets = [a for a in manifest["assets"] if a.get("id") not in new_ids]

    z_anchor = next(
        (i + 1 for i, a in enumerate(assets) if a.get("id") == "zombie_giant"),
        len(assets),
    )
    for offset, ze in enumerate(zombie_entries):
        assets.insert(z_anchor + offset, _manifest_clean(ze))

    b_anchor = next(
        (i + 1 for i, a in enumerate(assets) if a.get("id") == "boss_necromancer_lord"),
        len(assets),
    )
    for offset, be in enumerate(boss_entries):
        assets.insert(b_anchor + offset, _manifest_clean(be))

    manifest["assets"] = assets
    manifest["total_assets"] = len(assets)

    with open(manifest_path, "w", encoding="utf-8") as fp:
        json.dump(manifest, fp, indent=2)
        fp.write("\n")
    print(f"Merged 10 Giant Bomb enemies into asset_manifest.json: total_assets={manifest['total_assets']}")


def main():
    t0 = time.time()
    guids = iua.build_guid_index(iua.VENDOR_ASSETS)
    zombie_entries = [
        iua.import_rigged_character(out_id, cat, prefab, height, style, guids)
        for out_id, cat, prefab, height, style in GIANTBOMB_ZOMBIES
    ]
    boss_entries = [
        iua.import_rigged_character(out_id, cat, prefab, height, style, guids)
        for out_id, cat, prefab, height, style in GIANTBOMB_BOSSES
    ]
    merge_manifest_entries(zombie_entries, boss_entries)
    print(f"IMPORT_GIANTBOMB_ENEMIES COMPLETE: 10 assets in {time.time() - t0:.2f}s")


if __name__ == "__main__":
    main()
