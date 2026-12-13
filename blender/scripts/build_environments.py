"""Build 7 biome arena meshes for Minigore 2: Zombies Remastered."""

import math
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _add_perimeter_pillars(objs, count, radius, height, width, mat, top_mat=None):
    for i in range(count):
        ang = i * (2.0 * math.pi / count)
        x = radius * math.cos(ang)
        y = radius * math.sin(ang)
        objs.append(
            cl.add_box(f"Pillar_{i}", (width, width, height), (x, y, height * 0.5), rot=(0.0, 0.0, ang), bevel=0.08, material=mat)
        )
        if top_mat is not None:
            objs.append(
                cl.add_box(f"PillarTop_{i}", (width * 0.7, width * 0.7, 0.35), (x, y, height + 0.18), rot=(0.0, 0.0, ang), bevel=0.04, material=top_mat)
            )


def build_env_forest():
    cl.reset_scene()
    m_grass = cl.make_material("EnvForest_Grass", (0.16, 0.42, 0.16), roughness=0.88)
    m_dirt = cl.make_material("EnvForest_Dirt", (0.34, 0.24, 0.14), roughness=0.92)
    m_stone = cl.make_material("EnvForest_Stone", (0.32, 0.34, 0.35), roughness=0.88)
    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_grass),
        cl.add_box("PathX", (52.0, 4.2, 0.04), (0.0, 0.0, 0.0), bevel=0.01, material=m_dirt),
        cl.add_box("PathY", (4.2, 52.0, 0.04), (0.0, 0.0, 0.0), bevel=0.01, material=m_dirt),
    ]
    _add_perimeter_pillars(objs, 16, 27.5, 1.6, 2.4, m_stone)
    return cl.export_static_asset("env_forest", "environments", objs, blend_category="environments")


def build_env_graveyard():
    cl.reset_scene()
    m_soil = cl.make_material("EnvGrave_Soil", (0.16, 0.19, 0.18), roughness=0.90)
    m_cobble = cl.make_material("EnvGrave_Cobble", (0.28, 0.30, 0.34), roughness=0.82)
    m_iron = cl.make_material("EnvGrave_Iron", (0.14, 0.15, 0.18), metallic=0.8, roughness=0.45)
    m_glow = cl.make_material("EnvGrave_Rune", (0.22, 0.85, 0.65), emission=(0.2, 0.9, 0.65), emission_strength=1.4, roughness=0.3)
    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_soil),
        cl.add_cylinder("CenterPad", 5.5, 0.05, 16, (0.0, 0.0, 0.0), bevel=0.01, material=m_cobble),
        cl.add_cylinder("InnerRing", 3.2, 0.06, 16, (0.0, 0.0, 0.0), bevel=0.005, material=m_glow),
    ]
    _add_perimeter_pillars(objs, 12, 27.0, 2.8, 1.4, m_cobble, top_mat=m_iron)
    return cl.export_static_asset("env_graveyard", "environments", objs, blend_category="environments")


def build_env_snowy_wilderness():
    cl.reset_scene()
    m_snow = cl.make_material("EnvSnow_Snow", (0.86, 0.92, 0.98), roughness=0.65)
    m_ice = cl.make_material("EnvSnow_Ice", (0.45, 0.78, 0.95), metallic=0.15, roughness=0.12)
    m_rock = cl.make_material("EnvSnow_Rock", (0.28, 0.32, 0.38), roughness=0.86)
    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_snow),
        cl.add_cylinder("IcePond", 7.2, 0.05, 16, (6.0, -5.0, 0.0), bevel=0.01, material=m_ice),
    ]
    _add_perimeter_pillars(objs, 14, 27.5, 2.2, 2.8, m_rock, top_mat=m_snow)
    return cl.export_static_asset("env_snowy_wilderness", "environments", objs, blend_category="environments")


def build_env_desert():
    cl.reset_scene()
    m_sand = cl.make_material("EnvDesert_Sand", (0.82, 0.62, 0.34), roughness=0.90)
    m_mesa = cl.make_material("EnvDesert_Mesa", (0.64, 0.34, 0.18), roughness=0.86)
    m_road = cl.make_material("EnvDesert_Road", (0.58, 0.44, 0.26), roughness=0.88)
    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_sand),
        cl.add_box("Road", (54.0, 4.8, 0.04), (0.0, 0.0, 0.0), rot=(0.0, 0.0, 0.35), bevel=0.01, material=m_road),
    ]
    _add_perimeter_pillars(objs, 12, 27.5, 3.0, 3.2, m_mesa)
    return cl.export_static_asset("env_desert", "environments", objs, blend_category="environments")


def build_env_abandoned_village():
    cl.reset_scene()
    m_earth = cl.make_material("EnvVillage_Earth", (0.26, 0.22, 0.16), roughness=0.90)
    m_cobble = cl.make_material("EnvVillage_Cobble", (0.36, 0.35, 0.34), roughness=0.82)
    m_wood = cl.make_material("EnvVillage_Wood", (0.34, 0.20, 0.11), roughness=0.78)
    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_earth),
        cl.add_box("TownSquare", (18.0, 18.0, 0.05), (0.0, 0.0, 0.0), bevel=0.02, material=m_cobble),
        cl.add_box("RoadN", (4.5, 22.0, 0.04), (0.0, 18.0, 0.0), bevel=0.01, material=m_cobble),
        cl.add_box("RoadS", (4.5, 22.0, 0.04), (0.0, -18.0, 0.0), bevel=0.01, material=m_cobble),
    ]
    _add_perimeter_pillars(objs, 16, 26.5, 1.8, 1.6, m_wood, top_mat=m_cobble)
    return cl.export_static_asset("env_abandoned_village", "environments", objs, blend_category="environments")


def build_env_dark_forest():
    cl.reset_scene()
    m_moss = cl.make_material("EnvDark_Moss", (0.09, 0.16, 0.14), roughness=0.88)
    m_bark = cl.make_material("EnvDark_Bark", (0.13, 0.10, 0.12), roughness=0.86)
    m_crystal = cl.make_material("EnvDark_Crystal", (0.55, 0.22, 0.98), emission=(0.55, 0.20, 1.0), emission_strength=2.2, roughness=0.2)
    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_moss),
        cl.add_cylinder("HollowRing", 9.0, 0.04, 16, (0.0, 0.0, 0.0), bevel=0.01, material=m_bark),
    ]
    _add_perimeter_pillars(objs, 12, 26.5, 2.8, 1.8, m_bark, top_mat=m_crystal)
    return cl.export_static_asset("env_dark_forest", "environments", objs, blend_category="environments")


def build_env_boss_arena():
    cl.reset_scene()
    m_basalt = cl.make_material("EnvBoss_Basalt", (0.11, 0.11, 0.14), roughness=0.68)
    m_trim = cl.make_material("EnvBoss_Trim", (0.34, 0.30, 0.26), metallic=0.72, roughness=0.38)
    m_lava = cl.make_material("EnvBoss_Magma", (1.0, 0.32, 0.06), emission=(1.0, 0.28, 0.04), emission_strength=2.5, roughness=0.25)
    objs = [
        cl.add_cylinder("ArenaFloor", 30.0, 1.0, 24, (0.0, 0.0, -0.5), bevel=0.12, material=m_basalt),
        cl.add_cylinder("CenterDais", 8.0, 0.06, 20, (0.0, 0.0, 0.0), bevel=0.02, material=m_trim),
        cl.add_cylinder("RuneRing", 14.0, 0.04, 24, (0.0, 0.0, 0.0), bevel=0.01, material=m_lava),
    ]
    _add_perimeter_pillars(objs, 8, 25.5, 5.2, 2.2, m_basalt, top_mat=m_lava)
    return cl.export_static_asset("env_boss_arena", "environments", objs, blend_category="environments")


def build_all():
    return [
        build_env_forest(),
        build_env_graveyard(),
        build_env_snowy_wilderness(),
        build_env_desert(),
        build_env_abandoned_village(),
        build_env_dark_forest(),
        build_env_boss_arena(),
    ]


if __name__ == "__main__":
    results = build_all()
    print(f"Built {len(results)} biome arenas.")
