"""Build 2 original rigged & animated bosses for Minigore 2: Zombies Remastered."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def build_boss_lumberjack_titan():
    cl.reset_scene()
    m_skin = cl.make_material("Titan_Skin", (0.38, 0.36, 0.34), roughness=0.72)
    m_shirt = cl.make_material("Titan_Plaid", (0.62, 0.09, 0.09), roughness=0.65)
    m_dark = cl.make_material("Titan_Dark", (0.14, 0.08, 0.07), roughness=0.72)
    m_bark = cl.make_material("Titan_Bark", (0.24, 0.16, 0.10), roughness=0.85)
    m_steel = cl.make_material("Titan_Steel", (0.58, 0.62, 0.68), metallic=0.88, roughness=0.30)
    m_glow = cl.make_material("Titan_Molten", (1.0, 0.45, 0.06), emission=(1.0, 0.42, 0.04), emission_strength=3.2, roughness=0.2)

    b = cl.RiggedBuilder("boss_lumberjack_titan", scale=2.1, width_scale=1.22, height_scale=1.10)

    # Heavy legs & iron-shod boots
    b.box("Thigh_L", (0.22, 0.22, 0.36), (0.17, 0.0, 0.56), bevel=0.03, mat=m_dark)
    b.box("Thigh_R", (0.22, 0.22, 0.36), (-0.17, 0.0, 0.56), bevel=0.03, mat=m_dark)
    b.box("Shin_L", (0.20, 0.21, 0.28), (0.18, 0.0, 0.27), bevel=0.025, mat=m_bark)
    b.box("Shin_R", (0.20, 0.21, 0.28), (-0.18, 0.0, 0.27), bevel=0.025, mat=m_bark)
    b.box("Shin_L", (0.24, 0.32, 0.15), (0.18, -0.05, 0.08), bevel=0.03, mat=m_steel)
    b.box("Shin_R", (0.24, 0.32, 0.15), (-0.18, -0.05, 0.08), bevel=0.03, mat=m_steel)

    # Massive torso + glowing furnace belt + bark-spiked pauldrons
    b.box("Pelvis", (0.52, 0.32, 0.24), (0.0, 0.0, 0.79), bevel=0.04, mat=m_dark)
    b.box("Pelvis", (0.55, 0.34, 0.08), (0.0, 0.0, 0.88), bevel=0.015, mat=m_steel)
    b.box("Pelvis", (0.14, 0.08, 0.10), (0.0, -0.17, 0.88), bevel=0.015, mat=m_glow)
    b.box("Spine", (0.54, 0.34, 0.26), (0.0, 0.0, 1.02), bevel=0.045, mat=m_shirt)
    b.box("Chest", (0.66, 0.40, 0.38), (0.0, 0.0, 1.31), bevel=0.05, mat=m_shirt)
    b.box("Chest", (0.22, 0.42, 0.39), (0.0, 0.0, 1.31), bevel=0.02, mat=m_dark)
    b.sphere("Chest", 0.24, (0.37, 0.0, 1.44), scale=(1.1, 1.0, 0.9), mat=m_bark)
    b.sphere("Chest", 0.24, (-0.37, 0.0, 1.44), scale=(1.1, 1.0, 0.9), mat=m_bark)
    b.cone("Chest", 0.07, 0.01, 0.26, (0.42, 0.0, 1.62), rot=(0.0, 0.35, 0.0), segments=7, mat=m_steel)
    b.cone("Chest", 0.07, 0.01, 0.26, (-0.42, 0.0, 1.62), rot=(0.0, -0.35, 0.0), segments=7, mat=m_steel)

    # Arms + Gauntlets (seamless shoulder -> elbow -> wrist chain)
    b.capsule("Arm_L", 0.12, 0.35, (0.42, 0.0, 1.265), rot=(0.0, -0.62, 0.0), mat=m_shirt)
    b.capsule("Arm_R", 0.12, 0.35, (-0.42, 0.0, 1.265), rot=(0.0, 0.62, 0.0), mat=m_shirt)
    b.capsule("Forearm_L", 0.11, 0.33, (0.55, -0.07, 1.035), rot=(-0.54, -0.36, 0.0), mat=m_skin)
    b.capsule("Forearm_R", 0.11, 0.33, (-0.55, -0.07, 1.035), rot=(-0.54, 0.36, 0.0), mat=m_skin)
    b.box("Forearm_L", (0.18, 0.18, 0.16), (0.61, -0.14, 0.91), bevel=0.03, mat=m_steel)
    b.box("Forearm_R", (0.18, 0.18, 0.16), (-0.61, -0.14, 0.91), bevel=0.03, mat=m_steel)

    # Colossal Double-Headed Titan Axe bound to WeaponSocket
    b.cyl("WeaponSocket", 0.035, 1.30, (-0.61, -0.36, 0.96), rot=(1.35, 0.0, 0.0), segments=8, mat=m_bark)
    b.box("WeaponSocket", (0.10, 0.26, 0.36), (-0.61, -0.82, 1.12), rot=(0.2, 0.0, 0.0), bevel=0.02, mat=m_steel)
    b.box("WeaponSocket", (0.04, 0.32, 0.42), (-0.61, -0.88, 1.13), rot=(0.2, 0.0, 0.0), bevel=0.01, mat=m_glow)

    # Head, glowing beard veins, iron crown-cap
    b.box("Head", (0.46, 0.44, 0.44), (0.0, 0.0, 1.72), bevel=0.07, mat=m_skin)
    b.box("Head", (0.48, 0.36, 0.20), (0.0, -0.06, 1.56), bevel=0.04, mat=m_dark)
    b.box("Head", (0.10, 0.05, 0.08), (0.11, -0.23, 1.75), bevel=0.01, mat=m_glow)
    b.box("Head", (0.10, 0.05, 0.08), (-0.11, -0.23, 1.75), bevel=0.01, mat=m_glow)
    b.box("Head", (0.48, 0.46, 0.14), (0.0, 0.0, 1.93), bevel=0.03, mat=m_steel)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="boss")
    return cl.export_character_lods("boss_lumberjack_titan", "bosses", arm_obj, mesh_obj, anims)


def build_boss_necromancer_lord():
    cl.reset_scene()
    m_bone = cl.make_material("Necro_Bone", (0.82, 0.80, 0.72), roughness=0.52)
    m_robe = cl.make_material("Necro_Robe", (0.11, 0.08, 0.19), roughness=0.72)
    m_trim = cl.make_material("Necro_Gold", (0.76, 0.58, 0.22), metallic=0.82, roughness=0.32)
    m_soul = cl.make_material("Necro_Soul", (0.18, 0.98, 0.58), emission=(0.15, 1.0, 0.55), emission_strength=3.4, roughness=0.15)
    m_void = cl.make_material("Necro_Void", (0.58, 0.18, 0.96), emission=(0.6, 0.15, 1.0), emission_strength=2.2, roughness=0.2)

    b = cl.RiggedBuilder("boss_necromancer_lord", scale=1.95, width_scale=0.98, height_scale=1.18)

    # Robed lower body + armored greaves
    b.box("Thigh_L", (0.20, 0.22, 0.36), (0.15, 0.0, 0.56), bevel=0.03, mat=m_robe)
    b.box("Thigh_R", (0.20, 0.22, 0.36), (-0.15, 0.0, 0.56), bevel=0.03, mat=m_robe)
    b.box("Shin_L", (0.18, 0.20, 0.28), (0.16, 0.0, 0.26), bevel=0.025, mat=m_robe)
    b.box("Shin_R", (0.18, 0.20, 0.28), (-0.16, 0.0, 0.26), bevel=0.025, mat=m_robe)
    b.box("Shin_L", (0.20, 0.28, 0.13), (0.16, -0.04, 0.07), bevel=0.025, mat=m_trim)
    b.box("Shin_R", (0.20, 0.28, 0.13), (-0.16, -0.04, 0.07), bevel=0.025, mat=m_trim)

    # Layered robe torso + ribcage + high collar + soul core
    b.box("Pelvis", (0.48, 0.32, 0.24), (0.0, 0.0, 0.79), bevel=0.04, mat=m_robe)
    b.box("Spine", (0.44, 0.29, 0.26), (0.0, 0.0, 1.01), bevel=0.04, mat=m_robe)
    b.box("Chest", (0.54, 0.34, 0.36), (0.0, 0.0, 1.29), bevel=0.045, mat=m_robe)
    # Ribcage bars
    for rz in (1.18, 1.27, 1.36):
        b.box("Chest", (0.42, 0.08, 0.05), (0.0, -0.17, rz), bevel=0.01, mat=m_bone)
    b.sphere("Chest", 0.10, (0.0, -0.18, 1.28), mat=m_soul)
    # High necromancer collar & shoulder horns
    b.box("Chest", (0.52, 0.10, 0.24), (0.0, 0.16, 1.50), bevel=0.02, mat=m_trim)
    b.cone("Chest", 0.10, 0.01, 0.30, (0.36, 0.0, 1.54), rot=(0.0, 0.45, 0.0), segments=8, mat=m_bone)
    b.cone("Chest", 0.10, 0.01, 0.30, (-0.36, 0.0, 1.54), rot=(0.0, -0.45, 0.0), segments=8, mat=m_bone)

    # Arms (seamless shoulder -> elbow -> wrist chain)
    b.capsule("Arm_L", 0.092, 0.34, (0.41, 0.0, 1.265), rot=(0.0, -0.64, 0.0), mat=m_robe)
    b.capsule("Arm_R", 0.092, 0.34, (-0.41, 0.0, 1.265), rot=(0.0, 0.64, 0.0), mat=m_robe)
    b.capsule("Forearm_L", 0.082, 0.33, (0.55, -0.07, 1.035), rot=(-0.54, -0.38, 0.0), mat=m_bone)
    b.capsule("Forearm_R", 0.082, 0.33, (-0.55, -0.07, 1.035), rot=(-0.54, 0.38, 0.0), mat=m_bone)
    b.box("Forearm_L", (0.14, 0.15, 0.14), (0.60, -0.14, 0.91), bevel=0.025, mat=m_trim)
    b.box("Forearm_R", (0.14, 0.15, 0.14), (-0.60, -0.14, 0.91), bevel=0.025, mat=m_trim)

    # Necromancer Soul-Lantern Staff bound to WeaponSocket
    b.cyl("WeaponSocket", 0.028, 1.45, (-0.60, -0.34, 0.96), rot=(1.38, 0.0, 0.0), segments=8, mat=m_trim)
    b.box("WeaponSocket", (0.14, 0.14, 0.14), (-0.60, -0.96, 1.12), rot=(0.3, 0.785, 0.0), bevel=0.02, mat=m_trim)
    b.sphere("WeaponSocket", 0.11, (-0.60, -1.04, 1.14), subdivisions=2, mat=m_soul)

    # Skull head + horned lich crown
    b.box("Head", (0.38, 0.38, 0.40), (0.0, 0.0, 1.71), bevel=0.06, mat=m_bone)
    b.box("Head", (0.09, 0.04, 0.08), (0.09, -0.20, 1.74), bevel=0.01, mat=m_soul)
    b.box("Head", (0.09, 0.04, 0.08), (-0.09, -0.20, 1.74), bevel=0.01, mat=m_soul)
    b.box("Head", (0.44, 0.44, 0.12), (0.0, 0.0, 1.92), bevel=0.02, mat=m_trim)
    b.cone("Head", 0.06, 0.01, 0.34, (0.19, -0.02, 2.08), rot=(0.15, 0.30, 0.0), segments=8, mat=m_void)
    b.cone("Head", 0.06, 0.01, 0.34, (-0.19, -0.02, 2.08), rot=(0.15, -0.30, 0.0), segments=8, mat=m_void)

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
