"""Build 3 original rigged & animated hero characters for Minigore 2: Zombies Remastered."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _add_chunky_hero_limbs(b, m_skin, m_boot, m_pants, m_sleeve, m_glove):
    # Short punchy legs & chunky boots
    b.box("Thigh_L", (0.21, 0.22, 0.24), (0.16, 0.0, 0.42), bevel=0.03, mat=m_pants, uv_scale=2.6)
    b.box("Thigh_R", (0.21, 0.22, 0.24), (-0.16, 0.0, 0.42), bevel=0.03, mat=m_pants, uv_scale=2.6)
    b.box("Shin_L", (0.19, 0.21, 0.18), (0.17, 0.0, 0.22), bevel=0.025, mat=m_pants, uv_scale=2.6)
    b.box("Shin_R", (0.19, 0.21, 0.18), (-0.17, 0.0, 0.22), bevel=0.025, mat=m_pants, uv_scale=2.6)
    b.box("Shin_L", (0.23, 0.31, 0.16), (0.17, -0.04, 0.08), bevel=0.035, mat=m_boot)
    b.box("Shin_R", (0.23, 0.31, 0.16), (-0.17, -0.04, 0.08), bevel=0.035, mat=m_boot)

    # Forward combat arms & chunky gloves
    b.capsule("Arm_L", 0.095, 0.28, (0.415, -0.05, 0.96), rot=(-0.45, -0.68, 0.0), mat=m_sleeve, uv_scale=2.6)
    b.capsule("Arm_R", 0.095, 0.28, (-0.415, -0.05, 0.96), rot=(-0.45, 0.68, 0.0), mat=m_sleeve, uv_scale=2.6)
    b.capsule("Forearm_L", 0.085, 0.26, (0.50, -0.19, 0.83), rot=(-1.03, -0.38, 0.0), mat=m_skin)
    b.capsule("Forearm_R", 0.085, 0.26, (-0.50, -0.19, 0.83), rot=(-1.03, 0.38, 0.0), mat=m_skin)
    b.box("Forearm_L", (0.15, 0.15, 0.14), (0.52, -0.29, 0.78), bevel=0.03, mat=m_glove)
    b.box("Forearm_R", (0.15, 0.15, 0.14), (-0.52, -0.29, 0.78), bevel=0.03, mat=m_glove)


def build_john_hero():
    cl.reset_scene()
    m_face = cl.make_textured_material("John_Face", "face_john.png", roughness=0.52)
    m_skin = cl.make_material("John_Skin", (0.89, 0.65, 0.49), roughness=0.55)
    m_flannel = cl.make_textured_material("John_Flannel", "cloth_flannel_red.png", roughness=0.62)
    m_denim = cl.make_textured_material("John_Denim", "cloth_denim.png", roughness=0.72)
    m_boot = cl.make_material("John_Boot", (0.18, 0.11, 0.07), roughness=0.62)
    m_hair = cl.make_material("John_Hair", (0.075, 0.038, 0.022), roughness=0.90)
    m_belt = cl.make_textured_material("John_Belt", "wood_plank.png", roughness=0.55)
    m_buckle = cl.make_material("John_Buckle", (0.94, 0.76, 0.22), metallic=0.88, roughness=0.25)

    b = cl.RiggedBuilder("john_hero", scale=1.0, width_scale=1.05, height_scale=1.0)
    _add_chunky_hero_limbs(b, m_skin, m_boot, m_denim, m_flannel, m_boot)

    # Stocky torso with iconic red lumberjack flannel
    b.box("Pelvis", (0.50, 0.32, 0.20), (0.0, 0.0, 0.58), bevel=0.04, mat=m_denim, uv_scale=2.4)
    b.box("Pelvis", (0.53, 0.34, 0.075), (0.0, 0.0, 0.66), bevel=0.015, mat=m_belt)
    b.box("Pelvis", (0.14, 0.06, 0.09), (0.0, -0.17, 0.66), bevel=0.012, mat=m_buckle)
    b.box("Spine", (0.52, 0.34, 0.22), (0.0, 0.0, 0.77), bevel=0.04, mat=m_flannel, uv_scale=2.4)
    b.box("Chest", (0.62, 0.38, 0.28), (0.0, 0.0, 0.96), bevel=0.05, mat=m_flannel, uv_scale=2.4)
    # Shoulder pads & suspenders accent
    b.box("Chest", (0.20, 0.24, 0.11), (0.34, 0.0, 1.07), bevel=0.03, mat=m_flannel, uv_scale=2.8)
    b.box("Chest", (0.20, 0.24, 0.11), (-0.34, 0.0, 1.07), bevel=0.03, mat=m_flannel, uv_scale=2.8)
    # Backpack / ammo roll
    b.box("Chest", (0.38, 0.18, 0.28), (0.0, 0.24, 0.96), bevel=0.035, mat=m_belt)

    # Big iconic Minigore 2 square head + hand-painted face + pompadour hair + chunky chin beard wrap
    b.head_box("Head", size=(0.66, 0.60, 0.60), loc=(0.0, 0.0, 1.36), bevel=0.07, mat_face=m_face, mat_sides=m_skin)
    b.box("Head", (0.68, 0.62, 0.17), (0.0, 0.01, 1.62), bevel=0.045, mat=m_hair)
    b.box("Head", (0.44, 0.25, 0.15), (0.0, -0.20, 1.67), bevel=0.04, mat=m_hair)
    # Sideburns & lower beard rim so beard wraps around sides too
    b.box("Head", (0.67, 0.44, 0.16), (0.0, 0.08, 1.15), bevel=0.03, mat=m_hair)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="hero")
    return cl.export_character_lods("john_hero", "characters", arm_obj, mesh_obj, anims)


def build_jenny_hunter():
    cl.reset_scene()
    m_face = cl.make_textured_material("Jenny_Face", "face_jenny.png", roughness=0.48)
    m_skin = cl.make_material("Jenny_Skin", (0.93, 0.72, 0.58), roughness=0.50)
    m_tunic = cl.make_textured_material("Jenny_Tunic", "cloth_tunic_emerald.png", roughness=0.60)
    m_scarf = cl.make_material("Jenny_Scarf", (0.90, 0.44, 0.14), roughness=0.62)
    m_pants = cl.make_textured_material("Jenny_Pants", "cloth_denim.png", roughness=0.68)
    m_boot = cl.make_material("Jenny_Boot", (0.28, 0.16, 0.10), roughness=0.58)
    m_hair = cl.make_material("Jenny_Hair", (0.72, 0.26, 0.10), roughness=0.52)
    m_metal = cl.make_textured_material("Jenny_Metal", "metal_gunmetal.png", metallic=0.82, roughness=0.30)

    b = cl.RiggedBuilder("jenny_hunter", scale=0.98, width_scale=0.94, height_scale=1.0)
    _add_chunky_hero_limbs(b, m_skin, m_boot, m_pants, m_tunic, m_boot)

    # Stocky hunter tunic + scarf + back quiver
    b.box("Pelvis", (0.46, 0.29, 0.19), (0.0, 0.0, 0.58), bevel=0.04, mat=m_pants, uv_scale=2.4)
    b.box("Pelvis", (0.49, 0.31, 0.065), (0.0, 0.0, 0.66), bevel=0.015, mat=m_boot)
    b.box("Spine", (0.46, 0.30, 0.22), (0.0, 0.0, 0.77), bevel=0.04, mat=m_tunic, uv_scale=2.4)
    b.box("Chest", (0.54, 0.34, 0.27), (0.0, 0.0, 0.96), bevel=0.05, mat=m_tunic, uv_scale=2.4)
    b.cyl("Chest", 0.26, 0.10, (0.0, 0.0, 1.09), segments=12, bevel=0.02, mat=m_scarf)
    b.box("Chest", (0.12, 0.36, 0.30), (0.06, 0.0, 0.96), rot=(0.0, 0.45, 0.0), bevel=0.015, mat=m_boot)
    # Quiver & arrows
    b.cyl("Chest", 0.08, 0.42, (0.14, 0.24, 1.02), rot=(0.15, -0.35, 0.0), segments=8, mat=m_boot)
    b.cone("Chest", 0.095, 0.02, 0.10, (0.20, 0.28, 1.24), rot=(0.15, -0.35, 0.0), mat=m_metal)

    # Chunky square head + painted face + ranger hood rim + auburn bangs + ponytail
    b.head_box("Head", size=(0.62, 0.58, 0.58), loc=(0.0, 0.0, 1.35), bevel=0.07, mat_face=m_face, mat_sides=m_skin)
    b.box("Head", (0.66, 0.44, 0.60), (0.0, 0.11, 1.38), bevel=0.06, mat=m_tunic, uv_scale=2.2)
    b.box("Head", (0.58, 0.28, 0.14), (0.0, -0.15, 1.63), bevel=0.04, mat=m_hair)
    b.capsule("Head", 0.09, 0.36, (0.0, 0.36, 1.26), rot=(0.55, 0.0, 0.0), mat=m_hair)

    arm_obj, mesh_obj = b.finalize()
    anims = cl.generate_character_animations(arm_obj, style="hero")
    return cl.export_character_lods("jenny_hunter", "characters", arm_obj, mesh_obj, anims)


def build_ranger_warden():
    cl.reset_scene()
    m_face = cl.make_textured_material("Warden_Face", "face_warden.png", roughness=0.45)
    m_skin = cl.make_material("Warden_Skin", (0.78, 0.56, 0.43), roughness=0.55)
    m_duster = cl.make_textured_material("Warden_Duster", "cloth_duster_armor.png", roughness=0.66)
    m_armor = cl.make_textured_material("Warden_Armor", "metal_gunmetal.png", metallic=0.78, roughness=0.34)
    m_pants = cl.make_textured_material("Warden_Pants", "cloth_denim.png", roughness=0.70)
    m_boot = cl.make_material("Warden_Boot", (0.14, 0.12, 0.11), roughness=0.62)
    m_hat = cl.make_material("Warden_Hat", (0.28, 0.20, 0.12), roughness=0.66)
    m_visor = cl.make_material("Warden_VisorGlow", (0.15, 0.88, 1.0), emission=(0.15, 0.88, 1.0), emission_strength=1.8, roughness=0.2)

    b = cl.RiggedBuilder("ranger_warden", scale=1.04, width_scale=1.04, height_scale=1.02)
    _add_chunky_hero_limbs(b, m_skin, m_boot, m_pants, m_duster, m_armor)

    # Knee pads
    b.box("Shin_L", (0.15, 0.09, 0.12), (0.17, -0.12, 0.28), bevel=0.02, mat=m_armor)
    b.box("Shin_R", (0.15, 0.09, 0.12), (-0.17, -0.12, 0.28), bevel=0.02, mat=m_armor)

    # Armored duster torso + pauldrons + tactical pack
    b.box("Pelvis", (0.50, 0.32, 0.20), (0.0, 0.0, 0.58), bevel=0.04, mat=m_duster, uv_scale=2.2)
    b.box("Spine", (0.50, 0.33, 0.22), (0.0, 0.0, 0.77), bevel=0.04, mat=m_duster, uv_scale=2.2)
    b.box("Chest", (0.60, 0.38, 0.28), (0.0, 0.0, 0.96), bevel=0.05, mat=m_armor, uv_scale=2.4)
    b.box("Chest", (0.22, 0.26, 0.13), (0.36, 0.0, 1.08), bevel=0.03, mat=m_armor)
    b.box("Chest", (0.22, 0.26, 0.13), (-0.36, 0.0, 1.08), bevel=0.03, mat=m_armor)
    b.box("Chest", (0.38, 0.18, 0.28), (0.0, 0.25, 0.96), bevel=0.03, mat=m_armor)

    # Chunky square head + painted visor face + wide-brim tactical ranger hat
    b.head_box("Head", size=(0.64, 0.60, 0.58), loc=(0.0, 0.0, 1.35), bevel=0.07, mat_face=m_face, mat_sides=m_armor)
    b.cyl("Head", 0.56, 0.05, (0.0, 0.0, 1.65), segments=16, bevel=0.015, mat=m_hat)
    b.cone("Head", 0.34, 0.26, 0.24, (0.0, 0.0, 1.78), segments=14, bevel=0.02, mat=m_hat)
    b.box("Head", (0.24, 0.05, 0.05), (0.0, -0.30, 1.68), bevel=0.01, mat=m_visor)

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
