"""Build 8 original rigged & animated zombie classes for Minigore 2: Zombies Remastered."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _add_chunky_zombie_base(b, m_skin, m_cloth, m_pants, m_face, claw_scale=1.0, head_scale=1.0):
    # Short punchy legs & undead feet
    b.box("Thigh_L", (0.20, 0.20, 0.24), (0.16, 0.0, 0.42), bevel=0.025, mat=m_pants, uv_scale=2.4)
    b.box("Thigh_R", (0.20, 0.20, 0.24), (-0.16, 0.0, 0.42), bevel=0.025, mat=m_pants, uv_scale=2.4)
    b.box("Shin_L", (0.17, 0.19, 0.18), (0.17, 0.0, 0.22), bevel=0.02, mat=m_skin)
    b.box("Shin_R", (0.17, 0.19, 0.18), (-0.17, 0.0, 0.22), bevel=0.02, mat=m_pants, uv_scale=2.4)
    b.box("Shin_L", (0.21, 0.28, 0.14), (0.17, -0.04, 0.07), bevel=0.025, mat=m_skin)
    b.box("Shin_R", (0.21, 0.28, 0.14), (-0.17, -0.04, 0.07), bevel=0.025, mat=m_skin)

    # Stocky zombie torso
    b.box("Pelvis", (0.48, 0.30, 0.20), (0.0, 0.0, 0.58), bevel=0.035, mat=m_pants, uv_scale=2.4)
    b.box("Spine", (0.48, 0.31, 0.22), (0.0, 0.0, 0.77), bevel=0.035, mat=m_cloth, uv_scale=2.4)
    b.box("Chest", (0.58, 0.36, 0.28), (0.0, 0.0, 0.96), bevel=0.045, mat=m_cloth, uv_scale=2.4)

    # Outstretched grabbing arms & claws
    b.capsule("Arm_L", 0.092, 0.28, (0.415, -0.05, 0.96), rot=(-0.45, -0.68, 0.0), mat=m_cloth, uv_scale=2.4)
    b.capsule("Arm_R", 0.092, 0.28, (-0.415, -0.05, 0.96), rot=(-0.45, 0.68, 0.0), mat=m_cloth, uv_scale=2.4)
    b.capsule("Forearm_L", 0.084, 0.26, (0.50, -0.19, 0.83), rot=(-1.03, -0.38, 0.0), mat=m_skin)
    b.capsule("Forearm_R", 0.084, 0.26, (-0.50, -0.19, 0.83), rot=(-1.03, 0.38, 0.0), mat=m_skin)
    b.box("Forearm_L", (0.14 * claw_scale, 0.18 * claw_scale, 0.14 * claw_scale), (0.52, -0.30, 0.78), bevel=0.025, mat=m_skin)
    b.box("Forearm_R", (0.14 * claw_scale, 0.18 * claw_scale, 0.14 * claw_scale), (-0.52, -0.30, 0.78), bevel=0.025, mat=m_skin)

    # Big chunky Minigore 2 square head with painted face on -Y
    hs = float(head_scale)
    b.head_box(
        "Head",
        size=(0.64 * hs, 0.58 * hs, 0.58 * hs),
        loc=(0.0, 0.0, 1.35),
        bevel=0.065,
        mat_face=m_face,
        mat_sides=m_skin,
    )


def build_zombie_basic():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZBasic_Face", "face_zombie_basic.png", roughness=0.62)
    m_skin = cl.make_material("ZBasic_Skin", (0.44, 0.62, 0.36), roughness=0.68)
    m_cloth = cl.make_textured_material("ZBasic_Shirt", "cloth_zombie_tattered.png", roughness=0.78)
    m_pants = cl.make_textured_material("ZBasic_Pants", "cloth_denim.png", roughness=0.80)

    b = cl.RiggedBuilder("zombie_basic", scale=1.0, width_scale=1.0, height_scale=0.98)
    _add_chunky_zombie_base(b, m_skin, m_cloth, m_pants, m_face)
    b.box("Head", (0.52, 0.48, 0.12), (0.04, 0.04, 1.65), rot=(0.0, 0.08, 0.0), bevel=0.03, mat=m_pants)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_shambler")
    return cl.export_character_lods("zombie_basic", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_fast():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZFast_Face", "face_zombie_fast.png", roughness=0.55)
    m_skin = cl.make_material("ZFast_Skin", (0.64, 0.54, 0.52), roughness=0.58)
    m_cloth = cl.make_textured_material("ZFast_Rag", "cloth_zombie_tattered.png", roughness=0.78)
    m_pants = cl.make_material("ZFast_Pants", (0.14, 0.11, 0.12), roughness=0.80)
    m_bone = cl.make_material("ZFast_Bone", (0.92, 0.88, 0.78), roughness=0.45)

    b = cl.RiggedBuilder("zombie_fast", scale=0.95, width_scale=0.88, height_scale=1.02)
    _add_chunky_zombie_base(b, m_skin, m_cloth, m_pants, m_face, claw_scale=1.22)
    for z in (0.82, 0.94, 1.06):
        b.cone("Chest", 0.06, 0.01, 0.18, (0.0, 0.21, z), rot=(-0.85, 0.0, 0.0), segments=6, mat=m_bone)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_runner")
    return cl.export_character_lods("zombie_fast", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_heavy():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZHeavy_Face", "face_zombie_heavy.png", roughness=0.64)
    m_skin = cl.make_material("ZHeavy_Skin", (0.38, 0.48, 0.34), roughness=0.72)
    m_cloth = cl.make_textured_material("ZHeavy_Vest", "cloth_duster_armor.png", roughness=0.72)
    m_pants = cl.make_textured_material("ZHeavy_Pants", "cloth_denim.png", roughness=0.78)

    b = cl.RiggedBuilder("zombie_heavy", scale=1.22, width_scale=1.30, height_scale=1.10)
    _add_chunky_zombie_base(b, m_skin, m_cloth, m_pants, m_face, claw_scale=1.35)
    b.sphere("Chest", 0.22, (0.36, 0.02, 1.05), scale=(1.1, 1.0, 0.9), mat=m_skin)
    b.sphere("Chest", 0.22, (-0.36, 0.02, 1.05), scale=(1.1, 1.0, 0.9), mat=m_skin)
    b.box("Head", (0.64, 0.16, 0.10), (0.0, -0.24, 1.56), bevel=0.02, mat=m_skin)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_brute")
    return cl.export_character_lods("zombie_heavy", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_ranged():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZRanged_Face", "face_zombie_ranged.png", roughness=0.52)
    m_skin = cl.make_material("ZRanged_Skin", (0.28, 0.56, 0.46), roughness=0.55)
    m_cloth = cl.make_textured_material("ZRanged_Robe", "cloth_zombie_tattered.png", roughness=0.75)
    m_pants = cl.make_material("ZRanged_Pants", (0.12, 0.16, 0.13), roughness=0.80)
    m_acid = cl.make_material("ZRanged_Acid", (0.35, 0.98, 0.24), emission=(0.28, 1.0, 0.20), emission_strength=2.5, roughness=0.2)

    b = cl.RiggedBuilder("zombie_ranged", scale=1.0, width_scale=0.96, height_scale=1.0)
    _add_chunky_zombie_base(b, m_skin, m_cloth, m_pants, m_face)
    b.sphere("Chest", 0.20, (0.0, 0.22, 0.98), scale=(1.1, 0.95, 1.15), mat=m_acid)
    b.sphere("Chest", 0.10, (0.22, -0.15, 1.02), mat=m_acid)
    b.sphere("Head", 0.13, (-0.28, 0.06, 1.46), mat=m_acid)
    b.sphere("Head", 0.11, (0.26, 0.08, 1.24), mat=m_acid)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_shambler")
    return cl.export_character_lods("zombie_ranged", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_explosive():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZExp_Face", "face_zombie_explosive.png", roughness=0.58)
    m_skin = cl.make_material("ZExp_Skin", (0.28, 0.26, 0.28), roughness=0.72)
    m_cloth = cl.make_textured_material("ZExp_Harness", "cloth_zombie_tattered.png", roughness=0.72)
    m_pants = cl.make_material("ZExp_Pants", (0.15, 0.13, 0.12), roughness=0.80)
    m_glow = cl.make_material("ZExp_Plasma", (1.0, 0.38, 0.05), emission=(1.0, 0.34, 0.02), emission_strength=2.8, roughness=0.2)
    m_barrel = cl.make_textured_material("ZExp_Barrel", "hazard_barrel.png", metallic=0.35, roughness=0.42)

    b = cl.RiggedBuilder("zombie_explosive", scale=1.08, width_scale=1.18, height_scale=0.98)
    _add_chunky_zombie_base(b, m_skin, m_cloth, m_pants, m_face)
    b.sphere("Spine", 0.32, (0.0, -0.06, 0.80), scale=(1.1, 1.15, 0.92), mat=m_glow)
    b.cyl("Chest", 0.18, 0.46, (0.0, 0.26, 0.94), segments=12, mat=m_barrel, uv_scale=1.6)
    b.cyl("Chest", 0.19, 0.06, (0.0, 0.26, 1.10), segments=12, mat=m_glow)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_shambler")
    return cl.export_character_lods("zombie_explosive", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_armored():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZArm_Face", "face_zombie_armored.png", roughness=0.38, metallic=0.4)
    m_skin = cl.make_material("ZArm_Skin", (0.40, 0.50, 0.36), roughness=0.70)
    m_armor = cl.make_textured_material("ZArm_Steel", "metal_gunmetal.png", metallic=0.82, roughness=0.36)
    m_duster = cl.make_textured_material("ZArm_Rust", "cloth_duster_armor.png", metallic=0.45, roughness=0.58)
    m_pants = cl.make_textured_material("ZArm_Pants", "cloth_denim.png", roughness=0.78)

    b = cl.RiggedBuilder("zombie_armored", scale=1.08, width_scale=1.12, height_scale=1.04)
    _add_chunky_zombie_base(b, m_skin, m_armor, m_pants, m_face)
    b.box("Chest", (0.64, 0.42, 0.32), (0.0, 0.0, 0.97), bevel=0.04, mat=m_armor, uv_scale=2.2)
    b.box("Chest", (0.24, 0.28, 0.15), (0.38, 0.0, 1.09), bevel=0.03, mat=m_duster)
    b.box("Chest", (0.24, 0.28, 0.15), (-0.38, 0.0, 1.09), bevel=0.03, mat=m_duster)
    b.box("Head", (0.68, 0.64, 0.24), (0.0, 0.01, 1.56), bevel=0.04, mat=m_armor)
    b.box("Shin_L", (0.21, 0.11, 0.22), (0.17, -0.08, 0.22), bevel=0.02, mat=m_armor)
    b.box("Shin_R", (0.21, 0.11, 0.22), (-0.17, -0.08, 0.22), bevel=0.02, mat=m_armor)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_brute")
    return cl.export_character_lods("zombie_armored", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_elite():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZElite_Face", "face_zombie_elite.png", roughness=0.54)
    m_skin = cl.make_material("ZElite_Skin", (0.24, 0.18, 0.32), roughness=0.62)
    m_armor = cl.make_textured_material("ZElite_Obsidian", "metal_gunmetal.png", metallic=0.65, roughness=0.34)
    m_rune = cl.make_material("ZElite_Rune", (0.76, 0.24, 1.0), emission=(0.76, 0.22, 1.0), emission_strength=2.6, roughness=0.18)
    m_pants = cl.make_material("ZElite_Pants", (0.10, 0.09, 0.14), roughness=0.75)

    b = cl.RiggedBuilder("zombie_elite", scale=1.12, width_scale=1.08, height_scale=1.08)
    _add_chunky_zombie_base(b, m_skin, m_armor, m_pants, m_face, claw_scale=1.25)
    b.cone("Head", 0.08, 0.01, 0.34, (0.24, -0.02, 1.72), rot=(0.15, 0.35, 0.0), segments=8, mat=m_rune)
    b.cone("Head", 0.08, 0.01, 0.34, (-0.24, -0.02, 1.72), rot=(0.15, -0.35, 0.0), segments=8, mat=m_rune)
    b.box("Chest", (0.22, 0.10, 0.22), (0.0, -0.18, 0.96), rot=(0.0, 0.785, 0.0), bevel=0.02, mat=m_rune)
    b.cone("Chest", 0.10, 0.01, 0.28, (0.38, 0.0, 1.15), rot=(0.0, 0.5, 0.0), segments=8, mat=m_armor)
    b.cone("Chest", 0.10, 0.01, 0.28, (-0.38, 0.0, 1.15), rot=(0.0, -0.5, 0.0), segments=8, mat=m_armor)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_runner")
    return cl.export_character_lods("zombie_elite", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_giant():
    cl.reset_scene()
    m_face = cl.make_textured_material("ZGiant_Face", "face_zombie_giant.png", roughness=0.66)
    m_skin = cl.make_material("ZGiant_Skin", (0.36, 0.44, 0.30), roughness=0.76)
    m_stone = cl.make_textured_material("ZGiant_Stone", "stone_cliff.png", roughness=0.86)
    m_cloth = cl.make_textured_material("ZGiant_Loincloth", "cloth_zombie_tattered.png", roughness=0.82)
    m_teeth = cl.make_material("ZGiant_Teeth", (0.86, 0.80, 0.66), roughness=0.48)

    b = cl.RiggedBuilder("zombie_giant", scale=1.72, width_scale=1.22, height_scale=1.12)
    _add_chunky_zombie_base(b, m_skin, m_skin, m_cloth, m_face, claw_scale=1.35)
    b.sphere("Chest", 0.25, (0.36, 0.0, 1.06), subdivisions=1, mat=m_stone)
    b.sphere("Chest", 0.25, (-0.36, 0.0, 1.06), subdivisions=1, mat=m_stone)
    b.cyl("Forearm_L", 0.12, 0.10, (0.51, -0.22, 0.81), rot=(0.95, 0.18, 0.0), segments=8, mat=m_stone)
    b.cyl("Forearm_R", 0.12, 0.10, (-0.51, -0.22, 0.81), rot=(0.95, -0.18, 0.0), segments=8, mat=m_stone)
    b.cone("Head", 0.05, 0.01, 0.16, (0.14, -0.30, 1.22), rot=(-0.3, 0.0, 0.0), segments=6, mat=m_teeth)
    b.cone("Head", 0.05, 0.01, 0.16, (-0.14, -0.30, 1.22), rot=(-0.3, 0.0, 0.0), segments=6, mat=m_teeth)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_brute")
    return cl.export_character_lods("zombie_giant", "zombies", arm_obj, mesh_obj, anims)


def build_all():
    return [
        build_zombie_basic(),
        build_zombie_fast(),
        build_zombie_heavy(),
        build_zombie_ranged(),
        build_zombie_explosive(),
        build_zombie_armored(),
        build_zombie_elite(),
        build_zombie_giant(),
    ]


if __name__ == "__main__":
    results = build_all()
    print(f"Built {len(results)} zombies.")
