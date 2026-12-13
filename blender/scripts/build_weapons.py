"""Build 6 original weapons and 5 loot pickups for Minigore 2: Zombies Remastered."""

import math
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl

WS = 1.35  # Bold readable Minigore 2 twin-stick weapon scale


def _s(v):
    if isinstance(v, tuple):
        return tuple(x * WS for x in v)
    return v * WS


def _mats():
    return {
        "steel": cl.make_textured_material("Wep_Steel", "metal_gunmetal.png", roughness=0.30, metallic=0.82),
        "dark": cl.make_material("Wep_DarkMetal", (0.14, 0.15, 0.18), metallic=0.78, roughness=0.38),
        "wood": cl.make_textured_material("Wep_Wood", "wood_stock.png", roughness=0.62),
        "plank": cl.make_textured_material("Wep_Plank", "wood_plank.png", roughness=0.64),
        "grip": cl.make_material("Wep_Grip", (0.11, 0.10, 0.10), roughness=0.76),
        "brass": cl.make_material("Wep_Brass", (0.92, 0.72, 0.22), metallic=0.90, roughness=0.22),
        "red": cl.make_material("Wep_Red", (0.86, 0.14, 0.12), roughness=0.42),
        "olive": cl.make_textured_material("Wep_Olive", "cloth_tunic_emerald.png", roughness=0.58),
        "sight": cl.make_material("Wep_GlowSight", (0.25, 0.96, 1.0), emission=(0.25, 0.96, 1.0), emission_strength=2.6, roughness=0.15),
        "muzzle": cl.make_material("Wep_GlowMuzzle", (1.0, 0.56, 0.12), emission=(1.0, 0.52, 0.10), emission_strength=2.4, roughness=0.2),
        "gold": cl.make_material("Loot_Gold", (1.0, 0.80, 0.14), metallic=0.92, roughness=0.20, emission=(0.55, 0.38, 0.02), emission_strength=0.8),
        "white": cl.make_material("Loot_White", (0.95, 0.96, 0.97), roughness=0.38),
        "clover": cl.make_material("Loot_Clover", (0.18, 0.96, 0.30), emission=(0.18, 1.0, 0.28), emission_strength=2.4, roughness=0.22),
    }


def build_weapon_pistol():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Grip", _s((0.065, 0.115, 0.175)), _s((0.0, 0.04, -0.05)), rot=(0.25, 0.0, 0.0), bevel=_s(0.012), material=m["wood"], uv_scale=3.2),
        cl.add_box("Frame", _s((0.075, 0.31, 0.075)), _s((0.0, -0.08, 0.04)), bevel=_s(0.01), material=m["dark"]),
        cl.add_box("Slide", _s((0.080, 0.33, 0.070)), _s((0.0, -0.09, 0.095)), bevel=_s(0.012), material=m["steel"], uv_scale=3.0),
        cl.add_cylinder("Barrel", _s(0.024), _s(0.09), 10, _s((0.0, -0.27, 0.09)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.004), material=m["steel"], uv_scale=3.0),
        cl.add_box("SightGlow", _s((0.028, 0.03, 0.026)), _s((0.0, -0.22, 0.135)), bevel=_s(0.004), material=m["sight"]),
        cl.add_box("TriggerGuard", _s((0.032, 0.08, 0.05)), _s((0.0, -0.04, 0.0)), bevel=_s(0.005), material=m["dark"]),
    ]
    return cl.export_static_asset("weapon_pistol", "weapons", objs)


def build_weapon_shotgun():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Stock", _s((0.075, 0.31, 0.115)), _s((0.0, 0.16, 0.01)), rot=(-0.18, 0.0, 0.0), bevel=_s(0.015), material=m["wood"], uv_scale=2.8),
        cl.add_box("Receiver", _s((0.090, 0.25, 0.105)), _s((0.0, -0.06, 0.05)), bevel=_s(0.012), material=m["steel"], uv_scale=2.8),
        cl.add_cylinder("Barrel", _s(0.028), _s(0.56), 12, _s((0.0, -0.44, 0.08)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.005), material=m["steel"], uv_scale=2.8),
        cl.add_cylinder("TubeMag", _s(0.024), _s(0.46), 10, _s((0.0, -0.39, 0.03)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.004), material=m["dark"]),
        cl.add_box("Pump", _s((0.082, 0.19, 0.072)), _s((0.0, -0.32, 0.025)), bevel=_s(0.012), material=m["wood"], uv_scale=3.0),
        cl.add_box("FrontSight", _s((0.024, 0.035, 0.028)), _s((0.0, -0.68, 0.11)), bevel=_s(0.004), material=m["muzzle"]),
    ]
    return cl.export_static_asset("weapon_shotgun", "weapons", objs)


def build_weapon_assault_rifle():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Stock", _s((0.070, 0.25, 0.115)), _s((0.0, 0.16, 0.03)), bevel=_s(0.012), material=m["wood"], uv_scale=2.8),
        cl.add_box("Grip", _s((0.058, 0.09, 0.145)), _s((0.0, 0.02, -0.05)), rot=(0.25, 0.0, 0.0), bevel=_s(0.01), material=m["grip"]),
        cl.add_box("Receiver", _s((0.085, 0.35, 0.115)), _s((0.0, -0.08, 0.05)), bevel=_s(0.012), material=m["steel"], uv_scale=2.8),
        cl.add_box("Handguard", _s((0.090, 0.26, 0.095)), _s((0.0, -0.36, 0.055)), bevel=_s(0.012), material=m["olive"], uv_scale=2.8),
        cl.add_cylinder("Barrel", _s(0.022), _s(0.28), 10, _s((0.0, -0.58, 0.06)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.004), material=m["steel"], uv_scale=2.8),
        cl.add_box("Magazine", _s((0.054, 0.095, 0.21)), _s((0.0, -0.14, -0.08)), rot=(-0.2, 0.0, 0.0), bevel=_s(0.01), material=m["steel"], uv_scale=3.0),
        cl.add_box("Sight", _s((0.055, 0.15, 0.055)), _s((0.0, -0.08, 0.13)), bevel=_s(0.008), material=m["dark"]),
        cl.add_box("SightLens", _s((0.034, 0.02, 0.034)), _s((0.0, -0.15, 0.13)), bevel=_s(0.004), material=m["sight"]),
    ]
    return cl.export_static_asset("weapon_assault_rifle", "weapons", objs)


def build_weapon_minigun():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Body", _s((0.21, 0.39, 0.23)), _s((0.0, -0.05, 0.06)), bevel=_s(0.03), material=m["steel"], uv_scale=2.4),
        cl.add_cylinder("DrumMag", _s(0.135), _s(0.21), 14, _s((0.0, -0.06, -0.12)), rot=(0.0, 1.5708, 0.0), bevel=_s(0.015), material=m["olive"], uv_scale=2.4),
        cl.add_box("TopHandle", _s((0.15, 0.19, 0.055)), _s((0.0, 0.02, 0.21)), bevel=_s(0.01), material=m["grip"]),
        cl.add_box("RearHandle", _s((0.17, 0.075, 0.13)), _s((0.0, 0.18, 0.06)), bevel=_s(0.01), material=m["grip"]),
        cl.add_cylinder("Clamp1", _s(0.098), _s(0.045), 14, _s((0.0, -0.40, 0.06)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.008), material=m["brass"]),
        cl.add_cylinder("Clamp2", _s(0.098), _s(0.045), 14, _s((0.0, -0.68, 0.06)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.008), material=m["brass"]),
        cl.add_cylinder("MuzzleGlowRing", _s(0.078), _s(0.025), 14, _s((0.0, -0.78, 0.06)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.004), material=m["muzzle"]),
    ]
    for i in range(6):
        ang = i * (2.0 * math.pi / 6.0)
        bx = 0.062 * math.cos(ang)
        bz = 0.06 + 0.062 * math.sin(ang)
        objs.append(
            cl.add_cylinder(f"Barrel_{i}", _s(0.019), _s(0.58), 8, _s((bx, -0.50, bz)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.003), material=m["steel"], uv_scale=2.8)
        )
    return cl.export_static_asset("weapon_minigun", "weapons", objs)


def build_weapon_grenade_launcher():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Stock", _s((0.075, 0.25, 0.115)), _s((0.0, 0.16, 0.01)), bevel=_s(0.015), material=m["wood"], uv_scale=2.8),
        cl.add_box("Grip", _s((0.058, 0.085, 0.145)), _s((0.0, 0.02, -0.05)), rot=(0.25, 0.0, 0.0), bevel=_s(0.01), material=m["grip"]),
        cl.add_cylinder("Drum", _s(0.105), _s(0.19), 12, _s((0.0, -0.10, 0.06)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.015), material=m["olive"], uv_scale=2.6),
        cl.add_cylinder("Barrel", _s(0.058), _s(0.37), 12, _s((0.0, -0.36, 0.08)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.008), material=m["steel"], uv_scale=2.8),
        cl.add_cylinder("MuzzleRing", _s(0.068), _s(0.055), 12, _s((0.0, -0.52, 0.08)), rot=(1.5708, 0.0, 0.0), bevel=_s(0.006), material=m["brass"]),
        cl.add_box("SightGlow", _s((0.032, 0.04, 0.032)), _s((0.0, -0.28, 0.15)), bevel=_s(0.005), material=m["muzzle"]),
    ]
    return cl.export_static_asset("weapon_grenade_launcher", "weapons", objs)


def build_weapon_chainsaw():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("MotorBody", _s((0.21, 0.33, 0.21)), _s((0.0, 0.0, 0.06)), bevel=_s(0.03), material=m["red"]),
        cl.add_box("TopHandle", _s((0.17, 0.17, 0.048)), _s((0.0, -0.02, 0.20)), bevel=_s(0.01), material=m["steel"], uv_scale=2.6),
        cl.add_box("RearHandle", _s((0.13, 0.13, 0.13)), _s((0.0, 0.20, 0.06)), bevel=_s(0.015), material=m["grip"]),
        cl.add_box("Blade", _s((0.038, 0.64, 0.14)), _s((0.0, -0.45, 0.05)), bevel=_s(0.012), material=m["steel"], uv_scale=2.8),
        cl.add_box("Exhaust", _s((0.085, 0.11, 0.085)), _s((0.12, -0.04, 0.08)), bevel=_s(0.01), material=m["dark"]),
    ]
    for i in range(6):
        y = -0.22 - i * 0.09
        objs.append(cl.add_cone(f"ToothTop_{i}", _s(0.022), _s(0.004), _s(0.044), 6, _s((0.0, y, 0.135)), bevel=0.0, material=m["brass"]))
        objs.append(cl.add_cone(f"ToothBot_{i}", _s(0.022), _s(0.004), _s(0.044), 6, _s((0.0, y, -0.035)), rot=(3.1416, 0.0, 0.0), bevel=0.0, material=m["brass"]))
    return cl.export_static_asset("weapon_chainsaw", "weapons", objs)


def build_loot_coin():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_cylinder("CoinDisc", _s(0.24), _s(0.075), 16, (0.0, 0.0, 0.34), rot=(1.5708, 0.0, 0.0), bevel=0.018, material=m["gold"]),
        cl.add_box("CoinEmblem", _s((0.12, 0.095, 0.12)), (0.0, 0.0, 0.34), rot=(0.0, 0.785, 0.0), bevel=0.012, material=m["brass"]),
    ]
    return cl.export_static_asset("loot_coin", "weapons", objs)


def build_loot_medkit():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("MedBox", (0.50, 0.38, 0.28), (0.0, 0.0, 0.16), bevel=0.035, material=m["white"]),
        cl.add_box("Handle", (0.18, 0.07, 0.07), (0.0, 0.0, 0.32), bevel=0.012, material=m["dark"]),
        cl.add_box("CrossH", (0.24, 0.07, 0.07), (0.0, 0.0, 0.31), bevel=0.01, material=m["red"]),
        cl.add_box("CrossV", (0.07, 0.24, 0.07), (0.0, 0.0, 0.31), bevel=0.01, material=m["red"]),
    ]
    return cl.export_static_asset("loot_medkit", "weapons", objs)


def build_loot_ammo_crate():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("CrateBody", (0.54, 0.36, 0.32), (0.0, 0.0, 0.17), bevel=0.03, material=m["olive"], uv_scale=2.2),
        cl.add_box("Lid", (0.58, 0.40, 0.08), (0.0, 0.0, 0.34), bevel=0.018, material=m["steel"], uv_scale=2.2),
        cl.add_box("LatchL", (0.07, 0.05, 0.10), (0.15, -0.19, 0.27), bevel=0.01, material=m["brass"]),
        cl.add_box("LatchR", (0.07, 0.05, 0.10), (-0.15, -0.19, 0.27), bevel=0.01, material=m["brass"]),
        cl.add_box("Stripe", (0.34, 0.38, 0.06), (0.0, 0.0, 0.17), bevel=0.008, material=m["gold"]),
    ]
    return cl.export_static_asset("loot_ammo_crate", "weapons", objs)


def build_loot_clover_powerup():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_cylinder("Stem", 0.035, 0.24, 8, (0.0, 0.0, 0.12), bevel=0.006, material=m["clover"]),
    ]
    for i in range(4):
        ang = i * (math.pi / 2.0) + math.pi / 4.0
        lx = 0.18 * math.cos(ang)
        ly = 0.18 * math.sin(ang)
        objs.append(
            cl.add_sphere(f"Leaf_{i}", 0.15, 2, (lx, ly, 0.32), scale=(1.0, 1.0, 0.45), material=m["clover"])
        )
    return cl.export_static_asset("loot_clover_powerup", "weapons", objs)


def build_loot_chest():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Base", (0.72, 0.48, 0.34), (0.0, 0.0, 0.18), bevel=0.03, material=m["plank"], uv_scale=2.0),
        cl.add_cylinder("Lid", 0.24, 0.72, 12, (0.0, 0.0, 0.36), rot=(0.0, 1.5708, 0.0), bevel=0.018, material=m["plank"], uv_scale=2.0),
        cl.add_box("BandL", (0.08, 0.51, 0.38), (0.22, 0.0, 0.22), bevel=0.012, material=m["gold"]),
        cl.add_box("BandR", (0.08, 0.51, 0.38), (-0.22, 0.0, 0.22), bevel=0.012, material=m["gold"]),
        cl.add_box("Lock", (0.12, 0.07, 0.14), (0.0, -0.25, 0.29), bevel=0.014, material=m["gold"]),
    ]
    return cl.export_static_asset("loot_chest", "weapons", objs)


def build_all():
    return [
        build_weapon_pistol(),
        build_weapon_shotgun(),
        build_weapon_assault_rifle(),
        build_weapon_minigun(),
        build_weapon_grenade_launcher(),
        build_weapon_chainsaw(),
        build_loot_coin(),
        build_loot_medkit(),
        build_loot_ammo_crate(),
        build_loot_clover_powerup(),
        build_loot_chest(),
    ]


if __name__ == "__main__":
    results = build_all()
    print(f"Built {len(results)} weapons & loot items.")
