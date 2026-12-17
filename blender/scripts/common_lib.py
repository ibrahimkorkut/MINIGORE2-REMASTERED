"""Shared Blender 5.2 procedural modeling, rigging, UV, animation, and GLB export helpers
for Minigore 2: Zombies Remastered.
"""

import math
import os
import bpy
import bmesh
from mathutils import Euler, Matrix, Vector

PROJECT_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
ASSETS_DIR = os.path.join(PROJECT_ROOT, "assets")
BLENDER_DIR = os.path.join(PROJECT_ROOT, "blender")
TEXTURES_DIR = os.path.join(BLENDER_DIR, "textures")
EXPORTS_DIR = os.path.join(BLENDER_DIR, "exports")
PREVIEWS_DIR = os.path.join(EXPORTS_DIR, "previews")

HUMANOID_BONE_NAMES = [
    "Root",
    "Pelvis",
    "Spine",
    "Chest",
    "Head",
    "Arm_L",
    "Forearm_L",
    "Arm_R",
    "Forearm_R",
    "WeaponSocket",
    "Thigh_L",
    "Shin_L",
    "Thigh_R",
    "Shin_R",
]

STANDARD_ANIMATIONS = [
    "Idle",
    "Walk",
    "Run",
    "Shoot",
    "Reload",
    "Attack",
    "Hit",
    "Death",
    "Special",
]


def ensure_dir(path):
    os.makedirs(path, exist_ok=True)
    return path


def rel_asset_path(abs_path):
    return os.path.relpath(abs_path, PROJECT_ROOT).replace("\\", "/")


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    if scene.world is None:
        world = bpy.data.worlds.new("World")
        scene.world = world
    return scene


def make_material(
    name,
    base_color,
    metallic=0.0,
    roughness=0.6,
    emission=(0.0, 0.0, 0.0),
    emission_strength=0.0,
):
    """Create or reuse a Principled BSDF material verified for Blender 5.2."""
    mat = bpy.data.materials.get(name)
    if mat is None:
        mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")

    if len(base_color) == 3:
        rgba = (float(base_color[0]), float(base_color[1]), float(base_color[2]), 1.0)
    else:
        rgba = tuple(float(c) for c in base_color)
    bsdf.inputs["Base Color"].default_value = rgba
    bsdf.inputs["Metallic"].default_value = float(metallic)
    bsdf.inputs["Roughness"].default_value = float(roughness)

    if len(emission) == 3:
        em_rgba = (float(emission[0]), float(emission[1]), float(emission[2]), 1.0)
    else:
        em_rgba = tuple(float(c) for c in emission)
    bsdf.inputs["Emission Color"].default_value = em_rgba
    bsdf.inputs["Emission Strength"].default_value = float(emission_strength)
    return mat


def make_textured_material(
    name,
    tex_filename,
    roughness=0.58,
    metallic=0.0,
    emission=(0.0, 0.0, 0.0),
    emission_strength=0.0,
    normal_filename=None,
    orm_filename=None,
    normal_strength=1.0,
):
    """Create or reuse a Principled BSDF material with packed sRGB albedo, optional normal & ORM maps."""
    mat = bpy.data.materials.get(name)
    if mat is None:
        mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")

    # Remove stale texture/helper nodes if material is being reconfigured
    for node in list(nt.nodes):
        if node.type in ("TEX_IMAGE", "NORMAL_MAP", "SEPARATE_COLOR", "SEPXYZ"):
            nt.nodes.remove(node)

    def _resolve_tex(fname):
        p = os.path.join(TEXTURES_DIR, fname)
        if not os.path.exists(p):
            alt = os.path.join(ASSETS_DIR, "textures", fname)
            if os.path.exists(alt):
                p = alt
            else:
                raise FileNotFoundError(f"Missing texture file: {p}")
        return p

    def _load_packed(fname, colorspace="sRGB"):
        img = bpy.data.images.load(_resolve_tex(fname), check_existing=True)
        try:
            img.colorspace_settings.name = colorspace
        except Exception:
            pass
        if img.packed_file is None:
            img.pack()
        return img

    img = _load_packed(tex_filename, "sRGB")
    tex_node = nt.nodes.new("ShaderNodeTexImage")
    tex_node.image = img
    tex_node.extension = "REPEAT"
    tex_node.location = (-340, 260)

    # Pure white multiplier on Base Color so packed texture displays at true saturation
    bsdf.inputs["Base Color"].default_value = (1.0, 1.0, 1.0, 1.0)
    nt.links.new(tex_node.outputs["Color"], bsdf.inputs["Base Color"])

    bsdf.inputs["Metallic"].default_value = float(metallic)
    bsdf.inputs["Roughness"].default_value = float(roughness)

    if normal_filename:
        n_img = _load_packed(normal_filename, "Non-Color")
        n_tex = nt.nodes.new("ShaderNodeTexImage")
        n_tex.image = n_img
        n_tex.extension = "REPEAT"
        n_tex.location = (-520, -260)
        n_map = nt.nodes.new("ShaderNodeNormalMap")
        n_map.inputs["Strength"].default_value = float(normal_strength)
        n_map.location = (-240, -260)
        nt.links.new(n_tex.outputs["Color"], n_map.inputs["Color"])
        nt.links.new(n_map.outputs["Normal"], bsdf.inputs["Normal"])

    if orm_filename:
        orm_img = _load_packed(orm_filename, "Non-Color")
        orm_tex = nt.nodes.new("ShaderNodeTexImage")
        orm_tex.image = orm_img
        orm_tex.extension = "REPEAT"
        orm_tex.location = (-520, -40)
        sep = nt.nodes.new("ShaderNodeSeparateColor")
        sep.location = (-260, -40)
        nt.links.new(orm_tex.outputs["Color"], sep.inputs["Color"])
        nt.links.new(sep.outputs["Green"], bsdf.inputs["Roughness"])
        nt.links.new(sep.outputs["Blue"], bsdf.inputs["Metallic"])

        # Connect Red channel (AO) to glTF Material Output node so glTF exporter packs occlusionTexture!
        gltf_out = None
        for n in nt.nodes:
            if n.type == "GROUP" and n.node_tree and "glTF Material Output" in n.node_tree.name:
                gltf_out = n
                break
        if gltf_out is None:
            ng = bpy.data.node_groups.get("glTF Material Output")
            if ng is None:
                ng = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
                ng.interface.new_socket(name="Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
            gltf_out = nt.nodes.new("ShaderNodeGroup")
            gltf_out.node_tree = ng
            gltf_out.location = (80, -180)
        if "Occlusion" in gltf_out.inputs:
            nt.links.new(sep.outputs["Red"], gltf_out.inputs["Occlusion"])

    if len(emission) == 3:
        em_rgba = (float(emission[0]), float(emission[1]), float(emission[2]), 1.0)
    else:
        em_rgba = tuple(float(c) for c in emission)
    bsdf.inputs["Emission Color"].default_value = em_rgba
    bsdf.inputs["Emission Strength"].default_value = float(emission_strength)
    return mat


def apply_box_uv(bm, scale=1.0):
    """Assign deterministic box-projected UVs directly in bmesh (headless-safe)."""
    uv_layer = bm.loops.layers.uv.verify()
    bm.faces.ensure_lookup_table()
    for face in bm.faces:
        n = face.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in face.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                u, v = co.x * scale, co.y * scale
            elif ax >= ay and ax >= az:
                u, v = co.y * scale, co.z * scale
            else:
                u, v = co.x * scale, co.z * scale
            loop[uv_layer].uv = (u * 0.5 + 0.5, v * 0.5 + 0.5)


def _finalize_bmesh_object(
    name,
    bm,
    location=(0.0, 0.0, 0.0),
    rotation=(0.0, 0.0, 0.0),
    material=None,
    collection=None,
    uv_scale=1.0,
    smooth=True,
    skip_box_uv=False,
    skip_recalc_normals=False,
):
    if not skip_recalc_normals:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if not skip_box_uv:
        apply_box_uv(bm, scale=uv_scale)

    mesh = bpy.data.meshes.new(name + "_MeshData")
    bm.to_mesh(mesh)
    bm.free()

    if smooth:
        for poly in mesh.polygons:
            poly.use_smooth = True

    obj = bpy.data.objects.new(name, mesh)
    target_col = collection if collection is not None else bpy.context.scene.collection
    target_col.objects.link(obj)

    obj.location = Vector(location)
    obj.rotation_euler = Euler(rotation, "XYZ")

    if material is not None:
        if isinstance(material, (list, tuple)):
            for m in material:
                obj.data.materials.append(m)
        else:
            obj.data.materials.append(material)

    return obj


def _safe_bevel(bm, bevel_width, segments=2):
    if bevel_width <= 0.0 or len(bm.edges) == 0:
        return
    min_len = min((e.calc_length() for e in bm.edges), default=0.0)
    clamped = min(float(bevel_width), min_len * 0.35)
    if clamped <= 1e-5:
        return
    bmesh.ops.bevel(
        bm,
        geom=list(bm.edges),
        offset=clamped,
        segments=max(1, int(segments)),
        affect="EDGES",
        clamp_overlap=True,
    )


def add_box(
    name,
    size=(1.0, 1.0, 1.0),
    location=(0.0, 0.0, 0.0),
    rotation=(0.0, 0.0, 0.0),
    bevel=0.03,
    bevel_segments=2,
    material=None,
    collection=None,
    uv_scale=1.0,
    smooth=True,
    rot=None,
):
    if rot is not None:
        rotation = rot
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    sx, sy, sz = float(size[0]), float(size[1]), float(size[2])
    bmesh.ops.scale(bm, vec=(sx, sy, sz), verts=bm.verts)
    _safe_bevel(bm, bevel, bevel_segments)
    return _finalize_bmesh_object(
        name,
        bm,
        location=location,
        rotation=rotation,
        material=material,
        collection=collection,
        uv_scale=uv_scale,
        smooth=smooth,
    )


def add_head_box(
    name,
    size=(0.66, 0.60, 0.60),
    location=(0.0, 0.0, 1.36),
    rotation=(0.0, 0.0, 0.0),
    bevel=0.06,
    bevel_segments=2,
    mat_face=None,
    mat_sides=None,
    collection=None,
    uv_scale=1.6,
    smooth=True,
):
    """Create a beveled chunky head box with mat_face mapped upright on the -Y front face."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    sx, sy, sz = float(size[0]), float(size[1]), float(size[2])
    bmesh.ops.scale(bm, vec=(sx, sy, sz), verts=bm.verts)
    _safe_bevel(bm, bevel, bevel_segments)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)

    # First assign side UVs across entire mesh
    apply_box_uv(bm, scale=uv_scale)
    uv_layer = bm.loops.layers.uv.verify()

    front_faces = [f for f in bm.faces if f.normal.y < -0.92]
    if front_faces:
        xs = [v.co.x for f in front_faces for v in f.verts]
        zs = [v.co.z for f in front_faces for v in f.verts]
        min_x, max_x = min(xs), max(xs)
        min_z, max_z = min(zs), max(zs)
        dx = max(max_x - min_x, 1e-5)
        dz = max(max_z - min_z, 1e-5)
    else:
        min_x, dx, min_z, dz = -sx * 0.5, sx, -sz * 0.5, sz

    for face in bm.faces:
        if face.normal.y < -0.92:
            face.material_index = 0
            for loop in face.loops:
                u = (loop.vert.co.x - min_x) / dx
                v = (loop.vert.co.z - min_z) / dz
                loop[uv_layer].uv = (0.01 + 0.98 * u, 0.01 + 0.98 * v)
        else:
            face.material_index = 1

    mats = [mat_face, mat_sides if mat_sides is not None else mat_face]
    return _finalize_bmesh_object(
        name,
        bm,
        location=location,
        rotation=rotation,
        material=mats,
        collection=collection,
        uv_scale=uv_scale,
        smooth=smooth,
        skip_box_uv=True,
    )


def add_cylinder(
    name,
    radius=0.5,
    depth=1.0,
    segments=12,
    location=(0.0, 0.0, 0.0),
    rotation=(0.0, 0.0, 0.0),
    bevel=0.015,
    bevel_segments=1,
    material=None,
    collection=None,
    uv_scale=1.0,
    smooth=True,
    rot=None,
):
    if rot is not None:
        rotation = rot
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=max(5, int(segments)),
        radius1=float(radius),
        radius2=float(radius),
        depth=float(depth),
    )
    _safe_bevel(bm, bevel, bevel_segments)
    return _finalize_bmesh_object(
        name,
        bm,
        location=location,
        rotation=rotation,
        material=material,
        collection=collection,
        uv_scale=uv_scale,
        smooth=smooth,
    )


def add_cone(
    name,
    radius1=0.5,
    radius2=0.0,
    depth=1.0,
    segments=12,
    location=(0.0, 0.0, 0.0),
    rotation=(0.0, 0.0, 0.0),
    bevel=0.0,
    material=None,
    collection=None,
    uv_scale=1.0,
    smooth=True,
    rot=None,
):
    if rot is not None:
        rotation = rot
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=max(5, int(segments)),
        radius1=float(radius1),
        radius2=float(radius2),
        depth=float(depth),
    )
    if bevel > 0.0:
        _safe_bevel(bm, bevel, 1)
    return _finalize_bmesh_object(
        name,
        bm,
        location=location,
        rotation=rotation,
        material=material,
        collection=collection,
        uv_scale=uv_scale,
        smooth=smooth,
    )


def add_sphere(
    name,
    radius=0.5,
    subdivisions=2,
    location=(0.0, 0.0, 0.0),
    rotation=(0.0, 0.0, 0.0),
    scale=(1.0, 1.0, 1.0),
    material=None,
    collection=None,
    uv_scale=1.0,
    smooth=True,
    rot=None,
):
    if rot is not None:
        rotation = rot
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=max(1, int(subdivisions)), radius=float(radius))
    if tuple(scale) != (1.0, 1.0, 1.0):
        bmesh.ops.scale(bm, vec=scale, verts=bm.verts)
    return _finalize_bmesh_object(
        name,
        bm,
        location=location,
        rotation=rotation,
        material=material,
        collection=collection,
        uv_scale=uv_scale,
        smooth=smooth,
    )


def add_capsule(
    name,
    radius=0.25,
    depth=0.8,
    segments=12,
    location=(0.0, 0.0, 0.0),
    rotation=(0.0, 0.0, 0.0),
    material=None,
    collection=None,
    uv_scale=1.0,
    smooth=True,
    rot=None,
):
    if rot is not None:
        rotation = rot
    bm = bmesh.new()
    cyl_depth = max(0.02, float(depth) - 2.0 * float(radius))
    bmesh.ops.create_cone(
        bm,
        cap_ends=False,
        cap_tris=False,
        segments=max(6, int(segments)),
        radius1=float(radius),
        radius2=float(radius),
        depth=cyl_depth,
    )
    for sign in (-1.0, 1.0):
        cap = bmesh.new()
        bmesh.ops.create_uvsphere(
            cap, u_segments=max(6, int(segments)), v_segments=8, radius=float(radius)
        )
        bmesh.ops.translate(cap, verts=cap.verts, vec=(0.0, 0.0, sign * cyl_depth * 0.5))
        tmp_mesh = bpy.data.meshes.new("_cap_tmp")
        cap.to_mesh(tmp_mesh)
        cap.free()
        bm.from_mesh(tmp_mesh)
        bpy.data.meshes.remove(tmp_mesh)

    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    return _finalize_bmesh_object(
        name,
        bm,
        location=location,
        rotation=rotation,
        material=material,
        collection=collection,
        uv_scale=uv_scale,
        smooth=smooth,
    )


def _merge_bmesh(dst_bm, src_bm):
    tmp_mesh = bpy.data.meshes.new("_merge_tmp")
    src_bm.to_mesh(tmp_mesh)
    src_bm.free()
    dst_bm.from_mesh(tmp_mesh)
    bpy.data.meshes.remove(tmp_mesh)


def sample_outer_ground_height(
    x,
    y,
    flat_half_x,
    flat_half_y,
    size=160.0,
    hill_height=3.0,
    seed=11,
):
    """Deterministic rolling clay hill height beyond the rectangular fenced arena."""
    dx = max(0.0, abs(x) - (flat_half_x + 1.4))
    dy = max(0.0, abs(y) - (flat_half_y + 1.4))
    dist_out = math.hypot(dx, dy)
    if dist_out <= 0.0:
        return 0.0
    max_out = max(14.0, size * 0.5 - max(flat_half_x, flat_half_y) - 4.0)
    t = min(1.0, dist_out / max_out)
    smooth_t = t * t * (3.0 - 2.0 * t)
    wave = (
        0.74
        + 0.32 * math.sin(x * 0.13 + seed * 0.7) * math.cos(y * 0.12 - seed * 0.5)
        + 0.16 * math.sin((x + y) * 0.21 + seed * 1.1)
    )
    return smooth_t * hill_height * max(0.22, wave)


def build_sculpted_arena_ground(
    name,
    material,
    size=66.0,
    grid=28,
    uv_tile_repeat=8.0,
    outer_hill_radius=25.5,
    hill_height=2.2,
    seed=11,
    flat_half_x=None,
    flat_half_y=None,
):
    """Build a subdivided ground mesh flat (z=0) inside playable bounds with sculpted outer clay hills."""
    import random
    rng = random.Random(seed)
    bm = bmesh.new()
    half = size * 0.5
    step = size / float(grid)
    use_rect = flat_half_x is not None and flat_half_y is not None

    verts_grid = []
    for iy in range(grid + 1):
        row = []
        y = -half + iy * step
        for ix in range(grid + 1):
            x = -half + ix * step
            if use_rect:
                z = sample_outer_ground_height(
                    x, y, flat_half_x, flat_half_y, size=size, hill_height=hill_height, seed=seed
                )
            else:
                r = math.hypot(x, y)
                if r <= outer_hill_radius:
                    z = 0.0
                else:
                    t = min(1.0, (r - outer_hill_radius) / max(size * 0.5 - outer_hill_radius, 1.0))
                    smooth_t = t * t * (3.0 - 2.0 * t)
                    undulate = 0.78 + 0.35 * math.sin(x * 0.31 + seed) * math.cos(y * 0.27 - seed)
                    z = smooth_t * hill_height * undulate + rng.uniform(-0.08, 0.08) * smooth_t
            v = bm.verts.new((x, y, z))
            row.append(v)
        verts_grid.append(row)

    bm.verts.ensure_lookup_table()
    for iy in range(grid):
        for ix in range(grid):
            v00 = verts_grid[iy][ix]
            v10 = verts_grid[iy][ix + 1]
            v11 = verts_grid[iy + 1][ix + 1]
            v01 = verts_grid[iy + 1][ix]
            bm.faces.new((v00, v10, v11, v01))

    bm.normal_update()
    for f in bm.faces:
        if f.normal.z < 0.0:
            f.normal_flip()
    bm.normal_update()

    uv_layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        for loop in face.loops:
            co = loop.vert.co
            u = ((co.x / size) + 0.5) * uv_tile_repeat
            v = ((co.y / size) + 0.5) * uv_tile_repeat
            loop[uv_layer].uv = (u, v)

    return _finalize_bmesh_object(
        name,
        bm,
        material=material,
        smooth=True,
        skip_box_uv=True,
        skip_recalc_normals=True,
    )


def _add_prism_hex(bm, corners_bot, corners_top):
    """Create a 6-face closed prism between 4 bottom (CCW) and 4 top (CCW) 3D vertices."""
    vb = [bm.verts.new(c) for c in corners_bot]
    vt = [bm.verts.new(c) for c in corners_top]
    bm.faces.new((vb[3], vb[2], vb[1], vb[0]))
    bm.faces.new((vt[0], vt[1], vt[2], vt[3]))
    for i in range(4):
        ni = (i + 1) % 4
        bm.faces.new((vb[i], vb[ni], vt[ni], vt[i]))


def add_minigore_fence_perimeter(
    name,
    half_x,
    half_y,
    material,
    panel_len=3.45,
    post_height=1.22,
    seed=10,
):
    """Build continuous Minigore 2 tapered double-rail wooden perimeter fence flush around playable bounds."""
    import random
    rng = random.Random(seed)
    bm = bmesh.new()

    fx = float(half_x) + 0.14
    fy = float(half_y) + 0.14

    def _add_panel(cx, cy, tangent, inward_normal, p_len, h_scale, yaw_jitter):
        ca, sa = math.cos(yaw_jitter), math.sin(yaw_jitter)
        tx = tangent[0] * ca - tangent[1] * sa
        ty = tangent[0] * sa + tangent[1] * ca
        nx = inward_normal[0] * ca - inward_normal[1] * sa
        ny = inward_normal[0] * sa + inward_normal[1] * ca

        def _pt(u, v_in, z):
            return (cx + tx * u + nx * v_in, cy + ty * u + ny * v_in, z)

        # Two upward-flaring trapezoidal posts per panel matching reference image
        post_offsets = (-p_len * 0.34, p_len * 0.34)
        for idx, pu in enumerate(post_offsets):
            lean = -0.07 if idx == 0 else 0.07
            w_bot = 0.075
            w_top = 0.175
            d = 0.055
            z0 = -0.08
            z1 = post_height * h_scale
            u_top = pu + lean
            bot = [
                _pt(pu - w_bot, -d, z0),
                _pt(pu + w_bot, -d, z0),
                _pt(pu + w_bot, d, z0),
                _pt(pu - w_bot, d, z0),
            ]
            top = [
                _pt(u_top - w_top, -d, z1),
                _pt(u_top + w_top, -d, z1),
                _pt(u_top + w_top, d, z1),
                _pt(u_top - w_top, d, z1),
            ]
            _add_prism_hex(bm, bot, top)

        # Two horizontal chunky beveled/slanted-end rails crossing in front (inward side) of posts
        rail_specs = [
            (0.80 * h_scale, 0.068, 0.050, 0.060, 0.10),
            (0.38 * h_scale, 0.076, 0.056, 0.062, 0.07),
        ]
        half_span = p_len * 0.48
        for rz, rh, rd, r_inward, slant in rail_specs:
            z_b = rz - rh
            z_t = rz + rh
            v0 = r_inward - rd
            v1 = r_inward + rd
            # Diagonal slanted tips (top edge juts slightly outward beyond bottom edge)
            bot = [
                _pt(-half_span, v0, z_b),
                _pt(half_span, v0, z_b),
                _pt(half_span, v1, z_b),
                _pt(-half_span, v1, z_b),
            ]
            top = [
                _pt(-half_span - slant, v0, z_t),
                _pt(half_span + slant, v0, z_t),
                _pt(half_span + slant, v1, z_t),
                _pt(-half_span - slant, v1, z_t),
            ]
            _add_prism_hex(bm, bot, top)

    # 4 sides: tangent along wall, inward_normal pointing toward arena center (0,0)
    sides = [
        ((0.0, fy), (1.0, 0.0), (0.0, -1.0), 2.0 * fx),
        ((0.0, -fy), (-1.0, 0.0), (0.0, 1.0), 2.0 * fx),
        ((fx, 0.0), (0.0, -1.0), (-1.0, 0.0), 2.0 * fy),
        ((-fx, 0.0), (0.0, 1.0), (1.0, 0.0), 2.0 * fy),
    ]
    for base_c, tang, in_n, span in sides:
        count = max(6, int(round(span / panel_len)))
        step = span / float(count)
        for i in range(count):
            u = -span * 0.5 + (i + 0.5) * step
            jit_n = rng.uniform(-0.025, 0.025)
            px = base_c[0] + tang[0] * u + in_n[0] * jit_n
            py = base_c[1] + tang[1] * u + in_n[1] * jit_n
            h_sc = rng.uniform(0.95, 1.06)
            y_jit = rng.uniform(-0.024, 0.024)
            _add_panel(px, py, tang, in_n, step * 0.985, h_sc, y_jit)

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return _finalize_bmesh_object(
        name,
        bm,
        location=(0.0, 0.0, 0.0),
        material=material,
        uv_scale=0.85,
        smooth=False,
        skip_recalc_normals=True,
    )


def add_clay_bush_cluster(
    name,
    center_xy,
    scale=1.0,
    material=None,
    seed=0,
    z_offset=-0.06,
    z_base=0.0,
    subdivisions=2,
):
    """Sculpt a puffy layered play-doh clay bush cluster from 5 squashed overlapping icospheres."""
    import random
    rng = random.Random(seed)
    bm = bmesh.new()
    lobe_specs = [
        (0.0, 0.0, 0.52, 0.68, 1.0, 0.85),
        (-0.46, 0.18, 0.34, 0.48, 0.95, 0.78),
        (0.45, -0.15, 0.36, 0.46, 1.0, 0.80),
        (0.14, 0.44, 0.32, 0.42, 0.92, 0.75),
        (-0.20, -0.42, 0.30, 0.40, 0.95, 0.74),
    ]
    ang = rng.uniform(0.0, math.tau)
    ca, sa = math.cos(ang), math.sin(ang)

    for ox, oy, oz, rad, sx, sz in lobe_specs:
        sub = bmesh.new()
        bmesh.ops.create_icosphere(sub, subdivisions=max(1, int(subdivisions)), radius=rad * scale)
        bmesh.ops.scale(
            sub,
            vec=(sx * rng.uniform(0.92, 1.08), rng.uniform(0.92, 1.08), sz * rng.uniform(0.88, 1.12)),
            verts=sub.verts,
        )
        rx = (ox * ca - oy * sa) * scale
        ry = (ox * sa + oy * ca) * scale
        bmesh.ops.translate(sub, verts=sub.verts, vec=(rx, ry, oz * scale + z_offset))
        _merge_bmesh(bm, sub)

    return _finalize_bmesh_object(
        name,
        bm,
        location=(center_xy[0], center_xy[1], float(z_base)),
        material=material,
        uv_scale=0.85,
        smooth=True,
    )


def add_clay_flagstone(
    name,
    center_xy,
    size_xy=(2.2, 1.5),
    thickness=0.055,
    rot_z=0.0,
    material=None,
    seed=0,
):
    """Build a smooth rounded organic 8-sided beveled clay river-stone slab flush on ground."""
    import random
    rng = random.Random(seed)
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=8,
        radius1=0.52,
        radius2=0.44,
        depth=thickness,
    )
    bmesh.ops.scale(bm, vec=(size_xy[0], size_xy[1], 1.0), verts=bm.verts)
    # Deterministic per-XY-column organic river-stone wobble so top & bottom edges match
    col_wobble = {}
    for v in bm.verts:
        key = (round(v.co.x, 3), round(v.co.y, 3))
        if key not in col_wobble:
            col_wobble[key] = (
                rng.uniform(-0.07, 0.07) * size_xy[0],
                rng.uniform(-0.07, 0.07) * size_xy[1],
            )
        dx, dy = col_wobble[key]
        v.co.x += dx
        v.co.y += dy
    _safe_bevel(bm, thickness * 0.28, segments=1)
    return _finalize_bmesh_object(
        name,
        bm,
        location=(center_xy[0], center_xy[1], thickness * 0.14),
        rotation=(0.0, 0.0, rot_z),
        material=material,
        uv_scale=0.55,
        smooth=True,
    )


def add_clay_boulder_cluster(
    name,
    center_xy,
    scale=1.0,
    rot_z=0.0,
    material=None,
    cap_material=None,
    seed=0,
    z_base=0.0,
    subdivisions=2,
):
    """Build a sculpted rounded clay boulder cluster for perimeter framing."""
    import random
    rng = random.Random(seed)
    objs = []
    rocks = [
        (0.0, 0.0, 0.72, 1.05, 1.22, 0.88),
        (0.78, -0.35, 0.48, 0.72, 0.92, 0.75),
        (-0.68, 0.42, 0.42, 0.62, 0.88, 0.70),
    ]
    bm = bmesh.new()
    for ox, oy, oz, rad, sx, sz in rocks:
        sub = bmesh.new()
        bmesh.ops.create_icosphere(sub, subdivisions=max(1, int(subdivisions)), radius=rad * scale)
        for v in sub.verts:
            v.co.x *= sx * rng.uniform(0.90, 1.12)
            v.co.y *= rng.uniform(0.90, 1.12)
            v.co.z *= sz * rng.uniform(0.88, 1.10)
            if v.co.z < -0.2 * rad * scale:
                v.co.z *= 0.45
        bmesh.ops.translate(sub, verts=sub.verts, vec=(ox * scale, oy * scale, oz * scale))
        _merge_bmesh(bm, sub)

    objs.append(
        _finalize_bmesh_object(
            name,
            bm,
            location=(center_xy[0], center_xy[1], float(z_base)),
            rotation=(0.0, 0.0, rot_z),
            material=material,
            uv_scale=0.45,
            smooth=True,
        )
    )
    if cap_material is not None:
        objs.append(
            add_sphere(
                f"{name}_Cap",
                radius=0.82 * scale,
                subdivisions=max(1, int(subdivisions)),
                location=(center_xy[0], center_xy[1], float(z_base) + 1.48 * scale),
                scale=(1.05, 0.92, 0.34),
                material=cap_material,
                uv_scale=0.5,
                smooth=True,
            )
        )
    return objs


def add_outer_clay_pine_tree(
    name,
    center_xy,
    z_base=0.0,
    scale=1.0,
    rot_z=0.0,
    mat_foliage=None,
    mat_trunk=None,
    seed=0,
):
    """Build a compact stylized clay pine tree (~85 tris) for outer diorama horizon forests."""
    objs = []
    # Trunk cylinder
    objs.append(
        add_cone(
            f"{name}_Trunk",
            radius1=0.34 * scale,
            radius2=0.20 * scale,
            depth=1.55 * scale,
            segments=6,
            location=(center_xy[0], center_xy[1], float(z_base) + 0.70 * scale),
            rotation=(0.0, 0.0, rot_z),
            material=mat_trunk if mat_trunk is not None else mat_foliage,
            uv_scale=0.7,
            smooth=True,
        )
    )
    # 3 stacked puffy clay canopy cones
    bm = bmesh.new()
    tiers = [
        (1.65, 1.38, 0.25, 1.65),
        (2.60, 1.08, 0.16, 1.42),
        (3.45, 0.78, 0.05, 1.18),
    ]
    for idx, (tz, r1, r2, h) in enumerate(tiers):
        sub = bmesh.new()
        bmesh.ops.create_cone(
            sub,
            cap_ends=True,
            cap_tris=False,
            segments=7,
            radius1=r1 * scale,
            radius2=r2 * scale,
            depth=h * scale,
        )
        bmesh.ops.rotate(
            sub,
            verts=sub.verts,
            cent=(0.0, 0.0, 0.0),
            matrix=Euler((0.03 * ((idx % 2) * 2 - 1), -0.02, 0.25 * idx + seed * 0.1), "XYZ").to_matrix(),
        )
        bmesh.ops.translate(sub, verts=sub.verts, vec=(0.0, 0.0, tz * scale))
        _merge_bmesh(bm, sub)
    objs.append(
        _finalize_bmesh_object(
            f"{name}_Canopy",
            bm,
            location=(center_xy[0], center_xy[1], float(z_base)),
            rotation=(0.0, 0.0, rot_z),
            material=mat_foliage,
            uv_scale=0.65,
            smooth=True,
        )
    )
    return objs


def add_reflective_water_patch(
    name,
    center_xy,
    radius_xy=(3.2, 2.2),
    rot_z=0.0,
    material=None,
    z_height=0.015,
    segments=18,
):
    """Build a thin organic glossy water/ice/puddle patch at z_height for planar + SSR reflections."""
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm,
        cap_ends=True,
        cap_tris=False,
        segments=max(8, int(segments)),
        radius1=1.0,
        radius2=0.98,
        depth=0.016,
    )
    for v in bm.verts:
        ang = math.atan2(v.co.y, v.co.x)
        wobble = 1.0 + 0.14 * math.sin(ang * 3.0 + rot_z) + 0.08 * math.cos(ang * 5.0 - rot_z)
        v.co.x *= radius_xy[0] * wobble
        v.co.y *= radius_xy[1] * wobble
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    uv_layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        for loop in face.loops:
            loop[uv_layer].uv = (loop.vert.co.x * 0.25 + 0.5, loop.vert.co.y * 0.25 + 0.5)
    return _finalize_bmesh_object(
        name,
        bm,
        location=(center_xy[0], center_xy[1], z_height),
        rotation=(0.0, 0.0, rot_z),
        material=material,
        smooth=True,
        skip_box_uv=True,
    )


def add_glowing_rune_pentagram(
    name,
    center_xy,
    radius=7.5,
    material=None,
    z_height=0.022,
):
    """Build a glowing beveled ground pentagram + outer rune ring matching the Dark Forest reference."""
    bm = bmesh.new()
    pts = []
    for i in range(5):
        a = math.radians(90.0 + i * 72.0)
        pts.append((radius * math.cos(a), radius * math.sin(a)))

    # 5 star chords (0->2->4->1->3->0)
    order = [0, 2, 4, 1, 3, 0]
    for i in range(5):
        p0 = pts[order[i]]
        p1 = pts[order[i + 1]]
        mx = 0.5 * (p0[0] + p1[0])
        my = 0.5 * (p0[1] + p1[1])
        length = math.hypot(p1[0] - p0[0], p1[1] - p0[1])
        ang = math.atan2(p1[1] - p0[1], p1[0] - p0[0])
        bar = bmesh.new()
        bmesh.ops.create_cube(bar, size=1.0)
        bmesh.ops.scale(bar, vec=(length, 0.28, 0.032), verts=bar.verts)
        bmesh.ops.rotate(bar, verts=bar.verts, cent=(0.0, 0.0, 0.0), matrix=Matrix.Rotation(ang, 3, "Z"))
        bmesh.ops.translate(bar, verts=bar.verts, vec=(mx, my, z_height))
        _merge_bmesh(bm, bar)

    # Outer segmented ring
    ring_segs = 20
    for i in range(ring_segs):
        a0 = i * (math.tau / ring_segs)
        a1 = (i + 1) * (math.tau / ring_segs)
        p0 = (radius * math.cos(a0), radius * math.sin(a0))
        p1 = (radius * math.cos(a1), radius * math.sin(a1))
        mx = 0.5 * (p0[0] + p1[0])
        my = 0.5 * (p0[1] + p1[1])
        seg_len = math.hypot(p1[0] - p0[0], p1[1] - p0[1]) * 1.06
        ang = math.atan2(p1[1] - p0[1], p1[0] - p0[0])
        bar = bmesh.new()
        bmesh.ops.create_cube(bar, size=1.0)
        bmesh.ops.scale(bar, vec=(seg_len, 0.24, 0.028), verts=bar.verts)
        bmesh.ops.rotate(bar, verts=bar.verts, cent=(0.0, 0.0, 0.0), matrix=Matrix.Rotation(ang, 3, "Z"))
        bmesh.ops.translate(bar, verts=bar.verts, vec=(mx, my, z_height - 0.002))
        _merge_bmesh(bm, bar)

    return _finalize_bmesh_object(
        name,
        bm,
        location=(center_xy[0], center_xy[1], 0.0),
        material=material,
        uv_scale=0.5,
        smooth=True,
    )


def add_silhouette_dead_tree(
    name,
    center_xy,
    scale=1.0,
    rot_z=0.0,
    material=None,
    z_base=0.0,
):
    """Build a gnarled dark silhouette foreground/perimeter dead tree with twisted branches."""
    bm = bmesh.new()

    def _add_limb(r1, r2, length, loc, rot_euler):
        limb = bmesh.new()
        bmesh.ops.create_cone(
            limb,
            cap_ends=True,
            cap_tris=False,
            segments=7,
            radius1=r1 * scale,
            radius2=r2 * scale,
            depth=length * scale,
        )
        bmesh.ops.rotate(limb, verts=limb.verts, cent=(0.0, 0.0, 0.0), matrix=Euler(rot_euler, "XYZ").to_matrix())
        bmesh.ops.translate(limb, verts=limb.verts, vec=(loc[0] * scale, loc[1] * scale, loc[2] * scale))
        _merge_bmesh(bm, limb)

    # Trunk + 4 sweeping gnarled branches
    _add_limb(0.38, 0.20, 2.8, (0.0, 0.0, 1.35), (0.04, -0.05, 0.0))
    _add_limb(0.20, 0.06, 2.0, (0.65, 0.20, 2.75), (-0.18, 0.72, 0.2))
    _add_limb(0.18, 0.05, 1.85, (-0.62, -0.15, 2.65), (0.20, -0.68, -0.3))
    _add_limb(0.14, 0.04, 1.45, (0.20, 0.65, 3.05), (-0.70, 0.22, 0.1))
    _add_limb(0.11, 0.03, 1.25, (1.15, 0.35, 3.55), (-0.12, 0.45, 0.3))

    return _finalize_bmesh_object(
        name,
        bm,
        location=(center_xy[0], center_xy[1], float(z_base)),
        rotation=(0.0, 0.0, rot_z),
        material=material,
        uv_scale=0.6,
        smooth=True,
    )


def build_humanoid_armature(name, scale=1.0, width_scale=1.0, height_scale=1.0):
    """Build a 14-bone chunky Minigore 2 chibi-action humanoid armature."""
    sx = float(scale) * float(width_scale)
    sy = float(scale) * float(width_scale)
    sz = float(scale) * float(height_scale)

    def v(x, y, z):
        return Vector((x * sx, y * sy, z * sz))

    arm_data = bpy.data.armatures.new(name + "_ArmData")
    arm_obj = bpy.data.objects.new(name + "_Armature", arm_data)
    bpy.context.scene.collection.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")

    bone_specs = [
        ("Root", None, (0.0, 0.0, 0.0), (0.0, 0.0, 0.20)),
        ("Pelvis", "Root", (0.0, 0.0, 0.50), (0.0, 0.0, 0.68)),
        ("Spine", "Pelvis", (0.0, 0.0, 0.68), (0.0, 0.0, 0.86)),
        ("Chest", "Spine", (0.0, 0.0, 0.86), (0.0, 0.0, 1.10)),
        ("Head", "Chest", (0.0, 0.0, 1.12), (0.0, 0.0, 1.66)),
        ("Arm_L", "Chest", (0.35, 0.0, 1.04), (0.48, -0.10, 0.88)),
        ("Forearm_L", "Arm_L", (0.48, -0.10, 0.88), (0.52, -0.28, 0.78)),
        ("Arm_R", "Chest", (-0.35, 0.0, 1.04), (-0.48, -0.10, 0.88)),
        ("Forearm_R", "Arm_R", (-0.48, -0.10, 0.88), (-0.52, -0.28, 0.78)),
        ("WeaponSocket", "Forearm_R", (-0.52, -0.28, 0.78), (-0.52, -0.54, 0.78)),
        ("Thigh_L", "Pelvis", (0.16, 0.0, 0.52), (0.17, 0.0, 0.28)),
        ("Shin_L", "Thigh_L", (0.17, 0.0, 0.28), (0.17, 0.0, 0.05)),
        ("Thigh_R", "Pelvis", (-0.16, 0.0, 0.52), (-0.17, 0.0, 0.28)),
        ("Shin_R", "Thigh_R", (-0.17, 0.0, 0.28), (-0.17, 0.0, 0.05)),
    ]

    created = {}
    for bname, parent_name, head, tail in bone_specs:
        eb = arm_data.edit_bones.new(bname)
        eb.head = v(*head)
        eb.tail = v(*tail)
        eb.use_deform = True
        if parent_name is not None:
            eb.parent = created[parent_name]
            eb.use_connect = False
        created[bname] = eb

    bpy.ops.object.mode_set(mode="OBJECT")
    return arm_obj


def bake_and_merge_parts(name, parts_with_bones, arm_obj):
    """Assign each part's vertices to its bone group, merge into 1 skinned mesh."""
    if not parts_with_bones:
        raise ValueError("parts_with_bones cannot be empty")

    mesh_objs = []
    for idx, (obj, bone_name) in enumerate(parts_with_bones):
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

        if not obj.data.uv_layers:
            bm = bmesh.new()
            bm.from_mesh(obj.data)
            apply_box_uv(bm)
            bm.to_mesh(obj.data)
            bm.free()
        obj.data.uv_layers[0].name = "UVMap"

        obj.vertex_groups.clear()
        vg = obj.vertex_groups.new(name=bone_name)
        vert_indices = [vert.index for vert in obj.data.vertices]
        if vert_indices:
            vg.add(vert_indices, 1.0, "REPLACE")
        mesh_objs.append(obj)

    bpy.ops.object.select_all(action="DESELECT")
    for obj in mesh_objs:
        obj.select_set(True)
    base_obj = mesh_objs[0]
    bpy.context.view_layer.objects.active = base_obj
    if len(mesh_objs) > 1:
        bpy.ops.object.join()

    base_obj.name = name + "_Mesh"
    base_obj.data.name = name + "_MeshData"

    existing_vgs = {vg.name for vg in base_obj.vertex_groups}
    for bname in HUMANOID_BONE_NAMES:
        if bname not in existing_vgs:
            base_obj.vertex_groups.new(name=bname)

    base_obj.parent = arm_obj
    arm_mod = base_obj.modifiers.new(name="Armature", type="ARMATURE")
    arm_mod.object = arm_obj
    arm_mod.use_vertex_groups = True

    return base_obj


class RiggedBuilder:
    """Ergonomic builder for stylized multi-part rigged characters, zombies, and bosses."""

    def __init__(self, name, scale=1.0, width_scale=1.0, height_scale=1.0):
        self.name = name
        self.scale = float(scale)
        self.width_scale = float(width_scale)
        self.height_scale = float(height_scale)
        self.armature = build_humanoid_armature(
            name,
            scale=self.scale,
            width_scale=self.width_scale,
            height_scale=self.height_scale,
        )
        self.parts = []
        self._counter = 0

    def _xform_loc(self, loc):
        sx = self.scale * self.width_scale
        sy = self.scale * self.width_scale
        sz = self.scale * self.height_scale
        return (loc[0] * sx, loc[1] * sy, loc[2] * sz)

    def _xform_size(self, size):
        sx = self.scale * self.width_scale
        sy = self.scale * self.width_scale
        sz = self.scale * self.height_scale
        return (size[0] * sx, size[1] * sy, size[2] * sz)

    def _next_name(self, prefix):
        self._counter += 1
        return f"{self.name}_{prefix}_{self._counter}"

    def box(self, bone, size, loc, rot=(0.0, 0.0, 0.0), bevel=0.025, mat=None, uv_scale=2.2):
        obj = add_box(
            self._next_name("Box"),
            size=self._xform_size(size),
            location=self._xform_loc(loc),
            rotation=rot,
            bevel=bevel * self.scale,
            material=mat,
            uv_scale=uv_scale / max(self.scale, 0.25),
        )
        self.parts.append((obj, bone))
        return obj

    def head_box(
        self,
        bone="Head",
        size=(0.66, 0.60, 0.60),
        loc=(0.0, 0.0, 1.36),
        rot=(0.0, 0.0, 0.0),
        bevel=0.06,
        mat_face=None,
        mat_sides=None,
        uv_scale=1.8,
    ):
        obj = add_head_box(
            self._next_name("HeadBox"),
            size=self._xform_size(size),
            location=self._xform_loc(loc),
            rotation=rot,
            bevel=bevel * self.scale,
            mat_face=mat_face,
            mat_sides=mat_sides,
            uv_scale=uv_scale / max(self.scale, 0.25),
        )
        self.parts.append((obj, bone))
        return obj

    def cyl(
        self,
        bone,
        radius,
        depth,
        loc,
        rot=(0.0, 0.0, 0.0),
        segments=12,
        bevel=0.012,
        mat=None,
        uv_scale=2.0,
    ):
        obj = add_cylinder(
            self._next_name("Cyl"),
            radius=radius * self.scale * self.width_scale,
            depth=depth * self.scale * self.height_scale,
            segments=segments,
            location=self._xform_loc(loc),
            rotation=rot,
            bevel=bevel * self.scale,
            material=mat,
            uv_scale=uv_scale / max(self.scale, 0.25),
        )
        self.parts.append((obj, bone))
        return obj

    def cone(
        self,
        bone,
        r1,
        r2,
        depth,
        loc,
        rot=(0.0, 0.0, 0.0),
        segments=12,
        bevel=0.0,
        mat=None,
        uv_scale=2.0,
    ):
        obj = add_cone(
            self._next_name("Cone"),
            radius1=r1 * self.scale * self.width_scale,
            radius2=r2 * self.scale * self.width_scale,
            depth=depth * self.scale * self.height_scale,
            segments=segments,
            location=self._xform_loc(loc),
            rotation=rot,
            bevel=bevel * self.scale,
            material=mat,
            uv_scale=uv_scale / max(self.scale, 0.25),
        )
        self.parts.append((obj, bone))
        return obj

    def sphere(
        self,
        bone,
        radius,
        loc,
        scale=(1.0, 1.0, 1.0),
        rot=(0.0, 0.0, 0.0),
        subdivisions=2,
        mat=None,
        uv_scale=2.0,
    ):
        obj = add_sphere(
            self._next_name("Sph"),
            radius=radius * self.scale,
            subdivisions=subdivisions,
            location=self._xform_loc(loc),
            rotation=rot,
            scale=(scale[0] * self.width_scale, scale[1] * self.width_scale, scale[2] * self.height_scale),
            material=mat,
            uv_scale=uv_scale / max(self.scale, 0.25),
        )
        self.parts.append((obj, bone))
        return obj

    def capsule(
        self,
        bone,
        radius,
        depth,
        loc,
        rot=(0.0, 0.0, 0.0),
        segments=12,
        mat=None,
        uv_scale=2.2,
    ):
        obj = add_capsule(
            self._next_name("Cap"),
            radius=radius * self.scale * self.width_scale,
            depth=depth * self.scale * self.height_scale,
            segments=segments,
            location=self._xform_loc(loc),
            rotation=rot,
            material=mat,
            uv_scale=uv_scale / max(self.scale, 0.25),
        )
        self.parts.append((obj, bone))
        return obj

    def finalize(self):
        mesh_obj = bake_and_merge_parts(self.name, self.parts, self.armature)
        return self.armature, mesh_obj


def _reset_pose(arm_obj):
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.location = (0.0, 0.0, 0.0)
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)


def _key_pose(arm_obj, frame, rot_map=None, loc_map=None):
    rot_map = rot_map or {}
    loc_map = loc_map or {}
    for bname, pb in arm_obj.pose.bones.items():
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = Euler(rot_map.get(bname, (0.0, 0.0, 0.0)), "XYZ")
        pb.location = Vector(loc_map.get(bname, (0.0, 0.0, 0.0)))
        pb.keyframe_insert(data_path="rotation_euler", frame=frame)
        if bname in loc_map or bname == "Pelvis":
            pb.keyframe_insert(data_path="location", frame=frame)


def generate_character_animations(arm_obj, style="hero"):
    """Create 9 distinct procedural keyframe animations pushed onto NLA strips."""
    if arm_obj.animation_data is None:
        arm_obj.animation_data_create()

    for trk in list(arm_obj.animation_data.nla_tracks):
        arm_obj.animation_data.nla_tracks.remove(trk)
    arm_obj.animation_data.action = None

    is_zombie = "zombie" in style
    lean = 0.04 if style == "hero" else (0.14 if is_zombie else 0.08)
    arm_reach = -0.26 if is_zombie else -0.14
    stride = 0.28 if style == "zombie_runner" else (0.20 if style == "zombie_brute" else 0.24)
    bob = 0.035 if style != "zombie_brute" else 0.042
    head_tilt = 0.10 if is_zombie else 0.0

    anims_spec = {
        "Idle": [
            (1, {"Spine": (lean, 0.0, 0.0), "Head": (0.0, head_tilt * 0.4, 0.0), "Arm_L": (arm_reach * 0.4, 0.08, 0.0), "Arm_R": (arm_reach * 0.4, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (24, {"Spine": (lean + 0.03, 0.0, 0.03), "Head": (-0.04, -head_tilt * 0.4, 0.05), "Arm_L": (arm_reach * 0.55, 0.12, 0.0), "Arm_R": (arm_reach * 0.55, -0.12, 0.0)}, {"Pelvis": (0.0, 0.0, 0.025)}),
            (48, {"Spine": (lean, 0.0, 0.0), "Head": (0.0, head_tilt * 0.4, 0.0), "Arm_L": (arm_reach * 0.4, 0.08, 0.0), "Arm_R": (arm_reach * 0.4, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Walk": [
            (1, {"Spine": (lean, 0.0, 0.05), "Head": (0.0, head_tilt * 0.5, -0.04), "Thigh_L": (stride, 0.0, 0.0), "Shin_L": (-0.18, 0.0, 0.0), "Thigh_R": (-stride, 0.0, 0.0), "Shin_R": (-0.08, 0.0, 0.0), "Arm_L": (arm_reach - 0.16, 0.08, 0.0), "Arm_R": (arm_reach + 0.16, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, -0.01)}),
            (9, {"Spine": (lean + 0.03, 0.0, 0.0), "Thigh_L": (0.0, 0.0, 0.0), "Shin_L": (-0.24, 0.0, 0.0), "Thigh_R": (0.0, 0.0, 0.0), "Shin_R": (-0.05, 0.0, 0.0), "Arm_L": (arm_reach, 0.08, 0.0), "Arm_R": (arm_reach, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, bob)}),
            (17, {"Spine": (lean, 0.0, -0.05), "Head": (0.0, -head_tilt * 0.5, 0.04), "Thigh_L": (-stride, 0.0, 0.0), "Shin_L": (-0.08, 0.0, 0.0), "Thigh_R": (stride, 0.0, 0.0), "Shin_R": (-0.18, 0.0, 0.0), "Arm_L": (arm_reach + 0.16, 0.08, 0.0), "Arm_R": (arm_reach - 0.16, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, -0.01)}),
            (25, {"Spine": (lean + 0.03, 0.0, 0.0), "Thigh_L": (0.0, 0.0, 0.0), "Shin_L": (-0.05, 0.0, 0.0), "Thigh_R": (0.0, 0.0, 0.0), "Shin_R": (-0.24, 0.0, 0.0), "Arm_L": (arm_reach, 0.08, 0.0), "Arm_R": (arm_reach, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, bob)}),
            (32, {"Spine": (lean, 0.0, 0.05), "Head": (0.0, head_tilt * 0.5, -0.04), "Thigh_L": (stride, 0.0, 0.0), "Shin_L": (-0.18, 0.0, 0.0), "Thigh_R": (-stride, 0.0, 0.0), "Shin_R": (-0.08, 0.0, 0.0), "Arm_L": (arm_reach - 0.16, 0.08, 0.0), "Arm_R": (arm_reach + 0.16, -0.08, 0.0)}, {"Pelvis": (0.0, 0.0, -0.01)}),
        ],
        "Run": [
            (1, {"Spine": (lean + 0.10, 0.0, 0.08), "Head": (-0.06, 0.0, -0.05), "Thigh_L": (0.30, 0.0, 0.0), "Shin_L": (-0.26, 0.0, 0.0), "Thigh_R": (-0.28, 0.0, 0.0), "Shin_R": (-0.14, 0.0, 0.0), "Arm_L": (-0.28, 0.10, 0.0), "Forearm_L": (-0.22, 0.0, 0.0), "Arm_R": (0.24, -0.10, 0.0), "Forearm_R": (-0.20, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, -0.02)}),
            (6, {"Spine": (lean + 0.12, 0.0, 0.0), "Head": (-0.08, 0.0, 0.0), "Thigh_L": (0.08, 0.0, 0.0), "Shin_L": (-0.28, 0.0, 0.0), "Thigh_R": (-0.08, 0.0, 0.0), "Shin_R": (-0.10, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.06)}),
            (11, {"Spine": (lean + 0.10, 0.0, -0.08), "Head": (-0.06, 0.0, 0.05), "Thigh_L": (-0.28, 0.0, 0.0), "Shin_L": (-0.14, 0.0, 0.0), "Thigh_R": (0.30, 0.0, 0.0), "Shin_R": (-0.26, 0.0, 0.0), "Arm_L": (0.24, 0.10, 0.0), "Forearm_L": (-0.20, 0.0, 0.0), "Arm_R": (-0.28, -0.10, 0.0), "Forearm_R": (-0.22, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, -0.02)}),
            (16, {"Spine": (lean + 0.12, 0.0, 0.0), "Head": (-0.08, 0.0, 0.0), "Thigh_L": (-0.08, 0.0, 0.0), "Shin_L": (-0.10, 0.0, 0.0), "Thigh_R": (0.08, 0.0, 0.0), "Shin_R": (-0.28, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.06)}),
            (20, {"Spine": (lean + 0.10, 0.0, 0.08), "Head": (-0.06, 0.0, -0.05), "Thigh_L": (0.30, 0.0, 0.0), "Shin_L": (-0.26, 0.0, 0.0), "Thigh_R": (-0.28, 0.0, 0.0), "Shin_R": (-0.14, 0.0, 0.0), "Arm_L": (-0.28, 0.10, 0.0), "Forearm_L": (-0.22, 0.0, 0.0), "Arm_R": (0.24, -0.10, 0.0), "Forearm_R": (-0.20, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, -0.02)}),
        ],
        "Shoot": [
            (1, {"Chest": (0.03, 0.0, -0.06), "Arm_R": (-0.26, -0.06, 0.0), "Forearm_R": (-0.12, 0.0, 0.0), "WeaponSocket": (0.0, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (4, {"Chest": (-0.08, 0.0, -0.10), "Head": (-0.04, 0.0, 0.04), "Arm_R": (-0.34, -0.06, 0.0), "Forearm_R": (-0.20, 0.0, 0.0), "WeaponSocket": (-0.10, 0.0, 0.0)}, {"Pelvis": (0.0, 0.015, -0.025)}),
            (15, {"Chest": (0.03, 0.0, -0.06), "Arm_R": (-0.26, -0.06, 0.0), "Forearm_R": (-0.12, 0.0, 0.0), "WeaponSocket": (0.0, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Reload": [
            (1, {"Arm_R": (-0.22, -0.08, 0.0), "Arm_L": (-0.18, 0.10, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (14, {"Head": (0.10, 0.0, 0.0), "Arm_R": (-0.20, 0.14, 0.10), "Forearm_R": (-0.22, 0.0, 0.0), "Arm_L": (-0.24, -0.18, -0.14), "Forearm_L": (-0.24, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, -0.03)}),
            (26, {"Head": (0.05, 0.0, 0.0), "Arm_R": (-0.22, 0.04, 0.04), "Forearm_R": (-0.18, 0.0, 0.0), "Arm_L": (-0.22, -0.12, -0.08), "Forearm_L": (-0.20, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, -0.015)}),
            (36, {"Arm_R": (-0.22, -0.08, 0.0), "Arm_L": (-0.18, 0.10, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Attack": [
            (1, {"Chest": (0.0, 0.0, 0.0), "Arm_R": (-0.18, -0.10, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (7, {"Chest": (-0.08, 0.0, -0.14), "Arm_R": (-0.32, -0.14, -0.12), "Forearm_R": (-0.20, 0.0, 0.0), "Arm_L": (-0.22, 0.14, 0.10)}, {"Pelvis": (0.0, 0.0, 0.03)}),
            (14, {"Chest": (0.12, 0.0, 0.14), "Arm_R": (-0.18, 0.12, 0.16), "Forearm_R": (-0.12, 0.0, 0.0), "Arm_L": (0.16, 0.12, -0.10)}, {"Pelvis": (0.0, 0.0, -0.05)}),
            (24, {"Chest": (0.0, 0.0, 0.0), "Arm_R": (-0.18, -0.10, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Hit": [
            (1, {"Spine": (0.0, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (5, {"Spine": (-0.14, 0.0, 0.08), "Chest": (-0.10, 0.0, 0.06), "Head": (-0.14, 0.0, -0.06), "Arm_L": (-0.18, 0.22, 0.0), "Arm_R": (-0.18, -0.22, 0.0)}, {"Pelvis": (0.0, 0.04, -0.03)}),
            (16, {"Spine": (0.0, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
        "Death": [
            (1, {"Spine": (0.0, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (12, {"Spine": (-0.14, 0.0, 0.06), "Chest": (-0.12, 0.0, 0.0), "Head": (-0.12, 0.0, 0.0), "Thigh_L": (-0.18, 0.10, 0.0), "Thigh_R": (-0.18, -0.10, 0.0), "Arm_L": (-0.18, 0.22, 0.0), "Arm_R": (-0.18, -0.22, 0.0)}, {"Pelvis": (0.0, 0.08, -0.12)}),
            (32, {"Pelvis": (-0.82, 0.0, 0.0), "Spine": (-0.06, 0.0, 0.0), "Head": (0.10, 0.0, 0.08), "Arm_L": (0.12, 0.24, 0.14), "Arm_R": (0.12, -0.24, -0.14), "Thigh_L": (0.10, 0.10, 0.0), "Thigh_R": (0.10, -0.10, 0.0)}, {"Pelvis": (0.0, 0.18, -0.24)}),
        ],
        "Special": [
            (1, {"Spine": (0.0, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
            (10, {"Spine": (0.08, 0.0, 0.0), "Arm_L": (-0.28, 0.14, 0.0), "Arm_R": (-0.28, -0.14, 0.0), "Head": (-0.10, 0.0, 0.0), "Thigh_L": (0.16, 0.06, 0.0), "Shin_L": (-0.22, 0.0, 0.0), "Thigh_R": (0.16, -0.06, 0.0), "Shin_R": (-0.22, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, -0.05)}),
            (22, {"Spine": (-0.08, 0.0, 0.0), "Chest": (-0.06, 0.0, 0.0), "Arm_L": (-0.22, 0.20, 0.0), "Arm_R": (-0.22, -0.20, 0.0), "Head": (0.06, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.10)}),
            (36, {"Spine": (0.0, 0.0, 0.0)}, {"Pelvis": (0.0, 0.0, 0.0)}),
        ],
    }

    for anim_name in STANDARD_ANIMATIONS:
        keyframes = anims_spec[anim_name]
        act = bpy.data.actions.new(name=anim_name)
        arm_obj.animation_data.action = act
        _reset_pose(arm_obj)
        for frame, rot_map, loc_map in keyframes:
            _key_pose(arm_obj, frame, rot_map, loc_map)

        trk = arm_obj.animation_data.nla_tracks.new()
        trk.name = anim_name
        strip = trk.strips.new(anim_name, 1, act)
        strip.name = anim_name
        arm_obj.animation_data.action = None

    _reset_pose(arm_obj)
    return list(STANDARD_ANIMATIONS)


def export_glb(objects, filepath):
    ensure_dir(os.path.dirname(filepath))
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]

    bpy.ops.export_scene.gltf(
        filepath=filepath,
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_animations=True,
        export_nla_strips=True,
        export_skins=True,
        export_def_bones=True,
    )


def count_tris(mesh_obj):
    tris = 0
    for poly in mesh_obj.data.polygons:
        n = len(poly.vertices)
        if n >= 3:
            tris += n - 2
    return tris


def export_character_lods(name, category, arm_obj, mesh_obj, animations, decimate_ratio=0.45):
    """Export LOD0 & LOD1 GLBs to assets/<category>/ and save .blend to blender/<category>/."""
    asset_dir = ensure_dir(os.path.join(ASSETS_DIR, category))
    blend_dir = ensure_dir(os.path.join(BLENDER_DIR, category))

    lod0_path = os.path.join(asset_dir, f"{name}_lod0.glb")
    lod1_path = os.path.join(asset_dir, f"{name}_lod1.glb")
    blend_path = os.path.join(blend_dir, f"{name}.blend")

    poly_lod0 = count_tris(mesh_obj)
    export_glb([arm_obj, mesh_obj], lod0_path)

    lod1_mesh_data = mesh_obj.data.copy()
    lod1_obj = bpy.data.objects.new(name + "_LOD1", lod1_mesh_data)
    bpy.context.scene.collection.objects.link(lod1_obj)
    for vg in mesh_obj.vertex_groups:
        new_vg = lod1_obj.vertex_groups.new(name=vg.name)
        for v in lod1_mesh_data.vertices:
            for g in v.groups:
                if g.group == vg.index:
                    new_vg.add([v.index], g.weight, "REPLACE")

    dec_mod = lod1_obj.modifiers.new(name="Decimate", type="DECIMATE")
    dec_mod.ratio = float(decimate_ratio)
    bpy.context.view_layer.objects.active = lod1_obj
    bpy.ops.object.modifier_apply(modifier="Decimate")

    lod1_obj.parent = arm_obj
    arm_mod = lod1_obj.modifiers.new(name="Armature", type="ARMATURE")
    arm_mod.object = arm_obj
    arm_mod.use_vertex_groups = True

    poly_lod1 = count_tris(lod1_obj)
    export_glb([arm_obj, lod1_obj], lod1_path)

    bpy.data.objects.remove(lod1_obj, do_unlink=True)
    bpy.data.meshes.remove(lod1_mesh_data, do_unlink=True)

    bpy.ops.wm.save_as_mainfile(filepath=blend_path)

    return {
        "id": name,
        "category": category,
        "lod0": rel_asset_path(lod0_path),
        "lod1": rel_asset_path(lod1_path),
        "blend": rel_asset_path(blend_path),
        "poly_count": poly_lod0,
        "poly_count_lod0": poly_lod0,
        "poly_count_lod1": poly_lod1,
        "bones": len(arm_obj.data.bones),
        "animations": list(animations),
    }


def export_static_asset(name, asset_category, objects, blend_category=None):
    """Merge/export static multi-material asset to assets/<asset_category>/<name>.glb and .blend."""
    if not objects:
        raise ValueError(f"No objects to export for {name}")

    for obj in objects:
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        if not obj.data.uv_layers:
            bm = bmesh.new()
            bm.from_mesh(obj.data)
            apply_box_uv(bm)
            bm.to_mesh(obj.data)
            bm.free()
        obj.data.uv_layers[0].name = "UVMap"

    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    main_obj = objects[0]
    bpy.context.view_layer.objects.active = main_obj
    if len(objects) > 1:
        bpy.ops.object.join()
    main_obj.name = name

    asset_dir = ensure_dir(os.path.join(ASSETS_DIR, asset_category))
    blend_dir = ensure_dir(os.path.join(BLENDER_DIR, blend_category or asset_category))
    glb_path = os.path.join(asset_dir, f"{name}.glb")
    blend_path = os.path.join(blend_dir, f"{name}.blend")

    tris = count_tris(main_obj)
    export_glb([main_obj], glb_path)
    bpy.ops.wm.save_as_mainfile(filepath=blend_path)

    return {
        "id": name,
        "category": blend_category or asset_category,
        "lod0": rel_asset_path(glb_path),
        "lod1": None,
        "blend": rel_asset_path(blend_path),
        "poly_count": tris,
        "poly_count_lod0": tris,
        "poly_count_lod1": None,
        "bones": 0,
        "animations": [],
    }
