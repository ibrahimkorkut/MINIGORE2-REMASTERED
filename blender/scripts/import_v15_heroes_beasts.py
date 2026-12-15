"""Import 16 additional playable Minigore 2 heroes and 26 authentic Beast forms
from Unity YAML assets into Blender 5.2 GLBs and merge them into assets/asset_manifest.json
without touching env_*.glb or existing assets.
"""

import json
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl
from import_unity_assets import VENDOR_ASSETS, build_guid_index, import_rigged_character


V15_HERO_SPECS = [
    ("grandpa_hero", "Models/Grandpa1st/Grandpa1st.prefab", 1.72),
    ("grandma_hero", "Models/Grandma1st/Grandma1st.prefab", 1.68),
    ("jerry_hero", "Models/JerryGore1st/JerryGore1st.prefab", 1.76),
    ("kid_hero", "Models/KidGore1st/KidGore1st.prefab", 1.42),
    ("hookchamp_hero", "Models/HookChamp1st/HookChamp1st.prefab", 1.76),
    ("sensei_hero", "Models/SenseiEvan1st/SenseiEvan1st.prefab", 1.74),
    ("envirobear_hero", "Models/EnviroBear1st/EnviroBear1st.prefab", 1.88),
    ("easterbunny_hero", "Models/EasterBunny1st/EasterBunny1st.prefab", 1.80),
    ("flylord_hero", "Models/FlyLord1st/FlyLord1st.prefab", 1.78),
    ("furry_hero", "Models/FriendlyFurry1st/FriendlyFurry1st.prefab", 1.82),
    ("undeadjenny_hero", "Models/UndeadJenny1st/UndeadJenny1st.prefab", 1.72),
    ("zombieville_hero", "Models/Zombieville1st/Zombieville1st.prefab", 1.74),
    ("whitegangster_hero", "Models/WhiteGangsterGore1st/WhiteGangsterGore1st.prefab", 1.78),
    ("xmasgore_hero", "Models/XmasGore1st/XmasGore1st.prefab", 1.78),
    ("evanhsu_hero", "Models/EvanHsu1st/EvanHsu1st.prefab", 1.76),
    ("minipenguin_hero", "Models/Penguin1st/Penguin1st.prefab", 1.35),
]

V15_BEAST_SPECS = [
    ("john_hero_beast", "Models/JohnGoreBeast/JohnGoreBeast.prefab", 2.35),
    ("jenny_hunter_beast", "Models/JennyGoreBeast/JennyGoreBeast.prefab", 2.28),
    ("ranger_warden_beast", "Models/BikeBaronBeast/BikeBaronBeast.prefab", 2.38),
    ("ninja_hero_beast", "Models/NinjaBeast/NinjaBeast.prefab", 2.30),
    ("knight_hero_beast", "Models/KnightBeast/KnightBeast.prefab", 2.42),
    ("santa_hero_beast", "Models/SantaBeast/SantaBeast.prefab", 2.42),
    ("gangster_hero_beast", "Models/GangsterGoreBeast/GangsterGoreBeast.prefab", 2.35),
    ("zombie_hero_beast", "Models/ZombieGoreBeast/ZombieGoreBeast.prefab", 2.35),
    ("scarecrow_hero_beast", "Models/ScarecrowBeast/ScarecrowBeast.prefab", 2.38),
    ("penguin_hero_beast", "Models/EmperorPenguinBeast/EmperorPenguinBeast.prefab", 2.20),
    ("grandpa_hero_beast", "Models/GrandpaBeast/GrandpaBeast.prefab", 2.30),
    ("grandma_hero_beast", "Models/GrandmaBeast/GrandmaBeast.prefab", 2.26),
    ("jerry_hero_beast", "Models/JerryGoreBeast/JerryGoreBeast.prefab", 2.32),
    ("kid_hero_beast", "Models/KidGoreBeast/KidGoreBeast.prefab", 2.05),
    ("hookchamp_hero_beast", "Models/HookChampBeast/HookChampBeast.prefab", 2.34),
    ("sensei_hero_beast", "Models/SenseiEvanBeast/SenseiEvanBeast.prefab", 2.32),
    ("envirobear_hero_beast", "Models/EnviroBearBeast/EnviroBearBeast.prefab", 2.46),
    ("easterbunny_hero_beast", "Models/EasterBunnyBeast/EasterBunnyBeast.prefab", 2.36),
    ("flylord_hero_beast", "Models/FlyLordBeast/FlyLordBeast.prefab", 2.34),
    ("furry_hero_beast", "Models/FriendlyFurryBeast/FriendlyFurryBeast.prefab", 2.40),
    ("undeadjenny_hero_beast", "Models/UndeadJennyBeast/UndeadJennyBeast.prefab", 2.28),
    ("zombieville_hero_beast", "Models/ZombievilleBeast/ZombievilleBeast.prefab", 2.32),
    ("whitegangster_hero_beast", "Models/WhiteGangsterGoreBeast/WhiteGangsterGoreBeast.prefab", 2.35),
    ("xmasgore_hero_beast", "Models/XmasGoreBeast/XmasGoreBeast.prefab", 2.35),
    ("evanhsu_hero_beast", "Models/EvanHsuBeast/EvanHsuBeast.prefab", 2.34),
    ("minipenguin_hero_beast", "Models/PenguinBeast/PenguinBeast.prefab", 2.05),
]

ALL_V15_SPECS = V15_HERO_SPECS + V15_BEAST_SPECS


def main():
    if not os.path.isdir(VENDOR_ASSETS):
        raise FileNotFoundError(f"Vendor assets missing: {VENDOR_ASSETS}")

    guids = build_guid_index(VENDOR_ASSETS)
    manifest_path = os.path.join(cl.ASSETS_DIR, "asset_manifest.json")
    with open(manifest_path, "r", encoding="utf-8") as fp:
        manifest = json.load(fp)

    new_entries = []
    for asset_id, prefab_rel, target_h in ALL_V15_SPECS:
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

    # Upsert right after penguin_hero cleanly, keeping all existing entries untouched
    new_ids = {e["id"] for e in new_entries}
    existing = [a for a in manifest["assets"] if a["id"] not in new_ids]
    insert_at = next(
        (i + 1 for i, a in enumerate(existing) if a["id"] == "penguin_hero"),
        len(existing),
    )
    manifest["assets"] = existing[:insert_at] + new_entries + existing[insert_at:]
    manifest["total_assets"] = len(manifest["assets"])

    with open(manifest_path, "w", encoding="utf-8") as fp:
        json.dump(manifest, fp, indent=2)
    print(f"Updated {manifest_path}: total_assets={manifest['total_assets']}")


if __name__ == "__main__":
    main()
