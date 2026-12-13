"""Build original voxel-chibi rigged & animated playable hero 'Ibrahim' in Blender 5.2
for Minigore 2: Zombies Remastered, matching the chunky Minigore voxel concept.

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


def vblock(b, bone, size, loc, rot=(0.0, 0.0, 0.0), bevel=0.010, mat=None):
    """Create a crisp flat-shaded micro-beveled voxel block attached to a rig bone."""
    obj = cl.add_box(
        b._next_name("VBlk"),
        size=b._xform_size(size),
        location=b._xform_loc(loc),
        rotation=rot,
        bevel=bevel * b.scale,
        bevel_segments=1,
        material=mat,
        uv_scale=2.2 / max(b.scale, 0.25),
        smooth=False,
    )
    b.parts.append((obj, bone))
    return obj


def _build_voxel_hair(b, m_hair, m_hair_alt):
    """Build multi-layered staggered voxel curly espresso hair matching concept silhouette."""
    hair_blocks = []

    def add_hb(x, y, z, sx, sy, sz, alt=False):
        hair_blocks.append((x, y, z, sx, sy, sz, m_hair_alt if alt else m_hair))

    # Core solid scalp cap & full back cover down to collar line
    add_hb(0.0, 0.02, 1.67, 0.68, 0.62, 0.14, False)
    add_hb(0.0, 0.26, 1.44, 0.68, 0.16, 0.44, False)
    add_hb(0.0, 0.34, 1.48, 0.58, 0.10, 0.36, True)
    add_hb(0.0, 0.30, 1.24, 0.58, 0.12, 0.14, False)

    # Crown staggered voxel curls (layered ridges across top for tactile chibi volume)
    crown_grid = [
        (-0.24, -0.18, 1.75, 0.18, 0.18, 0.12, True),
        (-0.08, -0.20, 1.77, 0.18, 0.18, 0.14, False),
        (0.08, -0.19, 1.78, 0.18, 0.18, 0.15, True),
        (0.24, -0.17, 1.75, 0.18, 0.18, 0.12, False),
        (-0.26, -0.02, 1.79, 0.18, 0.20, 0.14, False),
        (-0.10, -0.01, 1.82, 0.20, 0.20, 0.16, True),
        (0.09, -0.02, 1.83, 0.20, 0.20, 0.17, False),
        (0.26, -0.01, 1.78, 0.18, 0.20, 0.13, True),
        (-0.24, 0.16, 1.77, 0.18, 0.20, 0.14, True),
        (-0.08, 0.18, 1.81, 0.20, 0.20, 0.16, False),
        (0.09, 0.17, 1.80, 0.20, 0.20, 0.15, True),
        (0.25, 0.15, 1.75, 0.18, 0.20, 0.13, False),
        # Upper peak bumps for playful messy curls
        (-0.14, -0.08, 1.89, 0.14, 0.14, 0.08, False),
        (0.04, 0.02, 1.90, 0.16, 0.16, 0.09, True),
        (0.16, -0.12, 1.86, 0.13, 0.13, 0.08, False),
        (-0.04, 0.14, 1.88, 0.15, 0.14, 0.08, True),
    ]
    for row in crown_grid:
        add_hb(*row)

    # Side temple walls & sideburns framing above/behind both ears
    for side in (-1.0, 1.0):
        add_hb(side * 0.34, 0.04, 1.62, 0.10, 0.44, 0.22, side > 0)
        add_hb(side * 0.35, 0.16, 1.46, 0.09, 0.26, 0.24, False)
        add_hb(side * 0.35, -0.12, 1.54, 0.09, 0.18, 0.18, True)
        add_hb(side * 0.34, -0.22, 1.56, 0.08, 0.12, 0.14, False)

    # Asymmetrical stepped curly bangs dipping cleanly onto top forehead
    bangs = [
        (-0.25, -0.29, 1.61, 0.13, 0.10, 0.11, False),
        (-0.14, -0.30, 1.63, 0.12, 0.10, 0.10, True),
        (-0.03, -0.31, 1.60, 0.13, 0.11, 0.12, False),
        (0.08, -0.32, 1.57, 0.13, 0.11, 0.13, True),
        (0.18, -0.30, 1.61, 0.12, 0.10, 0.11, False),
        (0.26, -0.28, 1.59, 0.11, 0.10, 0.12, True),
        # Second depth step of curl tips
        (-0.08, -0.33, 1.66, 0.11, 0.08, 0.09, True),
        (0.05, -0.34, 1.63, 0.11, 0.09, 0.09, False),
        (0.16, -0.32, 1.66, 0.10, 0.08, 0.08, True),
    ]
    for row in bangs:
        add_hb(*row)

    for x, y, z, sx, sy, sz, mat in hair_blocks:
        vblock(b, "Head", (sx, sy, sz), (x, y, z), bevel=0.008, mat=mat)


def build_ibrahim_hero():
    cl.reset_scene()

    m_skin = cl.make_material("Ibrahim_Skin", (0.80, 0.56, 0.37), roughness=0.68)
    m_skin_dark = cl.make_material("Ibrahim_SkinDark", (0.52, 0.34, 0.21), roughness=0.76)
    m_hair = cl.make_material("Ibrahim_Hair", (0.11, 0.068, 0.042), roughness=0.82)
    m_hair_alt = cl.make_material("Ibrahim_HairAlt", (0.15, 0.095, 0.058), roughness=0.80)
    m_brow = cl.make_material("Ibrahim_Brow", (0.14, 0.075, 0.038), roughness=0.72)
    m_eye = cl.make_material("Ibrahim_Eye", (0.018, 0.016, 0.016), roughness=0.22)
    m_hoodie = cl.make_material("Ibrahim_Hoodie", (0.44, 0.435, 0.415), roughness=0.82)
    m_hoodie_shade = cl.make_material("Ibrahim_HoodieShade", (0.32, 0.315, 0.30), roughness=0.86)
    m_tee = cl.make_material("Ibrahim_Tee", (0.76, 0.75, 0.72), roughness=0.78)
    m_chain = cl.make_material("Ibrahim_Chain", (0.74, 0.75, 0.74), metallic=0.38, roughness=0.35)
    m_pants = cl.make_material("Ibrahim_Pants", (0.10, 0.105, 0.12), roughness=0.82)
    m_shoe = cl.make_material("Ibrahim_Shoe", (0.78, 0.76, 0.72), roughness=0.64)
    m_sole = cl.make_material("Ibrahim_Sole", (0.58, 0.56, 0.52), roughness=0.74)

    b = cl.RiggedBuilder("ibrahim_hero", scale=1.02, width_scale=1.02, height_scale=1.0)

    # Short chunky dark charcoal pants + crisp blocky off-white sneakers
    for side, t_bone, s_bone in ((1.0, "Thigh_L", "Shin_L"), (-1.0, "Thigh_R", "Shin_R")):
        vblock(b, t_bone, (0.23, 0.24, 0.24), (side * 0.16, 0.0, 0.42), bevel=0.012, mat=m_pants)
        vblock(b, s_bone, (0.21, 0.22, 0.18), (side * 0.17, 0.0, 0.22), bevel=0.012, mat=m_pants)
        vblock(b, s_bone, (0.24, 0.33, 0.13), (side * 0.17, -0.04, 0.09), bevel=0.012, mat=m_shoe)
        vblock(b, s_bone, (0.25, 0.34, 0.04), (side * 0.17, -0.04, 0.02), bevel=0.008, mat=m_sole)

    # Blocky grey hoodie sleeves + stubby square peach skin hands
    vblock(b, "Arm_L", (0.19, 0.20, 0.26), (0.415, -0.05, 0.96), rot=(-0.45, -0.68, 0.0), bevel=0.012, mat=m_hoodie)
    vblock(b, "Arm_R", (0.19, 0.20, 0.26), (-0.415, -0.05, 0.96), rot=(-0.45, 0.68, 0.0), bevel=0.012, mat=m_hoodie)
    vblock(b, "Forearm_L", (0.18, 0.19, 0.24), (0.50, -0.19, 0.83), rot=(-1.03, -0.38, 0.0), bevel=0.012, mat=m_hoodie)
    vblock(b, "Forearm_R", (0.18, 0.19, 0.24), (-0.50, -0.19, 0.83), rot=(-1.03, 0.38, 0.0), bevel=0.012, mat=m_hoodie)
    vblock(b, "Forearm_L", (0.15, 0.15, 0.14), (0.52, -0.29, 0.78), bevel=0.012, mat=m_skin)
    vblock(b, "Forearm_R", (0.15, 0.15, 0.14), (-0.52, -0.29, 0.78), bevel=0.012, mat=m_skin)

    # Lower torso & open grey zip-up hoodie revealing crisp off-white crewneck tee
    vblock(b, "Pelvis", (0.52, 0.34, 0.19), (0.0, 0.0, 0.58), bevel=0.014, mat=m_pants)
    vblock(b, "Spine", (0.40, 0.32, 0.22), (0.0, -0.02, 0.76), bevel=0.010, mat=m_tee)
    vblock(b, "Chest", (0.40, 0.32, 0.26), (0.0, -0.02, 0.96), bevel=0.010, mat=m_tee)
    # Back jacket shell & open left/right front hoodie panels
    vblock(b, "Spine", (0.58, 0.20, 0.22), (0.0, 0.09, 0.76), bevel=0.012, mat=m_hoodie)
    vblock(b, "Chest", (0.64, 0.22, 0.28), (0.0, 0.10, 0.96), bevel=0.014, mat=m_hoodie)
    for side in (-1.0, 1.0):
        vblock(b, "Spine", (0.20, 0.35, 0.21), (side * 0.21, -0.01, 0.75), bevel=0.012, mat=m_hoodie)
        vblock(b, "Chest", (0.22, 0.37, 0.27), (side * 0.22, -0.01, 0.96), bevel=0.012, mat=m_hoodie)
        # Stepped lapel/jacket placket edge
        vblock(b, "Chest", (0.06, 0.07, 0.36), (side * 0.125, -0.185, 0.86), bevel=0.008, mat=m_hoodie_shade)
        vblock(b, "Chest", (0.20, 0.26, 0.11), (side * 0.34, 0.0, 1.06), bevel=0.012, mat=m_hoodie)

    # Neck block + Hood DOWN chunky folded collar wrapping shoulders
    vblock(b, "Chest", (0.25, 0.22, 0.13), (0.0, 0.0, 1.11), bevel=0.010, mat=m_skin)
    vblock(b, "Chest", (0.76, 0.26, 0.16), (0.0, 0.17, 1.08), bevel=0.014, mat=m_hoodie)
    vblock(b, "Chest", (0.58, 0.13, 0.10), (0.0, 0.09, 1.13), bevel=0.010, mat=m_hoodie_shade)
    vblock(b, "Chest", (0.24, 0.34, 0.14), (0.31, -0.02, 1.06), rot=(0.10, 0.0, -0.18), bevel=0.012, mat=m_hoodie)
    vblock(b, "Chest", (0.24, 0.34, 0.14), (-0.31, -0.02, 1.06), rot=(0.10, 0.0, 0.18), bevel=0.012, mat=m_hoodie)

    # 3D stepped voxel silver chain draped cleanly across upper white tee collar
    chain_steps = [
        (-0.105, -0.182, 1.045),
        (-0.080, -0.188, 1.018),
        (-0.055, -0.192, 0.990),
        (-0.028, -0.195, 0.968),
        (0.0, -0.196, 0.960),
        (0.028, -0.195, 0.968),
        (0.055, -0.192, 0.990),
        (0.080, -0.188, 1.018),
        (0.105, -0.182, 1.045),
    ]
    for cx, cy, cz in chain_steps:
        vblock(b, "Chest", (0.038, 0.038, 0.038), (cx, cy, cz), bevel=0.005, mat=m_chain)

    # Big chunky Minigore 2 beveled voxel head + 3D ears + 3D determined face
    vblock(b, "Head", (0.68, 0.62, 0.56), (0.0, 0.0, 1.38), bevel=0.018, mat=m_skin)
    for side in (-1.0, 1.0):
        # Blocky ears + inset ear cavity
        vblock(b, "Head", (0.09, 0.14, 0.18), (side * 0.37, 0.02, 1.35), bevel=0.010, mat=m_skin)
        vblock(b, "Head", (0.04, 0.07, 0.10), (side * 0.382, -0.018, 1.35), bevel=0.004, mat=m_skin_dark)
        # Determined angled dark-brown eyebrows & blocky black rectangular eyes
        brow_rot = (0.0, -0.14 if side > 0 else 0.14, 0.0)
        vblock(b, "Head", (0.19, 0.045, 0.058), (side * 0.145, -0.322, 1.445), rot=brow_rot, bevel=0.006, mat=m_brow)
        vblock(b, "Head", (0.115, 0.045, 0.110), (side * 0.145, -0.314, 1.365), bevel=0.007, mat=m_eye)

    # Straight determined mouth groove
    vblock(b, "Head", (0.14, 0.04, 0.034), (0.0, -0.314, 1.225), bevel=0.004, mat=m_skin_dark)

    # Signature 3D voxel curly espresso hair crown, back, sideburns, and bangs
    _build_voxel_hair(b, m_hair, m_hair_alt)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="hero")
    entry = cl.export_character_lods(
        "ibrahim_hero", "characters", arm_obj, mesh_obj, anims, decimate_ratio=0.45
    )
    print(
        f"Built voxel ibrahim_hero: LOD0={entry['poly_count_lod0']} LOD1={entry['poly_count_lod1']} bones={entry['bones']}"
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
