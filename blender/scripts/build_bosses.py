"""Build 2 original rigged & animated bosses for Minigore 2: Zombies Remastered."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def build_boss_lumberjack_titan():
    cl.reset_scene()
    m_face = cl.make_textured_material("Titan_Face", "face_boss_lumberjack.png", roughness=0.58)
    m_skin = cl.make_material("Titan_Skin", (0.48, 0.39, 0.36), roughness=0.70)
    m_shirt = cl.make_textured_material("Titan_Plaid", "cloth_flannel_red.png", roughness=0.64)
    m_dark = cl.make_material("Titan_Dark", (0.16, 0.09, 0.07), roughness=0.72)
    m_bark = cl.make_textured_material("Titan_Bark", "bark_pine.png", roughness=0.84)
    m_steel = cl.make_textured_material("Titan_Steel", "metal_gunmetal.png", metallic=0.85, roughness=0.30)
    m_glow = cl.make_material("Titan_Molten", (1.0, 0.45, 0.06), emission=(1.0, 0.42, 0.04), emission_strength=3.0, roughness=0.2)

    b = cl.RiggedBuilder("boss_lumberjack_titan", scale=2.05, width_scale=1.22, height_scale=1.08)

    # Short punchy legs & iron-shod boots
    b.box("Thigh_L", (0.23, 0.24, 0.25), (0.17, 0.0, 0.42), bevel=0.03, mat=m_dark)
    b.box("Thigh_R", (0.23, 0.24, 0.25), (-0.17, 0.0, 0.42), bevel=0.03, mat=m_dark)
    b.box("Shin_L", (0.21, 0.22, 0.18), (0.18, 0.0, 0.22), bevel=0.025, mat=m_bark)
    b.box("Shin_R", (0.21, 0.22, 0.18), (-0.18, 0.0, 0.22), bevel=0.025, mat=m_bark)
    b.box("Shin_L", (0.25, 0.34, 0.16), (0.18, -0.05, 0.08), bevel=0.035, mat=m_steel)
    b.box("Shin_R", (0.25, 0.34, 0.16), (-0.18, -0.05, 0.08), bevel=0.035, mat=m_steel)

    # Massive flannel torso + molten buckle + spiked bark pauldrons
    b.box("Pelvis", (0.54, 0.34, 0.22), (0.0, 0.0, 0.58), bevel=0.04, mat=m_dark)
    b.box("Pelvis", (0.58, 0.36, 0.08), (0.0, 0.0, 0.67), bevel=0.015, mat=m_steel)
    b.box("Pelvis", (0.15, 0.08, 0.10), (0.0, -0.18, 0.67), bevel=0.015, mat=m_glow)
    b.box("Spine", (0.56, 0.36, 0.24), (0.0, 0.0, 0.77), bevel=0.045, mat=m_shirt, uv_scale=2.2)
    b.box("Chest", (0.68, 0.42, 0.32), (0.0, 0.0, 0.97), bevel=0.05, mat=m_shirt, uv_scale=2.2)
    b.box("Chest", (0.22, 0.44, 0.33), (0.0, 0.0, 0.97), bevel=0.02, mat=m_dark)
    b.sphere("Chest", 0.25, (0.40, 0.0, 1.08), scale=(1.1, 1.0, 0.9), mat=m_bark)
    b.sphere("Chest", 0.25, (-0.40, 0.0, 1.08), scale=(1.1, 1.0, 0.9), mat=m_bark)
    b.cone("Chest", 0.075, 0.01, 0.26, (0.44, 0.0, 1.26), rot=(0.0, 0.35, 0.0), segments=7, mat=m_steel)
    b.cone("Chest", 0.075, 0.01, 0.26, (-0.44, 0.0, 1.26), rot=(0.0, -0.35, 0.0), segments=7, mat=m_steel)

    # Forward combat arms + iron gauntlets
    b.capsule("Arm_L", 0.115, 0.29, (0.415, -0.05, 0.96), rot=(-0.45, -0.68, 0.0), mat=m_shirt, uv_scale=2.2)
    b.capsule("Arm_R", 0.115, 0.29, (-0.415, -0.05, 0.96), rot=(-0.45, 0.68, 0.0), mat=m_shirt, uv_scale=2.2)
    b.capsule("Forearm_L", 0.105, 0.27, (0.50, -0.19, 0.83), rot=(-1.03, -0.38, 0.0), mat=m_skin)
    b.capsule("Forearm_R", 0.105, 0.27, (-0.50, -0.19, 0.83), rot=(-1.03, 0.38, 0.0), mat=m_skin)
    b.box("Forearm_L", (0.18, 0.18, 0.16), (0.52, -0.29, 0.78), bevel=0.03, mat=m_steel)
    b.box("Forearm_R", (0.18, 0.18, 0.16), (-0.52, -0.29, 0.78), bevel=0.03, mat=m_steel)

    # Colossal Double-Headed Titan Axe bound to WeaponSocket
    b.cyl("WeaponSocket", 0.038, 1.35, (-0.52, -0.50, 0.84), rot=(1.35, 0.0, 0.0), segments=8, mat=m_bark)
    b.box("WeaponSocket", (0.10, 0.28, 0.38), (-0.52, -0.98, 1.00), rot=(0.2, 0.0, 0.0), bevel=0.02, mat=m_steel)
    b.box("WeaponSocket", (0.04, 0.34, 0.44), (-0.52, -1.04, 1.01), rot=(0.2, 0.0, 0.0), bevel=0.01, mat=m_glow)

    # Colossal square head + painted scarred face + beard wrap + iron crown-cap
    b.head_box("Head", size=(0.68, 0.62, 0.62), loc=(0.0, 0.0, 1.37), bevel=0.07, mat_face=m_face, mat_sides=m_skin)
    b.box("Head", (0.70, 0.46, 0.18), (0.0, 0.08, 1.15), bevel=0.04, mat=m_dark)
    b.box("Head", (0.70, 0.64, 0.16), (0.0, 0.0, 1.68), bevel=0.035, mat=m_steel)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="boss")
    return cl.export_character_lods("boss_lumberjack_titan", "bosses", arm_obj, mesh_obj, anims)


def build_boss_necromancer_lord():
    cl.reset_scene()
    m_face = cl.make_textured_material("Necro_Face", "face_boss_necromancer.png", roughness=0.48)
    m_bone = cl.make_material("Necro_Bone", (0.86, 0.84, 0.76), roughness=0.52)
    m_robe = cl.make_material("Necro_Robe", (0.12, 0.08, 0.22), roughness=0.70)
    m_trim = cl.make_material("Necro_Gold", (0.82, 0.62, 0.22), metallic=0.84, roughness=0.30)
    m_soul = cl.make_material("Necro_Soul", (0.18, 0.98, 0.62), emission=(0.15, 1.0, 0.58), emission_strength=3.2, roughness=0.15)
    m_void = cl.make_material("Necro_Void", (0.62, 0.20, 0.98), emission=(0.62, 0.16, 1.0), emission_strength=2.2, roughness=0.2)

    b = cl.RiggedBuilder("boss_necromancer_lord", scale=1.92, width_scale=1.02, height_scale=1.14)

    # Robed lower body + gold greaves
    b.box("Thigh_L", (0.21, 0.22, 0.25), (0.16, 0.0, 0.42), bevel=0.03, mat=m_robe)
    b.box("Thigh_R", (0.21, 0.22, 0.25), (-0.16, 0.0, 0.42), bevel=0.03, mat=m_robe)
    b.box("Shin_L", (0.19, 0.20, 0.18), (0.17, 0.0, 0.22), bevel=0.025, mat=m_robe)
    b.box("Shin_R", (0.19, 0.20, 0.18), (-0.17, 0.0, 0.22), bevel=0.025, mat=m_robe)
    b.box("Shin_L", (0.22, 0.30, 0.14), (0.17, -0.04, 0.08), bevel=0.03, mat=m_trim)
    b.box("Shin_R", (0.22, 0.30, 0.14), (-0.17, -0.04, 0.08), bevel=0.03, mat=m_trim)

    # Layered robe torso + ribcage + high collar + soul core
    b.box("Pelvis", (0.52, 0.34, 0.22), (0.0, 0.0, 0.58), bevel=0.04, mat=m_robe)
    b.box("Spine", (0.48, 0.31, 0.22), (0.0, 0.0, 0.77), bevel=0.04, mat=m_robe)
    b.box("Chest", (0.58, 0.36, 0.30), (0.0, 0.0, 0.97), bevel=0.045, mat=m_robe)
    for rz in (0.87, 0.96, 1.05):
        b.box("Chest", (0.46, 0.08, 0.05), (0.0, -0.18, rz), bevel=0.01, mat=m_bone)
    b.sphere("Chest", 0.11, (0.0, -0.19, 0.96), mat=m_soul)
    b.box("Chest", (0.58, 0.12, 0.28), (0.0, 0.18, 1.18), bevel=0.025, mat=m_trim)
    b.cone("Chest", 0.10, 0.01, 0.30, (0.38, 0.0, 1.20), rot=(0.0, 0.45, 0.0), segments=8, mat=m_bone)
    b.cone("Chest", 0.10, 0.01, 0.30, (-0.38, 0.0, 1.20), rot=(0.0, -0.45, 0.0), segments=8, mat=m_bone)

    # Forward combat arms
    b.capsule("Arm_L", 0.095, 0.28, (0.415, -0.05, 0.96), rot=(-0.45, -0.68, 0.0), mat=m_robe)
    b.capsule("Arm_R", 0.095, 0.28, (-0.415, -0.05, 0.96), rot=(-0.45, 0.68, 0.0), mat=m_robe)
    b.capsule("Forearm_L", 0.084, 0.26, (0.50, -0.19, 0.83), rot=(-1.03, -0.38, 0.0), mat=m_bone)
    b.capsule("Forearm_R", 0.084, 0.26, (-0.50, -0.19, 0.83), rot=(-1.03, 0.38, 0.0), mat=m_bone)
    b.box("Forearm_L", (0.15, 0.16, 0.14), (0.52, -0.29, 0.78), bevel=0.025, mat=m_trim)
    b.box("Forearm_R", (0.15, 0.16, 0.14), (-0.52, -0.29, 0.78), bevel=0.025, mat=m_trim)

    # Necromancer Soul-Lantern Staff bound to WeaponSocket
    b.cyl("WeaponSocket", 0.030, 1.48, (-0.52, -0.48, 0.84), rot=(1.38, 0.0, 0.0), segments=8, mat=m_trim)
    b.box("WeaponSocket", (0.15, 0.15, 0.15), (-0.52, -1.12, 1.00), rot=(0.3, 0.785, 0.0), bevel=0.02, mat=m_trim)
    b.sphere("WeaponSocket", 0.12, (-0.52, -1.20, 1.02), subdivisions=2, mat=m_soul)

    # Big square skull head + painted skull face + horned lich crown
    b.head_box("Head", size=(0.60, 0.56, 0.58), loc=(0.0, 0.0, 1.37), bevel=0.065, mat_face=m_face, mat_sides=m_bone)
    b.box("Head", (0.64, 0.60, 0.13), (0.0, 0.0, 1.66), bevel=0.025, mat=m_trim)
    b.cone("Head", 0.075, 0.01, 0.38, (0.24, -0.02, 1.84), rot=(0.15, 0.30, 0.0), segments=8, mat=m_void)
    b.cone("Head", 0.075, 0.01, 0.38, (-0.24, -0.02, 1.84), rot=(0.15, -0.30, 0.0), segments=8, mat=m_void)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="boss")
    return cl.export_character_lods("boss_necromancer_lord", "bosses", arm_obj, mesh_obj, anims)


def build_all():
    return [
        build_boss_lumberjack_titan(),
        build_boss_necromancer_lord(),
    ]


if __name__ == "__main__":
    results = build_all()
    print(f"Built {len(results)} bosses.")
