"""Render a multi-asset studio showcase preview PNG in Blender 5.2."""

import math
import os
import sys
import bpy
from mathutils import Vector

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl


def _import_glb(rel_path, location=(0.0, 0.0, 0.0), rot_z=0.0, scale=1.0):
    abs_path = os.path.join(cl.PROJECT_ROOT, rel_path.replace("/", os.sep))
    if not os.path.exists(abs_path):
        print(f"WARN missing preview asset: {abs_path}")
        return None
    before = set(bpy.context.scene.objects)
    bpy.ops.import_scene.gltf(filepath=abs_path)
    after = set(bpy.context.scene.objects)
    new_objs = list(after - before)

    # Parent top-level imported objects to an empty pivot for clean placement
    pivot = bpy.data.objects.new(os.path.basename(rel_path) + "_Pivot", None)
    bpy.context.scene.collection.objects.link(pivot)
    for obj in new_objs:
        if obj.parent is None:
            obj.parent = pivot
    pivot.location = Vector(location)
    pivot.rotation_euler = (0.0, 0.0, rot_z)
    pivot.scale = (scale, scale, scale)
    return pivot


def _point_at(obj, target):
    direction = Vector(target) - obj.location
    rot_quat = direction.to_track_quat("-Z", "Y")
    obj.rotation_euler = rot_quat.to_euler()


def main():
    scene = cl.reset_scene()

    # Dynamically choose render engine compatible with Blender 5.2
    available_engines = [
        e.identifier for e in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items
    ]
    if "BLENDER_EEVEE_NEXT" in available_engines:
        scene.render.engine = "BLENDER_EEVEE_NEXT"
    elif "BLENDER_EEVEE" in available_engines:
        scene.render.engine = "BLENDER_EEVEE"
    else:
        scene.render.engine = available_engines[0]
    print(f"Preview render engine: {scene.render.engine} (available={available_engines})")

    # Dark moody night-forest world background
    if scene.world and scene.world.use_nodes:
        bg = next((n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND"), None)
        if bg:
            bg.inputs["Color"].default_value = (0.035, 0.045, 0.075, 1.0)
            bg.inputs["Strength"].default_value = 0.8

    # Ground stage (dark slate disc with subtle central pedestal)
    m_floor = cl.make_material("Stage_Floor", (0.07, 0.085, 0.11), roughness=0.80)
    m_pedestal = cl.make_material("Stage_Pedestal", (0.12, 0.15, 0.19), roughness=0.65)
    cl.add_cylinder("StageFloor", 14.0, 0.4, 32, (0.0, 0.0, -0.2), bevel=0.05, material=m_floor)
    cl.add_cylinder("StagePedestal", 5.8, 0.04, 32, (0.0, 0.0, 0.0), bevel=0.01, material=m_pedestal)

    # Showcase lineup (glTF imports Y-up rotated to Z-up automatically by Blender)
    _import_glb("assets/characters/john_hero_lod0.glb", location=(-1.4, -2.0, 0.0), rot_z=0.15)
    _import_glb("assets/characters/jenny_hunter_lod0.glb", location=(-3.0, -1.3, 0.0), rot_z=0.35)
    _import_glb("assets/characters/ranger_warden_lod0.glb", location=(-4.4, -0.4, 0.0), rot_z=0.50)

    _import_glb("assets/zombies/zombie_basic_lod0.glb", location=(1.4, -1.8, 0.0), rot_z=-0.20)
    _import_glb("assets/zombies/zombie_explosive_lod0.glb", location=(3.0, -1.1, 0.0), rot_z=-0.35)
    _import_glb("assets/zombies/zombie_elite_lod0.glb", location=(4.4, -0.3, 0.0), rot_z=-0.45)

    _import_glb("assets/bosses/boss_lumberjack_titan_lod0.glb", location=(-1.8, 2.1, 0.0), rot_z=0.12)
    _import_glb("assets/bosses/boss_necromancer_lord_lod0.glb", location=(1.9, 2.2, 0.0), rot_z=-0.12)

    _import_glb("assets/weapons/weapon_minigun.glb", location=(0.0, -3.2, 0.32), rot_z=1.2, scale=1.3)
    _import_glb("assets/weapons/loot_chest.glb", location=(-1.3, -3.3, 0.0), rot_z=0.3, scale=1.1)
    _import_glb("assets/weapons/loot_clover_powerup.glb", location=(1.3, -3.3, 0.05), rot_z=0.0, scale=1.3)

    _import_glb("assets/environments/prop_pine_tree.glb", location=(-5.6, 3.0, 0.0))
    _import_glb("assets/environments/prop_lantern_post.glb", location=(5.2, 2.2, 0.0), rot_z=-1.8)
    _import_glb("assets/environments/prop_gravestone.glb", location=(5.0, -2.1, 0.0), rot_z=-0.4)

    # 3-point + warm rim lighting
    key_data = bpy.data.lights.new(name="KeyLight", type="SUN")
    key_data.energy = 3.2
    key_data.color = (1.0, 0.94, 0.86)
    key_obj = bpy.data.objects.new("KeyLight", key_data)
    scene.collection.objects.link(key_obj)
    key_obj.location = (6.0, -8.0, 10.0)
    _point_at(key_obj, (0.0, 0.0, 1.5))

    fill_data = bpy.data.lights.new(name="FillLight", type="AREA")
    fill_data.energy = 420.0
    fill_data.size = 6.0
    fill_data.color = (0.45, 0.68, 1.0)
    fill_obj = bpy.data.objects.new("FillLight", fill_data)
    scene.collection.objects.link(fill_obj)
    fill_obj.location = (-7.5, -5.0, 4.5)
    _point_at(fill_obj, (0.0, 0.5, 1.2))

    rim_data = bpy.data.lights.new(name="RimLight", type="AREA")
    rim_data.energy = 550.0
    rim_data.size = 5.0
    rim_data.color = (1.0, 0.55, 0.25)
    rim_obj = bpy.data.objects.new("RimLight", rim_data)
    scene.collection.objects.link(rim_obj)
    rim_obj.location = (3.5, 7.5, 5.5)
    _point_at(rim_obj, (0.0, 0.0, 1.5))

    # Camera (framed cleanly with headroom for boss crowns/horns)
    cam_data = bpy.data.cameras.new("PreviewCam")
    cam_data.lens = 32.0
    cam_obj = bpy.data.objects.new("PreviewCam", cam_data)
    scene.collection.objects.link(cam_obj)
    cam_obj.location = (0.0, -13.2, 4.3)
    _point_at(cam_obj, (0.0, 0.2, 1.85))
    scene.camera = cam_obj

    cl.ensure_dir(cl.PREVIEWS_DIR)
    out_png = os.path.join(cl.PREVIEWS_DIR, "showcase_preview.png")
    scene.render.resolution_x = 1600
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.filepath = out_png

    bpy.ops.render.render(write_still=True)
    print(f"PREVIEW RENDERED: {out_png}")


if __name__ == "__main__":
    main()
