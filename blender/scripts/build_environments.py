"""Build 7 sculpted 3D 'oyun hamuru' (play-doh clay diorama) biome arenas for Minigore 2: Zombies Remastered."""

import math
import os
import random
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _add_perimeter_clay_boulders(objs, count, radius, scale, mat, top_mat=None, seed=10):
    for i in range(count):
        ang = i * (math.tau / count) + (0.06 if i % 2 == 0 else -0.05)
        r = radius + (1.2 if i % 3 == 0 else -0.6)
        x = r * math.cos(ang)
        y = r * math.sin(ang)
        s = scale * (0.90 + 0.25 * ((i % 3) / 2.0))
        objs.extend(
            cl.add_clay_boulder_cluster(
                f"Boulder_{i}",
                (x, y),
                scale=s,
                rot_z=ang + 0.3 * i,
                material=mat,
                cap_material=top_mat,
                seed=seed + i * 17,
            )
        )


def _add_bush_ring(objs, spots, mat_bush, seed=50, base_scale=1.25):
    for idx, (bx, by, sc) in enumerate(spots):
        objs.append(
            cl.add_clay_bush_cluster(
                f"ClayBush_{idx}",
                (bx, by),
                scale=base_scale * sc,
                material=mat_bush,
                seed=seed + idx * 31,
            )
        )


def _add_flagstone_cluster(objs, stones, mat_stone, seed=90):
    for idx, (sx, sy, w, h, rot) in enumerate(stones):
        objs.append(
            cl.add_clay_flagstone(
                f"Flagstone_{idx}",
                (sx, sy),
                size_xy=(w, h),
                thickness=0.048,
                rot_z=rot,
                material=mat_stone,
                seed=seed + idx * 19,
            )
        )


def _add_fence_ring(objs, count, radius, mat_wood, skip_quadrant=False):
    for i in range(count):
        ang = i * (math.tau / count)
        if skip_quadrant and 0.15 < ang < 1.35:
            continue
        x = radius * math.cos(ang)
        y = radius * math.sin(ang)
        objs.append(
            cl.add_box(
                f"FenceRail_{i}",
                (0.22, 3.6, 0.20),
                (x, y, 0.68),
                rot=(0.0, 0.0, ang),
                bevel=0.04,
                bevel_segments=1,
                material=mat_wood,
                uv_scale=0.8,
            )
        )
        objs.append(
            cl.add_box(
                f"FencePost_{i}",
                (0.30, 0.30, 1.06),
                (x, y, 0.52),
                rot=(0.0, 0.0, ang),
                bevel=0.05,
                bevel_segments=1,
                material=mat_wood,
                uv_scale=0.9,
            )
        )


def _scatter_ring_bushes(count, min_r, max_r, seed, skip_lake=False):
    rng = random.Random(seed)
    spots = []
    for i in range(count):
        ang = i * (math.tau / count) + rng.uniform(-0.16, 0.16)
        r = rng.uniform(min_r, max_r)
        bx = r * math.cos(ang)
        by = r * math.sin(ang)
        if skip_lake and bx > 8.0 and by > 8.0:
            continue
        spots.append((bx, by, rng.uniform(0.85, 1.38)))
    return spots


def build_env_forest():
    cl.reset_scene()
    m_ground = cl.make_textured_material(
        "EnvForest_ClayGround",
        "forest_albedo.png",
        roughness=0.74,
        normal_filename="forest_normal.png",
        orm_filename="forest_orm.png",
        normal_strength=1.35,
    )
    m_bush = cl.make_textured_material(
        "EnvForest_ClayBush",
        "clay_bush_albedo.png",
        roughness=0.68,
        normal_filename="clay_bush_normal.png",
        orm_filename="clay_bush_orm.png",
        normal_strength=1.15,
    )
    m_stone = cl.make_textured_material(
        "EnvForest_ClayStone",
        "clay_stone_albedo.png",
        roughness=0.62,
        normal_filename="clay_stone_normal.png",
        orm_filename="clay_stone_orm.png",
        normal_strength=1.25,
    )
    m_plank = cl.make_textured_material(
        "EnvForest_ClayWood",
        "clay_wood_albedo.png",
        roughness=0.68,
        normal_filename="clay_wood_normal.png",
        orm_filename="clay_wood_orm.png",
        normal_strength=1.1,
    )
    m_water = cl.make_textured_material(
        "ReflectiveWater_Forest",
        "water_lake.png",
        roughness=0.06,
        metallic=0.10,
        normal_filename="clay_water_normal.png",
        normal_strength=0.65,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground", m_ground, size=68.0, grid=28, uv_tile_repeat=8.0, outer_hill_radius=24.8, hill_height=2.4, seed=101
        ),
        # Glossy turquoise lake + clay shoreline + wooden pier dock
        cl.add_reflective_water_patch("LakeWater", (16.5, 16.5), (9.5, 8.2), 0.45, m_water, z_height=0.015, segments=22),
        cl.add_reflective_water_patch("Puddle_W", (-9.5, -5.5), (2.9, 2.0), -0.4, m_water, z_height=0.013, segments=16),
        cl.add_reflective_water_patch("Puddle_S", (5.5, -13.0), (2.4, 1.7), 0.7, m_water, z_height=0.013, segments=16),
        cl.add_box("PierDeck", (2.8, 6.2, 0.14), (11.2, 11.8, 0.11), rot=(0.0, 0.0, -0.785), bevel=0.04, material=m_plank, uv_scale=0.8),
        cl.add_box("PierPilingL", (0.28, 0.28, 0.58), (12.8, 14.0, 0.16), bevel=0.04, material=m_plank, uv_scale=1.1),
        cl.add_box("PierPilingR", (0.28, 0.28, 0.58), (14.0, 12.8, 0.16), bevel=0.04, material=m_plank, uv_scale=1.1),
    ]

    # Rounded play-doh flagstones forming crossing garden stepping paths
    stones = []
    for i in range(-5, 6):
        if i == 0:
            continue
        stones.append((i * 3.4, 0.4 * math.sin(i), 2.1, 1.45, 0.18 * (i % 3 - 1)))
        if i * 3.4 < 11.0:
            stones.append((0.4 * math.cos(i), i * 3.4, 1.5, 2.0, 0.22 * (i % 2)))
    stones.extend([
        (7.5, 7.8, 2.3, 1.6, 0.65),
        (9.2, 9.6, 2.0, 1.5, 0.78),
        (-5.2, 4.8, 2.4, 1.8, -0.35),
        (4.5, -5.0, 2.2, 1.7, 0.42),
    ])
    _add_flagstone_cluster(objs, stones, m_stone, seed=111)

    bush_spots = _scatter_ring_bushes(14, 12.0, 21.5, seed=120, skip_lake=True)
    _add_bush_ring(objs, bush_spots, m_bush, seed=130, base_scale=1.35)
    _add_fence_ring(objs, 14, 24.4, m_plank, skip_quadrant=True)
    _add_perimeter_clay_boulders(objs, 14, 26.8, 1.55, m_stone, seed=140)
    return cl.export_static_asset("env_forest", "environments", objs, blend_category="environments")


def build_env_dark_forest():
    """Signature 'oyun hamuru' twilight diorama matching the user's reference image."""
    cl.reset_scene()
    m_ground = cl.make_textured_material(
        "EnvDark_ClayGround",
        "dark_forest_albedo.png",
        roughness=0.68,
        normal_filename="dark_forest_normal.png",
        orm_filename="dark_forest_orm.png",
        normal_strength=1.45,
    )
    m_bush = cl.make_textured_material(
        "EnvDark_ClayBush",
        "clay_night_bush_albedo.png",
        roughness=0.64,
        normal_filename="clay_night_bush_normal.png",
        orm_filename="clay_night_bush_orm.png",
        normal_strength=1.2,
    )
    m_stone = cl.make_textured_material(
        "EnvDark_ClayStone",
        "clay_stone_albedo.png",
        roughness=0.58,
        normal_filename="clay_stone_normal.png",
        orm_filename="clay_stone_orm.png",
        normal_strength=1.3,
    )
    m_puddle = cl.make_textured_material(
        "ReflectivePuddle_DarkForest",
        "dark_forest_albedo.png",
        roughness=0.04,
        metallic=0.14,
        normal_filename="clay_water_normal.png",
        normal_strength=0.35,
    )
    m_pentagram = cl.make_material(
        "EnvDark_FirePentagram",
        (1.0, 0.56, 0.14),
        emission=(1.0, 0.44, 0.08),
        emission_strength=3.6,
        roughness=0.22,
    )
    m_spore_glow = cl.make_material(
        "EnvDark_SporePod",
        (0.45, 1.0, 0.25),
        emission=(0.38, 1.0, 0.20),
        emission_strength=2.8,
        roughness=0.25,
    )
    m_silhouette = cl.make_material(
        "EnvDark_SilhouetteTree",
        (0.03, 0.04, 0.06),
        roughness=0.88,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground", m_ground, size=68.0, grid=28, uv_tile_repeat=8.0, outer_hill_radius=24.8, hill_height=2.6, seed=202
        ),
        # Glowing fiery-orange ritual pentagram in the background clearing (just like reference!)
        cl.add_glowing_rune_pentagram("RitualPentagram", (0.0, 9.5), radius=7.2, material=m_pentagram, z_height=0.022),
        # Glossy rain puddles reflecting characters, fireflies, and pentagram
        cl.add_reflective_water_patch("RainPuddle_Center", (-3.8, -1.8), (3.4, 2.2), 0.35, m_puddle, z_height=0.015, segments=18),
        cl.add_reflective_water_patch("RainPuddle_East", (8.2, -3.5), (3.1, 2.4), -0.55, m_puddle, z_height=0.015, segments=18),
        cl.add_reflective_water_patch("RainPuddle_North", (-7.5, 8.2), (2.8, 1.9), 0.80, m_puddle, z_height=0.015, segments=16),
        cl.add_reflective_water_patch("RainPuddle_South", (1.5, -10.2), (3.6, 2.1), -0.20, m_puddle, z_height=0.015, segments=16),
    ]

    # Rounded clay flagstones like the top-left of the reference image
    stones = [
        (-7.8, 3.2, 2.8, 2.0, 0.35),
        (-10.4, 4.4, 2.5, 1.8, -0.22),
        (-9.0, 6.2, 2.2, 1.6, 0.68),
        (-5.2, 4.8, 2.1, 1.5, -0.45),
        (-6.2, -5.8, 2.6, 1.8, 0.25),
        (-3.6, -7.2, 2.3, 1.7, -0.18),
        (5.5, 4.2, 2.5, 1.9, 0.52),
        (8.4, 2.5, 2.2, 1.6, -0.35),
        (6.4, -7.4, 2.7, 1.9, 0.14),
        (0.0, 0.0, 2.6, 2.0, 0.12),
    ]
    _add_flagstone_cluster(objs, stones, m_stone, seed=221)

    # Puffy layered clay bush clusters framing clearing + glowing spore pods nestled inside bushes
    bush_spots = [
        (-6.8, 1.2, 1.25), (-9.2, -1.5, 1.45), (7.6, 5.4, 1.35), (10.5, 0.5, 1.40),
        (-12.5, 8.0, 1.55), (12.0, -8.5, 1.50), (-11.0, -11.5, 1.45), (4.5, 14.5, 1.40),
        (-4.5, 15.0, 1.35), (14.5, 8.5, 1.50), (-15.5, 2.0, 1.45), (0.5, -15.2, 1.50),
    ]
    _add_bush_ring(objs, bush_spots, m_bush, seed=230, base_scale=1.32)

    spore_spots = [(-6.2, 1.8), (8.2, 4.6), (-10.2, -10.8), (11.2, -7.8), (4.0, 13.6), (-8.5, -2.2)]
    for idx, (sx, sy) in enumerate(spore_spots):
        objs.append(
            cl.add_sphere(
                f"GlowSpore_{idx}",
                radius=0.22,
                subdivisions=1,
                location=(sx, sy, 0.45),
                scale=(1.1, 1.1, 0.85),
                material=m_spore_glow,
            )
        )

    # Gnarled dark foreground/perimeter silhouette trees matching reference bottom corners
    tree_spots = [
        (-14.5, -14.5, 1.25, 0.4),
        (14.0, -14.0, 1.20, -0.7),
        (-18.5, 6.0, 1.35, 1.2),
        (18.5, 7.5, 1.30, -1.4),
        (0.0, -19.5, 1.15, 0.2),
    ]
    for idx, (tx, ty, sc, rot) in enumerate(tree_spots):
        objs.append(cl.add_silhouette_dead_tree(f"SilhouetteTree_{idx}", (tx, ty), scale=sc, rot_z=rot, material=m_silhouette))

    _add_perimeter_clay_boulders(objs, 14, 26.5, 1.6, m_stone, seed=250)
    return cl.export_static_asset("env_dark_forest", "environments", objs, blend_category="environments")


def build_env_graveyard():
    cl.reset_scene()
    m_ground = cl.make_textured_material(
        "EnvGrave_ClayGround",
        "graveyard_albedo.png",
        roughness=0.72,
        normal_filename="graveyard_normal.png",
        orm_filename="graveyard_orm.png",
        normal_strength=1.35,
    )
    m_stone = cl.make_textured_material(
        "EnvGrave_ClayStone",
        "clay_stone_albedo.png",
        roughness=0.60,
        normal_filename="clay_stone_normal.png",
        orm_filename="clay_stone_orm.png",
        normal_strength=1.3,
    )
    m_bush = cl.make_textured_material(
        "EnvGrave_ClayBush",
        "clay_night_bush_albedo.png",
        roughness=0.66,
        normal_filename="clay_night_bush_normal.png",
        orm_filename="clay_night_bush_orm.png",
        normal_strength=1.15,
    )
    m_puddle = cl.make_textured_material(
        "ReflectivePuddle_Graveyard",
        "dark_forest_albedo.png",
        roughness=0.04,
        metallic=0.14,
        normal_filename="clay_water_normal.png",
        normal_strength=0.35,
    )
    m_glow = cl.make_material(
        "EnvGrave_SpectralRune",
        (0.22, 0.96, 0.68),
        emission=(0.18, 0.98, 0.65),
        emission_strength=3.0,
        roughness=0.22,
    )
    m_iron = cl.make_textured_material(
        "EnvGrave_Iron",
        "metal_gunmetal.png",
        metallic=0.80,
        roughness=0.38,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground", m_ground, size=66.0, grid=28, uv_tile_repeat=8.0, outer_hill_radius=24.2, hill_height=2.5, seed=303
        ),
        cl.add_cylinder("CenterAltar", 4.6, 0.05, 18, (0.0, 0.0, 0.01), bevel=0.02, material=m_stone, uv_scale=0.5),
        cl.add_glowing_rune_pentagram("AltarRune", (0.0, 0.0), radius=4.2, material=m_glow, z_height=0.024),
        cl.add_reflective_water_patch("GravePuddle_NW", (-8.5, 7.2), (3.2, 2.2), 0.4, m_puddle, z_height=0.015, segments=16),
        cl.add_reflective_water_patch("GravePuddle_SE", (9.2, -6.8), (3.0, 2.0), -0.5, m_puddle, z_height=0.015, segments=16),
    ]

    stones = []
    for i in range(-5, 6):
        if abs(i) <= 1:
            continue
        stones.append((i * 3.3, 0.25 * math.sin(i), 2.1, 1.5, 0.1 * i))
        stones.append((0.25 * math.cos(i), i * 3.3, 1.5, 2.1, -0.1 * i))
    _add_flagstone_cluster(objs, stones, m_stone, seed=315)

    bush_spots = _scatter_ring_bushes(12, 12.5, 21.0, seed=330)
    _add_bush_ring(objs, bush_spots, m_bush, seed=340, base_scale=1.25)
    _add_perimeter_clay_boulders(objs, 14, 26.0, 1.55, m_stone, top_mat=m_iron, seed=350)
    return cl.export_static_asset("env_graveyard", "environments", objs, blend_category="environments")


def build_env_snowy_wilderness():
    cl.reset_scene()
    m_snow = cl.make_textured_material(
        "EnvSnow_ClayGround",
        "snowy_wilderness_albedo.png",
        roughness=0.56,
        normal_filename="snowy_wilderness_normal.png",
        orm_filename="snowy_wilderness_orm.png",
        normal_strength=1.2,
    )
    m_snow_bush = cl.make_textured_material(
        "EnvSnow_ClayDrift",
        "clay_snow_bush_albedo.png",
        roughness=0.54,
        normal_filename="clay_snow_bush_normal.png",
        orm_filename="clay_snow_bush_orm.png",
        normal_strength=1.1,
    )
    m_ice = cl.make_textured_material(
        "ReflectiveIce_Snowy",
        "water_lake.png",
        roughness=0.05,
        metallic=0.14,
        normal_filename="clay_water_normal.png",
        normal_strength=0.45,
    )
    m_stone = cl.make_textured_material(
        "EnvSnow_ClayRock",
        "clay_stone_albedo.png",
        roughness=0.62,
        normal_filename="clay_stone_normal.png",
        orm_filename="clay_stone_orm.png",
        normal_strength=1.25,
    )
    m_plank = cl.make_textured_material(
        "EnvSnow_ClayWood",
        "clay_wood_albedo.png",
        roughness=0.70,
        normal_filename="clay_wood_normal.png",
        orm_filename="clay_wood_orm.png",
        normal_strength=1.1,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground", m_snow, size=70.0, grid=28, uv_tile_repeat=8.0, outer_hill_radius=25.8, hill_height=2.5, seed=404
        ),
        # Glossy mirror-like frozen ice ponds
        cl.add_reflective_water_patch("IceLake_Main", (8.5, -6.5), (8.2, 6.2), 0.3, m_ice, z_height=0.015, segments=22),
        cl.add_reflective_water_patch("IcePatch_NW", (-9.5, 8.0), (4.5, 3.2), -0.4, m_ice, z_height=0.015, segments=18),
        cl.add_box("SnowBridge", (12.0, 2.8, 0.12), (8.2, -6.4, 0.08), rot=(0.0, 0.0, 0.35), bevel=0.04, material=m_plank, uv_scale=0.8),
    ]

    stones = [
        (-4.5, -3.2, 2.2, 1.6, 0.2),
        (-2.0, -1.8, 2.0, 1.5, -0.3),
        (1.0, -3.6, 2.4, 1.7, 0.4),
        (-6.0, 4.2, 2.3, 1.6, -0.15),
    ]
    _add_flagstone_cluster(objs, stones, m_stone, seed=415)

    bush_spots = _scatter_ring_bushes(12, 13.5, 22.5, seed=420)
    _add_bush_ring(objs, bush_spots, m_snow_bush, seed=430, base_scale=1.35)
    _add_perimeter_clay_boulders(objs, 14, 27.6, 1.65, m_stone, top_mat=m_snow_bush, seed=440)
    return cl.export_static_asset("env_snowy_wilderness", "environments", objs, blend_category="environments")


def build_env_desert():
    cl.reset_scene()
    m_sand = cl.make_textured_material(
        "EnvDesert_ClaySand",
        "desert_albedo.png",
        roughness=0.76,
        normal_filename="desert_normal.png",
        orm_filename="desert_orm.png",
        normal_strength=1.25,
    )
    m_sandstone = cl.make_textured_material(
        "EnvDesert_ClayMesa",
        "clay_sandstone_albedo.png",
        roughness=0.72,
        normal_filename="clay_sandstone_normal.png",
        orm_filename="clay_sandstone_orm.png",
        normal_strength=1.3,
    )
    m_wood = cl.make_textured_material(
        "EnvDesert_ClayWood",
        "clay_wood_albedo.png",
        roughness=0.74,
        normal_filename="clay_wood_normal.png",
        orm_filename="clay_wood_orm.png",
        normal_strength=1.1,
    )
    m_oasis = cl.make_textured_material(
        "ReflectiveWater_Oasis",
        "water_lake.png",
        roughness=0.05,
        metallic=0.10,
        normal_filename="clay_water_normal.png",
        normal_strength=0.6,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground", m_sand, size=72.0, grid=28, uv_tile_repeat=8.0, outer_hill_radius=26.5, hill_height=2.8, seed=505
        ),
        cl.add_reflective_water_patch("DesertOasis", (-12.5, 11.0), (5.8, 4.4), 0.5, m_oasis, z_height=0.015, segments=20),
    ]

    stones = []
    for i in range(-5, 6):
        stones.append((i * 3.8, 1.5 * math.sin(i * 0.7), 2.5, 1.8, 0.25 * i))
    _add_flagstone_cluster(objs, stones, m_sandstone, seed=520)

    _add_fence_ring(objs, 12, 24.8, m_wood)
    _add_perimeter_clay_boulders(objs, 14, 28.0, 1.75, m_sandstone, top_mat=m_sand, seed=530)
    return cl.export_static_asset("env_desert", "environments", objs, blend_category="environments")


def build_env_abandoned_village():
    cl.reset_scene()
    m_earth = cl.make_textured_material(
        "EnvVillage_ClayGround",
        "abandoned_village_albedo.png",
        roughness=0.72,
        normal_filename="abandoned_village_normal.png",
        orm_filename="abandoned_village_orm.png",
        normal_strength=1.35,
    )
    m_stone = cl.make_textured_material(
        "EnvVillage_ClayStone",
        "clay_stone_albedo.png",
        roughness=0.62,
        normal_filename="clay_stone_normal.png",
        orm_filename="clay_stone_orm.png",
        normal_strength=1.25,
    )
    m_bush = cl.make_textured_material(
        "EnvVillage_ClayBush",
        "clay_bush_albedo.png",
        roughness=0.68,
        normal_filename="clay_bush_normal.png",
        orm_filename="clay_bush_orm.png",
        normal_strength=1.15,
    )
    m_wood = cl.make_textured_material(
        "EnvVillage_ClayWood",
        "clay_wood_albedo.png",
        roughness=0.70,
        normal_filename="clay_wood_normal.png",
        orm_filename="clay_wood_orm.png",
        normal_strength=1.1,
    )
    m_puddle = cl.make_textured_material(
        "ReflectivePuddle_Village",
        "dark_forest_albedo.png",
        roughness=0.04,
        metallic=0.14,
        normal_filename="clay_water_normal.png",
        normal_strength=0.35,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground", m_earth, size=68.0, grid=28, uv_tile_repeat=8.0, outer_hill_radius=24.8, hill_height=2.3, seed=606
        ),
        cl.add_reflective_water_patch("VillagePuddle_1", (4.5, 4.2), (3.0, 2.1), 0.3, m_puddle, z_height=0.015, segments=16),
        cl.add_reflective_water_patch("VillagePuddle_2", (-6.2, -4.8), (2.8, 1.9), -0.6, m_puddle, z_height=0.015, segments=16),
    ]

    # Town square flagstones + radial roads
    stones = []
    for gx in range(-2, 3):
        for gy in range(-2, 3):
            stones.append((gx * 3.1, gy * 3.1, 2.4, 2.2, 0.08 * ((gx + gy) % 3 - 1)))
    for i in (3, 4, 5, -3, -4, -5):
        stones.append((i * 3.4, 0.0, 2.4, 1.9, 0.1 * i))
        stones.append((0.0, i * 3.4, 1.9, 2.4, -0.1 * i))
    _add_flagstone_cluster(objs, stones, m_stone, seed=615)

    bush_spots = _scatter_ring_bushes(10, 14.0, 21.5, seed=625)
    _add_bush_ring(objs, bush_spots, m_bush, seed=635, base_scale=1.2)
    _add_fence_ring(objs, 14, 24.8, m_wood)
    _add_perimeter_clay_boulders(objs, 14, 26.8, 1.5, m_stone, seed=645)
    return cl.export_static_asset("env_abandoned_village", "environments", objs, blend_category="environments")


def build_env_boss_arena():
    cl.reset_scene()
    m_basalt = cl.make_textured_material(
        "EnvBoss_ClayObsidian",
        "boss_arena_albedo.png",
        roughness=0.58,
        normal_filename="boss_arena_normal.png",
        orm_filename="boss_arena_orm.png",
        normal_strength=1.45,
    )
    m_stone = cl.make_textured_material(
        "EnvBoss_ClayStone",
        "clay_stone_albedo.png",
        roughness=0.55,
        normal_filename="clay_stone_normal.png",
        orm_filename="clay_stone_orm.png",
        normal_strength=1.35,
    )
    m_lava = cl.make_material(
        "EnvBoss_Magma",
        (1.0, 0.36, 0.06),
        emission=(1.0, 0.30, 0.04),
        emission_strength=3.4,
        roughness=0.20,
    )
    m_obsidian_mirror = cl.make_textured_material(
        "ReflectivePuddle_BossMirror",
        "boss_arena_albedo.png",
        roughness=0.05,
        metallic=0.22,
        normal_filename="clay_water_normal.png",
        normal_strength=0.35,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground", m_basalt, size=64.0, grid=28, uv_tile_repeat=8.0, outer_hill_radius=23.2, hill_height=3.0, seed=707
        ),
        cl.add_glowing_rune_pentagram("BossArenaPentagram", (0.0, 0.0), radius=10.5, material=m_lava, z_height=0.022),
        cl.add_reflective_water_patch("ObsidianMirror_N", (0.0, 6.2), (3.8, 2.4), 0.0, m_obsidian_mirror, z_height=0.015, segments=18),
        cl.add_reflective_water_patch("ObsidianMirror_S", (0.0, -6.2), (3.8, 2.4), 0.0, m_obsidian_mirror, z_height=0.015, segments=18),
    ]

    stones = []
    for i in range(12):
        ang = i * (math.tau / 12.0)
        stones.append((13.5 * math.cos(ang), 13.5 * math.sin(ang), 2.8, 2.0, ang))
    _add_flagstone_cluster(objs, stones, m_stone, seed=715)

    _add_perimeter_clay_boulders(objs, 12, 24.8, 1.9, m_stone, top_mat=m_lava, seed=725)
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
    for r in results:
        print(f"Built {r['id']}: {r['poly_count']} tris -> {r['lod0']}")
    print(f"Built {len(results)} clay diorama biome arenas.")
