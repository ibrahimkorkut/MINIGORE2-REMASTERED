"""Build 10 modular environment props for Minigore 2: Zombies Remastered."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def build_prop_pine_tree():
    cl.reset_scene()
    m_trunk = cl.make_material("Prop_Bark", (0.30, 0.18, 0.10), roughness=0.85)
    m_leaf1 = cl.make_material("Prop_PineDark", (0.10, 0.34, 0.14), roughness=0.72)
    m_leaf2 = cl.make_material("Prop_PineMid", (0.14, 0.44, 0.18), roughness=0.68)

    objs = [
        cl.add_cylinder("Trunk", 0.24, 1.50, 8, (0.0, 0.0, 0.75), bevel=0.02, material=m_trunk),
        cl.add_cone("Tier1", 1.15, 0.18, 1.35, 9, (0.0, 0.0, 1.65), material=m_leaf1),
        cl.add_cone("Tier2", 0.90, 0.14, 1.25, 9, (0.0, 0.0, 2.45), material=m_leaf2),
        cl.add_cone("Tier3", 0.62, 0.04, 1.15, 9, (0.0, 0.0, 3.25), material=m_leaf1),
    ]
    return cl.export_static_asset("prop_pine_tree", "environments", objs, blend_category="props")


def build_prop_dead_tree():
    cl.reset_scene()
    m_dead = cl.make_material("Prop_DeadBark", (0.20, 0.16, 0.13), roughness=0.90)
    objs = [
        cl.add_cone("Trunk", 0.28, 0.14, 1.90, 8, (0.0, 0.0, 0.95), rot=(0.04, -0.05, 0.0), material=m_dead),
        cl.add_cone("BranchL", 0.12, 0.03, 1.15, 7, (0.38, 0.05, 1.95), rot=(0.15, 0.72, 0.2), material=m_dead),
        cl.add_cone("BranchR", 0.11, 0.03, 1.05, 7, (-0.36, -0.08, 1.75), rot=(-0.2, -0.68, 0.0), material=m_dead),
        cl.add_cone("BranchTop", 0.10, 0.02, 0.95, 7, (-0.05, 0.28, 2.25), rot=(-0.65, 0.1, 0.0), material=m_dead),
    ]
    return cl.export_static_asset("prop_dead_tree", "environments", objs, blend_category="props")


def build_prop_rock_cluster():
    cl.reset_scene()
    m_rock = cl.make_material("Prop_Rock", (0.34, 0.36, 0.38), roughness=0.88)
    m_moss = cl.make_material("Prop_MossRock", (0.24, 0.34, 0.24), roughness=0.84)
    objs = [
        cl.add_sphere("RockMain", 0.62, 1, (0.0, 0.0, 0.42), scale=(1.2, 0.95, 0.85), material=m_rock, smooth=False),
        cl.add_sphere("RockSide1", 0.44, 1, (0.58, 0.22, 0.28), scale=(1.0, 1.1, 0.75), material=m_moss, smooth=False),
        cl.add_sphere("RockSide2", 0.36, 1, (-0.52, -0.25, 0.22), scale=(1.1, 0.9, 0.7), material=m_rock, smooth=False),
        cl.add_sphere("RockSmall", 0.24, 1, (0.18, -0.52, 0.15), scale=(1.0, 1.0, 0.7), material=m_moss, smooth=False),
    ]
    return cl.export_static_asset("prop_rock_cluster", "environments", objs, blend_category="props")


def build_prop_gravestone():
    cl.reset_scene()
    m_stone = cl.make_material("Prop_GraveStone", (0.36, 0.38, 0.42), roughness=0.85)
    m_dark = cl.make_material("Prop_GraveDark", (0.20, 0.22, 0.25), roughness=0.88)
    objs = [
        cl.add_box("Plinth", (0.86, 0.48, 0.18), (0.0, 0.0, 0.09), bevel=0.025, material=m_dark),
        cl.add_box("Slab", (0.64, 0.22, 0.95), (0.0, 0.0, 0.64), rot=(0.06, 0.0, 0.0), bevel=0.035, material=m_stone),
        cl.add_cylinder("Arch", 0.32, 0.22, 12, (0.0, 0.03, 1.10), rot=(1.5708 + 0.06, 0.0, 0.0), bevel=0.015, material=m_stone),
        cl.add_box("CrossV", (0.10, 0.06, 0.44), (0.0, -0.10, 0.78), rot=(0.06, 0.0, 0.0), bevel=0.01, material=m_dark),
        cl.add_box("CrossH", (0.28, 0.06, 0.10), (0.0, -0.09, 0.86), rot=(0.06, 0.0, 0.0), bevel=0.01, material=m_dark),
    ]
    return cl.export_static_asset("prop_gravestone", "environments", objs, blend_category="props")


def build_prop_wooden_fence():
    cl.reset_scene()
    m_wood = cl.make_material("Prop_FenceWood", (0.38, 0.23, 0.12), roughness=0.78)
    m_iron = cl.make_material("Prop_FenceIron", (0.22, 0.23, 0.25), metallic=0.75, roughness=0.45)
    objs = [
        cl.add_box("PostL", (0.16, 0.16, 1.05), (-0.75, 0.0, 0.525), bevel=0.02, material=m_wood),
        cl.add_box("PostR", (0.16, 0.16, 1.05), (0.75, 0.0, 0.525), bevel=0.02, material=m_wood),
        cl.add_box("RailTop", (1.80, 0.08, 0.14), (0.0, -0.08, 0.82), bevel=0.015, material=m_wood),
        cl.add_box("RailBot", (1.80, 0.08, 0.14), (0.0, -0.08, 0.40), bevel=0.015, material=m_wood),
        cl.add_box("PlateL", (0.10, 0.04, 0.16), (-0.75, -0.12, 0.82), bevel=0.005, material=m_iron),
        cl.add_box("PlateR", (0.10, 0.04, 0.16), (0.75, -0.12, 0.82), bevel=0.005, material=m_iron),
    ]
    return cl.export_static_asset("prop_wooden_fence", "environments", objs, blend_category="props")


def build_prop_explosive_barrel():
    cl.reset_scene()
    m_red = cl.make_material("Prop_BarrelRed", (0.82, 0.12, 0.10), metallic=0.35, roughness=0.45)
    m_band = cl.make_material("Prop_BarrelYellow", (0.95, 0.72, 0.08), roughness=0.42)
    m_dark = cl.make_material("Prop_BarrelCap", (0.15, 0.15, 0.17), metallic=0.75, roughness=0.4)
    objs = [
        cl.add_cylinder("Drum", 0.36, 1.02, 14, (0.0, 0.0, 0.51), bevel=0.02, material=m_red),
        cl.add_cylinder("RimTop", 0.38, 0.06, 14, (0.0, 0.0, 0.99), bevel=0.01, material=m_dark),
        cl.add_cylinder("RimBot", 0.38, 0.06, 14, (0.0, 0.0, 0.03), bevel=0.01, material=m_dark),
        cl.add_cylinder("HazardBand", 0.375, 0.20, 14, (0.0, 0.0, 0.52), bevel=0.005, material=m_band),
        cl.add_cylinder("Plug", 0.05, 0.05, 8, (0.16, 0.0, 1.03), bevel=0.005, material=m_dark),
    ]
    return cl.export_static_asset("prop_explosive_barrel", "environments", objs, blend_category="props")


def build_prop_crate():
    cl.reset_scene()
    m_plank = cl.make_material("Prop_CratePlank", (0.48, 0.30, 0.16), roughness=0.75)
    m_frame = cl.make_material("Prop_CrateFrame", (0.30, 0.18, 0.09), roughness=0.78)
    objs = [
        cl.add_box("Core", (0.86, 0.86, 0.86), (0.0, 0.0, 0.45), bevel=0.02, material=m_plank),
        cl.add_box("FrameTop", (0.94, 0.94, 0.10), (0.0, 0.0, 0.86), bevel=0.015, material=m_frame),
        cl.add_box("FrameBot", (0.94, 0.94, 0.10), (0.0, 0.0, 0.05), bevel=0.015, material=m_frame),
        cl.add_box("DiagF", (0.10, 0.92, 0.96), (0.0, 0.0, 0.45), rot=(0.0, 0.785, 0.0), bevel=0.01, material=m_frame),
        cl.add_box("DiagS", (0.92, 0.10, 0.96), (0.0, 0.0, 0.45), rot=(0.785, 0.0, 0.0), bevel=0.01, material=m_frame),
    ]
    return cl.export_static_asset("prop_crate", "environments", objs, blend_category="props")


def build_prop_cabin():
    cl.reset_scene()
    m_wood = cl.make_material("Prop_CabinLog", (0.36, 0.21, 0.11), roughness=0.78)
    m_roof = cl.make_material("Prop_CabinRoof", (0.20, 0.14, 0.12), roughness=0.82)
    m_stone = cl.make_material("Prop_CabinStone", (0.32, 0.33, 0.35), roughness=0.88)
    m_door = cl.make_material("Prop_CabinDoor", (0.22, 0.12, 0.07), roughness=0.75)
    m_win = cl.make_material("Prop_CabinWindow", (1.0, 0.72, 0.24), emission=(1.0, 0.65, 0.18), emission_strength=2.2, roughness=0.2)

    objs = [
        cl.add_box("Foundation", (3.2, 2.8, 0.30), (0.0, 0.0, 0.15), bevel=0.03, material=m_stone),
        cl.add_box("Walls", (2.9, 2.5, 1.80), (0.0, 0.0, 1.20), bevel=0.04, material=m_wood),
        cl.add_box("RoofL", (1.95, 2.85, 0.18), (-0.82, 0.0, 2.48), rot=(0.0, -0.52, 0.0), bevel=0.03, material=m_roof),
        cl.add_box("RoofR", (1.95, 2.85, 0.18), (0.82, 0.0, 2.48), rot=(0.0, 0.52, 0.0), bevel=0.03, material=m_roof),
        cl.add_box("Ridge", (0.26, 2.90, 0.20), (0.0, 0.0, 2.94), bevel=0.03, material=m_roof),
        cl.add_box("Chimney", (0.45, 0.45, 1.50), (0.95, 0.65, 2.75), bevel=0.03, material=m_stone),
        cl.add_box("Door", (0.65, 0.12, 1.25), (0.0, -1.24, 0.92), bevel=0.02, material=m_door),
        cl.add_box("WinFrontL", (0.44, 0.10, 0.44), (-0.85, -1.24, 1.32), bevel=0.015, material=m_win),
        cl.add_box("WinFrontR", (0.44, 0.10, 0.44), (0.85, -1.24, 1.32), bevel=0.015, material=m_win),
        cl.add_box("WinSideL", (0.10, 0.50, 0.44), (-1.44, 0.0, 1.32), bevel=0.015, material=m_win),
        cl.add_box("WinSideR", (0.10, 0.50, 0.44), (1.44, 0.0, 1.32), bevel=0.015, material=m_win),
    ]
    return cl.export_static_asset("prop_cabin", "environments", objs, blend_category="props")


def build_prop_cactus():
    cl.reset_scene()
    m_cactus = cl.make_material("Prop_CactusGreen", (0.18, 0.52, 0.22), roughness=0.68)
    m_flower = cl.make_material("Prop_CactusFlower", (0.95, 0.28, 0.42), emission=(0.4, 0.08, 0.12), emission_strength=0.6, roughness=0.4)
    objs = [
        cl.add_capsule("Trunk", 0.22, 1.70, 10, (0.0, 0.0, 0.85), material=m_cactus),
        cl.add_capsule("ArmL", 0.14, 0.65, 8, (0.36, 0.0, 1.05), rot=(0.0, 1.35, 0.0), material=m_cactus),
        cl.add_capsule("ArmLUp", 0.14, 0.65, 8, (0.56, 0.0, 1.32), material=m_cactus),
        cl.add_capsule("ArmR", 0.13, 0.55, 8, (-0.34, 0.0, 0.82), rot=(0.0, -1.35, 0.0), material=m_cactus),
        cl.add_capsule("ArmRUp", 0.13, 0.55, 8, (-0.52, 0.0, 1.05), material=m_cactus),
        cl.add_sphere("Flower", 0.11, 1, (0.0, 0.0, 1.74), material=m_flower),
    ]
    return cl.export_static_asset("prop_cactus", "environments", objs, blend_category="props")


def build_prop_lantern_post():
    cl.reset_scene()
    m_iron = cl.make_material("Prop_PostIron", (0.14, 0.15, 0.18), metallic=0.82, roughness=0.38)
    m_glow = cl.make_material("Prop_LanternGlow", (1.0, 0.72, 0.24), emission=(1.0, 0.68, 0.18), emission_strength=3.2, roughness=0.2)
    objs = [
        cl.add_cylinder("Base", 0.24, 0.28, 8, (0.0, 0.0, 0.14), bevel=0.02, material=m_iron),
        cl.add_cylinder("Pole", 0.075, 2.50, 8, (0.0, 0.0, 1.40), bevel=0.01, material=m_iron),
        cl.add_box("Arm", (0.55, 0.08, 0.08), (0.24, 0.0, 2.58), bevel=0.01, material=m_iron),
        cl.add_box("LanternCap", (0.26, 0.26, 0.08), (0.48, 0.0, 2.45), bevel=0.015, material=m_iron),
        cl.add_box("LanternGlass", (0.18, 0.18, 0.24), (0.48, 0.0, 2.29), bevel=0.01, material=m_glow),
        cl.add_box("LanternBot", (0.22, 0.22, 0.06), (0.48, 0.0, 2.15), bevel=0.01, material=m_iron),
    ]
    return cl.export_static_asset("prop_lantern_post", "environments", objs, blend_category="props")


def build_all():
    return [
        build_prop_pine_tree(),
        build_prop_dead_tree(),
        build_prop_rock_cluster(),
        build_prop_gravestone(),
        build_prop_wooden_fence(),
        build_prop_explosive_barrel(),
        build_prop_crate(),
        build_prop_cabin(),
        build_prop_cactus(),
        build_prop_lantern_post(),
    ]


if __name__ == "__main__":
    results = build_all()
    print(f"Built {len(results)} modular props.")
