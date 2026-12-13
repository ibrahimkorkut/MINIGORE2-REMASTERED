"""Build 8 original rigged & animated zombie classes for Minigore 2: Zombies Remastered."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _add_zombie_base(b, m_skin, m_cloth, m_pants, m_eye, m_teeth, claw_scale=1.0):
    # Legs
    b.box("Thigh_L", (0.19, 0.19, 0.34), (0.16, 0.0, 0.56), bevel=0.025, mat=m_pants)
    b.box("Thigh_R", (0.19, 0.19, 0.34), (-0.16, 0.0, 0.56), bevel=0.025, mat=m_pants)
    b.box("Shin_L", (0.16, 0.17, 0.28), (0.17, 0.0, 0.27), bevel=0.02, mat=m_skin)
    b.box("Shin_R", (0.16, 0.17, 0.28), (-0.17, 0.0, 0.27), bevel=0.02, mat=m_pants)
    b.box("Shin_L", (0.19, 0.26, 0.12), (0.17, -0.04, 0.07), bevel=0.025, mat=m_skin)
    b.box("Shin_R", (0.19, 0.26, 0.12), (-0.17, -0.04, 0.07), bevel=0.025, mat=m_skin)

    # Torso
    b.box("Pelvis", (0.43, 0.26, 0.21), (0.0, 0.0, 0.78), bevel=0.035, mat=m_pants)
    b.box("Spine", (0.44, 0.27, 0.24), (0.0, 0.0, 1.00), bevel=0.035, mat=m_cloth)
    b.box("Chest", (0.52, 0.32, 0.34), (0.0, 0.0, 1.28), bevel=0.045, mat=m_cloth)

    # Arms & clawed hands (seamless shoulder -> elbow -> wrist chain)
    b.capsule("Arm_L", 0.090, 0.34, (0.41, 0.0, 1.265), rot=(0.0, -0.64, 0.0), mat=m_cloth)
    b.capsule("Arm_R", 0.090, 0.34, (-0.41, 0.0, 1.265), rot=(0.0, 0.64, 0.0), mat=m_cloth)
    b.capsule("Forearm_L", 0.082, 0.33, (0.55, -0.07, 1.035), rot=(-0.54, -0.38, 0.0), mat=m_skin)
    b.capsule("Forearm_R", 0.082, 0.33, (-0.55, -0.07, 1.035), rot=(-0.54, 0.38, 0.0), mat=m_skin)
    b.box("Forearm_L", (0.13 * claw_scale, 0.16 * claw_scale, 0.13 * claw_scale), (0.60, -0.16, 0.90), bevel=0.02, mat=m_skin)
    b.box("Forearm_R", (0.13 * claw_scale, 0.16 * claw_scale, 0.13 * claw_scale), (-0.60, -0.16, 0.90), bevel=0.02, mat=m_skin)

    # Head, jaw, eyes, jagged teeth
    b.box("Head", (0.42, 0.40, 0.40), (0.0, 0.0, 1.70), bevel=0.06, mat=m_skin)
    b.box("Head", (0.34, 0.16, 0.10), (0.0, -0.14, 1.54), bevel=0.02, mat=m_skin)
    b.box("Head", (0.085, 0.04, 0.075), (0.10, -0.21, 1.73), bevel=0.01, mat=m_eye)
    b.box("Head", (0.085, 0.04, 0.075), (-0.10, -0.21, 1.73), bevel=0.01, mat=m_eye)
    b.box("Head", (0.22, 0.04, 0.05), (0.0, -0.22, 1.58), bevel=0.008, mat=m_teeth)


def build_zombie_basic():
    cl.reset_scene()
    m_skin = cl.make_material("ZBasic_Skin", (0.44, 0.62, 0.38), roughness=0.68)
    m_cloth = cl.make_material("ZBasic_Shirt", (0.18, 0.30, 0.34), roughness=0.78)
    m_pants = cl.make_material("ZBasic_Pants", (0.16, 0.14, 0.12), roughness=0.8)
    m_eye = cl.make_material("ZBasic_Eye", (0.98, 0.82, 0.18), emission=(1.0, 0.72, 0.1), emission_strength=2.0, roughness=0.2)
    m_teeth = cl.make_material("ZBasic_Teeth", (0.86, 0.83, 0.72), roughness=0.45)

    b = cl.RiggedBuilder("zombie_basic", scale=1.0, width_scale=0.98, height_scale=0.98)
    _add_zombie_base(b, m_skin, m_cloth, m_pants, m_eye, m_teeth)
    # Torn hair tufts
    b.box("Head", (0.36, 0.34, 0.09), (0.04, 0.04, 1.90), rot=(0.0, 0.08, 0.0), bevel=0.02, mat=m_pants)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_shambler")
    return cl.export_character_lods("zombie_basic", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_fast():
    cl.reset_scene()
    m_skin = cl.make_material("ZFast_Skin", (0.58, 0.24, 0.22), roughness=0.58)
    m_cloth = cl.make_material("ZFast_Rag", (0.14, 0.10, 0.11), roughness=0.78)
    m_pants = cl.make_material("ZFast_Pants", (0.12, 0.11, 0.12), roughness=0.8)
    m_eye = cl.make_material("ZFast_Eye", (1.0, 0.15, 0.12), emission=(1.0, 0.15, 0.1), emission_strength=2.8, roughness=0.15)
    m_teeth = cl.make_material("ZFast_Teeth", (0.92, 0.88, 0.78), roughness=0.4)

    b = cl.RiggedBuilder("zombie_fast", scale=0.95, width_scale=0.82, height_scale=1.04)
    _add_zombie_base(b, m_skin, m_cloth, m_pants, m_eye, m_teeth, claw_scale=1.2)
    # Dorsal spines for aggressive silhouette
    for z in (1.10, 1.24, 1.38):
        b.cone("Chest", 0.055, 0.01, 0.16, (0.0, 0.19, z), rot=(-0.8, 0.0, 0.0), segments=6, mat=m_teeth)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_runner")
    return cl.export_character_lods("zombie_fast", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_heavy():
    cl.reset_scene()
    m_skin = cl.make_material("ZHeavy_Skin", (0.38, 0.48, 0.34), roughness=0.72)
    m_cloth = cl.make_material("ZHeavy_Vest", (0.30, 0.19, 0.12), roughness=0.75)
    m_pants = cl.make_material("ZHeavy_Pants", (0.18, 0.22, 0.28), roughness=0.78)
    m_eye = cl.make_material("ZHeavy_Eye", (1.0, 0.45, 0.10), emission=(1.0, 0.45, 0.08), emission_strength=2.2, roughness=0.2)
    m_teeth = cl.make_material("ZHeavy_Teeth", (0.84, 0.78, 0.65), roughness=0.5)

    b = cl.RiggedBuilder("zombie_heavy", scale=1.22, width_scale=1.32, height_scale=1.12)
    _add_zombie_base(b, m_skin, m_cloth, m_pants, m_eye, m_teeth, claw_scale=1.35)
    # Massive shoulder bulk & brow ridge
    b.sphere("Chest", 0.22, (0.33, 0.02, 1.38), scale=(1.1, 1.0, 0.9), mat=m_skin)
    b.sphere("Chest", 0.22, (-0.33, 0.02, 1.38), scale=(1.1, 1.0, 0.9), mat=m_skin)
    b.box("Head", (0.44, 0.14, 0.09), (0.0, -0.18, 1.82), bevel=0.02, mat=m_skin)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_brute")
    return cl.export_character_lods("zombie_heavy", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_ranged():
    cl.reset_scene()
    m_skin = cl.make_material("ZRanged_Skin", (0.36, 0.56, 0.34), roughness=0.52)
    m_cloth = cl.make_material("ZRanged_Robe", (0.15, 0.22, 0.16), roughness=0.75)
    m_pants = cl.make_material("ZRanged_Pants", (0.12, 0.14, 0.11), roughness=0.8)
    m_acid = cl.make_material("ZRanged_Acid", (0.28, 0.98, 0.22), emission=(0.25, 1.0, 0.18), emission_strength=2.6, roughness=0.2)
    m_teeth = cl.make_material("ZRanged_Teeth", (0.78, 0.85, 0.65), roughness=0.45)

    b = cl.RiggedBuilder("zombie_ranged", scale=1.0, width_scale=0.94, height_scale=1.02)
    _add_zombie_base(b, m_skin, m_cloth, m_pants, m_acid, m_teeth)
    # Glowing acid pustules & swollen throat/back sac
    b.sphere("Chest", 0.18, (0.0, 0.21, 1.30), scale=(1.1, 0.95, 1.15), mat=m_acid)
    b.sphere("Chest", 0.09, (0.19, -0.13, 1.34), mat=m_acid)
    b.sphere("Head", 0.11, (-0.16, 0.04, 1.76), mat=m_acid)
    b.sphere("Head", 0.12, (0.0, -0.17, 1.50), scale=(1.2, 0.8, 0.8), mat=m_acid)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_shambler")
    return cl.export_character_lods("zombie_ranged", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_explosive():
    cl.reset_scene()
    m_skin = cl.make_material("ZExp_Skin", (0.42, 0.34, 0.30), roughness=0.72)
    m_cloth = cl.make_material("ZExp_Harness", (0.18, 0.16, 0.15), roughness=0.7)
    m_pants = cl.make_material("ZExp_Pants", (0.14, 0.12, 0.11), roughness=0.8)
    m_glow = cl.make_material("ZExp_Plasma", (1.0, 0.38, 0.05), emission=(1.0, 0.32, 0.02), emission_strength=3.0, roughness=0.2)
    m_tank = cl.make_material("ZExp_Tank", (0.78, 0.14, 0.10), metallic=0.45, roughness=0.45)
    m_teeth = cl.make_material("ZExp_Teeth", (0.82, 0.76, 0.65), roughness=0.5)

    b = cl.RiggedBuilder("zombie_explosive", scale=1.08, width_scale=1.18, height_scale=0.98)
    _add_zombie_base(b, m_skin, m_cloth, m_pants, m_glow, m_teeth)
    # Swollen volatile glowing belly + explosive tank strapped to back
    b.sphere("Spine", 0.29, (0.0, -0.06, 1.06), scale=(1.1, 1.15, 0.95), mat=m_glow)
    b.cyl("Chest", 0.14, 0.42, (0.0, 0.22, 1.24), segments=10, mat=m_tank)
    b.cyl("Chest", 0.15, 0.06, (0.0, 0.22, 1.38), segments=10, mat=m_glow)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_shambler")
    return cl.export_character_lods("zombie_explosive", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_armored():
    cl.reset_scene()
    m_skin = cl.make_material("ZArm_Skin", (0.40, 0.50, 0.36), roughness=0.7)
    m_armor = cl.make_material("ZArm_Steel", (0.36, 0.40, 0.44), metallic=0.82, roughness=0.38)
    m_rust = cl.make_material("ZArm_Rust", (0.42, 0.22, 0.12), metallic=0.55, roughness=0.65)
    m_pants = cl.make_material("ZArm_Pants", (0.16, 0.17, 0.18), roughness=0.78)
    m_eye = cl.make_material("ZArm_Eye", (0.95, 0.22, 0.16), emission=(1.0, 0.2, 0.15), emission_strength=2.2, roughness=0.2)
    m_teeth = cl.make_material("ZArm_Teeth", (0.85, 0.82, 0.72), roughness=0.5)

    b = cl.RiggedBuilder("zombie_armored", scale=1.08, width_scale=1.12, height_scale=1.05)
    _add_zombie_base(b, m_skin, m_armor, m_pants, m_eye, m_teeth)
    # Armored chestplate, pauldrons, helmet, shin plates
    b.box("Chest", (0.58, 0.38, 0.36), (0.0, 0.0, 1.29), bevel=0.04, mat=m_armor)
    b.box("Chest", (0.22, 0.26, 0.14), (0.34, 0.0, 1.44), bevel=0.03, mat=m_rust)
    b.box("Chest", (0.22, 0.26, 0.14), (-0.34, 0.0, 1.44), bevel=0.03, mat=m_rust)
    b.box("Head", (0.48, 0.46, 0.24), (0.0, 0.01, 1.83), bevel=0.04, mat=m_armor)
    b.box("Shin_L", (0.20, 0.10, 0.26), (0.17, -0.07, 0.28), bevel=0.02, mat=m_armor)
    b.box("Shin_R", (0.20, 0.10, 0.26), (-0.17, -0.07, 0.28), bevel=0.02, mat=m_armor)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_brute")
    return cl.export_character_lods("zombie_armored", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_elite():
    cl.reset_scene()
    m_skin = cl.make_material("ZElite_Skin", (0.26, 0.22, 0.32), roughness=0.62)
    m_armor = cl.make_material("ZElite_Obsidian", (0.12, 0.10, 0.16), metallic=0.65, roughness=0.35)
    m_rune = cl.make_material("ZElite_Rune", (0.72, 0.22, 1.0), emission=(0.75, 0.2, 1.0), emission_strength=2.8, roughness=0.18)
    m_pants = cl.make_material("ZElite_Pants", (0.10, 0.09, 0.13), roughness=0.75)
    m_teeth = cl.make_material("ZElite_Teeth", (0.90, 0.88, 0.95), roughness=0.4)

    b = cl.RiggedBuilder("zombie_elite", scale=1.12, width_scale=1.06, height_scale=1.10)
    _add_zombie_base(b, m_skin, m_armor, m_pants, m_rune, m_teeth, claw_scale=1.25)
    # Horned crown + glowing rune core + spiked pauldrons
    b.cone("Head", 0.07, 0.01, 0.28, (0.18, -0.02, 1.98), rot=(0.15, 0.35, 0.0), segments=8, mat=m_rune)
    b.cone("Head", 0.07, 0.01, 0.28, (-0.18, -0.02, 1.98), rot=(0.15, -0.35, 0.0), segments=8, mat=m_rune)
    b.box("Chest", (0.20, 0.10, 0.20), (0.0, -0.15, 1.30), rot=(0.0, 0.785, 0.0), bevel=0.02, mat=m_rune)
    b.cone("Chest", 0.09, 0.01, 0.26, (0.36, 0.0, 1.50), rot=(0.0, 0.5, 0.0), segments=8, mat=m_armor)
    b.cone("Chest", 0.09, 0.01, 0.26, (-0.36, 0.0, 1.50), rot=(0.0, -0.5, 0.0), segments=8, mat=m_armor)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="zombie_runner")
    return cl.export_character_lods("zombie_elite", "zombies", arm_obj, mesh_obj, anims)


def build_zombie_giant():
    cl.reset_scene()
    m_skin = cl.make_material("ZGiant_Skin", (0.34, 0.42, 0.32), roughness=0.78)
    m_stone = cl.make_material("ZGiant_Stone", (0.28, 0.29, 0.27), roughness=0.88)
    m_cloth = cl.make_material("ZGiant_Loincloth", (0.24, 0.16, 0.11), roughness=0.82)
    m_eye = cl.make_material("ZGiant_Eye", (1.0, 0.58, 0.08), emission=(1.0, 0.55, 0.05), emission_strength=2.6, roughness=0.2)
    m_teeth = cl.make_material("ZGiant_Teeth", (0.82, 0.78, 0.66), roughness=0.5)

    b = cl.RiggedBuilder("zombie_giant", scale=1.75, width_scale=1.24, height_scale=1.15)
    _add_zombie_base(b, m_skin, m_skin, m_cloth, m_eye, m_teeth, claw_scale=1.35)
    # Stone shoulder boulders + wrist shackles + tusks
    b.sphere("Chest", 0.24, (0.34, 0.0, 1.40), subdivisions=1, mat=m_stone)
    b.sphere("Chest", 0.24, (-0.34, 0.0, 1.40), subdivisions=1, mat=m_stone)
    b.cyl("Forearm_L", 0.12, 0.10, (0.58, -0.12, 0.96), rot=(0.45, 0.18, 0.0), segments=8, mat=m_stone)
    b.cyl("Forearm_R", 0.12, 0.10, (-0.58, -0.12, 0.96), rot=(0.45, -0.18, 0.0), segments=8, mat=m_stone)
    b.cone("Head", 0.04, 0.008, 0.14, (0.11, -0.22, 1.60), rot=(-0.3, 0.0, 0.0), segments=6, mat=m_teeth)
    b.cone("Head", 0.04, 0.008, 0.14, (-0.11, -0.22, 1.60), rot=(-0.3, 0.0, 0.0), segments=6, mat=m_teeth)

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
