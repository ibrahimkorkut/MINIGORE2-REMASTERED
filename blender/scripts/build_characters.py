"""Build 3 original rigged & animated hero characters for Minigore 2: Zombies Remastered."""

import math
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _add_standard_eyes_and_limbs(b, m_skin, m_eye, m_boot, m_pants, m_sleeve, m_glove):
    # Legs & boots
    b.box("Thigh_L", (0.20, 0.20, 0.34), (0.16, 0.0, 0.56), bevel=0.03, mat=m_pants)
    b.box("Thigh_R", (0.20, 0.20, 0.34), (-0.16, 0.0, 0.56), bevel=0.03, mat=m_pants)
    b.box("Shin_L", (0.18, 0.20, 0.26), (0.17, 0.0, 0.28), bevel=0.025, mat=m_pants)
    b.box("Shin_R", (0.18, 0.20, 0.26), (-0.17, 0.0, 0.28), bevel=0.025, mat=m_pants)
    b.box("Shin_L", (0.21, 0.28, 0.14), (0.17, -0.04, 0.08), bevel=0.03, mat=m_boot)
    b.box("Shin_R", (0.21, 0.28, 0.14), (-0.17, -0.04, 0.08), bevel=0.03, mat=m_boot)

    # Arms & gloves (seamless shoulder -> elbow -> wrist chain)
    b.capsule("Arm_L", 0.095, 0.34, (0.41, 0.0, 1.265), rot=(0.0, -0.64, 0.0), mat=m_sleeve)
    b.capsule("Arm_R", 0.095, 0.34, (-0.41, 0.0, 1.265), rot=(0.0, 0.64, 0.0), mat=m_sleeve)
    b.capsule("Forearm_L", 0.085, 0.33, (0.55, -0.07, 1.035), rot=(-0.54, -0.38, 0.0), mat=m_skin)
    b.capsule("Forearm_R", 0.085, 0.33, (-0.55, -0.07, 1.035), rot=(-0.54, 0.38, 0.0), mat=m_skin)
    b.box("Forearm_L", (0.14, 0.14, 0.13), (0.60, -0.14, 0.92), bevel=0.025, mat=m_glove)
    b.box("Forearm_R", (0.14, 0.14, 0.13), (-0.60, -0.14, 0.92), bevel=0.025, mat=m_glove)

    # Eyes (facing -Y)
    b.box("Head", (0.085, 0.04, 0.075), (0.10, -0.22, 1.72), bevel=0.01, mat=m_eye)
    b.box("Head", (0.085, 0.04, 0.075), (-0.10, -0.22, 1.72), bevel=0.01, mat=m_eye)


def build_john_hero():
    cl.reset_scene()
    m_skin = cl.make_material("John_Skin", (0.87, 0.65, 0.50), roughness=0.55)
    m_jacket = cl.make_material("John_Jacket", (0.76, 0.12, 0.14), roughness=0.58)
    m_jacket_trim = cl.make_material("John_PlaidDark", (0.18, 0.05, 0.06), roughness=0.65)
    m_pants = cl.make_material("John_Denim", (0.14, 0.22, 0.42), roughness=0.72)
    m_boot = cl.make_material("John_Boot", (0.16, 0.10, 0.07), roughness=0.65)
    m_beard = cl.make_material("John_Beard", (0.17, 0.10, 0.06), roughness=0.75)
    m_belt = cl.make_material("John_Belt", (0.22, 0.13, 0.07), roughness=0.55)
    m_buckle = cl.make_material("John_Buckle", (0.88, 0.70, 0.22), metallic=0.85, roughness=0.28)
    m_eye = cl.make_material("John_Eye", (0.98, 0.98, 1.0), emission=(0.75, 0.9, 1.0), emission_strength=1.1, roughness=0.2)

    b = cl.RiggedBuilder("john_hero", scale=1.0, width_scale=1.04, height_scale=1.0)
    _add_standard_eyes_and_limbs(b, m_skin, m_eye, m_boot, m_pants, m_jacket, m_belt)

    # Torso & Jacket
    b.box("Pelvis", (0.46, 0.28, 0.22), (0.0, 0.0, 0.79), bevel=0.04, mat=m_pants)
    b.box("Pelvis", (0.49, 0.30, 0.07), (0.0, 0.0, 0.87), bevel=0.015, mat=m_belt)
    b.box("Pelvis", (0.13, 0.06, 0.08), (0.0, -0.15, 0.87), bevel=0.012, mat=m_buckle)
    b.box("Spine", (0.48, 0.30, 0.25), (0.0, 0.0, 1.01), bevel=0.04, mat=m_jacket)
    b.box("Chest", (0.56, 0.34, 0.34), (0.0, 0.0, 1.29), bevel=0.05, mat=m_jacket)
    # Plaid chest strap & shoulder patches
    b.box("Chest", (0.58, 0.14, 0.10), (0.0, 0.0, 1.32), bevel=0.02, mat=m_jacket_trim)
    b.box("Chest", (0.18, 0.36, 0.35), (0.0, 0.0, 1.29), bevel=0.02, mat=m_jacket_trim)
    b.box("Chest", (0.18, 0.20, 0.12), (0.31, 0.0, 1.43), bevel=0.03, mat=m_jacket_trim)
    b.box("Chest", (0.18, 0.20, 0.12), (-0.31, 0.0, 1.43), bevel=0.03, mat=m_jacket_trim)

    # Iconic chunky boxy head + beard + pompadour hair + brows
    b.box("Head", (0.44, 0.42, 0.42), (0.0, 0.0, 1.70), bevel=0.07, mat=m_skin)
    b.box("Head", (0.45, 0.34, 0.16), (0.0, -0.05, 1.56), bevel=0.04, mat=m_beard)
    b.box("Head", (0.46, 0.44, 0.15), (0.0, 0.02, 1.91), bevel=0.04, mat=m_beard)
    b.box("Head", (0.28, 0.18, 0.10), (0.0, -0.14, 1.96), bevel=0.03, mat=m_beard)
    b.box("Head", (0.14, 0.05, 0.04), (0.10, -0.22, 1.79), rot=(0.0, 0.18, 0.0), bevel=0.01, mat=m_beard)
    b.box("Head", (0.14, 0.05, 0.04), (-0.10, -0.22, 1.79), rot=(0.0, -0.18, 0.0), bevel=0.01, mat=m_beard)
    # Backpack / ammo roll
    b.box("Chest", (0.34, 0.16, 0.32), (0.0, 0.22, 1.28), bevel=0.03, mat=m_belt)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="hero")
    return cl.export_character_lods("john_hero", "characters", arm_obj, mesh_obj, anims)


def build_jenny_hunter():
    cl.reset_scene()
    m_skin = cl.make_material("Jenny_Skin", (0.91, 0.72, 0.59), roughness=0.5)
    m_cloak = cl.make_material("Jenny_Cloak", (0.09, 0.48, 0.36), roughness=0.62)
    m_scarf = cl.make_material("Jenny_Scarf", (0.86, 0.42, 0.12), roughness=0.65)
    m_pants = cl.make_material("Jenny_Leggings", (0.14, 0.15, 0.19), roughness=0.68)
    m_boot = cl.make_material("Jenny_Boot", (0.25, 0.15, 0.09), roughness=0.6)
    m_hair = cl.make_material("Jenny_Hair", (0.68, 0.25, 0.10), roughness=0.55)
    m_metal = cl.make_material("Jenny_Metal", (0.65, 0.70, 0.75), metallic=0.82, roughness=0.3)
    m_eye = cl.make_material("Jenny_Eye", (0.95, 0.78, 0.25), emission=(0.95, 0.72, 0.2), emission_strength=1.2, roughness=0.2)

    b = cl.RiggedBuilder("jenny_hunter", scale=0.96, width_scale=0.90, height_scale=1.02)
    _add_standard_eyes_and_limbs(b, m_skin, m_eye, m_boot, m_pants, m_cloak, m_boot)

    b.box("Pelvis", (0.40, 0.25, 0.20), (0.0, 0.0, 0.79), bevel=0.04, mat=m_pants)
    b.box("Pelvis", (0.44, 0.27, 0.06), (0.0, 0.0, 0.87), bevel=0.015, mat=m_boot)
    b.box("Spine", (0.40, 0.26, 0.25), (0.0, 0.0, 1.01), bevel=0.04, mat=m_cloak)
    b.box("Chest", (0.46, 0.30, 0.32), (0.0, 0.0, 1.28), bevel=0.05, mat=m_cloak)
    # Scarf collar + chest quiver strap
    b.cyl("Chest", 0.24, 0.11, (0.0, 0.0, 1.44), segments=10, bevel=0.02, mat=m_scarf)
    b.box("Chest", (0.12, 0.32, 0.34), (0.05, 0.0, 1.28), rot=(0.0, 0.45, 0.0), bevel=0.015, mat=m_boot)
    # Quiver & arrows on back
    b.cyl("Chest", 0.075, 0.44, (0.12, 0.22, 1.32), rot=(0.15, -0.35, 0.0), segments=8, mat=m_boot)
    b.cone("Chest", 0.09, 0.02, 0.10, (0.18, 0.25, 1.56), rot=(0.15, -0.35, 0.0), mat=m_metal)

    # Head + hood rim + ponytail
    b.box("Head", (0.39, 0.38, 0.39), (0.0, 0.0, 1.69), bevel=0.07, mat=m_skin)
    b.box("Head", (0.44, 0.34, 0.40), (0.0, 0.06, 1.73), bevel=0.05, mat=m_cloak)
    b.box("Head", (0.38, 0.22, 0.11), (0.0, -0.10, 1.88), bevel=0.03, mat=m_hair)
    b.capsule("Head", 0.07, 0.30, (0.0, 0.26, 1.62), rot=(0.55, 0.0, 0.0), mat=m_hair)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="hero")
    return cl.export_character_lods("jenny_hunter", "characters", arm_obj, mesh_obj, anims)


def build_ranger_warden():
    cl.reset_scene()
    m_skin = cl.make_material("Warden_Skin", (0.76, 0.56, 0.44), roughness=0.55)
    m_coat = cl.make_material("Warden_Coat", (0.45, 0.38, 0.26), roughness=0.7)
    m_armor = cl.make_material("Warden_Armor", (0.28, 0.32, 0.36), metallic=0.75, roughness=0.35)
    m_pants = cl.make_material("Warden_Pants", (0.18, 0.17, 0.15), roughness=0.72)
    m_boot = cl.make_material("Warden_Boot", (0.12, 0.11, 0.10), roughness=0.65)
    m_hat = cl.make_material("Warden_Hat", (0.26, 0.19, 0.12), roughness=0.68)
    m_visor = cl.make_material("Warden_Visor", (0.15, 0.85, 0.98), emission=(0.15, 0.85, 1.0), emission_strength=2.2, roughness=0.15)

    b = cl.RiggedBuilder("ranger_warden", scale=1.03, width_scale=1.02, height_scale=1.02)
    _add_standard_eyes_and_limbs(b, m_skin, m_visor, m_boot, m_pants, m_coat, m_armor)

    # Knee pads
    b.box("Shin_L", (0.14, 0.08, 0.12), (0.17, -0.11, 0.39), bevel=0.02, mat=m_armor)
    b.box("Shin_R", (0.14, 0.08, 0.12), (-0.17, -0.11, 0.39), bevel=0.02, mat=m_armor)

    # Armored torso + duster skirt + shoulder pauldrons
    b.box("Pelvis", (0.46, 0.28, 0.22), (0.0, 0.0, 0.79), bevel=0.04, mat=m_coat)
    b.box("Spine", (0.46, 0.29, 0.25), (0.0, 0.0, 1.01), bevel=0.04, mat=m_coat)
    b.box("Chest", (0.55, 0.35, 0.34), (0.0, 0.0, 1.29), bevel=0.05, mat=m_armor)
    b.box("Chest", (0.20, 0.24, 0.13), (0.33, 0.0, 1.43), bevel=0.03, mat=m_armor)
    b.box("Chest", (0.20, 0.24, 0.13), (-0.33, 0.0, 1.43), bevel=0.03, mat=m_armor)
    b.box("Chest", (0.36, 0.16, 0.30), (0.0, 0.22, 1.28), bevel=0.03, mat=m_armor)

    # Head + glowing tactical visor + wide-brim ranger hat
    b.box("Head", (0.42, 0.40, 0.40), (0.0, 0.0, 1.69), bevel=0.07, mat=m_skin)
    b.box("Head", (0.36, 0.10, 0.10), (0.0, -0.19, 1.72), bevel=0.015, mat=m_visor)
    b.box("Head", (0.44, 0.26, 0.14), (0.0, -0.08, 1.56), bevel=0.03, mat=m_armor)
    b.cyl("Head", 0.42, 0.04, (0.0, 0.0, 1.89), segments=14, bevel=0.01, mat=m_hat)
    b.cone("Head", 0.24, 0.19, 0.20, (0.0, 0.0, 1.99), segments=12, bevel=0.015, mat=m_hat)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="hero")
    return cl.export_character_lods("ranger_warden", "characters", arm_obj, mesh_obj, anims)


def build_all():
    return [
        build_john_hero(),
        build_jenny_hunter(),
        build_ranger_warden(),
    ]


if __name__ == "__main__":
    results = build_all()
    print(f"Built {len(results)} characters.")
