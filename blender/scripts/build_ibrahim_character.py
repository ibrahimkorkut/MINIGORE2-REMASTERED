"""Build original rigged & animated playable hero character 'Ibrahim' in Blender 5.2
for Minigore 2: Zombies Remastered.

Exports assets/characters/ibrahim_hero_lod0.glb, ibrahim_hero_lod1.glb,
blender/characters/ibrahim_hero.blend, and updates assets/asset_manifest.json.
"""

import json
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def build_ibrahim_hero():
    cl.reset_scene()

    m_face = cl.make_textured_material("Ibrahim_Face", "face_ibrahim.png", roughness=0.72)
    m_skin = cl.make_material("Ibrahim_Skin", (0.72, 0.50, 0.44), roughness=0.68)
    m_hoodie = cl.make_textured_material("Ibrahim_Hoodie", "cloth_hoodie_grey.png", roughness=0.88)
    m_lining = cl.make_material("Ibrahim_HoodLining", (0.68, 0.70, 0.73), roughness=0.90)
    m_tee = cl.make_material("Ibrahim_Tee", (0.78, 0.80, 0.82), roughness=0.86)
    m_silver = cl.make_material("Ibrahim_Silver", (0.86, 0.88, 0.92), metallic=0.92, roughness=0.20)
    m_hair = cl.make_material("Ibrahim_Hair", (0.035, 0.03, 0.03), roughness=0.92)
    m_joggers = cl.make_material("Ibrahim_Joggers", (0.06, 0.065, 0.08), roughness=0.88)
    m_sneaker = cl.make_material("Ibrahim_Sneaker", (0.76, 0.78, 0.80), roughness=0.62)
    m_sole = cl.make_material("Ibrahim_Sole", (0.32, 0.34, 0.38), roughness=0.70)

    b = cl.RiggedBuilder("ibrahim_hero", scale=1.02, width_scale=1.02, height_scale=1.0)

    # Dark charcoal joggers + chunky white streetwear sneakers with grey soles
    b.box("Thigh_L", (0.21, 0.22, 0.24), (0.16, 0.0, 0.42), bevel=0.03, mat=m_joggers)
    b.box("Thigh_R", (0.21, 0.22, 0.24), (-0.16, 0.0, 0.42), bevel=0.03, mat=m_joggers)
    b.box("Shin_L", (0.19, 0.21, 0.18), (0.17, 0.0, 0.22), bevel=0.025, mat=m_joggers)
    b.box("Shin_R", (0.19, 0.21, 0.18), (-0.17, 0.0, 0.22), bevel=0.025, mat=m_joggers)
    b.box("Shin_L", (0.23, 0.31, 0.14), (0.17, -0.04, 0.09), bevel=0.035, mat=m_sneaker)
    b.box("Shin_R", (0.23, 0.31, 0.14), (-0.17, -0.04, 0.09), bevel=0.035, mat=m_sneaker)
    b.box("Shin_L", (0.24, 0.32, 0.04), (0.17, -0.04, 0.02), bevel=0.01, mat=m_sole)
    b.box("Shin_R", (0.24, 0.32, 0.04), (-0.17, -0.04, 0.02), bevel=0.01, mat=m_sole)

    # Full heather-grey hoodie sleeves + cuffs + bare hands
    b.capsule("Arm_L", 0.10, 0.28, (0.415, -0.05, 0.96), rot=(-0.45, -0.68, 0.0), mat=m_hoodie, uv_scale=2.4)
    b.capsule("Arm_R", 0.10, 0.28, (-0.415, -0.05, 0.96), rot=(-0.45, 0.68, 0.0), mat=m_hoodie, uv_scale=2.4)
    b.capsule("Forearm_L", 0.092, 0.25, (0.50, -0.19, 0.83), rot=(-1.03, -0.38, 0.0), mat=m_hoodie, uv_scale=2.4)
    b.capsule("Forearm_R", 0.092, 0.25, (-0.50, -0.19, 0.83), rot=(-1.03, 0.38, 0.0), mat=m_hoodie, uv_scale=2.4)
    b.box("Forearm_L", (0.145, 0.145, 0.135), (0.52, -0.29, 0.78), bevel=0.03, mat=m_skin)
    b.box("Forearm_R", (0.145, 0.145, 0.135), (-0.52, -0.29, 0.78), bevel=0.03, mat=m_skin)

    # Lower torso: joggers waist + heather-grey hoodie rib hem + kangaroo pockets
    b.box("Pelvis", (0.50, 0.32, 0.19), (0.0, 0.0, 0.58), bevel=0.04, mat=m_joggers)
    b.box("Pelvis", (0.54, 0.35, 0.085), (0.0, 0.0, 0.67), bevel=0.02, mat=m_hoodie, uv_scale=2.4)
    b.box("Spine", (0.53, 0.35, 0.22), (0.0, 0.0, 0.77), bevel=0.04, mat=m_hoodie, uv_scale=2.4)
    b.box("Spine", (0.17, 0.05, 0.13), (0.14, -0.165, 0.75), bevel=0.015, mat=m_hoodie, uv_scale=2.4)
    b.box("Spine", (0.17, 0.05, 0.13), (-0.14, -0.165, 0.75), bevel=0.015, mat=m_hoodie, uv_scale=2.4)

    # Upper torso: inner crisp white crewneck tee + open zip-up grey hoodie panels
    b.box("Chest", (0.48, 0.34, 0.27), (0.0, -0.01, 0.96), bevel=0.04, mat=m_tee)
    b.box("Chest", (0.62, 0.19, 0.28), (0.0, 0.105, 0.96), bevel=0.045, mat=m_hoodie, uv_scale=2.4)
    b.box("Chest", (0.22, 0.38, 0.28), (0.21, 0.0, 0.96), bevel=0.04, mat=m_hoodie, uv_scale=2.4)
    b.box("Chest", (0.22, 0.38, 0.28), (-0.21, 0.0, 0.96), bevel=0.04, mat=m_hoodie, uv_scale=2.4)
    b.box("Chest", (0.20, 0.25, 0.11), (0.34, 0.0, 1.07), bevel=0.03, mat=m_hoodie, uv_scale=2.6)
    b.box("Chest", (0.20, 0.25, 0.11), (-0.34, 0.0, 1.07), bevel=0.03, mat=m_hoodie, uv_scale=2.6)

    # White inner fleece lapels along open zipper + metallic zipper track & slider
    b.box("Chest", (0.055, 0.05, 0.24), (0.11, -0.175, 0.98), rot=(0.0, -0.12, 0.0), bevel=0.012, mat=m_lining)
    b.box("Chest", (0.055, 0.05, 0.24), (-0.11, -0.175, 0.98), rot=(0.0, 0.12, 0.0), bevel=0.012, mat=m_lining)
    b.box("Spine", (0.032, 0.035, 0.20), (0.0, -0.175, 0.77), bevel=0.006, mat=m_silver)
    b.box("Chest", (0.022, 0.035, 0.21), (0.095, -0.190, 0.96), bevel=0.005, mat=m_silver)
    b.box("Chest", (0.022, 0.035, 0.21), (-0.095, -0.190, 0.96), bevel=0.005, mat=m_silver)
    b.box("Chest", (0.038, 0.045, 0.055), (0.0, -0.188, 0.87), bevel=0.008, mat=m_silver)

    # Hoodie drawstrings hanging near lapels
    b.capsule("Chest", 0.014, 0.16, (0.075, -0.196, 0.95), rot=(0.0, 0.06, 0.0), mat=m_lining)
    b.capsule("Chest", 0.014, 0.16, (-0.075, -0.196, 0.95), rot=(0.0, -0.06, 0.0), mat=m_lining)

    # Draped silver chain necklace over the white t-shirt neckline
    chain_pts = [
        (0.088, -0.184, 1.065, 0.45),
        (0.052, -0.191, 1.025, 0.72),
        (0.0, -0.194, 1.008, 1.57),
        (-0.052, -0.191, 1.025, -0.72),
        (-0.088, -0.184, 1.065, -0.45),
    ]
    for cx, cy, cz, roll in chain_pts:
        b.capsule("Chest", 0.017, 0.072, (cx, cy, cz), rot=(0.15, roll, 0.0), segments=10, mat=m_silver)

    # Proportional chunky Minigore-scale head mapped 1:1 with user's portrait
    b.head_box(
        "Head",
        size=(0.58, 0.54, 0.64),
        loc=(0.0, 0.0, 1.36),
        bevel=0.04,
        mat_face=m_face,
        mat_sides=m_skin,
    )

    # Sculpted grey hood UP wrapping back, sides, and top arch cleanly without face occlusion
    b.box("Head", (0.72, 0.42, 0.70), (0.0, 0.13, 1.39), bevel=0.07, mat=m_hoodie, uv_scale=2.2)
    b.box("Head", (0.10, 0.32, 0.64), (0.31, -0.08, 1.38), bevel=0.035, mat=m_hoodie, uv_scale=2.2)
    b.box("Head", (0.10, 0.32, 0.64), (-0.31, -0.08, 1.38), bevel=0.035, mat=m_hoodie, uv_scale=2.2)
    b.box("Head", (0.72, 0.50, 0.13), (0.0, 0.04, 1.72), rot=(-0.08, 0.0, 0.0), bevel=0.045, mat=m_hoodie, uv_scale=2.2)

    # Soft off-white inner fleece lining framing behind the cheeks and forehead border
    b.box("Head", (0.06, 0.15, 0.58), (0.27, -0.17, 1.37), bevel=0.02, mat=m_lining)
    b.box("Head", (0.06, 0.15, 0.58), (-0.27, -0.17, 1.37), bevel=0.02, mat=m_lining)
    b.box("Head", (0.60, 0.15, 0.07), (0.0, -0.17, 1.67), bevel=0.02, mat=m_lining)

    # Subtle dark hair crown tucked cleanly behind the photo hairline for top-down depth
    b.box("Head", (0.56, 0.40, 0.08), (0.0, -0.04, 1.66), bevel=0.03, mat=m_hair)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="hero")
    entry = cl.export_character_lods(
        "ibrahim_hero", "characters", arm_obj, mesh_obj, anims, decimate_ratio=0.45
    )
    print(
        f"Built ibrahim_hero: LOD0={entry['poly_count_lod0']} LOD1={entry['poly_count_lod1']} bones={entry['bones']}"
    )
    return entry


def update_manifest_entry(entry):
    manifest_path = os.path.join(cl.ASSETS_DIR, "asset_manifest.json")
    with open(manifest_path, "r", encoding="utf-8") as fp:
        manifest = json.load(fp)

    clean_entry = {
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

    assets = [a for a in manifest["assets"] if a.get("id") != "ibrahim_hero"]
    insert_at = next(
        (i + 1 for i, a in enumerate(assets) if a.get("id") == "ranger_warden"),
        len(assets),
    )
    assets.insert(insert_at, clean_entry)
    manifest["assets"] = assets
    manifest["total_assets"] = len(assets)

    with open(manifest_path, "w", encoding="utf-8") as fp:
        json.dump(manifest, fp, indent=2)
        fp.write("\n")
    print(f"Updated asset_manifest.json: total_assets={manifest['total_assets']}")


if __name__ == "__main__":
    built = build_ibrahim_hero()
    update_manifest_entry(built)
