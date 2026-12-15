"""Build 7 sculpted 3D 'oyun hamuru' (play-doh clay diorama) biome arenas for Minigore 2: Zombies Remastered."""

import math
import os
import random
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


# Synchronized with crates/engine_scene/src/scene_loader.rs (`arena_half_extents`)
BIOME_HALF_EXTENTS = {
    "forest": 28.0,
    "graveyard": 27.0,
    "snow": 29.0,
    "desert": 30.0,
    "village": 28.0,
    "dark_forest": 28.0,
    "boss": 26.0,
}


def _make_fence_material(prefix):
    return cl.make_textured_material(
        f"{prefix}_ClayFenceWood",
        "clay_fence_wood_albedo.png",
        roughness=0.68,
        normal_filename="clay_wood_normal.png",
        orm_filename="clay_wood_orm.png",
        normal_strength=1.05,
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
                subdivisions=2,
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


def _scatter_ring_bushes(count, min_r, max_r, seed, skip_lake=False):
    rng = random.Random(seed)
    spots = []
    for i in range(count):
        ang = i * (math.tau / count) + rng.uniform(-0.16, 0.16)
        r = rng.uniform(min_r, max_r)
        bx = r * math.cos(ang)
        by = r * math.sin(ang)
        if skip_lake and bx > 7.5 and by > 7.5:
            continue
        spots.append((bx, by, rng.uniform(0.85, 1.35)))
    return spots


def _add_outer_world_scenery(
    objs,
    half,
    ground_size,
    hill_height,
    ground_seed,
    seed,
    mat_boulder,
    mat_bush=None,
    mat_foliage=None,
    mat_trunk=None,
    mat_dead_tree=None,
    mat_boulder_cap=None,
    mat_glow_accent=None,
    tree_count=48,
    bush_count=42,
    boulder_count=28,
    dead_trees=False,
):
    """Populate dense 360-degree continuing clay diorama scenery far beyond the fence perimeter."""
    rng = random.Random(seed)

    def _outer_point(min_margin, max_margin, index=None, total=None):
        # Use structured angular/side coverage + jitter so no side of the fence looks sparse
        for attempt in range(20):
            if index is not None and total and attempt == 0:
                side = index % 4
                frac = ((index // 4) + rng.uniform(0.15, 0.85)) / max(1.0, total / 4.0)
                margin = rng.uniform(min_margin, max_margin)
                span = half + margin * 0.7
                along = -span + frac * (2.0 * span)
            else:
                side = rng.randrange(4)
                margin = rng.uniform(min_margin, max_margin)
                span = half + max_margin * 0.92
                along = rng.uniform(-span, span)
            if side == 0:
                x, y = along, half + margin
            elif side == 1:
                x, y = along, -(half + margin)
            elif side == 2:
                x, y = half + margin, along
            else:
                x, y = -(half + margin), along
            if max(abs(x), abs(y)) >= half + min_margin:
                return x, y
        return half + min_margin + 2.0, 0.0

    def _ground_z(x, y):
        return cl.sample_outer_ground_height(
            x, y, half, half, size=ground_size, hill_height=hill_height, seed=ground_seed
        )

    # 1. Outer boulders / rocky outcrops beyond fence
    for i in range(boulder_count):
        bx, by = _outer_point(3.2, 26.0, i, boulder_count)
        bz = _ground_z(bx, by) - 0.18
        sc = rng.uniform(1.30, 2.25)
        objs.extend(
            cl.add_clay_boulder_cluster(
                f"OuterBoulder_{i}",
                (bx, by),
                scale=sc,
                rot_z=rng.uniform(0.0, math.tau),
                material=mat_boulder,
                cap_material=mat_boulder_cap,
                seed=seed + 100 + i * 17,
                z_base=bz,
                subdivisions=1,
            )
        )

    # 2. Outer puffy clay bushes framing exterior of fence and rolling hills
    if mat_bush is not None:
        for i in range(bush_count):
            near_ring = i < (bush_count * 2) // 3
            min_m = 2.4 if near_ring else 10.0
            max_m = 13.5 if near_ring else 28.0
            bx, by = _outer_point(min_m, max_m, i, bush_count)
            bz = _ground_z(bx, by) - 0.14
            sc = rng.uniform(1.30, 2.05)
            objs.append(
                cl.add_clay_bush_cluster(
                    f"OuterBush_{i}",
                    (bx, by),
                    scale=sc,
                    material=mat_bush,
                    seed=seed + 300 + i * 29,
                    z_base=bz,
                    subdivisions=1,
                )
            )

    # 3. Outer trees (clay pine trees or twisted dark silhouette dead trees)
    if tree_count > 0:
        for i in range(tree_count):
            near_ring = i < (tree_count * 2) // 3
            min_m = 3.8 if near_ring else 13.0
            max_m = 16.5 if near_ring else 36.0
            tx, ty = _outer_point(min_m, max_m, i, tree_count)
            tz = _ground_z(tx, ty) - 0.18
            sc = rng.uniform(1.15, 1.80)
            rot = rng.uniform(0.0, math.tau)
            if dead_trees and mat_dead_tree is not None:
                objs.append(
                    cl.add_silhouette_dead_tree(
                        f"OuterDeadTree_{i}",
                        (tx, ty),
                        scale=sc,
                        rot_z=rot,
                        material=mat_dead_tree,
                        z_base=tz,
                    )
                )
            elif mat_foliage is not None:
                objs.extend(
                    cl.add_outer_clay_pine_tree(
                        f"OuterPine_{i}",
                        (tx, ty),
                        z_base=tz,
                        scale=sc,
                        rot_z=rot,
                        mat_foliage=mat_foliage,
                        mat_trunk=mat_trunk,
                        seed=seed + 500 + i * 13,
                    )
                )

    # 4. Optional glowing outer accents (e.g. Dark Forest spores / Boss embers beyond fence)
    if mat_glow_accent is not None:
        for i in range(14):
            gx, gy = _outer_point(3.5, 22.0, i, 14)
            gz = _ground_z(gx, gy) + rng.uniform(0.28, 0.55)
            objs.append(
                cl.add_sphere(
                    f"OuterGlowAccent_{i}",
                    radius=rng.uniform(0.22, 0.34),
                    subdivisions=1,
                    location=(gx, gy, gz),
                    scale=(1.1, 1.1, 0.85),
                    material=mat_glow_accent,
                )
            )


def build_env_forest():
    cl.reset_scene()
    half = BIOME_HALF_EXTENTS["forest"]
    ground_size = 160.0
    hill_height = 2.8
    ground_seed = 101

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
    m_fence = _make_fence_material("EnvForest")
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
            "Ground",
            m_ground,
            size=ground_size,
            grid=44,
            uv_tile_repeat=20.0,
            hill_height=hill_height,
            seed=ground_seed,
            flat_half_x=half,
            flat_half_y=half,
        ),
        # Glossy turquoise lake inside NE corner + puddles + wooden pier dock
        cl.add_reflective_water_patch("LakeWater", (16.5, 16.5), (9.0, 7.8), 0.45, m_water, z_height=0.015, segments=22),
        cl.add_reflective_water_patch("Puddle_W", (-9.5, -5.5), (2.9, 2.0), -0.4, m_water, z_height=0.013, segments=16),
        cl.add_reflective_water_patch("Puddle_S", (5.5, -13.0), (2.4, 1.7), 0.7, m_water, z_height=0.013, segments=16),
        cl.add_box("PierDeck", (2.8, 6.2, 0.14), (11.2, 11.8, 0.11), rot=(0.0, 0.0, -0.785), bevel=0.04, material=m_plank, uv_scale=0.8),
        cl.add_box("PierPilingL", (0.28, 0.28, 0.58), (12.8, 14.0, 0.16), bevel=0.04, material=m_plank, uv_scale=1.1),
        cl.add_box("PierPilingR", (0.28, 0.28, 0.58), (14.0, 12.8, 0.16), bevel=0.04, material=m_plank, uv_scale=1.1),
        # Continuous Minigore 2 tapered wooden perimeter fence flush around playable bounds
        cl.add_minigore_fence_perimeter("FencePerimeter", half, half, m_fence, panel_len=3.45, post_height=1.24, seed=111),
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

    bush_spots = _scatter_ring_bushes(12, 12.5, 22.0, seed=120, skip_lake=True)
    _add_bush_ring(objs, bush_spots, m_bush, seed=130, base_scale=1.3)

    _add_outer_world_scenery(
        objs,
        half=half,
        ground_size=ground_size,
        hill_height=hill_height,
        ground_seed=ground_seed,
        seed=140,
        mat_boulder=m_stone,
        mat_bush=m_bush,
        mat_foliage=m_bush,
        mat_trunk=m_plank,
        tree_count=48,
        bush_count=40,
        boulder_count=26,
    )
    return cl.export_static_asset("env_forest", "environments", objs, blend_category="environments")


def build_env_dark_forest():
    """Signature 'oyun hamuru' twilight diorama with perimeter fence and continuing misty woods."""
    cl.reset_scene()
    half = BIOME_HALF_EXTENTS["dark_forest"]
    ground_size = 160.0
    hill_height = 3.2
    ground_seed = 202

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
    m_fence = _make_fence_material("EnvDark")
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
            "Ground",
            m_ground,
            size=ground_size,
            grid=44,
            uv_tile_repeat=20.0,
            hill_height=hill_height,
            seed=ground_seed,
            flat_half_x=half,
            flat_half_y=half,
        ),
        cl.add_glowing_rune_pentagram("RitualPentagram", (0.0, 9.5), radius=7.2, material=m_pentagram, z_height=0.022),
        cl.add_reflective_water_patch("RainPuddle_Center", (-3.8, -1.8), (3.4, 2.2), 0.35, m_puddle, z_height=0.015, segments=18),
        cl.add_reflective_water_patch("RainPuddle_East", (8.2, -3.5), (3.1, 2.4), -0.55, m_puddle, z_height=0.015, segments=18),
        cl.add_reflective_water_patch("RainPuddle_North", (-7.5, 8.2), (2.8, 1.9), 0.80, m_puddle, z_height=0.015, segments=16),
        cl.add_reflective_water_patch("RainPuddle_South", (1.5, -10.2), (3.6, 2.1), -0.20, m_puddle, z_height=0.015, segments=16),
        cl.add_minigore_fence_perimeter("FencePerimeter", half, half, m_fence, panel_len=3.45, post_height=1.24, seed=212),
    ]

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

    bush_spots = [
        (-6.8, 1.2, 1.25), (-9.2, -1.5, 1.45), (7.6, 5.4, 1.35), (10.5, 0.5, 1.40),
        (-12.5, 8.0, 1.55), (12.0, -8.5, 1.50), (-11.0, -11.5, 1.45), (4.5, 14.5, 1.40),
        (-4.5, 15.0, 1.35), (14.5, 8.5, 1.50), (-15.5, 2.0, 1.45), (0.5, -15.2, 1.50),
    ]
    _add_bush_ring(objs, bush_spots, m_bush, seed=230, base_scale=1.3)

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

    tree_spots = [
        (-14.5, -14.5, 1.25, 0.4),
        (14.0, -14.0, 1.20, -0.7),
        (-18.5, 6.0, 1.35, 1.2),
        (18.5, 7.5, 1.30, -1.4),
        (0.0, -19.5, 1.15, 0.2),
    ]
    for idx, (tx, ty, sc, rot) in enumerate(tree_spots):
        objs.append(cl.add_silhouette_dead_tree(f"SilhouetteTree_{idx}", (tx, ty), scale=sc, rot_z=rot, material=m_silhouette))

    _add_outer_world_scenery(
        objs,
        half=half,
        ground_size=ground_size,
        hill_height=hill_height,
        ground_seed=ground_seed,
        seed=250,
        mat_boulder=m_stone,
        mat_bush=m_bush,
        mat_dead_tree=m_silhouette,
        mat_glow_accent=m_spore_glow,
        tree_count=44,
        bush_count=40,
        boulder_count=26,
        dead_trees=True,
    )
    return cl.export_static_asset("env_dark_forest", "environments", objs, blend_category="environments")


def build_env_graveyard():
    cl.reset_scene()
    half = BIOME_HALF_EXTENTS["graveyard"]
    ground_size = 160.0
    hill_height = 2.9
    ground_seed = 303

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
    m_fence = _make_fence_material("EnvGrave")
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
    m_silhouette = cl.make_material(
        "EnvGrave_DeadTree",
        (0.05, 0.06, 0.08),
        roughness=0.86,
    )
    m_iron = cl.make_textured_material(
        "EnvGrave_Iron",
        "metal_gunmetal.png",
        metallic=0.80,
        roughness=0.38,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground",
            m_ground,
            size=ground_size,
            grid=44,
            uv_tile_repeat=20.0,
            hill_height=hill_height,
            seed=ground_seed,
            flat_half_x=half,
            flat_half_y=half,
        ),
        cl.add_cylinder("CenterAltar", 4.6, 0.05, 18, (0.0, 0.0, 0.01), bevel=0.02, material=m_stone, uv_scale=0.5),
        cl.add_glowing_rune_pentagram("AltarRune", (0.0, 0.0), radius=4.2, material=m_glow, z_height=0.024),
        cl.add_reflective_water_patch("GravePuddle_NW", (-8.5, 7.2), (3.2, 2.2), 0.4, m_puddle, z_height=0.015, segments=16),
        cl.add_reflective_water_patch("GravePuddle_SE", (9.2, -6.8), (3.0, 2.0), -0.5, m_puddle, z_height=0.015, segments=16),
        cl.add_minigore_fence_perimeter("FencePerimeter", half, half, m_fence, panel_len=3.45, post_height=1.22, seed=313),
    ]

    stones = []
    for i in range(-5, 6):
        if abs(i) <= 1:
            continue
        stones.append((i * 3.3, 0.25 * math.sin(i), 2.1, 1.5, 0.1 * i))
        stones.append((0.25 * math.cos(i), i * 3.3, 1.5, 2.1, -0.1 * i))
    _add_flagstone_cluster(objs, stones, m_stone, seed=315)

    bush_spots = _scatter_ring_bushes(12, 12.5, 21.5, seed=330)
    _add_bush_ring(objs, bush_spots, m_bush, seed=340, base_scale=1.22)

    _add_outer_world_scenery(
        objs,
        half=half,
        ground_size=ground_size,
        hill_height=hill_height,
        ground_seed=ground_seed,
        seed=350,
        mat_boulder=m_stone,
        mat_bush=m_bush,
        mat_dead_tree=m_silhouette,
        mat_boulder_cap=m_iron,
        tree_count=38,
        bush_count=36,
        boulder_count=26,
        dead_trees=True,
    )
    return cl.export_static_asset("env_graveyard", "environments", objs, blend_category="environments")


def build_env_snowy_wilderness():
    cl.reset_scene()
    half = BIOME_HALF_EXTENTS["snow"]
    ground_size = 160.0
    hill_height = 3.0
    ground_seed = 404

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
    m_pine = cl.make_textured_material(
        "EnvSnow_ClayPine",
        "clay_bush_albedo.png",
        roughness=0.66,
        normal_filename="clay_bush_normal.png",
        orm_filename="clay_bush_orm.png",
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
    m_fence = _make_fence_material("EnvSnow")

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground",
            m_snow,
            size=ground_size,
            grid=44,
            uv_tile_repeat=20.0,
            hill_height=hill_height,
            seed=ground_seed,
            flat_half_x=half,
            flat_half_y=half,
        ),
        cl.add_reflective_water_patch("IceLake_Main", (8.5, -6.5), (8.2, 6.2), 0.3, m_ice, z_height=0.015, segments=22),
        cl.add_reflective_water_patch("IcePatch_NW", (-9.5, 8.0), (4.5, 3.2), -0.4, m_ice, z_height=0.015, segments=18),
        cl.add_box("SnowBridge", (12.0, 2.8, 0.12), (8.2, -6.4, 0.08), rot=(0.0, 0.0, 0.35), bevel=0.04, material=m_plank, uv_scale=0.8),
        cl.add_minigore_fence_perimeter("FencePerimeter", half, half, m_fence, panel_len=3.55, post_height=1.24, seed=414),
    ]

    stones = [
        (-4.5, -3.2, 2.2, 1.6, 0.2),
        (-2.0, -1.8, 2.0, 1.5, -0.3),
        (1.0, -3.6, 2.4, 1.7, 0.4),
        (-6.0, 4.2, 2.3, 1.6, -0.15),
    ]
    _add_flagstone_cluster(objs, stones, m_stone, seed=415)

    bush_spots = _scatter_ring_bushes(12, 13.5, 23.0, seed=420)
    _add_bush_ring(objs, bush_spots, m_snow_bush, seed=430, base_scale=1.32)

    _add_outer_world_scenery(
        objs,
        half=half,
        ground_size=ground_size,
        hill_height=hill_height,
        ground_seed=ground_seed,
        seed=440,
        mat_boulder=m_stone,
        mat_bush=m_snow_bush,
        mat_foliage=m_pine,
        mat_trunk=m_plank,
        mat_boulder_cap=m_snow_bush,
        tree_count=44,
        bush_count=38,
        boulder_count=26,
    )
    return cl.export_static_asset("env_snowy_wilderness", "environments", objs, blend_category="environments")


def build_env_desert():
    cl.reset_scene()
    half = BIOME_HALF_EXTENTS["desert"]
    ground_size = 160.0
    hill_height = 3.4
    ground_seed = 505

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
    m_fence = _make_fence_material("EnvDesert")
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
            "Ground",
            m_sand,
            size=ground_size,
            grid=44,
            uv_tile_repeat=20.0,
            hill_height=hill_height,
            seed=ground_seed,
            flat_half_x=half,
            flat_half_y=half,
        ),
        cl.add_reflective_water_patch("DesertOasis", (-12.5, 11.0), (5.8, 4.4), 0.5, m_oasis, z_height=0.015, segments=20),
        cl.add_minigore_fence_perimeter("FencePerimeter", half, half, m_fence, panel_len=3.6, post_height=1.22, seed=515),
    ]

    stones = []
    for i in range(-5, 6):
        stones.append((i * 3.8, 1.5 * math.sin(i * 0.7), 2.5, 1.8, 0.25 * i))
    _add_flagstone_cluster(objs, stones, m_sandstone, seed=520)

    _add_outer_world_scenery(
        objs,
        half=half,
        ground_size=ground_size,
        hill_height=hill_height,
        ground_seed=ground_seed,
        seed=530,
        mat_boulder=m_sandstone,
        mat_bush=m_sandstone,
        mat_boulder_cap=m_sand,
        tree_count=0,
        bush_count=22,
        boulder_count=28,
    )
    return cl.export_static_asset("env_desert", "environments", objs, blend_category="environments")


def build_env_abandoned_village():
    cl.reset_scene()
    half = BIOME_HALF_EXTENTS["village"]
    ground_size = 160.0
    hill_height = 2.9
    ground_seed = 606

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
    m_fence = _make_fence_material("EnvVillage")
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
            "Ground",
            m_earth,
            size=ground_size,
            grid=44,
            uv_tile_repeat=20.0,
            hill_height=hill_height,
            seed=ground_seed,
            flat_half_x=half,
            flat_half_y=half,
        ),
        cl.add_reflective_water_patch("VillagePuddle_1", (4.5, 4.2), (3.0, 2.1), 0.3, m_puddle, z_height=0.015, segments=16),
        cl.add_reflective_water_patch("VillagePuddle_2", (-6.2, -4.8), (2.8, 1.9), -0.6, m_puddle, z_height=0.015, segments=16),
        cl.add_minigore_fence_perimeter("FencePerimeter", half, half, m_fence, panel_len=3.45, post_height=1.24, seed=616),
    ]

    stones = []
    for gx in range(-2, 3):
        for gy in range(-2, 3):
            stones.append((gx * 3.1, gy * 3.1, 2.4, 2.2, 0.08 * ((gx + gy) % 3 - 1)))
    for i in (3, 4, 5, -3, -4, -5):
        stones.append((i * 3.4, 0.0, 2.4, 1.9, 0.1 * i))
        stones.append((0.0, i * 3.4, 1.9, 2.4, -0.1 * i))
    _add_flagstone_cluster(objs, stones, m_stone, seed=615)

    bush_spots = _scatter_ring_bushes(10, 14.0, 22.0, seed=625)
    _add_bush_ring(objs, bush_spots, m_bush, seed=635, base_scale=1.2)

    _add_outer_world_scenery(
        objs,
        half=half,
        ground_size=ground_size,
        hill_height=hill_height,
        ground_seed=ground_seed,
        seed=645,
        mat_boulder=m_stone,
        mat_bush=m_bush,
        mat_foliage=m_bush,
        mat_trunk=m_wood,
        tree_count=40,
        bush_count=36,
        boulder_count=24,
    )
    return cl.export_static_asset("env_abandoned_village", "environments", objs, blend_category="environments")


def build_env_boss_arena():
    cl.reset_scene()
    half = BIOME_HALF_EXTENTS["boss"]
    ground_size = 160.0
    hill_height = 3.6
    ground_seed = 707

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
    m_fence = _make_fence_material("EnvBoss")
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
    m_charred_tree = cl.make_material(
        "EnvBoss_CharredTree",
        (0.08, 0.05, 0.05),
        roughness=0.88,
    )

    objs = [
        cl.build_sculpted_arena_ground(
            "Ground",
            m_basalt,
            size=ground_size,
            grid=44,
            uv_tile_repeat=20.0,
            hill_height=hill_height,
            seed=ground_seed,
            flat_half_x=half,
            flat_half_y=half,
        ),
        cl.add_glowing_rune_pentagram("BossArenaPentagram", (0.0, 0.0), radius=10.5, material=m_lava, z_height=0.022),
        cl.add_reflective_water_patch("ObsidianMirror_N", (0.0, 6.2), (3.8, 2.4), 0.0, m_obsidian_mirror, z_height=0.015, segments=18),
        cl.add_reflective_water_patch("ObsidianMirror_S", (0.0, -6.2), (3.8, 2.4), 0.0, m_obsidian_mirror, z_height=0.015, segments=18),
        cl.add_minigore_fence_perimeter("FencePerimeter", half, half, m_fence, panel_len=3.4, post_height=1.22, seed=717),
    ]

    stones = []
    for i in range(12):
        ang = i * (math.tau / 12.0)
        stones.append((13.5 * math.cos(ang), 13.5 * math.sin(ang), 2.8, 2.0, ang))
    _add_flagstone_cluster(objs, stones, m_stone, seed=715)

    _add_outer_world_scenery(
        objs,
        half=half,
        ground_size=ground_size,
        hill_height=hill_height,
        ground_seed=ground_seed,
        seed=725,
        mat_boulder=m_stone,
        mat_boulder_cap=m_lava,
        mat_dead_tree=m_charred_tree,
        mat_glow_accent=m_lava,
        tree_count=18,
        bush_count=0,
        boulder_count=26,
        dead_trees=True,
    )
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
