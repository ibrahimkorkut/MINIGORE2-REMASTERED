"""Import V1.6 weapons, Dual-Wield variants, bosses, enemies, companions, MeatChunks gore,
SoulBox/MegaLoot pickups, and Merchant camp props into Blender 5.2 GLBs and merge them into
assets/asset_manifest.json without touching env_*.glb or existing assets.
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
    _loot_part_keep,
    _weapon_part_keep,
    build_guid_index,
    import_rigged_character,
    import_static_prefab,
)


def _prop_clean_keep(name):
    low = name.lower()
    return not any(tok in low for tok in ("outline", "silhouette", "glow", "bloom"))


STATIC_V16_SPECS = [
    # 9 New Base Weapons + Sheep Projectile (10)
    ("weapon_super_shotgun", "weapons", "weapons", "Models/Weapons/SuperShotgun/WeaponSuperShotgun/WeaponSuperShotgun.prefab", 0.92, "max", True, _weapon_part_keep, 0.45, 0.44),
    ("weapon_sheep_launcher", "weapons", "weapons", "Models/Weapons/SheepLauncher/WeaponSheepLauncher/WeaponSheepLauncher.prefab", 0.96, "max", True, _weapon_part_keep, 0.35, 0.48),
    ("weapon_sheep_proj", "weapons", "weapons", "Models/Weapons/Sheep/WeaponSheep/WeaponSheep.prefab", 0.62, "max", True, _prop_clean_keep, 0.0, 0.68),
    ("weapon_penguin_pistol", "weapons", "weapons", "Models/Weapons/PenguinPistol/WeaponPenguinPistol/WeaponPenguinPistol.prefab", 0.64, "max", True, _weapon_part_keep, 0.20, 0.48),
    ("weapon_bomb", "weapons", "weapons", "Models/Weapons/Bomb/WeaponBomb/WeaponBomb.prefab", 0.46, "max", True, _weapon_part_keep, 0.55, 0.42),
    ("weapon_axe", "weapons", "weapons", "Models/Weapons/Axe/WeaponAxeWalk/WeaponAxeWalk.prefab", 0.92, "max", True, _weapon_part_keep, 0.55, 0.38),
    ("weapon_axe_silver", "weapons", "weapons", "Models/Weapons/AxeSilver/WeaponAxeSilverWalk/WeaponAxeSilverWalk.prefab", 0.94, "max", True, _weapon_part_keep, 0.78, 0.28),
    ("weapon_hammer", "weapons", "weapons", "Models/Weapons/Hammer/WeaponHammerWalk/WeaponHammerWalk.prefab", 0.98, "max", True, _weapon_part_keep, 0.52, 0.42),
    ("weapon_sabre", "weapons", "weapons", "Models/Weapons/Sabre/WeaponSabreWalk/WeaponSabreWalk.prefab", 0.96, "max", True, _weapon_part_keep, 0.72, 0.30),
    ("weapon_sword", "weapons", "weapons", "Models/Weapons/Sword/WeaponSword/WeaponSword.prefab", 0.98, "max", True, _weapon_part_keep, 0.75, 0.28),
    # 7 Dual-Wield Weapons
    ("weapon_dw_shotgun", "weapons", "weapons", "Models/Weapons/Shotgun/WeaponDwShotgun/WeaponDwShotgun.prefab", 0.96, "max", True, _weapon_part_keep, 0.45, 0.44),
    ("weapon_dw_super_shotgun", "weapons", "weapons", "Models/Weapons/SuperShotgun/WeaponDwSuperShotgun/WeaponDwSuperShotgun.prefab", 1.00, "max", True, _weapon_part_keep, 0.48, 0.42),
    ("weapon_dw_machine_gun", "weapons", "weapons", "Models/Weapons/MachineGun/WeaponDwMachineGun/WeaponDwMachineGun.prefab", 0.78, "max", True, _weapon_part_keep, 0.48, 0.40),
    ("weapon_dw_m60", "weapons", "weapons", "Models/Weapons/M60/WeaponDwM60/WeaponDwM60.prefab", 1.08, "max", True, _weapon_part_keep, 0.48, 0.42),
    ("weapon_dw_minigun", "weapons", "weapons", "Models/Weapons/Minigun/WeaponDwMinigun/WeaponDwMinigun.prefab", 1.16, "max", True, _weapon_part_keep, 0.55, 0.36),
    ("weapon_dw_grenade_launcher", "weapons", "weapons", "Models/Weapons/GrenadeLauncher/WeaponDwGrenadeLauncher/WeaponDwGrenadeLauncher.prefab", 0.96, "max", True, _weapon_part_keep, 0.42, 0.46),
    ("weapon_dw_sheep_launcher", "weapons", "weapons", "Models/Weapons/SheepLauncher/WeaponDwSheepLauncher/WeaponDwSheepLauncher.prefab", 1.04, "max", True, _weapon_part_keep, 0.38, 0.46),
    # 3 Companions
    ("companion_guardian_demon", "weapons", "props", "Models/ItemGuardianDemon/ItemGuardianDemon.prefab", 1.15, "height", False, _prop_clean_keep, 0.05, 0.58),
    ("companion_grim_reaper", "weapons", "props", "Models/ItemGrimReaper/ItemGrimReaper.prefab", 1.18, "height", False, _prop_clean_keep, 0.12, 0.58),
    ("companion_penguin", "weapons", "props", "Models/ItemPenguin/ItemPenguin.prefab", 0.98, "height", False, _prop_clean_keep, 0.05, 0.52),
    # Gore Chunks & Special Loot Pickups
    ("vfx_meat_chunks", "weapons", "props", "Models/MeatChunks01/MeatChunks01.prefab", 0.48, "max", True, _prop_clean_keep, 0.0, 0.48),
    ("loot_soul_box_closed", "weapons", "weapons", "Models/SoulBoxClosed/SoulBoxClosed.prefab", 0.78, "max", False, _loot_part_keep, 0.25, 0.48),
    ("loot_soul_box_open", "weapons", "weapons", "Models/SoulBoxOpen/SoulBoxOpen.prefab", 0.82, "max", False, _loot_part_keep, 0.25, 0.48),
    ("loot_mega_loot", "weapons", "weapons", "Models/MegaLoot/MegaLoot.prefab", 0.88, "max", False, _prop_clean_keep, 0.35, 0.45),
    # Wormwolf trailing body + Merchant Camp props
    ("boss_wormwolf_body", "environments", "props", "Models/WormwolfBody/WormwolfBody.prefab", 1.75, "height", False, _prop_clean_keep, 0.0, 0.65),
    ("prop_merchant_store", "environments", "props", "Models/MerchantStore/MerchantStore.prefab", 2.45, "height", False, _prop_clean_keep, 0.05, 0.66),
    ("prop_merchant_wagon", "environments", "props", "Models/MerchantWagonPost/MerchantWagonPost.prefab", 1.95, "height", False, _prop_clean_keep, 0.05, 0.70),
    ("prop_merchant_idle", "environments", "props", "Models/MerchantIdle/MerchantIdle.prefab", 1.90, "height", False, _prop_clean_keep, 0.05, 0.65),
]

RIGGED_V16_SPECS = [
    # 6 New Bosses
    ("boss_metusalem", "bosses", "Models/Metusalem1st/Metusalem1st.prefab", 2.85, "boss"),
    ("boss_wormwolf", "bosses", "Models/WormwolfHead/WormwolfHead.prefab", 2.45, "boss"),
    ("boss_cossack_general", "bosses", "Models/CossackGeneral1st/CossackGeneral1st.prefab", 2.65, "boss"),
    ("boss_cossack_giant", "bosses", "Models/CossackGiant1st/CossackGiant1st.prefab", 3.05, "boss"),
    ("boss_pork_giant", "bosses", "Models/PorkGiant1st/PorkGiant1st.prefab", 2.95, "boss"),
    ("boss_furry_giant", "bosses", "Models/FurryGiant1st/FurryGiant1st.prefab", 3.05, "boss"),
    # 15 New Enemies
    ("zombie_alligator", "zombies", "Models/Alligator1st/Alligator1st.prefab", 1.48, "zombie_runner"),
    ("zombie_vulture", "zombies", "Models/Vulture1st/Vulture1st.prefab", 1.60, "zombie_runner"),
    ("zombie_sheep_small", "zombies", "Models/SheepSmall1st/SheepSmall1st.prefab", 1.18, "zombie_walker"),
    ("zombie_domovoi", "zombies", "Models/Domovoi1st/Domovoi1st.prefab", 1.66, "zombie_walker"),
    ("zombie_greedy", "zombies", "Models/Greedy1st/Greedy1st.prefab", 1.72, "zombie_runner"),
    ("zombie_evil_guard", "zombies", "Models/EvilGuard1st/EvilGuard1st.prefab", 1.90, "zombie_brute"),
    ("zombie_blind", "zombies", "Models/ZombieBlind/ZombieBlind.prefab", 1.74, "zombie_walker"),
    ("zombie_elf", "zombies", "Models/Zombie_Elf1st/Zombie_Elf1st.prefab", 1.44, "zombie_runner"),
    ("zombie_jester", "zombies", "Models/Zombie_Jester1st/Zombie_Jester1st.prefab", 1.76, "zombie_runner"),
    ("zombie_grandpa", "zombies", "Models/Zombie_Grandpa1st/Zombie_Grandpa1st.prefab", 1.72, "zombie_walker"),
    ("zombie_grandma", "zombies", "Models/Zombie_Grandma1st/Zombie_Grandma1st.prefab", 1.68, "zombie_walker"),
    ("zombie_jenny", "zombies", "Models/Zombie_Jenny1st/Zombie_Jenny1st.prefab", 1.72, "zombie_runner"),
    ("zombie_jerry", "zombies", "Models/Zombie_Jerry1st/Zombie_Jerry1st.prefab", 1.76, "zombie_walker"),
    ("zombie_envirobear", "zombies", "Models/Zombie_EnviroBear1st/Zombie_EnviroBear1st.prefab", 1.92, "zombie_brute"),
    ("zombie_zombieville", "zombies", "Models/Zombie_Zombieville1st/Zombie_Zombieville1st.prefab", 1.74, "zombie_walker"),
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
    ) in STATIC_V16_SPECS:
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

    for asset_id, cat, prefab_rel, target_h, anim_style in RIGGED_V16_SPECS:
        e = import_rigged_character(asset_id, cat, prefab_rel, target_h, anim_style, guids)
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
