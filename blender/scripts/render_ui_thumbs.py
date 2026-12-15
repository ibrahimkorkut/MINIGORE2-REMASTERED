"""Blender 5.2 studio thumbnail renderer for Minigore 2: Zombies Remastered UI.

Renders 192x192 RGBA thumbnails into assets/ui/thumbs/:
  - 3 Hero portraits (hero_john, hero_jenny, hero_warden)
  - 6 Weapon icons (weapon_pistol .. weapon_chainsaw)
  - 4 Hero passive icons (passive_max_hp, passive_move_speed, passive_armor, passive_magnet)
"""

import math
import os
import bpy
import bmesh
from mathutils import Euler, Vector

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
OUT_DIR = os.path.join(ROOT, "assets", "ui", "thumbs")
os.makedirs(OUT_DIR, exist_ok=True)


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = 192
    scene.render.resolution_y = 192
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    if hasattr(scene.eevee, "taa_render_samples"):
        scene.eevee.taa_render_samples = 32
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.exposure = -0.15

    world = bpy.data.worlds.new("StudioWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs[0].default_value = (0.06, 0.045, 0.04, 1.0)
        bg.inputs[1].default_value = 0.85
    return scene


def add_area_light(name, loc, rot_deg, energy, size, color):
    ldata = bpy.data.lights.new(name=name, type="AREA")
    ldata.energy = energy
    ldata.size = size
    ldata.color = color
    lobj = bpy.data.objects.new(name, ldata)
    bpy.context.collection.objects.link(lobj)
    lobj.location = Vector(loc)
    lobj.rotation_euler = Euler([math.radians(a) for a in rot_deg], "XYZ")
    return lobj


def setup_studio_lights(target, radius, intensity=1.0):
    d = max(radius * 3.0, 2.2)
    # Key light front-right-top (warm daylight)
    key = add_area_light("KeyLight", target + Vector((d * 0.7, -d * 0.9, d * 0.8)), (55, 0, 35), 145 * d * intensity, d * 1.2, (1.0, 0.95, 0.86))
    # Cool fill front-left
    fill = add_area_light("FillLight", target + Vector((-d * 0.85, -d * 0.7, d * 0.3)), (70, 0, -45), 65 * d * intensity, d * 1.5, (0.68, 0.82, 1.0))
    # Warm gold rim light from behind-top
    rim = add_area_light("RimLight", target + Vector((-d * 0.2, d * 0.95, d * 0.75)), (115, 0, 170), 190 * d * intensity, d * 1.1, (1.0, 0.78, 0.35))
    return [key, fill, rim]


def aim_camera_at(cam_obj, eye, target, lens_mm=45.0):
    cam_obj.location = eye
    direction = (target - eye).normalized()
    rot_quat = direction.to_track_quat("-Z", "Y")
    cam_obj.rotation_euler = rot_quat.to_euler()
    cam_obj.data.lens = lens_mm
    cam_obj.data.clip_start = 0.02
    cam_obj.data.clip_end = 100.0


def mesh_world_bounds(objs):
    min_v = Vector((1e9, 1e9, 1e9))
    max_v = Vector((-1e9, -1e9, -1e9))
    found = False
    for obj in objs:
        if obj.type != "MESH" or len(obj.data.vertices) == 0:
            continue
        found = True
        for corner in obj.bound_box:
            wc = obj.matrix_world @ Vector(corner)
            min_v.x = min(min_v.x, wc.x)
            min_v.y = min(min_v.y, wc.y)
            min_v.z = min(min_v.z, wc.z)
            max_v.x = max(max_v.x, wc.x)
            max_v.y = max(max_v.y, wc.y)
            max_v.z = max(max_v.z, wc.z)
    if not found:
        return Vector((-0.5, -0.5, -0.5)), Vector((0.5, 0.5, 0.5))
    return min_v, max_v


def import_glb(rel_path):
    full = os.path.join(ROOT, rel_path)
    before = set(bpy.context.scene.objects)
    bpy.ops.import_scene.gltf(filepath=full)
    bpy.context.view_layer.update()
    return [o for o in bpy.context.scene.objects if o not in before]


def make_pbr_mat(name, base_color, metallic=0.1, roughness=0.35, emission=None, emission_strength=0.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = (*base_color, 1.0)
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
        if emission is not None and "Emission Color" in bsdf.inputs:
            bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
            bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def boost_dark_materials(objs):
    """Add subtle readability sheen to pitch-black metallic materials."""
    for obj in objs:
        if obj.type != "MESH" or not obj.data:
            continue
        for mat in obj.data.materials:
            if not mat or not mat.use_nodes:
                continue
            bsdf = mat.node_tree.nodes.get("Principled BSDF")
            if bsdf:
                r_inp = bsdf.inputs.get("Roughness")
                if r_inp and r_inp.default_value > 0.75:
                    r_inp.default_value = 0.52


def render_hero(rel_path, out_name):
    scene = clear_scene()
    objs = import_glb(rel_path)
    min_v, max_v = mesh_world_bounds(objs)
    size = max_v - min_v
    # Frame full character head-to-shoulders with clean headroom
    target = Vector((
        0.5 * (min_v.x + max_v.x),
        0.5 * (min_v.y + max_v.y),
        min_v.z + size.z * 0.50,
    ))
    span = max(size.x, size.y, size.z, 0.9)
    cam_data = bpy.data.cameras.new("ThumbCam")
    cam_obj = bpy.data.objects.new("ThumbCam", cam_data)
    bpy.context.collection.objects.link(cam_obj)
    scene.camera = cam_obj

    # In glTF import, character front faces -Y (local +Z mapped to -Y)
    cam_dir = Vector((0.32, -1.0, 0.16)).normalized()
    dist = span * 1.62
    aim_camera_at(cam_obj, target + cam_dir * dist, target, lens_mm=50.0)
    setup_studio_lights(target, span * 0.65, intensity=1.1)
    scene.render.filepath = os.path.join(OUT_DIR, out_name)
    bpy.ops.render.render(write_still=True)


def render_weapon(rel_path, out_name):
    scene = clear_scene()
    objs = import_glb(rel_path)
    boost_dark_materials(objs)

    # Parent roots to pivot for showcase diagonal pose
    roots = [o for o in objs if o.parent is None]
    pivot = bpy.data.objects.new("WeaponPivot", None)
    bpy.context.collection.objects.link(pivot)
    for r in roots:
        r.parent = pivot
    pivot.rotation_euler = Euler((math.radians(14.0), math.radians(-20.0), math.radians(26.0)), "XYZ")
    bpy.context.view_layer.update()

    min_v, max_v = mesh_world_bounds(objs)
    size = max_v - min_v
    center = 0.5 * (min_v + max_v)
    span = max(size.x, size.y, size.z, 0.35)

    cam_data = bpy.data.cameras.new("WeaponCam")
    cam_obj = bpy.data.objects.new("WeaponCam", cam_data)
    bpy.context.collection.objects.link(cam_obj)
    scene.camera = cam_obj

    # Side-3/4 view orthogonal to weapon's longest horizontal span
    if size.y >= size.x:
        cam_dir = Vector((1.0, -0.45, 0.35)).normalized()
    else:
        cam_dir = Vector((0.45, -1.0, 0.35)).normalized()
    dist = span * 1.38
    aim_camera_at(cam_obj, center + cam_dir * dist, center, lens_mm=46.0)
    setup_studio_lights(center, span * 0.7)
    scene.render.filepath = os.path.join(OUT_DIR, out_name)
    bpy.ops.render.render(write_still=True)


def render_passive_medkit():
    scene = clear_scene()
    objs = import_glb("assets/weapons/loot_medkit.glb")
    roots = [o for o in objs if o.parent is None]
    pivot = bpy.data.objects.new("Pivot", None)
    bpy.context.collection.objects.link(pivot)
    for r in roots:
        r.parent = pivot
    pivot.rotation_euler = Euler((math.radians(16.0), math.radians(-12.0), math.radians(28.0)), "XYZ")
    bpy.context.view_layer.update()

    min_v, max_v = mesh_world_bounds(objs)
    center = 0.5 * (min_v + max_v)
    span = max((max_v - min_v).length * 0.72, 0.5)
    cam_obj = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    bpy.context.collection.objects.link(cam_obj)
    scene.camera = cam_obj
    aim_camera_at(cam_obj, center + Vector((0.55, -1.0, 0.45)).normalized() * span * 1.65, center, 46.0)
    setup_studio_lights(center, span * 0.7)
    scene.render.filepath = os.path.join(OUT_DIR, "passive_max_hp.png")
    bpy.ops.render.render(write_still=True)


def add_box(name, loc, scale, mat, rot_deg=(0, 0, 0), bevel=0.03):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = Vector(scale)
    obj.rotation_euler = Euler([math.radians(a) for a in rot_deg], "XYZ")
    bpy.ops.object.transform_apply(scale=True)
    if bevel > 0:
        mod = obj.modifiers.new("Bevel", "BEVEL")
        mod.width = bevel
        mod.segments = 2
    obj.data.materials.append(mat)
    return obj


def render_passive_boots():
    scene = clear_scene()
    mat_leather = make_pbr_mat("Leather", (0.24, 0.10, 0.04), metallic=0.05, roughness=0.52)
    mat_sole = make_pbr_mat("Sole", (0.05, 0.04, 0.04), metallic=0.1, roughness=0.65)
    mat_gold = make_pbr_mat("WingGold", (0.92, 0.64, 0.08), metallic=0.65, roughness=0.28, emission=(0.75, 0.48, 0.05), emission_strength=0.12)

    objs = [
        add_box("BootSole", (0.08, 0.0, -0.34), (0.68, 0.34, 0.12), mat_sole, bevel=0.02),
        add_box("BootToe", (0.10, 0.0, -0.20), (0.62, 0.32, 0.22), mat_leather, bevel=0.04),
        add_box("BootShaft", (-0.12, 0.0, 0.14), (0.34, 0.32, 0.56), mat_leather, bevel=0.04),
        add_box("BootCuff", (-0.12, 0.0, 0.42), (0.38, 0.36, 0.12), mat_gold, bevel=0.025),
        add_box("Wing1", (-0.34, -0.19, 0.24), (0.42, 0.05, 0.12), mat_gold, rot_deg=(0, -24, 18), bevel=0.015),
        add_box("Wing2", (-0.30, -0.19, 0.10), (0.32, 0.05, 0.10), mat_gold, rot_deg=(0, -18, 18), bevel=0.015),
        add_box("WingR1", (-0.34, 0.19, 0.24), (0.42, 0.05, 0.12), mat_gold, rot_deg=(0, -24, -18), bevel=0.015),
    ]
    min_v, max_v = mesh_world_bounds(objs)
    center = 0.5 * (min_v + max_v)
    span = max((max_v - min_v).length * 0.72, 0.6)
    cam_obj = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    bpy.context.collection.objects.link(cam_obj)
    scene.camera = cam_obj
    aim_camera_at(cam_obj, center + Vector((0.55, -1.0, 0.36)).normalized() * span * 1.62, center, 46.0)
    setup_studio_lights(center, span * 0.7, intensity=0.65)
    scene.render.filepath = os.path.join(OUT_DIR, "passive_move_speed.png")
    bpy.ops.render.render(write_still=True)


def render_passive_armor():
    scene = clear_scene()
    mat_steel = make_pbr_mat("Steel", (0.14, 0.19, 0.26), metallic=0.80, roughness=0.34)
    mat_brass = make_pbr_mat("Brass", (0.72, 0.48, 0.08), metallic=0.82, roughness=0.28)
    mat_core = make_pbr_mat("ArmorBlue", (0.06, 0.44, 0.92), metallic=0.1, roughness=0.25, emission=(0.08, 0.48, 0.98), emission_strength=0.35)

    objs = [
        add_box("ShieldBody", (0.0, 0.0, 0.02), (0.72, 0.14, 0.82), mat_steel, bevel=0.05),
        add_box("ShieldLower", (0.0, 0.0, -0.36), (0.50, 0.14, 0.28), mat_steel, rot_deg=(0, 45, 0), bevel=0.03),
        add_box("ShieldRimTop", (0.0, 0.0, 0.38), (0.78, 0.18, 0.12), mat_brass, bevel=0.025),
        add_box("ShieldCoreV", (0.0, -0.08, 0.02), (0.16, 0.08, 0.48), mat_core, bevel=0.02),
        add_box("ShieldCoreH", (0.0, -0.08, 0.08), (0.44, 0.08, 0.16), mat_core, bevel=0.02),
    ]
    min_v, max_v = mesh_world_bounds(objs)
    center = 0.5 * (min_v + max_v)
    span = max((max_v - min_v).length * 0.74, 0.6)
    cam_obj = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    bpy.context.collection.objects.link(cam_obj)
    scene.camera = cam_obj
    aim_camera_at(cam_obj, center + Vector((0.46, -1.0, 0.28)).normalized() * span * 1.58, center, 46.0)
    setup_studio_lights(center, span * 0.7, intensity=0.65)
    scene.render.filepath = os.path.join(OUT_DIR, "passive_armor.png")
    bpy.ops.render.render(write_still=True)


def render_passive_magnet():
    scene = clear_scene()
    mat_red = make_pbr_mat("MagnetRed", (0.56, 0.04, 0.05), metallic=0.20, roughness=0.38)
    mat_silver = make_pbr_mat("MagnetSilver", (0.52, 0.56, 0.62), metallic=0.85, roughness=0.25)
    mat_gold = make_pbr_mat("CoinGold", (0.86, 0.56, 0.05), metallic=0.75, roughness=0.25, emission=(0.65, 0.40, 0.02), emission_strength=0.12)

    objs = [
        add_box("MagLeft", (-0.28, 0.0, 0.14), (0.20, 0.18, 0.56), mat_red, bevel=0.03),
        add_box("MagRight", (0.28, 0.0, 0.14), (0.20, 0.18, 0.56), mat_red, bevel=0.03),
        add_box("MagBase", (0.0, 0.0, -0.20), (0.76, 0.18, 0.22), mat_red, bevel=0.04),
        add_box("TipL", (-0.28, 0.0, 0.44), (0.21, 0.19, 0.14), mat_silver, bevel=0.02),
        add_box("TipR", (0.28, 0.0, 0.44), (0.21, 0.19, 0.14), mat_silver, bevel=0.02),
    ]
    for cx, cz in [(-0.28, 0.68), (0.28, 0.68)]:
        bpy.ops.mesh.primitive_cylinder_add(radius=0.14, depth=0.06, location=(cx, -0.04, cz), rotation=(math.radians(78), 0, math.radians(15)))
        c = bpy.context.active_object
        c.data.materials.append(mat_gold)
        objs.append(c)

    min_v, max_v = mesh_world_bounds(objs)
    center = 0.5 * (min_v + max_v)
    span = max((max_v - min_v).length * 0.74, 0.6)
    cam_obj = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    bpy.context.collection.objects.link(cam_obj)
    scene.camera = cam_obj
    aim_camera_at(cam_obj, center + Vector((0.45, -1.0, 0.35)).normalized() * span * 1.56, center, 46.0)
    setup_studio_lights(center, span * 0.7, intensity=0.65)
    scene.render.filepath = os.path.join(OUT_DIR, "passive_magnet.png")
    bpy.ops.render.render(write_still=True)


def main():
    heroes = [
        ("assets/characters/john_hero_lod0.glb", "hero_john.png"),
        ("assets/characters/jenny_hunter_lod0.glb", "hero_jenny.png"),
        ("assets/characters/ranger_warden_lod0.glb", "hero_warden.png"),
        ("assets/characters/ninja_hero_lod0.glb", "hero_ninja.png"),
        ("assets/characters/knight_hero_lod0.glb", "hero_knight.png"),
        ("assets/characters/santa_hero_lod0.glb", "hero_santa.png"),
        ("assets/characters/gangster_hero_lod0.glb", "hero_gangster.png"),
        ("assets/characters/zombie_hero_lod0.glb", "hero_zombie.png"),
        ("assets/characters/scarecrow_hero_lod0.glb", "hero_scarecrow.png"),
        ("assets/characters/penguin_hero_lod0.glb", "hero_penguin.png"),
    ]
    for rel, out in heroes:
        render_hero(rel, out)

    weapons = [
        ("assets/weapons/weapon_pistol.glb", "weapon_pistol.png"),
        ("assets/weapons/weapon_shotgun.glb", "weapon_shotgun.png"),
        ("assets/weapons/weapon_assault_rifle.glb", "weapon_assault_rifle.png"),
        ("assets/weapons/weapon_minigun.glb", "weapon_minigun.png"),
        ("assets/weapons/weapon_grenade_launcher.glb", "weapon_grenade_launcher.png"),
        ("assets/weapons/weapon_chainsaw.glb", "weapon_chainsaw.png"),
    ]
    for rel, out in weapons:
        render_weapon(rel, out)

    render_passive_medkit()
    render_passive_boots()
    render_passive_armor()
    render_passive_magnet()
    print(f"UI_THUMBS_RENDERED_OK: {OUT_DIR}")


if __name__ == "__main__":
    main()
