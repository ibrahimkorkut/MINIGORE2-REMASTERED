"""Build 7 biome arena meshes for Minigore 2: Zombies Remastered."""

import math
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _add_perimeter_cliffs(objs, count, radius, height, width, mat, top_mat=None, uv_scale=0.5):
    for i in range(count):
        ang = i * (2.0 * math.pi / count)
        x = radius * math.cos(ang)
        y = radius * math.sin(ang)
        h_var = height * (0.88 + 0.24 * ((i % 3) / 2.0))
        objs.append(
            cl.add_box(
                f"Cliff_{i}",
                (width, width * 0.85, h_var),
                (x, y, h_var * 0.45),
                rot=(0.0, 0.0, ang + 0.15 * ((i % 2) * 2 - 1)),
                bevel=0.14,
                bevel_segments=1,
                material=mat,
                uv_scale=uv_scale,
                smooth=False,
            )
        )
        if top_mat is not None:
            objs.append(
                cl.add_box(
                    f"CliffCap_{i}",
                    (width * 0.72, width * 0.65, 0.36),
                    (x, y, h_var * 0.90 + 0.15),
                    rot=(0.0, 0.0, ang),
                    bevel=0.06,
                    bevel_segments=1,
                    material=top_mat,
                    uv_scale=uv_scale,
                )
            )


def _add_fence_ring(objs, count, radius, mat_wood, skip_quadrant=False):
    for i in range(count):
        ang = i * (2.0 * math.pi / count)
        if skip_quadrant and 0.15 < ang < 1.35:
            continue
        x = radius * math.cos(ang)
        y = radius * math.sin(ang)
        objs.append(
            cl.add_box(
                f"FenceRail_{i}",
                (0.24, 3.8, 0.22),
                (x, y, 0.72),
                rot=(0.0, 0.0, ang),
                bevel=0.02,
                bevel_segments=1,
                material=mat_wood,
                uv_scale=0.8,
            )
        )
        objs.append(
            cl.add_box(
                f"FencePost_{i}",
                (0.32, 0.32, 1.10),
                (x, y, 0.55),
                rot=(0.0, 0.0, ang),
                bevel=0.03,
                bevel_segments=1,
                material=mat_wood,
                uv_scale=0.9,
            )
        )


def build_env_forest():
    cl.reset_scene()
    m_grass = cl.make_textured_material("EnvForest_Grass", "forest_albedo.png", roughness=0.82)
    m_dirt = cl.make_textured_material("EnvForest_Dirt", "dirt_path.png", roughness=0.88)
    m_water = cl.make_textured_material("EnvForest_Water", "water_lake.png", roughness=0.14)
    m_plank = cl.make_textured_material("EnvForest_Plank", "wood_plank.png", roughness=0.72)
    m_cliff = cl.make_textured_material("EnvForest_Cliff", "stone_cliff.png", roughness=0.86)
    m_tuft = cl.make_textured_material("EnvForest_Tuft", "foliage_pine.png", roughness=0.70)

    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_grass, uv_scale=0.35),
        cl.add_box("PathX", (50.0, 4.4, 0.04), (0.0, 0.0, 0.005), bevel=0.01, material=m_dirt, uv_scale=0.45),
        cl.add_box("PathY", (4.4, 50.0, 0.04), (0.0, 0.0, 0.005), bevel=0.01, material=m_dirt, uv_scale=0.45),
        # Turquoise lake corner + sandy bank + wooden pier/dock
        cl.add_cylinder("LakeShore", 11.2, 0.04, 18, (17.5, 17.5, 0.004), bevel=0.01, material=m_dirt, uv_scale=0.40),
        cl.add_cylinder("LakeWater", 9.8, 0.05, 18, (18.2, 18.2, 0.014), bevel=0.01, material=m_water, uv_scale=0.35),
        cl.add_box("PierDeck", (2.8, 6.2, 0.16), (12.8, 13.4, 0.14), rot=(0.0, 0.0, -0.785), bevel=0.02, material=m_plank, uv_scale=0.85),
        cl.add_box("PierPilingL", (0.28, 0.28, 0.65), (14.4, 15.6, 0.18), bevel=0.02, material=m_plank, uv_scale=1.2),
        cl.add_box("PierPilingR", (0.28, 0.28, 0.65), (15.6, 14.4, 0.18), bevel=0.02, material=m_plank, uv_scale=1.2),
    ]

    # Decorative stylized grass tufts along meadow clearing edges
    tuft_spots = [
        (-8.5, -7.0), (-14.0, 6.5), (8.0, -11.5), (-18.0, -14.0),
        (15.0, -8.0), (-6.0, 15.0), (5.5, 17.5), (-12.5, -18.5),
    ]
    for idx, (tx, ty) in enumerate(tuft_spots):
        objs.append(
            cl.add_cone(f"GrassTuft_{idx}", 0.55, 0.08, 0.52, 6, (tx, ty, 0.25), material=m_tuft, uv_scale=1.4)
        )

    _add_fence_ring(objs, 16, 25.0, m_plank, skip_quadrant=True)
    _add_perimeter_cliffs(objs, 18, 28.0, 2.2, 3.4, m_cliff, uv_scale=0.45)
    return cl.export_static_asset("env_forest", "environments", objs, blend_category="environments")


def build_env_graveyard():
    cl.reset_scene()
    m_soil = cl.make_textured_material("EnvGrave_Soil", "graveyard_albedo.png", roughness=0.86)
    m_cobble = cl.make_textured_material("EnvGrave_Cobble", "cobble_stone.png", roughness=0.78)
    m_cliff = cl.make_textured_material("EnvGrave_Cliff", "stone_cliff.png", roughness=0.84)
    m_iron = cl.make_textured_material("EnvGrave_Iron", "metal_gunmetal.png", metallic=0.80, roughness=0.42)
    m_glow = cl.make_material("EnvGrave_Rune", (0.22, 0.92, 0.68), emission=(0.2, 0.95, 0.68), emission_strength=1.8, roughness=0.25)

    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_soil, uv_scale=0.35),
        cl.add_box("WalkwayNS", (3.8, 48.0, 0.04), (0.0, 0.0, 0.005), bevel=0.01, material=m_cobble, uv_scale=0.45),
        cl.add_box("WalkwayEW", (48.0, 3.8, 0.04), (0.0, 0.0, 0.005), bevel=0.01, material=m_cobble, uv_scale=0.45),
        cl.add_cylinder("CenterPad", 5.8, 0.06, 16, (0.0, 0.0, 0.01), bevel=0.01, material=m_cobble, uv_scale=0.45),
        cl.add_cylinder("InnerRing", 3.2, 0.07, 16, (0.0, 0.0, 0.015), bevel=0.005, material=m_glow),
    ]
    _add_perimeter_cliffs(objs, 14, 27.2, 3.0, 1.8, m_cliff, top_mat=m_iron, uv_scale=0.5)
    return cl.export_static_asset("env_graveyard", "environments", objs, blend_category="environments")


def build_env_snowy_wilderness():
    cl.reset_scene()
    m_snow = cl.make_textured_material("EnvSnow_Snow", "snowy_wilderness_albedo.png", roughness=0.58)
    m_ice = cl.make_textured_material("EnvSnow_Ice", "water_lake.png", roughness=0.10, metallic=0.12)
    m_rock = cl.make_textured_material("EnvSnow_Rock", "stone_cliff.png", roughness=0.84)
    m_plank = cl.make_textured_material("EnvSnow_Plank", "wood_plank.png", roughness=0.74)

    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_snow, uv_scale=0.35),
        cl.add_cylinder("IcePond", 8.0, 0.05, 18, (8.0, -6.5, 0.01), bevel=0.01, material=m_ice, uv_scale=0.35),
        cl.add_box("SnowTrail", (46.0, 4.0, 0.04), (0.0, 0.0, 0.005), rot=(0.0, 0.0, 0.25), bevel=0.01, material=m_plank, uv_scale=0.65),
    ]
    _add_perimeter_cliffs(objs, 16, 27.6, 2.6, 3.2, m_rock, top_mat=m_snow, uv_scale=0.45)
    return cl.export_static_asset("env_snowy_wilderness", "environments", objs, blend_category="environments")


def build_env_desert():
    cl.reset_scene()
    m_sand = cl.make_textured_material("EnvDesert_Sand", "desert_albedo.png", roughness=0.84)
    m_road = cl.make_textured_material("EnvDesert_Road", "dirt_path.png", roughness=0.86)
    m_mesa = cl.make_textured_material("EnvDesert_Mesa", "stone_cliff.png", roughness=0.84)
    m_wood = cl.make_textured_material("EnvDesert_Wood", "wood_plank.png", roughness=0.76)

    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_sand, uv_scale=0.35),
        cl.add_box("Road", (52.0, 4.8, 0.04), (0.0, 0.0, 0.005), rot=(0.0, 0.0, 0.35), bevel=0.01, material=m_road, uv_scale=0.45),
        cl.add_box("CrossTrail", (4.4, 48.0, 0.04), (0.0, 0.0, 0.005), rot=(0.0, 0.0, -0.25), bevel=0.01, material=m_road, uv_scale=0.45),
    ]
    _add_fence_ring(objs, 12, 24.8, m_wood)
    _add_perimeter_cliffs(objs, 14, 27.6, 3.2, 3.6, m_mesa, top_mat=m_road, uv_scale=0.45)
    return cl.export_static_asset("env_desert", "environments", objs, blend_category="environments")


def build_env_abandoned_village():
    cl.reset_scene()
    m_earth = cl.make_textured_material("EnvVillage_Earth", "abandoned_village_albedo.png", roughness=0.84)
    m_cobble = cl.make_textured_material("EnvVillage_Cobble", "cobble_stone.png", roughness=0.76)
    m_wood = cl.make_textured_material("EnvVillage_Wood", "wood_plank.png", roughness=0.74)
    m_stone = cl.make_textured_material("EnvVillage_Stone", "stone_cliff.png", roughness=0.84)

    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_earth, uv_scale=0.35),
        cl.add_box("TownSquare", (19.0, 19.0, 0.06), (0.0, 0.0, 0.01), bevel=0.02, material=m_cobble, uv_scale=0.45),
        cl.add_box("RoadN", (4.6, 20.0, 0.04), (0.0, 18.0, 0.005), bevel=0.01, material=m_cobble, uv_scale=0.45),
        cl.add_box("RoadS", (4.6, 20.0, 0.04), (0.0, -18.0, 0.005), bevel=0.01, material=m_cobble, uv_scale=0.45),
        cl.add_box("RoadE", (20.0, 4.6, 0.04), (18.0, 0.0, 0.005), bevel=0.01, material=m_cobble, uv_scale=0.45),
        cl.add_box("RoadW", (20.0, 4.6, 0.04), (-18.0, 0.0, 0.005), bevel=0.01, material=m_cobble, uv_scale=0.45),
    ]
    _add_fence_ring(objs, 16, 25.2, m_wood)
    _add_perimeter_cliffs(objs, 16, 27.6, 2.1, 2.2, m_stone, top_mat=m_cobble, uv_scale=0.5)
    return cl.export_static_asset("env_abandoned_village", "environments", objs, blend_category="environments")


def build_env_dark_forest():
    cl.reset_scene()
    m_moss = cl.make_textured_material("EnvDark_Moss", "dark_forest_albedo.png", roughness=0.82)
    m_bark = cl.make_textured_material("EnvDark_Bark", "bark_pine.png", roughness=0.84)
    m_cliff = cl.make_textured_material("EnvDark_Cliff", "stone_cliff.png", roughness=0.86)
    m_crystal = cl.make_material("EnvDark_Crystal", (0.42, 0.96, 0.88), emission=(0.35, 0.98, 0.86), emission_strength=2.4, roughness=0.2)

    objs = [
        cl.add_box("Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.1, material=m_moss, uv_scale=0.35),
        cl.add_cylinder("HollowRing", 9.5, 0.05, 18, (0.0, 0.0, 0.01), bevel=0.01, material=m_bark, uv_scale=0.45),
        cl.add_cylinder("RuneInner", 5.2, 0.06, 16, (0.0, 0.0, 0.015), bevel=0.01, material=m_crystal),
    ]
    _add_perimeter_cliffs(objs, 14, 27.0, 2.9, 2.4, m_cliff, top_mat=m_crystal, uv_scale=0.5)
    return cl.export_static_asset("env_dark_forest", "environments", objs, blend_category="environments")


def build_env_boss_arena():
    cl.reset_scene()
    m_basalt = cl.make_textured_material("EnvBoss_Basalt", "boss_arena_albedo.png", roughness=0.62)
    m_cobble = cl.make_textured_material("EnvBoss_Cobble", "cobble_stone.png", roughness=0.56)
    m_cliff = cl.make_textured_material("EnvBoss_Cliff", "stone_cliff.png", roughness=0.78)
    m_lava = cl.make_material("EnvBoss_Magma", (1.0, 0.34, 0.06), emission=(1.0, 0.30, 0.04), emission_strength=2.6, roughness=0.22)

    objs = [
        cl.add_cylinder("ArenaFloor", 30.0, 1.0, 24, (0.0, 0.0, -0.5), bevel=0.12, material=m_basalt, uv_scale=0.35),
        cl.add_cylinder("CenterDais", 8.2, 0.08, 20, (0.0, 0.0, 0.02), bevel=0.02, material=m_cobble, uv_scale=0.45),
        cl.add_cylinder("RuneRing", 14.5, 0.05, 24, (0.0, 0.0, 0.01), bevel=0.01, material=m_lava),
    ]
    _add_perimeter_cliffs(objs, 10, 26.0, 5.2, 2.6, m_cliff, top_mat=m_lava, uv_scale=0.45)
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
