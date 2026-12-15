"""Import the 6 unused V1.7 Story Mode 3D set-piece prefabs from vendor assets into Blender 5.2 GLBs
and merge them into assets/asset_manifest.json without touching existing GLBs.
"""

import json
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl
from import_unity_assets import (
    VENDOR_ASSETS,
    build_guid_index,
    import_static_prefab,
)


def _prop_clean_keep(name):
    low = name.lower()
    return not any(tok in low for tok in ("outline", "silhouette", "glow", "bloom"))


STORY_V17_SPECS = [
    ("story_metusalem_jenny", "environments", "props", "Models/MetusalemCarryingJenny/MetusalemCarryingJenny.prefab", 3.10, "height", False, _prop_clean_keep, 0.08, 0.62),
    ("story_merchant_capture", "environments", "props", "Models/MerchantJennyCapture/MerchantJennyCapture.prefab", 2.90, "height", False, _prop_clean_keep, 0.08, 0.62),
    ("story_merchant_landing", "environments", "props", "Models/MerchantLanding/MerchantLanding.prefab", 3.20, "height", False, _prop_clean_keep, 0.12, 0.58),
    ("story_merchant_takeoff", "environments", "props", "Models/MerchantTakeOff/MerchantTakeOff.prefab", 3.20, "height", False, _prop_clean_keep, 0.12, 0.58),
    ("story_helicopter", "environments", "props", "Models/ChallengeHelicopter/ChallengeHelicopter.prefab", 3.60, "max", False, _prop_clean_keep, 0.35, 0.45),
    ("story_pit_monster", "environments", "props", "Models/ChallengePitMonster/ChallengePitMonster.prefab", 3.40, "height", False, _prop_clean_keep, 0.05, 0.66),
]


def _manifest_entry(e):
    return {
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


def main():
    if not os.path.isdir(VENDOR_ASSETS):
        raise FileNotFoundError(f"Vendor assets missing: {VENDOR_ASSETS}")

    guids = build_guid_index(VENDOR_ASSETS)
    manifest_path = os.path.join(cl.ASSETS_DIR, "asset_manifest.json")
    with open(manifest_path, "r", encoding="utf-8") as fp:
        manifest = json.load(fp)

    new_entries = []
    for (
        asset_id,
        asset_cat,
        blend_cat,
        prefab_rel,
        size,
        mode,
        center_all,
        pfilter,
        metallic,
        roughness,
    ) in STORY_V17_SPECS:
        e = import_static_prefab(
            asset_id,
            asset_cat,
            blend_cat,
            prefab_rel,
            size,
            mode,
            center_all,
            guids,
            part_filter=pfilter,
            metallic=metallic,
            roughness=roughness,
        )
        new_entries.append(_manifest_entry(e))

    new_ids = {e["id"] for e in new_entries}
    existing = [a for a in manifest["assets"] if a["id"] not in new_ids]
    manifest["assets"] = existing + new_entries
    manifest["total_assets"] = len(manifest["assets"])

    with open(manifest_path, "w", encoding="utf-8") as fp:
        json.dump(manifest, fp, indent=2)
    print(f"Updated {manifest_path}: total_assets={manifest['total_assets']}")


if __name__ == "__main__":
    main()
