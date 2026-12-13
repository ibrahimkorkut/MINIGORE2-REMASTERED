"""Build 10 modular environment props for Minigore 2: Zombies Remastered."""

import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def build_prop_pine_tree():
    cl.reset_scene()
    m_trunk = cl.make_textured_material("Prop_Bark", "bark_pine.png", roughness=0.84)
    m_leaf1 = cl.make_textured_material("Prop_PineFoliage1", "foliage_pine.png", roughness=0.66)
    m_leaf2 = cl.make_textured_material("Prop_PineFoliage2", "foliage_pine.png", roughness=0.62)

    objs = [
        cl.add_cylinder("Trunk", 0.26, 1.55, 10, (0.0, 0.0, 0.775), bevel=0.02, material=m_trunk, uv_scale=1.2),
        cl.add_cone("Tier1", 1.32, 0.24, 1.25, 10, (0.0, 0.0, 1.48), material=m_leaf1, uv_scale=0.85),
        cl.add_cone("Tier2", 1.08, 0.20, 1.18, 10, (0.0, 0.0, 2.22), material=m_leaf2, uv_scale=0.95),
        cl.add_cone("Tier3", 0.82, 0.14, 1.08, 10, (0.0, 0.0, 2.92), material=m_leaf1, uv_scale=1.05),
        cl.add_cone("Tier4", 0.54, 0.03, 0.96, 10, (0.0, 0.0, 3.58), material=m_leaf2, uv_scale=1.15),
    ]
    return cl.export_static_asset("prop_pine_tree", "environments", objs, blend_category="props")


def build_prop_dead_tree():
    cl.reset_scene()
    m_dead = cl.make_textured_material("Prop_DeadBark", "bark_pine.png", roughness=0.90)
    objs = [
        cl.add_cone("Trunk", 0.30, 0.15, 1.95, 8, (0.0, 0.0, 0.975), rot=(0.04, -0.05, 0.0), material=m_dead, uv_scale=1.1),
        cl.add_cone("BranchL", 0.13, 0.03, 1.20, 7, (0.38, 0.05, 1.98), rot=(0.15, 0.72, 0.2), material=m_dead, uv_scale=1.2),
        cl.add_cone("BranchR", 0.12, 0.03, 1.08, 7, (-0.36, -0.08, 1.78), rot=(-0.2, -0.68, 0.0), material=m_dead, uv_scale=1.2),
        cl.add_cone("BranchTop", 0.10, 0.02, 0.98, 7, (-0.05, 0.28, 2.28), rot=(-0.65, 0.1, 0.0), material=m_dead, uv_scale=1.2),
    ]
    return cl.export_static_asset("prop_dead_tree", "environments", objs, blend_category="props")


def build_prop_rock_cluster():
    cl.reset_scene()
    m_rock = cl.make_textured_material("Prop_Rock", "stone_cliff.png", roughness=0.84)
    objs = [
        cl.add_sphere("RockMain", 0.66, 1, (0.0, 0.0, 0.44), scale=(1.2, 0.95, 0.85), material=m_rock, uv_scale=1.2, smooth=False),
        cl.add_sphere("RockSide1", 0.46, 1, (0.60, 0.22, 0.30), scale=(1.0, 1.1, 0.75), material=m_rock, uv_scale=1.2, smooth=False),
        cl.add_sphere("RockSide2", 0.38, 1, (-0.54, -0.25, 0.24), scale=(1.1, 0.9, 0.7), material=m_rock, uv_scale=1.2, smooth=False),
        cl.add_sphere("RockSmall", 0.26, 1, (0.18, -0.54, 0.16), scale=(1.0, 1.0, 0.7), material=m_rock, uv_scale=1.4, smooth=False),
    ]
    return cl.export_static_asset("prop_rock_cluster", "environments", objs, blend_category="props")


def build_prop_gravestone():
    cl.reset_scene()
    m_stone = cl.make_textured_material("Prop_GraveStone", "cobble_stone.png", roughness=0.82)
    m_dark = cl.make_textured_material("Prop_GraveDark", "stone_cliff.png", roughness=0.86)
    objs = [
        cl.add_box("Plinth", (0.90, 0.50, 0.20), (0.0, 0.0, 0.10), bevel=0.025, material=m_dark, uv_scale=1.4),
        cl.add_box("Slab", (0.68, 0.24, 0.98), (0.0, 0.0, 0.66), rot=(0.06, 0.0, 0.0), bevel=0.035, material=m_stone, uv_scale=1.4),
        cl.add_cylinder("Arch", 0.34, 0.24, 12, (0.0, 0.03, 1.13), rot=(1.5708 + 0.06, 0.0, 0.0), bevel=0.015, material=m_stone, uv_scale=1.4),
        cl.add_box("CrossV", (0.11, 0.06, 0.46), (0.0, -0.11, 0.80), rot=(0.06, 0.0, 0.0), bevel=0.01, material=m_dark, uv_scale=1.8),
        cl.add_box("CrossH", (0.30, 0.06, 0.11), (0.0, -0.10, 0.88), rot=(0.06, 0.0, 0.0), bevel=0.01, material=m_dark, uv_scale=1.8),
    ]
    return cl.export_static_asset("prop_gravestone", "environments", objs, blend_category="props")


def build_prop_wooden_fence():
    cl.reset_scene()
    m_wood = cl.make_textured_material("Prop_FenceWood", "wood_plank.png", roughness=0.74)
    m_iron = cl.make_textured_material("Prop_FenceIron", "metal_gunmetal.png", metallic=0.78, roughness=0.40)
    objs = [
        cl.add_box("PostL", (0.18, 0.18, 1.08), (-0.75, 0.0, 0.54), bevel=0.02, material=m_wood, uv_scale=1.6),
        cl.add_box("PostR", (0.18, 0.18, 1.08), (0.75, 0.0, 0.54), bevel=0.02, material=m_wood, uv_scale=1.6),
        cl.add_box("RailTop", (1.84, 0.09, 0.15), (0.0, -0.08, 0.84), bevel=0.015, material=m_wood, uv_scale=1.4),
        cl.add_box("RailBot", (1.84, 0.09, 0.15), (0.0, -0.08, 0.42), bevel=0.015, material=m_wood, uv_scale=1.4),
        cl.add_box("PlateL", (0.11, 0.04, 0.17), (-0.75, -0.13, 0.84), bevel=0.005, material=m_iron, uv_scale=2.2),
        cl.add_box("PlateR", (0.11, 0.04, 0.17), (0.75, -0.13, 0.84), bevel=0.005, material=m_iron, uv_scale=2.2),
    ]
    return cl.export_static_asset("prop_wooden_fence", "environments", objs, blend_category="props")


def build_prop_explosive_barrel():
    cl.reset_scene()
    m_barrel = cl.make_textured_material("Prop_HazardBarrel", "hazard_barrel.png", metallic=0.32, roughness=0.42)
    m_dark = cl.make_textured_material("Prop_BarrelCap", "metal_gunmetal.png", metallic=0.75, roughness=0.38)
    objs = [
        cl.add_cylinder("Drum", 0.38, 1.04, 16, (0.0, 0.0, 0.52), bevel=0.02, material=m_barrel, uv_scale=1.85),
        cl.add_cylinder("RimTop", 0.40, 0.06, 16, (0.0, 0.0, 1.01), bevel=0.01, material=m_dark, uv_scale=1.8),
        cl.add_cylinder("RimBot", 0.40, 0.06, 16, (0.0, 0.0, 0.03), bevel=0.01, material=m_dark, uv_scale=1.8),
        cl.add_cylinder("Plug", 0.055, 0.05, 8, (0.17, 0.0, 1.05), bevel=0.005, material=m_dark, uv_scale=2.0),
    ]
    return cl.export_static_asset("prop_explosive_barrel", "environments", objs, blend_category="props")


def build_prop_crate():
    cl.reset_scene()
    m_plank = cl.make_textured_material("Prop_CratePlank", "wood_plank.png", roughness=0.70)
    m_frame = cl.make_textured_material("Prop_CrateFrame", "wood_stock.png", roughness=0.72)
    objs = [
        cl.add_box("Core", (0.88, 0.88, 0.88), (0.0, 0.0, 0.46), bevel=0.02, material=m_plank, uv_scale=1.6),
        cl.add_box("FrameTop", (0.96, 0.96, 0.11), (0.0, 0.0, 0.88), bevel=0.015, material=m_frame, uv_scale=1.6),
        cl.add_box("FrameBot", (0.96, 0.96, 0.11), (0.0, 0.0, 0.055), bevel=0.015, material=m_frame, uv_scale=1.6),
        cl.add_box("DiagF", (0.11, 0.94, 0.98), (0.0, 0.0, 0.46), rot=(0.0, 0.785, 0.0), bevel=0.01, material=m_frame, uv_scale=1.6),
        cl.add_box("DiagS", (0.94, 0.11, 0.98), (0.0, 0.0, 0.46), rot=(0.785, 0.0, 0.0), bevel=0.01, material=m_frame, uv_scale=1.6),
    ]
    return cl.export_static_asset("prop_crate", "environments", objs, blend_category="props")


def build_prop_cabin():
    cl.reset_scene()
    m_wood = cl.make_textured_material("Prop_CabinLog", "wood_plank.png", roughness=0.74)
    m_roof = cl.make_textured_material("Prop_CabinRoof", "cobble_stone.png", roughness=0.80)
    m_stone = cl.make_textured_material("Prop_CabinStone", "stone_cliff.png", roughness=0.86)
    m_door = cl.make_textured_material("Prop_CabinDoor", "wood_stock.png", roughness=0.72)
    m_win = cl.make_material("Prop_CabinWindow", (1.0, 0.76, 0.26), emission=(1.0, 0.68, 0.18), emission_strength=2.4, roughness=0.2)

    objs = [
        cl.add_box("Foundation", (3.25, 2.85, 0.32), (0.0, 0.0, 0.16), bevel=0.03, material=m_stone, uv_scale=0.9),
        cl.add_box("Walls", (2.95, 2.55, 1.82), (0.0, 0.0, 1.22), bevel=0.04, material=m_wood, uv_scale=0.95),
        cl.add_box("RoofL", (2.00, 2.90, 0.18), (-0.83, 0.0, 2.50), rot=(0.0, -0.52, 0.0), bevel=0.03, material=m_roof, uv_scale=1.1),
        cl.add_box("RoofR", (2.00, 2.90, 0.18), (0.83, 0.0, 2.50), rot=(0.0, 0.52, 0.0), bevel=0.03, material=m_roof, uv_scale=1.1),
        cl.add_box("Ridge", (0.28, 2.95, 0.20), (0.0, 0.0, 2.96), bevel=0.03, material=m_roof, uv_scale=1.2),
        cl.add_box("Chimney", (0.46, 0.46, 1.54), (0.95, 0.65, 2.78), bevel=0.03, material=m_stone, uv_scale=1.2),
        cl.add_box("Door", (0.68, 0.12, 1.28), (0.0, -1.26, 0.94), bevel=0.02, material=m_door, uv_scale=1.4),
        cl.add_box("WinFrontL", (0.46, 0.10, 0.46), (-0.86, -1.26, 1.34), bevel=0.015, material=m_win),
        cl.add_box("WinFrontR", (0.46, 0.10, 0.46), (0.86, -1.26, 1.34), bevel=0.015, material=m_win),
        cl.add_box("WinSideL", (0.10, 0.52, 0.46), (-1.46, 0.0, 1.34), bevel=0.015, material=m_win),
        cl.add_box("WinSideR", (0.10, 0.52, 0.46), (1.46, 0.0, 1.34), bevel=0.015, material=m_win),
    ]
    return cl.export_static_asset("prop_cabin", "environments", objs, blend_category="props")


def build_prop_cactus():
    cl.reset_scene()
    m_cactus = cl.make_textured_material("Prop_CactusGreen", "foliage_pine.png", roughness=0.64)
    m_flower = cl.make_material("Prop_CactusFlower", (0.98, 0.30, 0.44), emission=(0.45, 0.08, 0.14), emission_strength=0.7, roughness=0.38)
    objs = [
        cl.add_capsule("Trunk", 0.23, 1.72, 10, (0.0, 0.0, 0.86), material=m_cactus, uv_scale=1.6),
        cl.add_capsule("ArmL", 0.15, 0.66, 8, (0.36, 0.0, 1.06), rot=(0.0, 1.35, 0.0), material=m_cactus, uv_scale=1.6),
        cl.add_capsule("ArmLUp", 0.15, 0.66, 8, (0.56, 0.0, 1.34), material=m_cactus, uv_scale=1.6),
        cl.add_capsule("ArmR", 0.14, 0.56, 8, (-0.34, 0.0, 0.84), rot=(0.0, -1.35, 0.0), material=m_cactus, uv_scale=1.6),
        cl.add_capsule("ArmRUp", 0.14, 0.56, 8, (-0.52, 0.0, 1.06), material=m_cactus, uv_scale=1.6),
        cl.add_sphere("Flower", 0.12, 1, (0.0, 0.0, 1.76), material=m_flower),
    ]
    return cl.export_static_asset("prop_cactus", "environments", objs, blend_category="props")


def build_prop_lantern_post():
    cl.reset_scene()
    m_iron = cl.make_textured_material("Prop_PostIron", "metal_gunmetal.png", metallic=0.82, roughness=0.36)
    m_glow = cl.make_material("Prop_LanternGlow", (1.0, 0.74, 0.24), emission=(1.0, 0.68, 0.18), emission_strength=3.2, roughness=0.2)
    objs = [
        cl.add_cylinder("Base", 0.25, 0.28, 8, (0.0, 0.0, 0.14), bevel=0.02, material=m_iron, uv_scale=1.8),
        cl.add_cylinder("Pole", 0.08, 2.52, 8, (0.0, 0.0, 1.40), bevel=0.01, material=m_iron, uv_scale=1.8),
        cl.add_box("Arm", (0.58, 0.085, 0.085), (0.25, 0.0, 2.58), bevel=0.01, material=m_iron, uv_scale=1.8),
        cl.add_box("LanternCap", (0.28, 0.28, 0.085), (0.50, 0.0, 2.45), bevel=0.015, material=m_iron, uv_scale=2.0),
        cl.add_box("LanternGlass", (0.20, 0.20, 0.26), (0.50, 0.0, 2.28), bevel=0.01, material=m_glow),
        cl.add_box("LanternBot", (0.24, 0.24, 0.065), (0.50, 0.0, 2.13), bevel=0.01, material=m_iron, uv_scale=2.0),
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
