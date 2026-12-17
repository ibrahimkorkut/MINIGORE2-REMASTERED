"""Build 7 standalone, texture-packed Blender 5.2 3D VFX master scenes (.blend)
for MINIGORE2-REMASTERED V1.8 Story Mode (21 scripted beats: ch01..ch07 x intro/boss/victory).

Usage:
  blender --background --python blender/scripts/build_v18_cinematics.py -- --pack-blends --local-eevee-keyframe
  blender --background --python blender/scripts/build_v18_cinematics.py -- --pack-blends --chapters 1
"""

import argparse
import math
import os
import random
import sys

import bpy
from mathutils import Euler, Vector

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
ASSETS_DIR = os.path.join(ROOT, "assets")
CINEMATICS_BLEND_DIR = os.path.join(ROOT, "blender", "cinematics")
EXPORTS_DIR = os.path.join(ROOT, "blender", "exports", "cinematics")
PREVIEWS_DIR = os.path.join(EXPORTS_DIR, "previews")

os.makedirs(CINEMATICS_BLEND_DIR, exist_ok=True)
os.makedirs(EXPORTS_DIR, exist_ok=True)
os.makedirs(PREVIEWS_DIR, exist_ok=True)

RES_X = 1024
RES_Y = 384
FPS = 24

CHAPTER_FILES = {
    1: "ch01_abduction.blend",
    2: "ch02_wormwolf.blend",
    3: "ch03_frost_citadel.blend",
    4: "ch04_scorched_ambush.blend",
    5: "ch05_pit_awakens.blend",
    6: "ch06_gate_of_shadows.blend",
    7: "ch07_final_rescue.blend",
}


def clear_all():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def set_cycles_gpu_or_cpu(scene):
    scene.render.engine = "CYCLES"
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.03
    scene.cycles.use_denoising = True
    try:
        scene.cycles.denoiser = "OPENIMAGEDENOISE"
    except Exception:
        pass
    scene.cycles.max_bounces = 6
    scene.cycles.diffuse_bounces = 3
    scene.cycles.glossy_bounces = 3
    scene.cycles.transmission_bounces = 4
    scene.cycles.volume_bounces = 1
    scene.cycles.transparent_max_bounces = 6
    scene.render.use_motion_blur = True
    scene.render.motion_blur_shutter = 0.45

    try:
        prefs = bpy.context.preferences.addons["cycles"].preferences
        prefs.get_devices()
        gpu_found = False
        for api in ("OPTIX", "CUDA", "HIP"):
            try:
                prefs.compute_device_type = api
                prefs.get_devices()
                for d in prefs.devices:
                    if d.type != "CPU":
                        d.use = True
                        gpu_found = True
                    else:
                        d.use = False
                if gpu_found:
                    scene.cycles.device = "GPU"
                    return
            except Exception:
                continue
        scene.cycles.device = "CPU"
    except Exception:
        scene.cycles.device = "CPU"


def setup_compositor(scene, glare_threshold=1.5, glare_strength=0.28, glare_size=0.65):
    """Configure Blender 5.2 compositing_node_group with exact Fog Glow enum and 4.x fallback."""
    if hasattr(scene, "compositing_node_group"):
        ng = bpy.data.node_groups.new(f"{scene.name}_Comp", "CompositorNodeTree")
        scene.compositing_node_group = ng
        if hasattr(ng, "interface"):
            ng.interface.new_socket("Image", in_out="OUTPUT", socket_type="NodeSocketColor")
        rl = ng.nodes.new("CompositorNodeRLayers")
        gl = ng.nodes.new("CompositorNodeGlare")
        for k, v in [
            ("Type", "Fog Glow"),
            ("Quality", "High"),
            ("Threshold", glare_threshold),
            ("Strength", glare_strength),
            ("Size", glare_size),
        ]:
            if k in gl.inputs:
                try:
                    gl.inputs[k].default_value = v
                except Exception:
                    pass
        out = ng.nodes.new("NodeGroupOutput")
        ng.links.new(rl.outputs["Image"], gl.inputs["Image"])
        ng.links.new(gl.outputs["Image"], out.inputs["Image"])
    else:
        scene.use_nodes = True
        nt = scene.node_tree
        nt.nodes.clear()
        rl = nt.nodes.new("CompositorNodeRLayers")
        gl = nt.nodes.new("CompositorNodeGlare")
        gl.glare_type = "FOG_GLOW"
        gl.threshold = glare_threshold
        gl.size = 7
        comp = nt.nodes.new("CompositorNodeComposite")
        nt.links.new(rl.outputs["Image"], gl.inputs["Image"])
        nt.links.new(gl.outputs["Image"], comp.inputs["Image"])


def configure_beat_scene(scene, frame_end=72, samples=48, exposure=0.0):
    scene.render.resolution_x = RES_X
    scene.render.resolution_y = RES_Y
    scene.render.resolution_percentage = 100
    scene.render.fps = FPS
    scene.frame_start = 1
    scene.frame_end = frame_end
    scene.render.image_settings.file_format = "JPEG"
    scene.render.image_settings.quality = 90

    set_cycles_gpu_or_cpu(scene)
    scene.cycles.samples = samples

    scene.view_settings.view_transform = "AgX"
    try:
        scene.view_settings.look = "AgX - High Contrast"
    except Exception:
        try:
            scene.view_settings.look = "None"
        except Exception:
            pass
    scene.view_settings.exposure = exposure
    setup_compositor(scene)


def setup_world_sky(scene, horizon_rgb, zenith_rgb, strength=1.0):
    world = bpy.data.worlds.new(f"{scene.name}_World")
    scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()

    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    bg.inputs["Strength"].default_value = strength

    tex_coord = nt.nodes.new("ShaderNodeTexCoord")
    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.0
    ramp.color_ramp.elements[0].color = (*horizon_rgb, 1.0)
    ramp.color_ramp.elements[1].position = 0.52
    ramp.color_ramp.elements[1].color = (*zenith_rgb, 1.0)

    nt.links.new(tex_coord.outputs["Generated"], sep.inputs["Vector"])
    nt.links.new(sep.outputs["Z"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bg.inputs["Color"])
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])
    return world


def make_collection(scene, name):
    col = bpy.data.collections.new(name)
    scene.collection.children.link(col)
    return col


def link_obj_to(obj, col):
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)


def mesh_world_bounds(objs):
    min_v = Vector((1e9, 1e9, 1e9))
    max_v = Vector((-1e9, -1e9, -1e9))
    found = False
    for obj in objs:
        if obj.type != "MESH" or not obj.data or len(obj.data.vertices) == 0:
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
        return Vector((-0.5, -0.5, 0.0)), Vector((0.5, 0.5, 1.0))
    return min_v, max_v


def clean_imported_materials(objs):
    for obj in objs:
        if obj.type != "MESH" or not obj.data:
            continue
        for mat in obj.data.materials:
            if not mat or not mat.use_nodes:
                continue
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf:
                r = bsdf.inputs.get("Roughness")
                if r and not r.is_linked and r.default_value > 0.88:
                    r.default_value = 0.60


def import_glb(scene, rel_path, name_prefix="Asset", col=None):
    full = os.path.join(ASSETS_DIR, rel_path)
    if not os.path.isfile(full):
        raise FileNotFoundError(f"Missing GLB: {full}")

    before_objs = set(bpy.data.objects)
    before_acts = set(bpy.data.actions)

    bpy.ops.import_scene.gltf(filepath=full)
    bpy.context.view_layer.update()

    new_objs = [o for o in bpy.data.objects if o not in before_objs]
    new_acts = [a for a in bpy.data.actions if a not in before_acts]

    kept_objs = []
    for o in new_objs:
        if o.name.startswith("Icosphere") and o.type == "MESH" and o.parent is None:
            bpy.data.objects.remove(o, do_unlink=True)
            continue
        kept_objs.append(o)

    if col is not None:
        for o in kept_objs:
            link_obj_to(o, col)

    clean_imported_materials(kept_objs)

    root = bpy.data.objects.new(f"{name_prefix}_Root", None)
    (col or scene.collection).objects.link(root)
    for o in kept_objs:
        if o.parent is None:
            o.parent = root

    bpy.context.view_layer.update()
    return root, kept_objs, new_acts


def apply_chibi_safe_cinematic_anim(arm, anim_clip, name_prefix, anim_offset=0):
    """Build clean, loopable, chibi-safe Blender keyframes directly on `arm` so imported
    extreme GLB clips (e.g. -2.3 rad Special or -1.55 rad Shoot) never fold or tear characters."""
    specs = {
        "Idle": [
            (1, {"Spine": (0.04, 0.0, 0.0), "Head": (0.0, 0.0, 0.02), "Arm_L": (-0.06, 0.06, 0.0), "Arm_R": (-0.06, -0.06, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (20, {"Spine": (0.06, 0.0, 0.02), "Head": (-0.04, 0.0, -0.03), "Arm_L": (-0.10, 0.08, 0.0), "Arm_R": (-0.10, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, 0.022)}),
            (40, {"Spine": (0.04, 0.0, 0.0), "Head": (0.0, 0.0, 0.02), "Arm_L": (-0.06, 0.06, 0.0), "Arm_R": (-0.06, -0.06, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Shoot": [
            (1, {"Chest": (0.03, 0.0, -0.04), "Head": (0.0, 0.0, 0.02), "Arm_R": (-0.22, -0.05, 0.0), "Forearm_R": (-0.10, 0.0, 0.0), "Arm_L": (-0.10, 0.06, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (6, {"Chest": (-0.06, 0.0, -0.08), "Head": (-0.04, 0.0, 0.04), "Arm_R": (-0.30, -0.05, 0.0), "Forearm_R": (-0.16, 0.0, 0.0), "Arm_L": (-0.12, 0.08, 0.0)}, {"Pelvis": (0.0, 0.012, -0.02)}),
            (18, {"Chest": (0.03, 0.0, -0.04), "Head": (0.0, 0.0, 0.02), "Arm_R": (-0.22, -0.05, 0.0), "Forearm_R": (-0.10, 0.0, 0.0), "Arm_L": (-0.10, 0.06, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Attack": [
            (1, {"Chest": (0.02, 0.0, 0.0), "Arm_R": (-0.14, -0.08, 0.0), "Arm_L": (-0.10, 0.08, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (10, {"Chest": (-0.06, 0.0, -0.10), "Head": (-0.04, 0.0, 0.0), "Arm_R": (-0.28, -0.12, -0.08), "Forearm_R": (-0.16, 0.0, 0.0), "Arm_L": (-0.16, 0.12, 0.06)}, {"Pelvis": (0.0, 0.0, 0.025)}),
            (20, {"Chest": (0.09, 0.0, 0.10), "Head": (0.04, 0.0, 0.0), "Arm_R": (-0.16, 0.10, 0.12), "Forearm_R": (-0.10, 0.0, 0.0), "Arm_L": (0.10, 0.10, -0.06)}, {"Pelvis": (0.0, 0.0, -0.03)}),
            (30, {"Chest": (0.02, 0.0, 0.0), "Arm_R": (-0.14, -0.08, 0.0), "Arm_L": (-0.10, 0.08, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Run": [
            (1, {"Spine": (0.08, 0.0, 0.06), "Head": (-0.04, 0.0, -0.04), "Thigh_L": (0.24, 0.0, 0.0), "Shin_L": (-0.20, 0.0, 0.0), "Thigh_R": (-0.22, 0.0, 0.0), "Arm_L": (-0.22, 0.08, 0.0), "Arm_R": (0.18, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, -0.015)}),
            (7, {"Spine": (0.10, 0.0, 0.0), "Head": (-0.05, 0.0, 0.0), "Thigh_L": (0.06, 0.0, 0.0), "Shin_L": (-0.22, 0.0, 0.0), "Thigh_R": (-0.06, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.048)}),
            (13, {"Spine": (0.08, 0.0, -0.06), "Head": (-0.04, 0.0, 0.04), "Thigh_L": (-0.22, 0.0, 0.0), "Thigh_R": (0.24, 0.0, 0.0), "Shin_R": (-0.20, 0.0, 0.0), "Arm_L": (0.18, 0.08, 0.0), "Arm_R": (-0.22, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, -0.015)}),
            (19, {"Spine": (0.10, 0.0, 0.0), "Head": (-0.05, 0.0, 0.0), "Thigh_L": (-0.06, 0.0, 0.0), "Thigh_R": (0.06, 0.0, 0.0), "Shin_R": (-0.22, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.048)}),
            (24, {"Spine": (0.08, 0.0, 0.06), "Head": (-0.04, 0.0, -0.04), "Thigh_L": (0.24, 0.0, 0.0), "Shin_L": (-0.20, 0.0, 0.0), "Thigh_R": (-0.22, 0.0, 0.0), "Arm_L": (-0.22, 0.08, 0.0), "Arm_R": (0.18, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, -0.015)}),
        ],
        "Special": [
            (1, {"Spine": (0.02, 0.0, 0.0), "Head": (0.0, 0.0, 0.02), "Arm_L": (-0.12, 0.10, 0.0), "Arm_R": (-0.12, -0.10, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (12, {"Spine": (0.05, 0.0, 0.0), "Head": (-0.06, 0.0, 0.04), "Arm_L": (-0.22, 0.14, 0.0), "Arm_R": (-0.22, -0.14, 0.0), "Thigh_L": (0.12, 0.04, 0.0), "Thigh_R": (0.12, -0.04, 0.0)}, {"Pelvis": (0.0, 0.0, -0.03)}),
            (24, {"Spine": (-0.05, 0.0, 0.0), "Chest": (-0.04, 0.0, 0.0), "Head": (0.05, 0.0, -0.03), "Arm_L": (-0.18, 0.18, 0.0), "Arm_R": (-0.18, -0.18, 0.0)}, {"Pelvis": (0.0, 0.0, 0.08)}),
            (36, {"Spine": (0.02, 0.0, 0.0), "Head": (0.0, 0.0, 0.02), "Arm_L": (-0.12, 0.10, 0.0), "Arm_R": (-0.12, -0.10, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
    }

    key = anim_clip if anim_clip in specs else "Idle"
    keyframes = specs[key]
    act = bpy.data.actions.new(name=f"{name_prefix}_{key}_Safe")
    arm.animation_data_create()
    arm.animation_data.action = act

    for frame, rot_map, loc_map in keyframes:
        for bname, pb in arm.pose.bones.items():
            pb.rotation_mode = "XYZ"
            pb.rotation_euler = Euler(rot_map.get(bname, (0.0, 0.0, 0.0)), "XYZ")
            pb.location = Vector(loc_map.get(bname, (0.0, 0.0, 0.0)))
            pb.scale = Vector((1.0, 1.0, 1.0))
            pb.keyframe_insert(data_path="rotation_euler", frame=frame)
            if bname in loc_map or bname == "Pelvis":
                pb.keyframe_insert(data_path="location", frame=frame)

    arm.animation_data.action = None
    track = arm.animation_data.nla_tracks.new()
    track.name = f"{name_prefix}_{key}"
    span = max(1, int(act.frame_range[1] - act.frame_range[0] + 1))
    start_f = 1 - (anim_offset % span)
    strip = track.strips.new(act.name, start_f, act)
    strip.repeat = 14.0
    if hasattr(act, "slots") and act.slots and hasattr(strip, "action_slot"):
        try:
            strip.action_slot = act.slots[0]
        except Exception:
            pass


def place_glb(
    scene,
    rel_path,
    name_prefix,
    loc=(0.0, 0.0, 0.0),
    yaw_deg=0.0,
    scale=1.0,
    anim_clip=None,
    ground=True,
    col=None,
    anim_offset=0,
):
    root, objs, _actions = import_glb(scene, rel_path, name_prefix, col=col)
    arm = next((o for o in objs if o.type == "ARMATURE"), None)

    # CRITICAL: import_scene.gltf leaves all 9 NLA tracks active/stacked (including Death/Hit),
    # which folds characters in half. Strip imported NLA tracks and reset pose bones BEFORE grounding/posing.
    if arm is not None:
        if arm.animation_data:
            for t in list(arm.animation_data.nla_tracks):
                arm.animation_data.nla_tracks.remove(t)
            arm.animation_data.action = None
        for pb in arm.pose.bones:
            pb.rotation_mode = "XYZ"
            pb.location = Vector((0.0, 0.0, 0.0))
            pb.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)
            pb.rotation_euler = Euler((0.0, 0.0, 0.0), "XYZ")
            pb.scale = Vector((1.0, 1.0, 1.0))
        bpy.context.view_layer.update()

    root.scale = Vector((scale, scale, scale))
    root.rotation_euler = Euler((0.0, 0.0, math.radians(yaw_deg)), "XYZ")
    root.location = Vector(loc)
    bpy.context.view_layer.update()

    if ground:
        min_v, _ = mesh_world_bounds(objs)
        root.location.z += float(loc[2]) - min_v.z
        bpy.context.view_layer.update()

    if arm is not None and anim_clip:
        apply_chibi_safe_cinematic_anim(arm, anim_clip, name_prefix, anim_offset=anim_offset)

    return root, objs, arm


def attach_weapon_to_hero(scene, hero_objs, weapon_rel, name_prefix, scale=0.95, col=None):
    arm = next((o for o in hero_objs if o.type == "ARMATURE"), None)
    w_root, w_objs, _ = import_glb(scene, weapon_rel, name_prefix, col=col)
    if arm and "WeaponSocket" in arm.pose.bones:
        w_root.parent = arm
        w_root.parent_type = "BONE"
        w_root.parent_bone = "WeaponSocket"
        w_root.location = Vector((0.0, 0.0, 0.0))
        w_root.rotation_euler = Euler((math.radians(-90.0), 0.0, math.radians(180.0)), "XYZ")
        w_root.scale = Vector((scale, scale, scale))
    return w_root, w_objs


def make_emissive_mat(name, color, strength=6.0, alpha=1.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs["Color"].default_value = (*color, 1.0)
    em.inputs["Strength"].default_value = strength
    if alpha < 0.999:
        mix = nt.nodes.new("ShaderNodeMixShader")
        trans = nt.nodes.new("ShaderNodeBsdfTransparent")
        mix.inputs["Fac"].default_value = alpha
        nt.links.new(trans.outputs["BSDF"], mix.inputs[1])
        nt.links.new(em.outputs["Emission"], mix.inputs[2])
        nt.links.new(mix.outputs["Shader"], out.inputs["Surface"])
    else:
        nt.links.new(em.outputs["Emission"], out.inputs["Surface"])
    return mat


def add_light(scene, name, ltype, loc, rot_deg=(0, 0, 0), energy=100.0, color=(1, 1, 1), size=1.0, spot_deg=45.0, col=None):
    ldata = bpy.data.lights.new(name=name, type=ltype)
    ldata.energy = energy
    ldata.color = color
    if ltype == "AREA":
        ldata.size = size
    elif ltype == "POINT":
        ldata.shadow_soft_size = size
    elif ltype == "SUN":
        ldata.angle = math.radians(max(0.5, size))
    elif ltype == "SPOT":
        ldata.spot_size = math.radians(spot_deg)
        ldata.spot_blend = 0.45
        ldata.shadow_soft_size = size

    lobj = bpy.data.objects.new(name, ldata)
    (col or scene.collection).objects.link(lobj)
    lobj.location = Vector(loc)
    lobj.rotation_euler = Euler([math.radians(a) for a in rot_deg], "XYZ")
    return lobj


def add_stage_key_fill(scene, hero_pos, subject_pos, key_color=(0.82, 0.92, 1.0), rim_color=(1.0, 0.72, 0.45), key_energy=320.0, col=None):
    """Ensure crisp 3/4 foreground key & rim readability on heroes and bosses even in night/storm scenes."""
    add_light(
        scene,
        "Stage_FrontKey",
        "AREA",
        (hero_pos[0] - 2.6, hero_pos[1] - 4.4, 3.6),
        rot_deg=(62.0, 0.0, -32.0),
        energy=key_energy,
        color=key_color,
        size=4.2,
        col=col,
    )
    add_light(
        scene,
        "Stage_SubjectFill",
        "AREA",
        (subject_pos[0] + 2.8, subject_pos[1] - 4.0, 3.8),
        rot_deg=(58.0, 0.0, 32.0),
        energy=key_energy * 0.9,
        color=rim_color,
        size=4.0,
        col=col,
    )
    add_light(
        scene,
        "Stage_BackRim",
        "AREA",
        (0.0, subject_pos[1] + 4.8, 4.5),
        rot_deg=(118.0, 0.0, 180.0),
        energy=key_energy * 0.75,
        color=rim_color,
        size=5.0,
        col=col,
    )


def keyframe_value(obj_or_data, data_path, keys):
    for frame, val in keys:
        setattr(obj_or_data, data_path, val)
        obj_or_data.keyframe_insert(data_path=data_path, frame=frame)


def keyframe_loc_rot(obj, keys_loc=None, keys_rot_deg=None, keys_scale=None):
    if keys_loc:
        for f, v in keys_loc:
            obj.location = Vector(v)
            obj.keyframe_insert(data_path="location", frame=f)
    if keys_rot_deg:
        for f, r in keys_rot_deg:
            obj.rotation_euler = Euler([math.radians(a) for a in r], "XYZ")
            obj.keyframe_insert(data_path="rotation_euler", frame=f)
    if keys_scale:
        for f, s in keys_scale:
            obj.scale = Vector(s) if isinstance(s, (tuple, list)) else Vector((s, s, s))
            obj.keyframe_insert(data_path="scale", frame=f)


# ---------------------------------------------------------------------------
# Procedural 3D VFX Builders (Tuned for AgX & Rich Readability)
# ---------------------------------------------------------------------------

def build_volumetric_atmosphere(scene, color=(0.55, 0.72, 0.95), fog_density=0.011, bounds_radius=24.0, col=None):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, 0.0, 5.5))
    box = bpy.context.active_object
    box.name = f"{scene.name}_FogDomain"
    box.scale = Vector((bounds_radius * 2.0, bounds_radius * 2.0, 14.0))
    bpy.ops.object.transform_apply(scale=True)
    if col:
        link_obj_to(box, col)

    mat = bpy.data.materials.new(f"{scene.name}_FogVolMat")
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    vol = nt.nodes.new("ShaderNodeVolumePrincipled")
    vol.inputs["Color"].default_value = (*color, 1.0)
    vol.inputs["Density"].default_value = fog_density
    vol.inputs["Anisotropy"].default_value = 0.65
    nt.links.new(vol.outputs["Volume"], out.inputs["Volume"])
    box.data.materials.append(mat)
    box.display_type = "WIRE"
    return box


def build_rift_portal(scene, loc, scale=1.0, color_a=(0.58, 0.12, 1.0), color_b=(1.0, 0.18, 0.72), frames=72, col=None):
    root = bpy.data.objects.new("VFX_RiftPortal", None)
    (col or scene.collection).objects.link(root)
    root.location = Vector(loc)
    root.scale = Vector((scale, scale, scale))

    bpy.ops.mesh.primitive_circle_add(vertices=48, radius=1.35, fill_type="NGON", location=(0, 0, 0))
    disc = bpy.context.active_object
    disc.name = "Portal_VortexDisc"
    disc.rotation_euler = Euler((math.radians(90.0), 0.0, 0.0), "XYZ")
    disc.parent = root
    if col:
        link_obj_to(disc, col)

    mat_disc = bpy.data.materials.new("PortalVortexMat")
    mat_disc.use_nodes = True
    nt = mat_disc.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    mix = nt.nodes.new("ShaderNodeMixShader")
    trans = nt.nodes.new("ShaderNodeBsdfTransparent")
    em = nt.nodes.new("ShaderNodeEmission")
    tc = nt.nodes.new("ShaderNodeTexCoord")
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.noise_dimensions = "4D"
    noise.inputs["Scale"].default_value = 4.5
    noise.inputs["Detail"].default_value = 6.0
    noise.inputs["Distortion"].default_value = 2.4
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.25
    ramp.color_ramp.elements[0].color = (*color_a, 1.0)
    ramp.color_ramp.elements[1].position = 0.75
    ramp.color_ramp.elements[1].color = (*color_b, 1.0)

    grad = nt.nodes.new("ShaderNodeTexGradient")
    grad.gradient_type = "QUADRATIC_SPHERE"

    nt.links.new(tc.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], em.inputs["Color"])
    em.inputs["Strength"].default_value = 5.5
    nt.links.new(tc.outputs["Object"], grad.inputs["Vector"])
    nt.links.new(grad.outputs["Fac"], mix.inputs["Fac"])
    nt.links.new(trans.outputs["BSDF"], mix.inputs[1])
    nt.links.new(em.outputs["Emission"], mix.inputs[2])
    nt.links.new(mix.outputs["Shader"], out.inputs["Surface"])
    disc.data.materials.append(mat_disc)

    w_inp = noise.inputs["W"]
    w_inp.default_value = 0.0
    w_inp.keyframe_insert("default_value", frame=1)
    w_inp.default_value = 3.2
    w_inp.keyframe_insert("default_value", frame=frames)

    mat_ring_a = make_emissive_mat("PortalRingA", color_a, strength=7.5, alpha=0.85)
    mat_ring_b = make_emissive_mat("PortalRingB", color_b, strength=9.0, alpha=0.80)
    for idx, (rad, minor, tilt, speed_dir, mat) in enumerate([
        (1.55, 0.045, (88, 12, 0), 360.0, mat_ring_a),
        (1.85, 0.035, (92, -16, 18), -540.0, mat_ring_b),
        (1.22, 0.030, (84, 8, -12), 720.0, mat_ring_b),
    ]):
        bpy.ops.mesh.primitive_torus_add(
            major_radius=rad,
            minor_radius=minor,
            major_segments=48,
            minor_segments=12,
            location=(0, 0, 0),
        )
        tor = bpy.context.active_object
        tor.name = f"Portal_Ring_{idx}"
        tor.parent = root
        if col:
            link_obj_to(tor, col)
        tor.data.materials.append(mat)
        keyframe_loc_rot(
            tor,
            keys_rot_deg=[
                (1, (tilt[0], tilt[1], tilt[2])),
                (frames, (tilt[0], tilt[1] + speed_dir, tilt[2])),
            ],
        )

    rng = random.Random(42)
    for i in range(10):
        ang0 = (i / 10.0) * math.tau
        rad = 1.65 + rng.uniform(-0.2, 0.35)
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=0.075, location=(0, 0, 0))
        shard = bpy.context.active_object
        shard.name = f"Portal_Shard_{i}"
        shard.scale = Vector((0.6, 0.6, 1.8))
        shard.parent = root
        if col:
            link_obj_to(shard, col)
        shard.data.materials.append(mat_ring_b if i % 2 == 0 else mat_ring_a)
        keys = []
        for f in range(1, frames + 1, 6):
            t = (f - 1) / max(1, frames - 1)
            a = ang0 + t * math.tau * 1.5
            keys.append((f, (math.cos(a) * rad, math.sin(a) * 0.25, math.sin(a) * rad)))
        keyframe_loc_rot(shard, keys_loc=keys, keys_rot_deg=[(1, (0, 0, 0)), (frames, (360, 540, 180))])

    p_light = add_light(
        scene,
        "Portal_GlowLight",
        "POINT",
        Vector(loc) + Vector((0.0, -0.8, 0.2)),
        energy=140.0 * scale,
        color=color_b,
        size=1.2 * scale,
        col=col,
    )
    keyframe_value(p_light.data, "energy", [(1, 110 * scale), (frames // 2, 200 * scale), (frames, 115 * scale)])
    return root


def build_fireball_explosion(scene, loc, peak_frame=32, scale=0.85, frames=72, col=None):
    """Billowing dark smoke Principled BSDF + vivid orange/gold fire emission (no white clip)."""
    root = bpy.data.objects.new(f"VFX_Explosion_{peak_frame}", None)
    (col or scene.collection).objects.link(root)
    root.location = Vector(loc)

    mat_fire = bpy.data.materials.new(f"FireballMat_{peak_frame}")
    mat_fire.use_nodes = True
    nt = mat_fire.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    mix = nt.nodes.new("ShaderNodeMixShader")
    smoke = nt.nodes.new("ShaderNodeBsdfPrincipled")
    smoke.inputs["Base Color"].default_value = (0.06, 0.04, 0.035, 1.0)
    smoke.inputs["Roughness"].default_value = 0.92
    em = nt.nodes.new("ShaderNodeEmission")
    em.inputs["Strength"].default_value = 6.5

    tc = nt.nodes.new("ShaderNodeTexCoord")
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.noise_dimensions = "4D"
    noise.inputs["Scale"].default_value = 3.4
    noise.inputs["Detail"].default_value = 7.0
    noise.inputs["Distortion"].default_value = 1.8

    col_ramp = nt.nodes.new("ShaderNodeValToRGB")
    col_ramp.color_ramp.elements[0].position = 0.35
    col_ramp.color_ramp.elements[0].color = (0.85, 0.12, 0.02, 1.0)
    col_ramp.color_ramp.elements[1].position = 0.78
    col_ramp.color_ramp.elements[1].color = (1.0, 0.56, 0.08, 1.0)

    fac_ramp = nt.nodes.new("ShaderNodeValToRGB")
    fac_ramp.color_ramp.elements[0].position = 0.42
    fac_ramp.color_ramp.elements[0].color = (0.0, 0.0, 0.0, 1.0)
    fac_ramp.color_ramp.elements[1].position = 0.68
    fac_ramp.color_ramp.elements[1].color = (1.0, 1.0, 1.0, 1.0)

    nt.links.new(tc.outputs["Object"], noise.inputs["Vector"])
    nt.links.new(noise.outputs["Fac"], col_ramp.inputs["Fac"])
    nt.links.new(col_ramp.outputs["Color"], em.inputs["Color"])
    nt.links.new(noise.outputs["Fac"], fac_ramp.inputs["Fac"])
    nt.links.new(fac_ramp.outputs["Color"], mix.inputs["Fac"])
    nt.links.new(smoke.outputs["BSDF"], mix.inputs[1])
    nt.links.new(em.outputs["Emission"], mix.inputs[2])
    nt.links.new(mix.outputs["Shader"], out.inputs["Surface"])

    w_inp = noise.inputs["W"]
    w_inp.default_value = 0.0
    w_inp.keyframe_insert("default_value", frame=1)
    w_inp.default_value = 2.8
    w_inp.keyframe_insert("default_value", frame=frames)

    start_f = max(1, peak_frame - 8)
    end_f = min(frames, peak_frame + 24)
    for layer, (rad, z_off, s_mult) in enumerate([(0.72, 0.55, 1.0), (0.95, 0.85, 0.82)]):
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=3, radius=rad * scale, location=(0, 0, z_off * scale))
        ball = bpy.context.active_object
        ball.name = f"Fireball_Core_{peak_frame}_{layer}"
        ball.parent = root
        if col:
            link_obj_to(ball, col)
        ball.data.materials.append(mat_fire)
        tex = bpy.data.textures.new(f"ExpDisp_{peak_frame}_{layer}", type="CLOUDS")
        tex.noise_scale = 0.65
        mod = ball.modifiers.new("Displace", "DISPLACE")
        mod.texture = tex
        mod.strength = 0.38 * scale
        keyframe_loc_rot(
            ball,
            keys_scale=[
                (1, 0.01),
                (start_f, 0.12),
                (peak_frame, 1.05 * s_mult),
                (end_f, 0.55 * s_mult),
                (frames, 0.02),
            ],
            keys_rot_deg=[(1, (0, 0, 0)), (frames, (45, 75, 110))],
        )

    bpy.ops.mesh.primitive_torus_add(major_radius=1.0, minor_radius=0.025, major_segments=48, minor_segments=10, location=(0, 0, 0.06))
    ring = bpy.context.active_object
    ring.name = f"Explosion_Shockwave_{peak_frame}"
    ring.parent = root
    if col:
        link_obj_to(ring, col)
    ring.data.materials.append(make_emissive_mat(f"ShockMat_{peak_frame}", (1.0, 0.45, 0.10), strength=4.5, alpha=0.55))
    keyframe_loc_rot(
        ring,
        keys_scale=[
            (1, 0.01),
            (start_f, 0.25 * scale),
            (peak_frame, 1.8 * scale),
            (end_f, 3.4 * scale),
            (frames, 0.01),
        ],
    )

    rng = random.Random(peak_frame * 17)
    mat_spark = make_emissive_mat(f"SparkMat_{peak_frame}", (1.0, 0.62, 0.16), strength=12.0)
    for i in range(12):
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=0.04 * scale, location=(0, 0, 0.3))
        sp = bpy.context.active_object
        sp.name = f"ExpSpark_{peak_frame}_{i}"
        sp.parent = root
        if col:
            link_obj_to(sp, col)
        sp.data.materials.append(mat_spark)
        ang = rng.uniform(0, math.tau)
        spd = rng.uniform(1.8, 4.2) * scale
        vz = rng.uniform(2.0, 4.5) * scale
        keyframe_loc_rot(
            sp,
            keys_loc=[
                (start_f, (0.0, 0.0, 0.2)),
                (peak_frame + 4, (math.cos(ang) * spd * 0.45, math.sin(ang) * spd * 0.45, vz * 0.55)),
                (end_f, (math.cos(ang) * spd, math.sin(ang) * spd, max(0.05, vz * 0.2 - 1.0))),
            ],
            keys_scale=[(1, 0.01), (start_f, 1.0), (end_f, 0.05)],
        )

    light = add_light(
        scene,
        f"ExpLight_{peak_frame}",
        "POINT",
        Vector(loc) + Vector((0, 0, 1.1 * scale)),
        energy=1.0,
        color=(1.0, 0.48, 0.14),
        size=0.8 * scale,
        col=col,
    )
    keyframe_value(
        light.data,
        "energy",
        [(1, 1.0), (start_f, 35.0), (peak_frame, 420.0 * scale), (end_f, 35.0), (frames, 1.0)],
    )
    return root


def build_lightning_bolt(scene, start, end, flash_frames, color=(0.45, 0.88, 1.0), seed=7, col=None):
    rng = random.Random(seed)
    curve_data = bpy.data.curves.new(f"LightningCurve_{seed}", type="CURVE")
    curve_data.dimensions = "3D"
    curve_data.bevel_depth = 0.036
    curve_data.bevel_resolution = 2

    p0 = Vector(start)
    p1 = Vector(end)
    steps = 12
    pts = []
    for i in range(steps + 1):
        t = i / steps
        p = p0.lerp(p1, t)
        if 0 < i < steps:
            p += Vector((rng.uniform(-0.55, 0.55), rng.uniform(-0.55, 0.55), rng.uniform(-0.2, 0.2)))
        pts.append(p)

    sp = curve_data.splines.new("POLY")
    sp.points.add(len(pts) - 1)
    for i, p in enumerate(pts):
        sp.points[i].co = (p.x, p.y, p.z, 1.0)

    for b_idx in (4, 7):
        br = curve_data.splines.new("POLY")
        b_start = pts[b_idx]
        b_dir = Vector((rng.uniform(-1.2, 1.2), rng.uniform(-1.0, 1.0), -rng.uniform(0.9, 1.6)))
        br_pts = [b_start, b_start + b_dir * 0.5 + Vector((rng.uniform(-0.3, 0.3), 0, 0)), b_start + b_dir]
        br.points.add(len(br_pts) - 1)
        for i, p in enumerate(br_pts):
            br.points[i].co = (p.x, p.y, p.z, 1.0)

    obj = bpy.data.objects.new(f"VFX_Lightning_{seed}", curve_data)
    (col or scene.collection).objects.link(obj)
    mat = make_emissive_mat(f"LightningMat_{seed}", color, strength=0.0)
    obj.data.materials.append(mat)

    em_node = next(n for n in mat.node_tree.nodes if n.type == "EMISSION")
    strength_inp = em_node.inputs["Strength"]
    light = add_light(
        scene,
        f"LightningLight_{seed}",
        "POINT",
        p1 + Vector((0.0, -0.4, 1.2)),
        energy=0.0,
        color=color,
        size=0.6,
        col=col,
    )

    frames = scene.frame_end
    for f in range(1, frames + 1):
        is_on = any(abs(f - ff) <= 1 for ff in flash_frames)
        val = 28.0 if is_on else 0.0
        l_val = 480.0 if is_on else 0.0
        if f in (1, frames) or any(abs(f - ff) <= 2 for ff in flash_frames):
            strength_inp.default_value = val
            strength_inp.keyframe_insert("default_value", frame=f)
            light.data.energy = l_val
            light.data.keyframe_insert("energy", frame=f)
            obj.scale = Vector((1, 1, 1)) if is_on else Vector((0.001, 0.001, 0.001))
            obj.keyframe_insert("scale", frame=f)

    return obj


def build_weather_particles(scene, kind, count, area_xyz=(14.0, 12.0, 6.5), frames=72, seed=101, col=None):
    rng = random.Random(seed)
    root = bpy.data.objects.new(f"VFX_Weather_{kind}", None)
    (col or scene.collection).objects.link(root)

    if kind == "snow":
        mat = make_emissive_mat("SnowFlakeMat", (0.85, 0.94, 1.0), strength=1.3)
        rad, sx, sy, sz = 0.032, 1.0, 1.0, 1.0
    elif kind == "rain":
        mat = make_emissive_mat("RainStreakMat", (0.62, 0.82, 1.0), strength=1.6, alpha=0.55)
        rad, sx, sy, sz = 0.009, 0.8, 0.8, 18.0
    elif kind == "embers":
        mat = make_emissive_mat("EmberMat", (1.0, 0.42, 0.08), strength=6.5)
        rad, sx, sy, sz = 0.025, 1.0, 1.0, 1.0
    elif kind == "fireflies":
        mat = make_emissive_mat("FireflyMat", (0.48, 1.0, 0.35), strength=5.5)
        rad, sx, sy, sz = 0.032, 1.0, 1.0, 1.0
    elif kind == "wisps":
        mat = make_emissive_mat("WispMat", (0.32, 0.95, 1.0), strength=5.0)
        rad, sx, sy, sz = 0.045, 1.0, 1.0, 1.2
    else:
        mat = make_emissive_mat("SandMoteMat", (1.0, 0.78, 0.42), strength=1.4, alpha=0.65)
        rad, sx, sy, sz = 0.028, 1.5, 0.8, 0.8

    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=rad)
    proto = bpy.context.active_object
    mesh_data = proto.data
    mesh_data.materials.append(mat)
    bpy.data.objects.remove(proto, do_unlink=True)

    wx, wy, wz = area_xyz
    for i in range(count):
        p = bpy.data.objects.new(f"P_{kind}_{i}", mesh_data)
        (col or scene.collection).objects.link(p)
        p.parent = root
        p.scale = Vector((sx, sy, sz)) * rng.uniform(0.7, 1.25)
        x0 = rng.uniform(-wx * 0.5, wx * 0.5)
        y0 = rng.uniform(-wy * 0.45, wy * 0.55)
        z0 = rng.uniform(0.4, wz)

        if kind == "rain":
            p.rotation_euler = Euler((math.radians(12.0), math.radians(18.0), 0.0), "XYZ")
            dx, dy, dz = -1.6, -0.4, -7.2
        elif kind == "snow":
            dx, dy, dz = rng.uniform(-2.0, 2.0), rng.uniform(-0.8, 0.8), -rng.uniform(2.5, 4.2)
        elif kind == "embers":
            dx, dy, dz = rng.uniform(-1.5, 1.5), rng.uniform(-0.8, 0.8), rng.uniform(2.5, 4.5)
        elif kind == "sand":
            dx, dy, dz = rng.uniform(3.2, 5.5), rng.uniform(-0.8, 0.8), rng.uniform(-0.4, 0.8)
        else:
            dx = rng.uniform(-1.2, 1.2)
            dy = rng.uniform(-0.9, 0.9)
            dz = rng.uniform(-0.5, 1.0)

        keyframe_loc_rot(
            p,
            keys_loc=[
                (1, (x0, y0, z0)),
                (frames // 2, (x0 + dx * 0.5, y0 + dy * 0.5, max(0.2, z0 + dz * 0.5))),
                (frames, (x0 + dx, y0 + dy, max(0.2, z0 + dz))),
            ],
        )
    return root


def build_muzzle_flash(scene, loc, yaw_deg=0.0, fire_frames=(12, 34, 56), col=None):
    root = bpy.data.objects.new(f"VFX_Muzzle_{fire_frames[0]}", None)
    (col or scene.collection).objects.link(root)
    root.location = Vector(loc)
    root.rotation_euler = Euler((0.0, 0.0, math.radians(yaw_deg)), "XYZ")

    bpy.ops.mesh.primitive_cone_add(vertices=6, radius1=0.14, radius2=0.02, depth=0.55, location=(0, -0.32, 0))
    cone = bpy.context.active_object
    cone.name = "MuzzleFlashCone"
    cone.rotation_euler = Euler((math.radians(90.0), 0.0, 0.0), "XYZ")
    cone.parent = root
    if col:
        link_obj_to(cone, col)
    cone.data.materials.append(make_emissive_mat(f"MuzzleMat_{fire_frames[0]}", (1.0, 0.72, 0.20), strength=14.0))

    bpy.ops.mesh.primitive_cylinder_add(vertices=6, radius=0.022, depth=2.8, location=(0, -1.8, 0))
    tracer = bpy.context.active_object
    tracer.name = "MuzzleTracer"
    tracer.rotation_euler = Euler((math.radians(90.0), 0.0, 0.0), "XYZ")
    tracer.parent = root
    if col:
        link_obj_to(tracer, col)
    tracer.data.materials.append(make_emissive_mat(f"TracerMat_{fire_frames[0]}", (1.0, 0.84, 0.30), strength=12.0))

    light = add_light(
        scene,
        f"MuzzleLight_{fire_frames[0]}",
        "POINT",
        Vector(loc),
        energy=0.0,
        color=(1.0, 0.72, 0.28),
        size=0.35,
        col=col,
    )

    frames = scene.frame_end
    for f in range(1, frames + 1):
        is_on = any(abs(f - ff) <= 1 for ff in fire_frames)
        sc = (1.1, 1.1, 1.1) if is_on else (0.001, 0.001, 0.001)
        en = 220.0 if is_on else 0.0
        if f in (1, frames) or any(abs(f - ff) <= 2 for ff in fire_frames):
            cone.scale = Vector(sc)
            cone.keyframe_insert("scale", frame=f)
            tracer.scale = Vector(sc)
            tracer.keyframe_insert("scale", frame=f)
            light.data.energy = en
            light.data.keyframe_insert("energy", frame=f)
    return root


def build_helicopter_vfx(scene, heli_root, target_loc, frames=96, col=None):
    keyframe_loc_rot(
        heli_root,
        keys_loc=[
            (1, (target_loc[0] - 0.5, target_loc[1] + 1.4, 3.1)),
            (frames // 2, (target_loc[0] + 0.1, target_loc[1] + 0.5, 2.25)),
            (frames, (target_loc[0] - 0.1, target_loc[1] + 0.7, 2.35)),
        ],
        keys_rot_deg=[
            (1, (-5.0, 6.0, 14.0)),
            (frames // 2, (3.0, -4.0, 20.0)),
            (frames, (2.0, 2.0, 16.0)),
        ],
    )

    rotor = bpy.data.objects.new("VFX_HeliRotor", None)
    (col or scene.collection).objects.link(rotor)
    rotor.parent = heli_root
    rotor.location = Vector((0.0, 0.0, 1.38))
    mat_blade = bpy.data.materials.new("HeliRotorMat")
    mat_blade.use_nodes = True
    bsdf = next(n for n in mat_blade.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = (0.14, 0.15, 0.16, 1.0)
    bsdf.inputs["Metallic"].default_value = 0.75
    bsdf.inputs["Roughness"].default_value = 0.32
    for idx, rot_z in enumerate((0.0, 90.0)):
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0, 0, 0))
        blade = bpy.context.active_object
        blade.name = f"RotorBlade_{idx}"
        blade.scale = Vector((3.6, 0.16, 0.03))
        blade.rotation_euler = Euler((0.0, 0.0, math.radians(rot_z)), "XYZ")
        bpy.ops.object.transform_apply(scale=True)
        blade.parent = rotor
        if col:
            link_obj_to(blade, col)
        blade.data.materials.append(mat_blade)
    keyframe_loc_rot(rotor, keys_rot_deg=[(1, (0, 0, 0)), (frames, (0, 0, 3600.0))])

    bpy.ops.mesh.primitive_cone_add(vertices=32, radius1=1.35, radius2=0.14, depth=3.6, location=(0.0, -0.5, -1.7))
    cone = bpy.context.active_object
    cone.name = "VFX_SearchlightCone"
    cone.parent = heli_root
    cone.rotation_euler = Euler((math.radians(-16.0), 0.0, 0.0), "XYZ")
    if col:
        link_obj_to(cone, col)
    cone.data.materials.append(make_emissive_mat("SearchlightConeMat", (1.0, 0.90, 0.62), strength=1.8, alpha=0.12))

    spot = add_light(
        scene,
        "Heli_SearchlightSpot",
        "SPOT",
        Vector((0.0, -0.4, 0.2)),
        rot_deg=(16.0, 0.0, 0.0),
        energy=1100.0,
        color=(1.0, 0.93, 0.72),
        size=0.45,
        spot_deg=40.0,
        col=col,
    )
    spot.parent = heli_root
    keyframe_loc_rot(
        spot,
        keys_rot_deg=[(1, (18.0, -10.0, 0.0)), (frames // 2, (16.0, 8.0, 0.0)), (frames, (18.0, -6.0, 0.0))],
    )

    bpy.ops.mesh.primitive_torus_add(
        major_radius=2.0,
        minor_radius=0.09,
        major_segments=48,
        minor_segments=10,
        location=(target_loc[0], target_loc[1] + 0.3, 0.10),
    )
    dust = bpy.context.active_object
    dust.name = "VFX_HeliDustRing"
    if col:
        link_obj_to(dust, col)
    dust.data.materials.append(make_emissive_mat("HeliDustMat", (0.95, 0.72, 0.42), strength=1.4, alpha=0.22))
    keyframe_loc_rot(
        dust,
        keys_scale=[(1, (0.7, 0.7, 0.4)), (frames // 2, (1.25, 1.25, 0.5)), (frames, (0.8, 0.8, 0.4))],
        keys_rot_deg=[(1, (0, 0, 0)), (frames, (0, 0, 240))],
    )
    return rotor


def build_cinematic_camera(scene, keyframes, lens_mm=34.0, fstop=2.8, shake_amp=0.0, focus_loc=(0, 0, 1.3), col=None):
    target = bpy.data.objects.new(f"{scene.name}_CamTarget", None)
    (col or scene.collection).objects.link(target)
    target.location = Vector(focus_loc)

    cam_data = bpy.data.cameras.new(f"{scene.name}_Cam")
    cam_data.lens = lens_mm
    cam_data.clip_start = 0.05
    cam_data.clip_end = 220.0
    cam_data.dof.use_dof = True
    cam_data.dof.focus_object = target
    cam_data.dof.aperture_fstop = fstop

    cam = bpy.data.objects.new(f"{scene.name}_Cam", cam_data)
    (col or scene.collection).objects.link(cam)
    scene.camera = cam

    tr = cam.constraints.new(type="TRACK_TO")
    tr.target = target
    tr.track_axis = "TRACK_NEGATIVE_Z"
    tr.up_axis = "UP_Y"

    rng = random.Random(hash(scene.name) & 0xFFFF)
    for f, eye, tgt in keyframes:
        jitter = Vector((
            rng.uniform(-shake_amp, shake_amp),
            rng.uniform(-shake_amp, shake_amp),
            rng.uniform(-shake_amp, shake_amp),
        )) if shake_amp > 0.0 else Vector((0, 0, 0))
        cam.location = Vector(eye) + jitter
        cam.keyframe_insert("location", frame=f)
        target.location = Vector(tgt) + jitter * 0.4
        target.keyframe_insert("location", frame=f)

    return cam, target


def build_ice_spikes(scene, center, frames=72, col=None):
    mat_ice = bpy.data.materials.new("IceCrystalMat")
    mat_ice.use_nodes = True
    nt = mat_ice.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = (0.38, 0.86, 1.0, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.08
    if "Transmission Weight" in bsdf.inputs:
        bsdf.inputs["Transmission Weight"].default_value = 0.45
    bsdf.inputs["Emission Color"].default_value = (0.20, 0.72, 1.0, 1.0)
    bsdf.inputs["Emission Strength"].default_value = 1.4

    rng = random.Random(303)
    for i in range(10):
        ang = (i / 10.0) * math.tau + rng.uniform(-0.15, 0.15)
        r = rng.uniform(1.3, 2.5)
        px = center[0] + math.cos(ang) * r
        py = center[1] + math.sin(ang) * r
        bpy.ops.mesh.primitive_cone_add(vertices=5, radius1=0.20, radius2=0.02, depth=rng.uniform(1.1, 2.1), location=(px, py, 0.0))
        spike = bpy.context.active_object
        spike.name = f"VFX_IceSpike_{i}"
        spike.rotation_euler = Euler((rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), ang), "XYZ")
        if col:
            link_obj_to(spike, col)
        spike.data.materials.append(mat_ice)
        rise_f = 10 + (i % 5) * 4
        keyframe_loc_rot(
            spike,
            keys_loc=[(1, (px, py, -0.8)), (rise_f, (px, py, 0.60)), (frames, (px, py, 0.68))],
            keys_scale=[(1, 0.05), (rise_f, 1.0), (frames, 1.05)],
        )


def build_magma_pit(scene, loc, frames=72, col=None):
    bpy.ops.mesh.primitive_circle_add(vertices=32, radius=1.9, fill_type="NGON", location=(loc[0], loc[1], 0.05))
    pit = bpy.context.active_object
    pit.name = "VFX_MagmaPit"
    if col:
        link_obj_to(pit, col)
    pit.data.materials.append(make_emissive_mat("MagmaPitMat", (1.0, 0.28, 0.04), strength=7.5))
    keyframe_loc_rot(pit, keys_scale=[(1, 0.65), (frames // 2, 1.1), (frames, 0.85)])
    add_light(scene, "MagmaPitLight", "POINT", (loc[0], loc[1], 0.7), energy=280.0, color=(1.0, 0.34, 0.06), size=1.3, col=col)


# ---------------------------------------------------------------------------
# 21 Story Beat Scene Builders (Wide Rule-of-Thirds CinemaScope Framing)
# ---------------------------------------------------------------------------

def build_beat_scene(chapter_idx, beat_slug):
    scene_name = f"ch{chapter_idx:02d}_{beat_slug}"
    scene = bpy.data.scenes.new(scene_name)
    bpy.context.window.scene = scene
    col = make_collection(scene, f"{scene_name}_Assets")

    is_hero_beat = (chapter_idx == 1 and beat_slug == "intro") or (chapter_idx == 7 and beat_slug == "victory")
    frames = 96 if is_hero_beat else 72
    samples = 64 if is_hero_beat else 48
    configure_beat_scene(scene, frame_end=frames, samples=samples, exposure=0.0)

    env_map = {
        1: "environments/env_forest.glb",
        2: "environments/env_graveyard.glb",
        3: "environments/env_snowy_wilderness.glb",
        4: "environments/env_desert.glb",
        5: "environments/env_abandoned_village.glb",
        6: "environments/env_dark_forest.glb",
        7: "environments/env_boss_arena.glb",
    }
    place_glb(scene, env_map[chapter_idx], f"Env_{chapter_idx}", loc=(0, 0, 0), ground=False, col=col)

    # ------------------------------------------------------------------
    # CHAPTER 1: WHISPERING FOREST (Elevated 3/4 Wide Diorama Angle)
    # ------------------------------------------------------------------
    if chapter_idx == 1 and beat_slug == "intro":
        setup_world_sky(scene, (0.09, 0.16, 0.14), (0.03, 0.04, 0.08), strength=1.0)
        build_volumetric_atmosphere(scene, color=(0.52, 0.72, 0.68), fog_density=0.009, col=col)
        add_light(scene, "TwilightSun", "SUN", (6, -8, 12), rot_deg=(58, 12, -28), energy=3.2, color=(0.78, 0.92, 0.85), size=3.5, col=col)
        add_stage_key_fill(scene, (-2.6, -0.4, 0), (2.0, 1.2, 0), key_color=(0.82, 0.94, 1.0), rim_color=(1.0, 0.52, 0.88), key_energy=340.0, col=col)

        _, j_objs, _ = place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.6, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        attach_weapon_to_hero(scene, j_objs, "weapons/weapon_shotgun.glb", "JohnShotgun", col=col)
        build_muzzle_flash(scene, (-1.75, -0.25, 0.78), yaw_deg=82.0, fire_frames=(18, 42, 74), col=col)

        mj_root, _, _ = place_glb(scene, "environments/story_metusalem_jenny.glb", "MetusalemJenny", loc=(2.0, 1.2, 0.0), yaw_deg=-42.0, scale=1.05, col=col)
        keyframe_loc_rot(mj_root, keys_loc=[(1, (2.0, 1.2, 0.05)), (48, (2.05, 1.35, 0.40)), (frames, (2.1, 1.5, 0.65))])

        place_glb(scene, "environments/prop_merchant_wagon.glb", "MerchantWagon", loc=(-3.8, 3.0, 0.0), yaw_deg=30.0, col=col)
        place_glb(scene, "environments/prop_merchant_idle.glb", "MerchantIdle", loc=(-2.3, 2.5, 0.0), yaw_deg=15.0, col=col)
        place_glb(scene, "environments/prop_explosive_barrel.glb", "Barrel", loc=(4.6, 3.8, 0.0), col=col)
        build_rift_portal(scene, (2.2, 2.6, 1.75), scale=1.1, color_a=(0.55, 0.10, 1.0), color_b=(1.0, 0.18, 0.72), frames=frames, col=col)
        build_fireball_explosion(scene, (4.6, 3.8, 0.0), peak_frame=44, scale=0.88, frames=frames, col=col)
        build_weather_particles(scene, "embers", 32, frames=frames, seed=11, col=col)
        build_cinematic_camera(
            scene,
            [
                (1, (-2.6, -10.8, 4.7), (0.0, 0.8, 1.25)),
                (48, (-0.6, -10.4, 4.5), (0.1, 0.9, 1.30)),
                (frames, (1.4, -10.6, 4.8), (0.2, 1.0, 1.35)),
            ],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.04,
            col=col,
        )

    elif chapter_idx == 1 and beat_slug == "boss":
        setup_world_sky(scene, (0.24, 0.10, 0.07), (0.04, 0.03, 0.06), strength=1.0)
        build_volumetric_atmosphere(scene, color=(0.85, 0.45, 0.30), fog_density=0.009, col=col)
        add_light(scene, "SunsetSun", "SUN", (6, 8, 9), rot_deg=(115, 0, 155), energy=3.8, color=(1.0, 0.55, 0.28), size=4.0, col=col)
        add_stage_key_fill(scene, (-2.6, -0.4, 0), (1.8, 1.0, 0), key_color=(0.80, 0.90, 1.0), rim_color=(1.0, 0.50, 0.22), key_energy=360.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.6, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        build_muzzle_flash(scene, (-1.75, -0.25, 0.75), yaw_deg=82.0, fire_frames=(16, 38, 56), col=col)
        boss, _, _ = place_glb(scene, "bosses/boss_lumberjack_titan_lod0.glb", "Lumberjack", loc=(1.8, 1.0, 0.0), yaw_deg=-48.0, scale=1.15, anim_clip="Attack", col=col)
        keyframe_loc_rot(boss, keys_loc=[(1, (1.9, 1.4, 0.0)), (36, (1.6, 0.8, 0.0)), (frames, (1.8, 1.0, 0.0))])
        build_fireball_explosion(scene, (4.2, 3.2, 0.0), peak_frame=34, scale=0.85, frames=frames, col=col)
        build_weather_particles(scene, "embers", 36, frames=frames, seed=12, col=col)
        build_cinematic_camera(
            scene,
            [
                (1, (-2.2, -10.6, 4.6), (-0.1, 0.5, 1.25)),
                (36, (0.0, -10.2, 4.4), (0.0, 0.6, 1.35)),
                (frames, (1.6, -10.5, 4.7), (0.0, 0.6, 1.30)),
            ],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.05,
            col=col,
        )

    elif chapter_idx == 1 and beat_slug == "victory":
        setup_world_sky(scene, (0.95, 0.65, 0.35), (0.28, 0.45, 0.72), strength=1.2)
        build_volumetric_atmosphere(scene, color=(1.0, 0.82, 0.55), fog_density=0.008, col=col)
        add_light(scene, "DawnSun", "SUN", (8, 8, 8), rot_deg=(110, 0, 145), energy=4.5, color=(1.0, 0.82, 0.52), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.5, -0.3, 0), (1.8, 1.2, 0), key_color=(1.0, 0.94, 0.82), rim_color=(1.0, 0.75, 0.38), key_energy=300.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.5, -0.3, 0.0), yaw_deg=78.0, anim_clip="Idle", col=col)
        m_root, _, _ = place_glb(scene, "environments/story_merchant_takeoff.glb", "MerchantTakeoff", loc=(1.8, 1.2, 0.0), yaw_deg=-40.0, col=col)
        keyframe_loc_rot(m_root, keys_loc=[(1, (1.8, 1.2, 0.0)), (frames, (1.9, 1.4, 0.85))])
        build_rift_portal(scene, (4.4, 5.4, 2.0), scale=0.80, color_a=(0.35, 0.85, 0.95), color_b=(0.65, 0.35, 1.0), frames=frames, col=col)
        build_weather_particles(scene, "fireflies", 30, frames=frames, seed=13, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.2, -10.8, 4.7), (0.0, 0.8, 1.25)), (frames, (1.0, -10.4, 4.9), (0.2, 1.0, 1.40))],
            lens_mm=35.0,
            fstop=3.2,
            col=col,
        )

    # ------------------------------------------------------------------
    # CHAPTER 2: CURSED GRAVEYARD
    # ------------------------------------------------------------------
    elif chapter_idx == 2 and beat_slug == "intro":
        setup_world_sky(scene, (0.07, 0.12, 0.22), (0.01, 0.02, 0.05), strength=0.95)
        build_volumetric_atmosphere(scene, color=(0.40, 0.62, 0.92), fog_density=0.011, col=col)
        add_light(scene, "MoonSun", "SUN", (-6, 10, 14), rot_deg=(120, 0, -145), energy=2.8, color=(0.62, 0.80, 1.0), size=2.0, col=col)
        add_stage_key_fill(scene, (-2.5, -0.4, 0), (1.8, 1.4, 0), key_color=(0.65, 0.84, 1.0), rim_color=(0.38, 0.95, 1.0), key_energy=340.0, col=col)

        _, j_objs, _ = place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.5, -0.4, 0.0), yaw_deg=85.0, anim_clip="Run", col=col)
        attach_weapon_to_hero(scene, j_objs, "weapons/weapon_shotgun.glb", "JohnWpn", col=col)
        place_glb(scene, "zombies/zombie_basic_lod0.glb", "Z1", loc=(1.8, 1.2, 0.0), yaw_deg=-45.0, anim_clip="Walk", col=col)
        place_glb(scene, "zombies/zombie_fast_lod0.glb", "Z2", loc=(0.6, 2.8, 0.0), yaw_deg=-30.0, anim_clip="Run", col=col)
        place_glb(scene, "environments/prop_gravestone.glb", "Grave1", loc=(3.2, 0.2, 0.0), yaw_deg=15.0, col=col)
        build_weather_particles(scene, "wisps", 26, frames=frames, seed=21, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.2, -10.8, 4.7), (0.0, 0.8, 1.2)), (frames, (1.2, -10.4, 4.8), (0.2, 1.0, 1.25))],
            lens_mm=34.0,
            fstop=3.2,
            col=col,
        )

    elif chapter_idx == 2 and beat_slug == "boss":
        setup_world_sky(scene, (0.08, 0.16, 0.18), (0.02, 0.03, 0.06), strength=0.95)
        build_volumetric_atmosphere(scene, color=(0.38, 0.85, 0.72), fog_density=0.010, col=col)
        add_light(scene, "MoonBack", "SUN", (4, 10, 12), rot_deg=(118, 0, 160), energy=3.0, color=(0.55, 0.88, 1.0), size=2.5, col=col)
        add_light(scene, "NecroRim", "POINT", (1.6, 2.0, 2.2), energy=260.0, color=(0.32, 1.0, 0.52), size=1.4, col=col)
        add_stage_key_fill(scene, (-2.6, -0.4, 0), (1.7, 1.2, 0), key_color=(0.72, 0.90, 1.0), rim_color=(0.32, 1.0, 0.60), key_energy=360.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.6, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        build_muzzle_flash(scene, (-1.75, -0.25, 0.76), yaw_deg=82.0, fire_frames=(14, 34, 54), col=col)
        ww, _, _ = place_glb(scene, "bosses/boss_wormwolf_lod0.glb", "Wormwolf", loc=(1.7, 1.2, 0.0), yaw_deg=-48.0, scale=1.08, anim_clip="Attack", col=col)
        keyframe_loc_rot(ww, keys_loc=[(1, (1.8, 1.6, 0.0)), (28, (1.6, 1.1, 0.0)), (frames, (1.5, 1.0, 0.0))])
        build_fireball_explosion(scene, (3.8, 3.0, 0.0), peak_frame=28, scale=0.80, frames=frames, col=col)
        build_weather_particles(scene, "wisps", 24, frames=frames, seed=22, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.6, 4.6), (0.0, 0.6, 1.25)), (28, (0.0, -10.2, 4.4), (0.1, 0.7, 1.30)), (frames, (1.5, -10.5, 4.7), (0.1, 0.6, 1.25))],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.05,
            col=col,
        )

    elif chapter_idx == 2 and beat_slug == "victory":
        setup_world_sky(scene, (0.28, 0.36, 0.52), (0.06, 0.09, 0.16), strength=1.05)
        build_volumetric_atmosphere(scene, color=(0.65, 0.78, 0.95), fog_density=0.008, col=col)
        add_light(scene, "MoonSun", "SUN", (6, 8, 10), rot_deg=(115, 0, 140), energy=3.4, color=(0.82, 0.90, 1.0), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.4, -0.3, 0), (1.8, 1.2, 0), key_color=(0.82, 0.90, 1.0), rim_color=(1.0, 0.78, 0.35), key_energy=320.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.4, -0.3, 0.0), yaw_deg=78.0, anim_clip="Idle", col=col)
        place_glb(scene, "environments/story_merchant_landing.glb", "MerchantLand", loc=(1.9, 1.2, 0.0), yaw_deg=-38.0, col=col)
        place_glb(scene, "weapons/loot_chest.glb", "Chest", loc=(0.0, 0.4, 0.0), yaw_deg=15.0, scale=1.2, col=col)
        add_light(scene, "ChestGlow", "POINT", (0.0, 0.4, 0.8), energy=180.0, color=(1.0, 0.78, 0.22), size=0.6, col=col)
        build_weather_particles(scene, "wisps", 18, frames=frames, seed=23, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.1, -10.6, 4.7), (0.0, 0.6, 1.15)), (frames, (1.1, -10.2, 4.8), (0.1, 0.7, 1.20))],
            lens_mm=34.0,
            fstop=3.2,
            col=col,
        )

    # ------------------------------------------------------------------
    # CHAPTER 3: SNOWY WILDERNESS
    # ------------------------------------------------------------------
    elif chapter_idx == 3 and beat_slug == "intro":
        setup_world_sky(scene, (0.25, 0.55, 0.75), (0.04, 0.14, 0.28), strength=1.1)
        build_volumetric_atmosphere(scene, color=(0.68, 0.86, 1.0), fog_density=0.009, col=col)
        add_light(scene, "AuroraSun", "SUN", (-6, 8, 10), rot_deg=(112, 0, -140), energy=3.5, color=(0.68, 0.94, 1.0), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.4, -0.3, 0), (1.6, 0.6, 0), key_color=(0.86, 0.94, 1.0), rim_color=(0.45, 0.88, 1.0), key_energy=320.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.4, -0.3, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        build_muzzle_flash(scene, (-1.6, -0.15, 0.75), yaw_deg=82.0, fire_frames=(18, 42), col=col)
        place_glb(scene, "characters/santa_hero_lod0.glb", "Santa", loc=(1.6, 0.6, 0.0), yaw_deg=-45.0, anim_clip="Special", col=col)
        build_weather_particles(scene, "snow", 65, frames=frames, seed=31, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.6, 4.6), (0.0, 0.2, 1.2)), (frames, (1.2, -10.2, 4.8), (0.1, 0.3, 1.25))],
            lens_mm=34.0,
            fstop=3.2,
            col=col,
        )

    elif chapter_idx == 3 and beat_slug == "boss":
        setup_world_sky(scene, (0.16, 0.42, 0.65), (0.03, 0.08, 0.20), strength=1.0)
        build_volumetric_atmosphere(scene, color=(0.52, 0.86, 1.0), fog_density=0.010, col=col)
        add_light(scene, "FrostSun", "SUN", (6, 8, 12), rot_deg=(116, 0, 150), energy=3.4, color=(0.62, 0.90, 1.0), size=3.0, col=col)
        add_light(scene, "FrostGlow", "POINT", (1.7, 1.2, 1.6), energy=280.0, color=(0.25, 0.82, 1.0), size=1.2, col=col)
        add_stage_key_fill(scene, (-2.5, -0.4, 0), (1.7, 1.2, 0), key_color=(0.82, 0.94, 1.0), rim_color=(0.32, 0.88, 1.0), key_energy=360.0, col=col)

        place_glb(scene, "characters/santa_hero_lod0.glb", "Santa", loc=(-2.5, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        place_glb(scene, "bosses/boss_winter_general_lod0.glb", "WinterGen", loc=(1.7, 1.2, 0.0), yaw_deg=-48.0, scale=1.15, anim_clip="Attack", col=col)
        build_ice_spikes(scene, (1.7, 1.2, 0.0), frames=frames, col=col)
        build_weather_particles(scene, "snow", 70, frames=frames, seed=32, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.7, 4.6), (0.0, 0.5, 1.25)), (frames, (1.4, -10.3, 4.8), (0.2, 0.7, 1.30))],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.04,
            col=col,
        )

    elif chapter_idx == 3 and beat_slug == "victory":
        setup_world_sky(scene, (0.85, 0.68, 0.52), (0.22, 0.42, 0.68), strength=1.15)
        build_volumetric_atmosphere(scene, color=(0.95, 0.86, 0.78), fog_density=0.008, col=col)
        add_light(scene, "WarmSnowSun", "SUN", (7, 9, 9), rot_deg=(110, 0, 140), energy=4.0, color=(1.0, 0.84, 0.65), size=2.2, col=col)
        add_stage_key_fill(scene, (-2.2, -0.3, 0), (1.5, 0.3, 0), key_color=(1.0, 0.94, 0.86), rim_color=(1.0, 0.75, 0.45), key_energy=280.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.2, -0.3, 0.0), yaw_deg=76.0, anim_clip="Idle", col=col)
        place_glb(scene, "characters/santa_hero_lod0.glb", "Santa", loc=(1.5, 0.3, 0.0), yaw_deg=-76.0, anim_clip="Special", col=col)
        build_weather_particles(scene, "snow", 30, frames=frames, seed=33, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-1.9, -10.4, 4.6), (-0.1, 0.0, 1.2)), (frames, (1.1, -10.1, 4.7), (0.0, 0.1, 1.25))],
            lens_mm=35.0,
            fstop=3.2,
            col=col,
        )

    # ------------------------------------------------------------------
    # CHAPTER 4: SCORCHED DESERT
    # ------------------------------------------------------------------
    elif chapter_idx == 4 and beat_slug == "intro":
        setup_world_sky(scene, (0.98, 0.52, 0.18), (0.35, 0.12, 0.10), strength=1.2)
        build_volumetric_atmosphere(scene, color=(0.98, 0.68, 0.36), fog_density=0.009, col=col)
        add_light(scene, "DesertSun", "SUN", (8, 9, 7), rot_deg=(106, 0, 138), energy=4.4, color=(1.0, 0.68, 0.34), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.3, -0.3, 0), (1.5, 0.5, 0), key_color=(1.0, 0.90, 0.75), rim_color=(1.0, 0.52, 0.18), key_energy=320.0, col=col)

        _, jerry_objs, _ = place_glb(scene, "characters/jerry_hero_lod0.glb", "Jerry", loc=(1.5, 0.5, 0.0), yaw_deg=-72.0, anim_clip="Shoot", col=col)
        attach_weapon_to_hero(scene, jerry_objs, "weapons/weapon_super_shotgun.glb", "JerrySG", col=col)
        build_muzzle_flash(scene, (0.8, 0.7, 0.78), yaw_deg=-72.0, fire_frames=(16, 36, 56), col=col)
        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.3, -0.3, 0.0), yaw_deg=78.0, anim_clip="Idle", col=col)
        place_glb(scene, "environments/prop_explosive_barrel.glb", "DesertBarrel", loc=(4.2, 3.6, 0.0), col=col)
        build_fireball_explosion(scene, (4.2, 3.6, 0.0), peak_frame=32, scale=0.85, frames=frames, col=col)
        build_weather_particles(scene, "sand", 45, frames=frames, seed=41, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.6, 4.6), (0.0, 0.4, 1.2)), (frames, (1.3, -10.2, 4.8), (0.2, 0.6, 1.25))],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.04,
            col=col,
        )

    elif chapter_idx == 4 and beat_slug == "boss":
        setup_world_sky(scene, (0.95, 0.38, 0.12), (0.24, 0.06, 0.06), strength=1.15)
        build_volumetric_atmosphere(scene, color=(0.95, 0.55, 0.25), fog_density=0.009, col=col)
        add_light(scene, "BlazeSun", "SUN", (6, 10, 8), rot_deg=(108, 0, 152), energy=4.2, color=(1.0, 0.55, 0.22), size=3.0, col=col)
        add_stage_key_fill(scene, (-2.6, -0.4, 0), (1.7, 1.2, 0), key_color=(1.0, 0.86, 0.68), rim_color=(1.0, 0.45, 0.15), key_energy=340.0, col=col)

        place_glb(scene, "characters/jerry_hero_lod0.glb", "Jerry", loc=(-2.6, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        build_muzzle_flash(scene, (-1.75, -0.25, 0.75), yaw_deg=82.0, fire_frames=(12, 32, 50), col=col)
        cg, _, _ = place_glb(scene, "bosses/boss_cossack_general_lod0.glb", "CossackGen", loc=(1.7, 1.2, 0.0), yaw_deg=-48.0, scale=1.16, anim_clip="Attack", col=col)
        keyframe_loc_rot(cg, keys_loc=[(1, (1.9, 1.8, 0.0)), (38, (1.6, 1.0, 0.0)), (frames, (1.7, 1.2, 0.0))])
        build_fireball_explosion(scene, (-0.5, 4.0, 0.0), peak_frame=24, scale=0.80, frames=frames, col=col)
        build_fireball_explosion(scene, (4.0, 3.4, 0.0), peak_frame=48, scale=0.85, frames=frames, col=col)
        build_weather_particles(scene, "sand", 55, frames=frames, seed=42, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.6, 4.6), (0.0, 0.6, 1.25)), (frames, (1.4, -10.2, 4.8), (0.2, 0.8, 1.30))],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.05,
            col=col,
        )

    elif chapter_idx == 4 and beat_slug == "victory":
        setup_world_sky(scene, (0.95, 0.45, 0.20), (0.18, 0.10, 0.16), strength=1.15)
        build_volumetric_atmosphere(scene, color=(0.90, 0.62, 0.42), fog_density=0.008, col=col)
        add_light(scene, "DuskSun", "SUN", (7, 9, 6), rot_deg=(104, 0, 145), energy=4.0, color=(1.0, 0.60, 0.28), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.2, -0.3, 0), (1.6, 0.4, 0), key_color=(1.0, 0.88, 0.72), rim_color=(1.0, 0.55, 0.25), key_energy=300.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.2, -0.3, 0.0), yaw_deg=76.0, anim_clip="Idle", col=col)
        place_glb(scene, "characters/jerry_hero_lod0.glb", "Jerry", loc=(1.6, 0.4, 0.0), yaw_deg=-76.0, anim_clip="Idle", col=col)
        build_weather_particles(scene, "embers", 30, frames=frames, seed=43, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-1.9, -10.5, 4.6), (0.0, 0.1, 1.2)), (frames, (1.1, -10.1, 4.7), (0.1, 0.2, 1.25))],
            lens_mm=35.0,
            fstop=3.2,
            col=col,
        )

    # ------------------------------------------------------------------
    # CHAPTER 5: ABANDONED VILLAGE
    # ------------------------------------------------------------------
    elif chapter_idx == 5 and beat_slug == "intro":
        setup_world_sky(scene, (0.12, 0.08, 0.16), (0.02, 0.02, 0.05), strength=0.95)
        build_volumetric_atmosphere(scene, color=(0.65, 0.42, 0.48), fog_density=0.010, col=col)
        add_light(scene, "MoonSun", "SUN", (-6, 10, 12), rot_deg=(118, 0, -145), energy=2.8, color=(0.68, 0.78, 1.0), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.5, -0.4, 0), (1.7, 1.3, 0), key_color=(0.78, 0.86, 1.0), rim_color=(1.0, 0.38, 0.14), key_energy=360.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.5, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        build_muzzle_flash(scene, (-1.65, -0.25, 0.75), yaw_deg=82.0, fire_frames=(22, 46), col=col)
        pm, _, _ = place_glb(scene, "environments/story_pit_monster.glb", "PitMonster", loc=(1.7, 1.3, 0.0), yaw_deg=-42.0, scale=1.08, col=col)
        keyframe_loc_rot(pm, keys_loc=[(1, (1.7, 1.3, -0.8)), (36, (1.7, 1.3, 0.0)), (frames, (1.65, 1.25, 0.08))])
        build_magma_pit(scene, (1.7, 1.3, 0.0), frames=frames, col=col)
        build_weather_particles(scene, "embers", 38, frames=frames, seed=51, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.1, -10.7, 4.7), (0.0, 0.6, 1.2)), (frames, (1.3, -10.3, 4.8), (0.2, 0.8, 1.3))],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.04,
            col=col,
        )

    elif chapter_idx == 5 and beat_slug == "boss":
        setup_world_sky(scene, (0.06, 0.14, 0.24), (0.01, 0.03, 0.07), strength=0.95)
        build_volumetric_atmosphere(scene, color=(0.45, 0.75, 1.0), fog_density=0.010, col=col)
        add_light(scene, "StormMoon", "SUN", (-5, 8, 12), rot_deg=(118, 0, -145), energy=2.8, color=(0.62, 0.82, 1.0), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.6, -0.4, 0), (1.7, 1.2, 0), key_color=(0.68, 0.86, 1.0), rim_color=(0.42, 0.90, 1.0), key_energy=380.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.6, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        build_muzzle_flash(scene, (-1.75, -0.25, 0.76), yaw_deg=82.0, fire_frames=(14, 42), col=col)
        place_glb(scene, "bosses/boss_frankenstein_lod0.glb", "Frankenstein", loc=(1.7, 1.2, 0.0), yaw_deg=-48.0, scale=1.18, anim_clip="Attack", col=col)
        build_lightning_bolt(scene, (2.4, 1.8, 9.5), (1.7, 1.2, 1.9), (12, 34, 54), color=(0.42, 0.90, 1.0), seed=501, col=col)
        build_lightning_bolt(scene, (0.2, 2.5, 9.5), (1.6, 1.3, 1.7), (14, 36, 56), color=(0.65, 0.95, 1.0), seed=502, col=col)
        build_weather_particles(scene, "rain", 50, frames=frames, seed=52, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.8, 4.7), (0.0, 0.6, 1.3)), (34, (0.0, -10.4, 4.5), (0.1, 0.7, 1.4)), (frames, (1.5, -10.6, 4.8), (0.1, 0.7, 1.35))],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.06,
            col=col,
        )

    elif chapter_idx == 5 and beat_slug == "victory":
        setup_world_sky(scene, (0.25, 0.32, 0.45), (0.05, 0.08, 0.14), strength=1.05)
        build_volumetric_atmosphere(scene, color=(0.72, 0.82, 0.95), fog_density=0.008, col=col)
        add_light(scene, "MoonSun", "SUN", (6, 8, 10), rot_deg=(112, 0, 140), energy=3.4, color=(0.82, 0.90, 1.0), size=2.2, col=col)
        add_stage_key_fill(scene, (-2.4, -0.3, 0), (1.8, 1.2, 0), key_color=(0.85, 0.92, 1.0), rim_color=(1.0, 0.72, 0.32), key_energy=320.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.4, -0.3, 0.0), yaw_deg=78.0, anim_clip="Idle", col=col)
        place_glb(scene, "environments/story_merchant_landing.glb", "MerchantLand", loc=(1.8, 1.2, 0.0), yaw_deg=-38.0, col=col)
        add_light(scene, "WagonWarm", "POINT", (1.6, 1.0, 1.4), energy=220.0, color=(1.0, 0.68, 0.25), size=0.8, col=col)
        build_weather_particles(scene, "embers", 22, frames=frames, seed=53, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.6, 4.7), (0.0, 0.6, 1.2)), (frames, (1.2, -10.2, 4.8), (0.1, 0.7, 1.25))],
            lens_mm=34.0,
            fstop=3.2,
            col=col,
        )

    # ------------------------------------------------------------------
    # CHAPTER 6: DARK FOREST
    # ------------------------------------------------------------------
    elif chapter_idx == 6 and beat_slug == "intro":
        setup_world_sky(scene, (0.05, 0.12, 0.14), (0.01, 0.02, 0.04), strength=0.92)
        build_volumetric_atmosphere(scene, color=(0.35, 0.72, 0.62), fog_density=0.011, col=col)
        add_light(scene, "ForestMoon", "SUN", (-5, 8, 12), rot_deg=(120, 0, -145), energy=2.8, color=(0.50, 0.88, 0.82), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.2, -0.3, 0), (1.6, 1.4, 0), key_color=(0.62, 0.90, 0.85), rim_color=(0.68, 0.45, 1.0), key_energy=340.0, col=col)

        _, j_objs, _ = place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.2, -0.3, 0.0), yaw_deg=85.0, anim_clip="Run", col=col)
        attach_weapon_to_hero(scene, j_objs, "weapons/weapon_assault_rifle.glb", "JohnAR", col=col)
        build_lightning_bolt(scene, (-0.8, 5.0, 9.5), (0.0, 4.5, 0.2), (18, 48), color=(0.72, 0.45, 1.0), seed=601, col=col)
        build_weather_particles(scene, "rain", 55, frames=frames, seed=61, col=col)
        build_weather_particles(scene, "fireflies", 30, frames=frames, seed=62, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.5, 4.6), (0.0, 0.6, 1.2)), (frames, (1.2, -10.1, 4.7), (0.1, 0.8, 1.25))],
            lens_mm=34.0,
            fstop=3.2,
            col=col,
        )

    elif chapter_idx == 6 and beat_slug == "boss":
        setup_world_sky(scene, (0.12, 0.05, 0.22), (0.02, 0.01, 0.05), strength=0.95)
        build_volumetric_atmosphere(scene, color=(0.52, 0.95, 0.45), fog_density=0.010, col=col)
        add_light(scene, "NecroMoon", "SUN", (5, 9, 12), rot_deg=(118, 0, 150), energy=3.0, color=(0.68, 0.50, 1.0), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.6, -0.4, 0), (1.7, 1.2, 0), key_color=(0.75, 0.82, 1.0), rim_color=(0.35, 1.0, 0.48), key_energy=360.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.6, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        build_muzzle_flash(scene, (-1.75, -0.25, 0.76), yaw_deg=82.0, fire_frames=(16, 38, 58), col=col)
        nl, _, _ = place_glb(scene, "bosses/boss_necromancer_lord_lod0.glb", "NecroLord", loc=(1.7, 1.2, 0.0), yaw_deg=-45.0, scale=1.08, anim_clip="Idle", col=col)
        keyframe_loc_rot(nl, keys_loc=[(1, (1.7, 1.2, 0.05)), (36, (1.7, 1.2, 0.35)), (frames, (1.7, 1.2, 0.08))])
        build_rift_portal(scene, (1.8, 2.2, 1.4), scale=0.80, color_a=(0.25, 1.0, 0.35), color_b=(0.65, 0.15, 1.0), frames=frames, col=col)
        build_lightning_bolt(scene, (1.7, 1.2, 8.5), (1.7, 1.2, 1.6), (20, 46), color=(0.45, 1.0, 0.55), seed=602, col=col)
        build_weather_particles(scene, "rain", 50, frames=frames, seed=63, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -11.2, 4.9), (0.0, 0.7, 1.35)), (frames, (1.4, -10.8, 5.1), (0.2, 0.9, 1.40))],
            lens_mm=33.0,
            fstop=3.2,
            shake_amp=0.04,
            col=col,
        )

    elif chapter_idx == 6 and beat_slug == "victory":
        setup_world_sky(scene, (0.65, 0.18, 0.18), (0.08, 0.02, 0.05), strength=1.1)
        build_volumetric_atmosphere(scene, color=(0.92, 0.38, 0.32), fog_density=0.009, col=col)
        add_light(scene, "CrimsonSun", "SUN", (6, 9, 9), rot_deg=(110, 0, 145), energy=3.8, color=(1.0, 0.45, 0.35), size=2.5, col=col)
        add_stage_key_fill(scene, (-2.4, -0.4, 0), (1.7, 1.6, 0), key_color=(1.0, 0.85, 0.78), rim_color=(1.0, 0.38, 0.25), key_energy=320.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.4, -0.4, 0.0), yaw_deg=82.0, anim_clip="Run", col=col)
        build_fireball_explosion(scene, (1.8, 2.2, 0.3), peak_frame=28, scale=0.95, frames=frames, col=col)
        build_weather_particles(scene, "embers", 40, frames=frames, seed=64, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -10.6, 4.7), (0.0, 0.7, 1.2)), (frames, (1.2, -10.2, 4.8), (0.2, 0.9, 1.25))],
            lens_mm=34.0,
            fstop=3.2,
            shake_amp=0.04,
            col=col,
        )

    # ------------------------------------------------------------------
    # CHAPTER 7: NECRO BOSS ARENA & FINAL RESCUE
    # ------------------------------------------------------------------
    elif chapter_idx == 7 and beat_slug == "intro":
        setup_world_sky(scene, (0.58, 0.10, 0.08), (0.06, 0.01, 0.03), strength=1.05)
        build_volumetric_atmosphere(scene, color=(0.95, 0.32, 0.18), fog_density=0.009, col=col)
        add_light(scene, "HellSun", "SUN", (6, 9, 9), rot_deg=(112, 0, 148), energy=3.8, color=(1.0, 0.42, 0.25), size=3.0, col=col)
        add_stage_key_fill(scene, (-2.5, -0.4, 0), (1.8, 1.3, 0), key_color=(1.0, 0.84, 0.72), rim_color=(1.0, 0.32, 0.22), key_energy=340.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.5, -0.4, 0.0), yaw_deg=82.0, anim_clip="Idle", col=col)
        place_glb(scene, "environments/story_metusalem_jenny.glb", "MetusalemJenny", loc=(1.8, 1.3, 0.0), yaw_deg=-42.0, scale=1.1, col=col)
        build_rift_portal(scene, (1.9, 2.7, 1.75), scale=1.15, color_a=(0.75, 0.12, 1.0), color_b=(1.0, 0.25, 0.12), frames=frames, col=col)
        build_fireball_explosion(scene, (-4.0, 4.0, 0.0), peak_frame=24, scale=0.80, frames=frames, col=col)
        build_fireball_explosion(scene, (4.4, 3.6, 0.0), peak_frame=48, scale=0.85, frames=frames, col=col)
        build_weather_particles(scene, "embers", 45, frames=frames, seed=71, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.1, -11.4, 5.0), (0.0, 0.7, 1.40)), (frames, (1.4, -11.0, 5.2), (0.2, 0.9, 1.45))],
            lens_mm=33.0,
            fstop=3.2,
            col=col,
        )

    elif chapter_idx == 7 and beat_slug == "boss":
        setup_world_sky(scene, (0.42, 0.06, 0.18), (0.04, 0.01, 0.05), strength=1.05)
        build_volumetric_atmosphere(scene, color=(0.82, 0.28, 0.65), fog_density=0.009, col=col)
        add_light(scene, "BossSun", "SUN", (5, 9, 10), rot_deg=(115, 0, 152), energy=3.6, color=(1.0, 0.45, 0.72), size=3.0, col=col)
        add_stage_key_fill(scene, (-2.6, -0.4, 0), (1.8, 1.3, 0), key_color=(1.0, 0.85, 0.80), rim_color=(0.88, 0.35, 1.0), key_energy=360.0, col=col)

        _, j_objs, _ = place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.6, -0.4, 0.0), yaw_deg=82.0, anim_clip="Shoot", col=col)
        attach_weapon_to_hero(scene, j_objs, "weapons/weapon_dw_shotgun.glb", "JohnDW", col=col)
        build_muzzle_flash(scene, (-1.75, -0.25, 0.78), yaw_deg=82.0, fire_frames=(10, 26, 44, 60), col=col)

        met, _, _ = place_glb(scene, "bosses/boss_metusalem_lod0.glb", "Metusalem", loc=(1.8, 1.3, 0.0), yaw_deg=-45.0, scale=1.18, anim_clip="Attack", col=col)
        keyframe_loc_rot(met, keys_loc=[(1, (1.8, 1.3, 0.0)), (36, (1.8, 1.3, 0.28)), (frames, (1.8, 1.3, 0.0))])
        build_lightning_bolt(scene, (1.8, 1.3, 8.8), (1.8, 1.3, 1.8), (16, 42, 62), color=(0.85, 0.32, 1.0), seed=702, col=col)
        build_fireball_explosion(scene, (3.8, 3.4, 0.0), peak_frame=36, scale=0.85, frames=frames, col=col)
        build_weather_particles(scene, "embers", 45, frames=frames, seed=72, col=col)
        build_cinematic_camera(
            scene,
            [(1, (-2.0, -11.3, 4.9), (0.0, 0.7, 1.35)), (36, (0.0, -10.9, 4.7), (0.1, 0.8, 1.40)), (frames, (1.5, -11.1, 5.0), (0.1, 0.8, 1.38))],
            lens_mm=33.0,
            fstop=3.2,
            shake_amp=0.05,
            col=col,
        )

    elif chapter_idx == 7 and beat_slug == "victory":
        setup_world_sky(scene, (0.98, 0.58, 0.24), (0.20, 0.32, 0.58), strength=1.15)
        build_volumetric_atmosphere(scene, color=(1.0, 0.72, 0.42), fog_density=0.008, col=col)
        add_light(scene, "FinaleDawn", "SUN", (8, 9, 8), rot_deg=(108, 0, 142), energy=4.4, color=(1.0, 0.78, 0.46), size=2.2, col=col)
        add_stage_key_fill(scene, (-2.4, -0.4, 0), (1.0, 1.6, 0), key_color=(1.0, 0.92, 0.78), rim_color=(1.0, 0.65, 0.32), key_energy=320.0, col=col)

        place_glb(scene, "characters/john_hero_lod0.glb", "John", loc=(-2.3, -0.4, 0.0), yaw_deg=72.0, anim_clip="Idle", col=col)
        place_glb(scene, "characters/jenny_hunter_lod0.glb", "Jenny", loc=(-1.0, -0.1, 0.0), yaw_deg=55.0, anim_clip="Special", col=col)
        heli_root, _, _ = place_glb(scene, "environments/story_helicopter.glb", "RescueChopper", loc=(1.1, 2.0, 2.3), yaw_deg=-24.0, scale=1.18, ground=False, col=col)
        build_helicopter_vfx(scene, heli_root, (1.1, 1.5, 0.0), frames=frames, col=col)
        build_fireball_explosion(scene, (-4.4, 4.8, 0.0), peak_frame=44, scale=0.95, frames=frames, col=col)
        build_weather_particles(scene, "embers", 45, frames=frames, seed=73, col=col)
        build_cinematic_camera(
            scene,
            [
                (1, (-2.2, -11.6, 4.7), (0.0, 0.7, 1.45)),
                (48, (0.0, -11.2, 4.5), (0.1, 0.8, 1.55)),
                (frames, (1.6, -11.4, 4.8), (0.1, 0.9, 1.50)),
            ],
            lens_mm=32.0,
            fstop=3.2,
            shake_amp=0.04,
            col=col,
        )

    return scene


def build_chapter(chapter_idx, pack_blends=True, local_eevee_keyframe=False):
    clear_all()
    beat_scenes = []
    for beat_slug in ("intro", "boss", "victory"):
        sc = build_beat_scene(chapter_idx, beat_slug)
        beat_scenes.append((beat_slug, sc))

    default_sc = bpy.data.scenes.get("Scene")
    if default_sc and len(bpy.data.scenes) > 1:
        bpy.data.scenes.remove(default_sc)

    if pack_blends:
        try:
            bpy.ops.file.pack_all()
        except Exception as exc:
            print(f"[WARN] pack_all ch{chapter_idx:02d}: {exc}")
        out_blend = os.path.join(CINEMATICS_BLEND_DIR, CHAPTER_FILES[chapter_idx])
        bpy.ops.wm.save_as_mainfile(filepath=out_blend)
        print(f"SAVED_BLEND: {out_blend}")

    if local_eevee_keyframe:
        for beat_slug, sc in beat_scenes:
            bpy.context.window.scene = sc
            prev_engine = sc.render.engine
            sc.render.engine = "BLENDER_EEVEE"
            if hasattr(sc.eevee, "taa_render_samples"):
                sc.eevee.taa_render_samples = 16
            sc.render.image_settings.file_format = "PNG"
            sc.frame_set(sc.frame_end // 2)
            out_png = os.path.join(PREVIEWS_DIR, f"ch{chapter_idx:02d}_{beat_slug}.png")
            sc.render.filepath = out_png
            bpy.ops.render.render(write_still=True)
            print(f"PREVIEW_PNG: {out_png}")
            sc.render.engine = prev_engine
            sc.render.image_settings.file_format = "JPEG"


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    p = argparse.ArgumentParser()
    p.add_argument("--pack-blends", action="store_true")
    p.add_argument("--local-eevee-keyframe", action="store_true")
    p.add_argument("--chapters", nargs="*", type=int, default=[1, 2, 3, 4, 5, 6, 7])
    return p.parse_args(argv)


def main():
    args = parse_args()
    for ch in args.chapters:
        if ch in CHAPTER_FILES:
            build_chapter(ch, pack_blends=args.pack_blends, local_eevee_keyframe=args.local_eevee_keyframe)


if __name__ == "__main__":
    main()
