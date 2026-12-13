"""Build 6 original weapons and 5 loot pickups for Minigore 2: Zombies Remastered."""

import math
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _mats():
    return {
        "steel": cl.make_material("Wep_Steel", (0.42, 0.46, 0.52), metallic=0.86, roughness=0.30),
        "dark": cl.make_material("Wep_DarkMetal", (0.14, 0.15, 0.18), metallic=0.78, roughness=0.40),
        "wood": cl.make_material("Wep_Wood", (0.36, 0.20, 0.10), roughness=0.68),
        "grip": cl.make_material("Wep_Grip", (0.11, 0.10, 0.10), roughness=0.78),
        "brass": cl.make_material("Wep_Brass", (0.85, 0.65, 0.20), metallic=0.90, roughness=0.25),
        "red": cl.make_material("Wep_Red", (0.78, 0.12, 0.12), roughness=0.45),
        "olive": cl.make_material("Wep_Olive", (0.22, 0.34, 0.18), roughness=0.65),
        "gold": cl.make_material("Loot_Gold", (1.0, 0.78, 0.14), metallic=0.92, roughness=0.22, emission=(0.45, 0.32, 0.02), emission_strength=0.6),
        "white": cl.make_material("Loot_White", (0.94, 0.95, 0.96), roughness=0.4),
        "clover": cl.make_material("Loot_Clover", (0.18, 0.95, 0.28), emission=(0.18, 1.0, 0.25), emission_strength=2.4, roughness=0.25),
    }


def build_weapon_pistol():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Grip", (0.06, 0.11, 0.17), (0.0, 0.04, -0.05), rot=(0.25, 0.0, 0.0), bevel=0.012, material=m["grip"]),
        cl.add_box("Frame", (0.07, 0.30, 0.07), (0.0, -0.08, 0.04), bevel=0.01, material=m["dark"]),
        cl.add_box("Slide", (0.075, 0.32, 0.065), (0.0, -0.09, 0.095), bevel=0.012, material=m["steel"]),
        cl.add_cylinder("Barrel", 0.022, 0.08, 10, (0.0, -0.27, 0.09), rot=(1.5708, 0.0, 0.0), bevel=0.004, material=m["dark"]),
        cl.add_box("TriggerGuard", (0.03, 0.08, 0.05), (0.0, -0.04, 0.0), bevel=0.005, material=m["dark"]),
    ]
    return cl.export_static_asset("weapon_pistol", "weapons", objs)


def build_weapon_shotgun():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Stock", (0.07, 0.30, 0.11), (0.0, 0.16, 0.01), rot=(-0.18, 0.0, 0.0), bevel=0.015, material=m["wood"]),
        cl.add_box("Receiver", (0.085, 0.24, 0.10), (0.0, -0.06, 0.05), bevel=0.012, material=m["dark"]),
        cl.add_cylinder("Barrel", 0.026, 0.56, 12, (0.0, -0.44, 0.08), rot=(1.5708, 0.0, 0.0), bevel=0.005, material=m["steel"]),
        cl.add_cylinder("TubeMag", 0.022, 0.46, 10, (0.0, -0.39, 0.03), rot=(1.5708, 0.0, 0.0), bevel=0.004, material=m["dark"]),
        cl.add_box("Pump", (0.075, 0.18, 0.065), (0.0, -0.32, 0.025), bevel=0.012, material=m["wood"]),
    ]
    return cl.export_static_asset("weapon_shotgun", "weapons", objs)


def build_weapon_assault_rifle():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Stock", (0.065, 0.24, 0.11), (0.0, 0.16, 0.03), bevel=0.012, material=m["grip"]),
        cl.add_box("Grip", (0.055, 0.09, 0.14), (0.0, 0.02, -0.05), rot=(0.25, 0.0, 0.0), bevel=0.01, material=m["grip"]),
        cl.add_box("Receiver", (0.08, 0.34, 0.11), (0.0, -0.08, 0.05), bevel=0.012, material=m["dark"]),
        cl.add_box("Handguard", (0.085, 0.26, 0.09), (0.0, -0.36, 0.055), bevel=0.012, material=m["olive"]),
        cl.add_cylinder("Barrel", 0.020, 0.26, 10, (0.0, -0.58, 0.06), rot=(1.5708, 0.0, 0.0), bevel=0.004, material=m["steel"]),
        cl.add_box("Magazine", (0.05, 0.09, 0.20), (0.0, -0.14, -0.08), rot=(-0.2, 0.0, 0.0), bevel=0.01, material=m["steel"]),
        cl.add_box("Sight", (0.05, 0.14, 0.05), (0.0, -0.08, 0.13), bevel=0.008, material=m["steel"]),
    ]
    return cl.export_static_asset("weapon_assault_rifle", "weapons", objs)


def build_weapon_minigun():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Body", (0.20, 0.38, 0.22), (0.0, -0.05, 0.06), bevel=0.03, material=m["dark"]),
        cl.add_cylinder("DrumMag", 0.13, 0.20, 14, (0.0, -0.06, -0.12), rot=(0.0, 1.5708, 0.0), bevel=0.015, material=m["olive"]),
        cl.add_box("TopHandle", (0.14, 0.18, 0.05), (0.0, 0.02, 0.21), bevel=0.01, material=m["grip"]),
        cl.add_box("RearHandle", (0.16, 0.07, 0.12), (0.0, 0.18, 0.06), bevel=0.01, material=m["grip"]),
        cl.add_cylinder("Clamp1", 0.095, 0.04, 14, (0.0, -0.40, 0.06), rot=(1.5708, 0.0, 0.0), bevel=0.008, material=m["brass"]),
        cl.add_cylinder("Clamp2", 0.095, 0.04, 14, (0.0, -0.68, 0.06), rot=(1.5708, 0.0, 0.0), bevel=0.008, material=m["brass"]),
    ]
    for i in range(6):
        ang = i * (2.0 * math.pi / 6.0)
        bx = 0.06 * math.cos(ang)
        bz = 0.06 + 0.06 * math.sin(ang)
        objs.append(
            cl.add_cylinder(f"Barrel_{i}", 0.018, 0.56, 8, (bx, -0.50, bz), rot=(1.5708, 0.0, 0.0), bevel=0.003, material=m["steel"])
        )
    return cl.export_static_asset("weapon_minigun", "weapons", objs)


def build_weapon_grenade_launcher():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Stock", (0.07, 0.24, 0.11), (0.0, 0.16, 0.01), bevel=0.015, material=m["grip"]),
        cl.add_box("Grip", (0.055, 0.08, 0.14), (0.0, 0.02, -0.05), rot=(0.25, 0.0, 0.0), bevel=0.01, material=m["grip"]),
        cl.add_cylinder("Drum", 0.10, 0.18, 12, (0.0, -0.10, 0.06), rot=(1.5708, 0.0, 0.0), bevel=0.015, material=m["olive"]),
        cl.add_cylinder("Barrel", 0.055, 0.36, 12, (0.0, -0.36, 0.08), rot=(1.5708, 0.0, 0.0), bevel=0.008, material=m["steel"]),
        cl.add_cylinder("MuzzleRing", 0.065, 0.05, 12, (0.0, -0.52, 0.08), rot=(1.5708, 0.0, 0.0), bevel=0.006, material=m["brass"]),
    ]
    return cl.export_static_asset("weapon_grenade_launcher", "weapons", objs)


def build_weapon_chainsaw():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("MotorBody", (0.20, 0.32, 0.20), (0.0, 0.0, 0.06), bevel=0.03, material=m["red"]),
        cl.add_box("TopHandle", (0.16, 0.16, 0.045), (0.0, -0.02, 0.20), bevel=0.01, material=m["dark"]),
        cl.add_box("RearHandle", (0.12, 0.12, 0.12), (0.0, 0.20, 0.06), bevel=0.015, material=m["grip"]),
        cl.add_box("Blade", (0.035, 0.62, 0.13), (0.0, -0.44, 0.05), bevel=0.012, material=m["steel"]),
        cl.add_box("Exhaust", (0.08, 0.10, 0.08), (0.12, -0.04, 0.08), bevel=0.01, material=m["dark"]),
    ]
    for i in range(6):
        y = -0.22 - i * 0.09
        objs.append(cl.add_cone(f"ToothTop_{i}", 0.02, 0.004, 0.04, 6, (0.0, y, 0.13), bevel=0.0, material=m["steel"]))
        objs.append(cl.add_cone(f"ToothBot_{i}", 0.02, 0.004, 0.04, 6, (0.0, y, -0.03), rot=(3.1416, 0.0, 0.0), bevel=0.0, material=m["steel"]))
    return cl.export_static_asset("weapon_chainsaw", "weapons", objs)


def build_loot_coin():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_cylinder("CoinDisc", 0.24, 0.07, 16, (0.0, 0.0, 0.26), rot=(1.5708, 0.0, 0.0), bevel=0.015, material=m["gold"]),
        cl.add_box("CoinEmblem", (0.12, 0.09, 0.12), (0.0, 0.0, 0.26), rot=(0.0, 0.785, 0.0), bevel=0.01, material=m["brass"]),
    ]
    return cl.export_static_asset("loot_coin", "weapons", objs)


def build_loot_medkit():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("MedBox", (0.44, 0.34, 0.24), (0.0, 0.0, 0.14), bevel=0.03, material=m["white"]),
        cl.add_box("Handle", (0.16, 0.06, 0.06), (0.0, 0.0, 0.28), bevel=0.01, material=m["dark"]),
        cl.add_box("CrossH", (0.20, 0.06, 0.06), (0.0, 0.0, 0.27), bevel=0.008, material=m["red"]),
        cl.add_box("CrossV", (0.06, 0.20, 0.06), (0.0, 0.0, 0.27), bevel=0.008, material=m["red"]),
    ]
    return cl.export_static_asset("loot_medkit", "weapons", objs)


def build_loot_ammo_crate():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("CrateBody", (0.48, 0.32, 0.28), (0.0, 0.0, 0.15), bevel=0.025, material=m["olive"]),
        cl.add_box("Lid", (0.52, 0.36, 0.07), (0.0, 0.0, 0.30), bevel=0.015, material=m["dark"]),
        cl.add_box("LatchL", (0.06, 0.04, 0.09), (0.14, -0.17, 0.24), bevel=0.008, material=m["brass"]),
        cl.add_box("LatchR", (0.06, 0.04, 0.09), (-0.14, -0.17, 0.24), bevel=0.008, material=m["brass"]),
        cl.add_box("Stripe", (0.30, 0.34, 0.05), (0.0, 0.0, 0.15), bevel=0.005, material=m["gold"]),
    ]
    return cl.export_static_asset("loot_ammo_crate", "weapons", objs)


def build_loot_clover_powerup():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_cylinder("Stem", 0.03, 0.20, 8, (0.0, 0.0, 0.10), bevel=0.005, material=m["clover"]),
    ]
    for i in range(4):
        ang = i * (math.pi / 2.0) + math.pi / 4.0
        lx = 0.15 * math.cos(ang)
        ly = 0.15 * math.sin(ang)
        objs.append(
            cl.add_sphere(f"Leaf_{i}", 0.13, 2, (lx, ly, 0.28), scale=(1.0, 1.0, 0.45), material=m["clover"])
        )
    return cl.export_static_asset("loot_clover_powerup", "weapons", objs)


def build_loot_chest():
    cl.reset_scene()
    m = _mats()
    objs = [
        cl.add_box("Base", (0.64, 0.42, 0.30), (0.0, 0.0, 0.16), bevel=0.025, material=m["wood"]),
        cl.add_cylinder("Lid", 0.21, 0.64, 12, (0.0, 0.0, 0.32), rot=(0.0, 1.5708, 0.0), bevel=0.015, material=m["wood"]),
        cl.add_box("BandL", (0.07, 0.45, 0.34), (0.20, 0.0, 0.20), bevel=0.01, material=m["gold"]),
        cl.add_box("BandR", (0.07, 0.45, 0.34), (-0.20, 0.0, 0.20), bevel=0.01, material=m["gold"]),
        cl.add_box("Lock", (0.11, 0.06, 0.12), (0.0, -0.22, 0.26), bevel=0.012, material=m["gold"]),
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
