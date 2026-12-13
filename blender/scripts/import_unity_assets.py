"""Convert authentic Minigore 2: Remastered Unity YAML assets (.prefab, .asset, .mat,
.meta, .png/.jpg) into rigged/static Blender 5.2 .blend files, LOD0/LOD1 GLBs,
and an updated assets/asset_manifest.json.
"""

import glob
import json
import math
import os
import re
import struct
import sys
import time

import bmesh
import bpy
from mathutils import Euler, Matrix, Quaternion, Vector

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

import common_lib as cl
import build_environments
import build_ibrahim_character
import build_props

VENDOR_ASSETS = os.path.join(
    cl.PROJECT_ROOT, "vendor", "minigore2_unity_assets", "Assets"
)

# Unity LH (+X right, +Y up, +Z forward) -> Blender RH (+X left/mirrored, -Y forward, +Z up)
# Mirrors X so glTF (+X right, +Y up, +Z forward) matches Unity view orientation.
M_UNITY_TO_BLENDER = Matrix(
    (
        (-1.0, 0.0, 0.0, 0.0),
        (0.0, 0.0, -1.0, 0.0),
        (0.0, 1.0, 0.0, 0.0),
        (0.0, 0.0, 0.0, 1.0),
    )
)


def build_guid_index(assets_root):
    """Map every 32-char Unity .meta GUID to its backing asset file path."""
    guids = {}
    for root, _, files in os.walk(assets_root):
        for fname in files:
            if not fname.endswith(".meta"):
                continue
            full = os.path.join(root, fname)
            with open(full, "rb") as fp:
                head = fp.read(256).decode("ascii", "ignore")
            m = re.search(r"guid:\s*([0-9a-f]{32})", head)
            if m:
                guids[m.group(1)] = full[:-5]
    return guids


def sync_terrain_and_prop_textures():
    """Copy authentic Minigore 2 biome ground and prop textures to blender/ and assets/textures."""
    tex_src = os.path.join(VENDOR_ASSETS, "Textures")
    cl.ensure_dir(cl.TEXTURES_DIR)
    cl.ensure_dir(os.path.join(cl.ASSETS_DIR, "textures"))

    mappings = [
        ("BackgroundSunnyLake.jpg", "forest_albedo.png", 1024),
        ("BackgroundGraveyard.jpg", "graveyard_albedo.png", 1024),
        ("BackgroundFrozenPlains.jpg", "snowy_wilderness_albedo.png", 1024),
        ("BackgroundDesertArena.jpg", "desert_albedo.png", 1024),
        ("BackgroundNightForest.jpg", "dark_forest_albedo.png", 1024),
        ("FenceBright01.png", "wood_plank.png", 512),
        ("NightRock01.png", "stone_cliff.png", 512),
        ("ArenaWallBasic.png", "cobble_stone.png", 512),
        ("TreeLarge01.png", "foliage_pine.png", 512),
        ("BorderTreeTrunk01.png", "bark_pine.png", 512),
    ]
    copied = 0
    for src_name, dst_name, target_size in mappings:
        src_path = os.path.join(tex_src, src_name)
        if not os.path.exists(src_path):
            continue
        cl.reset_scene()
        img = bpy.data.images.load(os.path.abspath(src_path), check_existing=False)
        if img.size[0] != target_size or img.size[1] != target_size:
            img.scale(target_size, target_size)
        for out_dir in (cl.TEXTURES_DIR, os.path.join(cl.ASSETS_DIR, "textures")):
            out_path = os.path.join(out_dir, dst_name)
            img.filepath_raw = out_path
            img.file_format = "PNG"
            img.save()
        copied += 1
    vfx_mappings = [
        ("Blood01.png", "vfx_blood_splat.png", 256, "alpha"),
        ("MuzzleFlashMachineGun01.png", "vfx_muzzle_flash.png", 256, "alpha"),
        ("GlowAdditiveGreen.png", "vfx_glow_green.png", 256, "additive"),
        ("GlowAdditiveOrange.png", "vfx_glow_orange.png", 256, "additive"),
        ("NightBush01.png", "night_bush.png", 512, "opaque_dark_green"),
        ("Bush02.png", "bush_foliage.png", 512, "opaque_green"),
    ]
    for src_name, dst_name, target_size, mode in vfx_mappings:
        src_path = os.path.join(tex_src, src_name)
        if not os.path.exists(src_path):
            continue
        cl.reset_scene()
        img = bpy.data.images.load(os.path.abspath(src_path), check_existing=False)
        img.alpha_mode = "STRAIGHT"
        if img.size[0] != target_size or img.size[1] != target_size:
            img.scale(target_size, target_size)
        pix = list(img.pixels[:])
        if mode == "additive":
            for i in range(0, len(pix), 4):
                r, g, b = pix[i], pix[i + 1], pix[i + 2]
                lum = max(r, g, b)
                a = min(1.0, lum * 2.2)
                if a > 0.01:
                    pix[i] = min(1.0, r / max(lum, 0.01) * 0.95 + 0.15)
                    pix[i + 1] = min(1.0, g / max(lum, 0.01) * 0.95 + 0.15)
                    pix[i + 2] = min(1.0, b / max(lum, 0.01) * 0.95 + 0.10)
                pix[i + 3] = a
            img.pixels[:] = pix
        elif mode.startswith("opaque_"):
            bg = (0.05, 0.14, 0.06) if mode == "opaque_dark_green" else (0.10, 0.28, 0.08)
            for i in range(0, len(pix), 4):
                a = pix[i + 3]
                pix[i] = pix[i] * a + bg[0] * (1.0 - a)
                pix[i + 1] = pix[i + 1] * a + bg[1] * (1.0 - a)
                pix[i + 2] = pix[i + 2] * a + bg[2] * (1.0 - a)
                pix[i + 3] = 1.0
            img.pixels[:] = pix
        out_dirs = (
            [os.path.join(cl.ASSETS_DIR, "textures")]
            if dst_name.startswith("vfx_")
            else [cl.TEXTURES_DIR, os.path.join(cl.ASSETS_DIR, "textures")]
        )
        for out_dir in out_dirs:
            out_path = os.path.join(out_dir, dst_name)
            img.filepath_raw = out_path
            img.file_format = "PNG"
            img.save()
        copied += 1

    print(f"Synced {copied} authentic Minigore 2 terrain/prop/VFX textures.")


def _unity_tex_to_packed_image(tex_path):
    """Load an image path into Blender (converting JPG to RGBA PNG in memory cleanly) and pack it."""
    abs_path = os.path.abspath(tex_path)
    img = bpy.data.images.load(abs_path, check_existing=True)
    try:
        img.colorspace_settings.name = "sRGB"
    except Exception:
        pass
    if img.packed_file is None:
        img.pack()
    return img


def get_or_create_material_from_unity(mat_path, guids, cache, metallic=0.0, roughness=0.68):
    """Parse a Unity .mat YAML file and build a packed Principled BSDF Blender material."""
    key = (os.path.abspath(mat_path) if mat_path else None, metallic, roughness)
    if key in cache:
        return cache[key]

    tex_path = None
    tint = (1.0, 1.0, 1.0, 1.0)
    if mat_path and os.path.exists(mat_path):
        with open(mat_path, "r", encoding="utf-8", errors="ignore") as fp:
            txt = fp.read()
        m_tex = re.search(r"_MainTex:.*?guid:\s*([0-9a-f]{32})", txt, re.S)
        if m_tex:
            g = m_tex.group(1)
            if g != "0" * 32 and g in guids:
                cand = guids[g]
                if os.path.exists(cand):
                    tex_path = cand
        m_col = re.search(
            r"_Color:\s*\{r:\s*([^,]+),\s*g:\s*([^,]+),\s*b:\s*([^,]+),\s*a:\s*([^}]+)\}",
            txt,
        )
        if m_col:
            tint = (
                float(m_col.group(1)),
                float(m_col.group(2)),
                float(m_col.group(3)),
                float(m_col.group(4)),
            )

    mat_name = (
        os.path.splitext(os.path.basename(mat_path))[0]
        if mat_path
        else "Unity_Fallback"
    )
    mat = bpy.data.materials.new(name=mat_name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = tint
    bsdf.inputs["Metallic"].default_value = float(metallic)
    bsdf.inputs["Roughness"].default_value = float(roughness)

    if tex_path is not None:
        img = _unity_tex_to_packed_image(tex_path)
        tex_node = nt.nodes.new("ShaderNodeTexImage")
        tex_node.image = img
        tex_node.extension = "REPEAT"
        tex_node.location = (-320, 260)
        bsdf.inputs["Base Color"].default_value = (1.0, 1.0, 1.0, 1.0)
        nt.links.new(tex_node.outputs["Color"], bsdf.inputs["Base Color"])

    cache[key] = mat
    return mat


def parse_unity_mesh(asset_path):
    """Parse a YAML Unity Mesh .asset into positions, normals, uvs, and per-submesh triangles."""
    with open(asset_path, "r", encoding="utf-8", errors="ignore") as fp:
        txt = fp.read()

    # SubMeshes
    submeshes = []
    sm_block = re.search(r"m_SubMeshes:\s*\n(.*?)\n  m_Shapes:", txt, re.S)
    if sm_block:
        for entry in re.finditer(
            r"firstByte:\s*(\d+).*?indexCount:\s*(\d+).*?baseVertex:\s*(-?\d+).*?firstVertex:\s*(\d+).*?vertexCount:\s*(\d+)",
            sm_block.group(1),
            re.S,
        ):
            submeshes.append(
                {
                    "firstByte": int(entry.group(1)),
                    "indexCount": int(entry.group(2)),
                    "baseVertex": int(entry.group(3)),
                    "firstVertex": int(entry.group(4)),
                    "vertexCount": int(entry.group(5)),
                }
            )

    m_idx_fmt = re.search(r"m_IndexFormat:\s*(\d+)", txt)
    idx_format = int(m_idx_fmt.group(1)) if m_idx_fmt else 0
    idx_size = 2 if idx_format == 0 else 4
    idx_fmt_char = "<H" if idx_format == 0 else "<I"

    m_idx_buf = re.search(r"m_IndexBuffer:\s*([0-9a-fA-F]+)", txt)
    if not m_idx_buf:
        return None
    idx_bytes = bytes.fromhex(m_idx_buf.group(1).strip())

    m_vc = re.search(r"m_VertexCount:\s*(\d+)", txt)
    m_ds = re.search(r"m_DataSize:\s*(\d+)", txt)
    m_data = re.search(r"_typelessdata:\s*([0-9a-fA-F]+)", txt)
    if not m_vc or not m_ds or not m_data:
        return None

    vc = int(m_vc.group(1))
    data_size = int(m_ds.group(1))
    vbuf = bytes.fromhex(m_data.group(1).strip())
    if vc == 0 or len(vbuf) < data_size:
        return None

    channels = []
    ch_block = re.search(r"m_Channels:\s*\n(.*?)\n  m_BindPose:", txt, re.S)
    if not ch_block:
        ch_block = re.search(r"m_Channels:\s*\n(.*?)\n    m_DataSize:", txt, re.S)
    if ch_block:
        for cm in re.finditer(
            r"stream:\s*(\d+)\s*\n\s*offset:\s*(\d+)\s*\n\s*format:\s*(\d+)\s*\n\s*dimension:\s*(\d+)",
            ch_block.group(1),
        ):
            channels.append(
                (
                    int(cm.group(1)),
                    int(cm.group(2)),
                    int(cm.group(3)),
                    int(cm.group(4)) & 0xF,
                )
            )

    def _fmt_bytes(fmt):
        if fmt == 0:
            return 4
        if fmt == 1:
            return 2
        if fmt in (2, 3, 4, 5):
            return 1
        return 4

    # Calculate per-stream offsets and strides
    streams = {}
    for st, off, fmt, dim in channels:
        if dim == 0:
            continue
        end = off + dim * _fmt_bytes(fmt)
        streams[st] = max(streams.get(st, 0), end)
    # Round strides to 4 bytes
    for st in list(streams.keys()):
        streams[st] = ((streams[st] + 3) // 4) * 4
    if len(streams) == 1 and 0 in streams and vc > 0:
        streams[0] = data_size // vc

    stream_base = {}
    cur = 0
    for st in sorted(streams.keys()):
        stream_base[st] = cur
        cur += ((streams[st] * vc + 15) // 16) * 16 if len(streams) > 1 else streams[st] * vc

    def _read_attr(ch_idx, count_needed):
        if ch_idx >= len(channels):
            return None
        st, off, fmt, dim = channels[ch_idx]
        if dim == 0 or st not in streams:
            return None
        stride = streams[st]
        base = stream_base[st]
        code = "f" if fmt == 0 else ("e" if fmt == 1 else "B")
        unpack_fmt = f"<{dim}{code}"
        vals = []
        for i in range(vc):
            pos = base + i * stride + off
            if pos + dim * _fmt_bytes(fmt) > len(vbuf):
                vals.append((0.0,) * count_needed)
                continue
            raw_t = struct.unpack_from(unpack_fmt, vbuf, pos)
            if fmt in (2, 4):
                raw_t = tuple(x / 255.0 for x in raw_t)
            vals.append(raw_t[:count_needed])
        return vals

    positions = _read_attr(0, 3)
    if positions is None:
        return None
    normals = _read_attr(1, 3)
    uvs = _read_attr(4, 2) or [(0.0, 0.0)] * vc

    if not submeshes:
        submeshes = [
            {
                "firstByte": 0,
                "indexCount": len(idx_bytes) // idx_size,
                "baseVertex": 0,
            }
        ]

    tris = []
    for sm_idx, sm in enumerate(submeshes):
        start_b = sm["firstByte"]
        count = sm["indexCount"]
        base_v = sm["baseVertex"]
        for k in range(0, count - 2, 3):
            b0 = start_b + k * idx_size
            if b0 + 3 * idx_size > len(idx_bytes):
                break
            i0 = struct.unpack_from(idx_fmt_char, idx_bytes, b0)[0] + base_v
            i1 = struct.unpack_from(idx_fmt_char, idx_bytes, b0 + idx_size)[0] + base_v
            i2 = struct.unpack_from(idx_fmt_char, idx_bytes, b0 + 2 * idx_size)[0] + base_v
            if i0 != i1 and i1 != i2 and i0 != i2:
                tris.append((i0, i1, i2, sm_idx))

    return {
        "positions": positions,
        "normals": normals,
        "uvs": uvs,
        "tris": tris,
    }


def _parse_vec3(s):
    m = re.search(r"\{x:\s*([^,]+),\s*y:\s*([^,]+),\s*z:\s*([^}]+)\}", s)
    return Vector((float(m.group(1)), float(m.group(2)), float(m.group(3)))) if m else Vector()


def _parse_quat(s):
    m = re.search(
        r"\{x:\s*([^,]+),\s*y:\s*([^,]+),\s*z:\s*([^,]+),\s*w:\s*([^}]+)\}", s
    )
    if not m:
        return Quaternion((1.0, 0.0, 0.0, 0.0))
    return Quaternion(
        (float(m.group(4)), float(m.group(1)), float(m.group(2)), float(m.group(3)))
    )


def parse_unity_prefab(prefab_path, guids):
    """Extract active Renderable parts from a Unity .prefab with full world matrices."""
    with open(prefab_path, "r", encoding="utf-8", errors="ignore") as fp:
        txt = fp.read()

    docs = re.split(r"^--- !u!(\d+) &(-?\d+)\s*$", txt, flags=re.MULTILINE)
    # docs = [header, class_id, file_id, body, class_id, file_id, body, ...]
    game_objects = {}
    transforms = {}
    mesh_filters = {}
    renderers = {}

    for i in range(1, len(docs) - 2, 3):
        cid = int(docs[i])
        fid = docs[i + 1]
        body = docs[i + 2]
        if cid == 1:  # GameObject
            m_name = re.search(r"m_Name:\s*(.+)", body)
            m_act = re.search(r"m_IsActive:\s*(\d+)", body)
            game_objects[fid] = {
                "name": m_name.group(1).strip() if m_name else f"GO_{fid}",
                "active": (int(m_act.group(1)) != 0) if m_act else True,
            }
        elif cid == 4:  # Transform
            m_go = re.search(r"m_GameObject:\s*\{fileID:\s*(-?\d+)\}", body)
            m_rot = re.search(r"m_LocalRotation:\s*(\{[^}]+\})", body)
            m_pos = re.search(r"m_LocalPosition:\s*(\{[^}]+\})", body)
            m_scl = re.search(r"m_LocalScale:\s*(\{[^}]+\})", body)
            m_fat = re.search(r"m_Father:\s*\{fileID:\s*(-?\d+)\}", body)
            loc = _parse_vec3(m_pos.group(1)) if m_pos else Vector()
            rot = _parse_quat(m_rot.group(1)) if m_rot else Quaternion((1, 0, 0, 0))
            scl = _parse_vec3(m_scl.group(1)) if m_scl else Vector((1, 1, 1))
            local_mat = (
                Matrix.Translation(loc)
                @ rot.to_matrix().to_4x4()
                @ Matrix.Diagonal((scl.x, scl.y, scl.z, 1.0))
            )
            transforms[fid] = {
                "go": m_go.group(1) if m_go else None,
                "father": m_fat.group(1) if m_fat else "0",
                "local": local_mat,
            }
        elif cid == 33:  # MeshFilter
            m_go = re.search(r"m_GameObject:\s*\{fileID:\s*(-?\d+)\}", body)
            m_mesh = re.search(r"m_Mesh:.*?guid:\s*([0-9a-f]{32})", body, re.S)
            if m_go and m_mesh:
                mesh_filters[m_go.group(1)] = guids.get(m_mesh.group(1))
        elif cid in (23, 137):  # MeshRenderer or SkinnedMeshRenderer
            m_go = re.search(r"m_GameObject:\s*\{fileID:\s*(-?\d+)\}", body)
            m_en = re.search(r"m_Enabled:\s*(\d+)", body)
            enabled = (int(m_en.group(1)) != 0) if m_en else True
            mats = []
            for mm in re.finditer(r"guid:\s*([0-9a-f]{32})", body):
                mats.append(guids.get(mm.group(1)))
            if cid == 137:
                m_mesh = re.search(r"m_Mesh:.*?guid:\s*([0-9a-f]{32})", body, re.S)
                if m_go and m_mesh:
                    mesh_filters[m_go.group(1)] = guids.get(m_mesh.group(1))
                # Exclude m_Mesh guid from mats list if duplicated
                if mats and m_mesh and guids.get(m_mesh.group(1)) == mats[-1]:
                    mats = mats[:-1]
            if m_go:
                renderers[m_go.group(1)] = {"enabled": enabled, "mats": mats}

    # Resolve world transforms + active hierarchy
    go_to_tid = {tr["go"]: tid for tid, tr in transforms.items() if tr["go"]}
    world_cache = {}

    def _get_world(tid):
        if tid in world_cache:
            return world_cache[tid]
        tr = transforms.get(tid)
        if not tr:
            return Matrix.Identity(4)
        fat = tr["father"]
        if fat and fat != "0" and fat in transforms:
            mat = _get_world(fat) @ tr["local"]
        else:
            mat = tr["local"]
        world_cache[tid] = mat
        return mat

    def _is_go_active(go_id):
        cur = go_id
        while cur and cur in game_objects:
            if not game_objects[cur]["active"]:
                return False
            tid = go_to_tid.get(cur)
            if not tid or tid not in transforms:
                break
            fat = transforms[tid]["father"]
            if not fat or fat == "0" or fat not in transforms:
                break
            cur = transforms[fat]["go"]
        return True

    parts = []
    for go_id, mesh_path in mesh_filters.items():
        if not mesh_path or not os.path.exists(mesh_path):
            continue
        if not _is_go_active(go_id):
            continue
        rinfo = renderers.get(go_id, {"enabled": True, "mats": []})
        if not rinfo["enabled"]:
            continue
        tid = go_to_tid.get(go_id)
        u_world = _get_world(tid) if tid else Matrix.Identity(4)
        parts.append(
            {
                "name": game_objects.get(go_id, {}).get("name", "Part"),
                "mesh_path": mesh_path,
                "mat_paths": rinfo["mats"],
                "blender_mat": M_UNITY_TO_BLENDER @ u_world,
            }
        )
    return parts


def build_blender_mesh_object(name, parsed_mesh, xform_mat, mat_list):
    """Create a Blender Mesh Object from parsed Unity mesh + matrix, fixing winding on negative det."""
    det = xform_mat.to_3x3().determinant()
    flip_winding = det < 0.0

    positions = parsed_mesh["positions"]
    uvs = parsed_mesh["uvs"]
    tris = parsed_mesh["tris"]

    bm = bmesh.new()
    uv_layer = bm.loops.layers.uv.verify()

    b_verts = []
    for p in positions:
        vp = xform_mat @ Vector((p[0], p[1], p[2]))
        b_verts.append(bm.verts.new(vp))
    bm.verts.ensure_lookup_table()

    for i0, i1, i2, sm_idx in tris:
        tri_idx = (i0, i2, i1) if flip_winding else (i0, i1, i2)
        try:
            f = bm.faces.new((b_verts[tri_idx[0]], b_verts[tri_idx[1]], b_verts[tri_idx[2]]))
        except ValueError:
            continue
        f.smooth = True
        f.material_index = min(sm_idx, max(0, len(mat_list) - 1))
        for loop, vi in zip(f.loops, tri_idx):
            u, v = uvs[vi]
            loop[uv_layer].uv = (float(u), float(v))

    bm.normal_update()
    mesh_data = bpy.data.meshes.new(name + "_Data")
    bm.to_mesh(mesh_data)
    bm.free()

    if mesh_data.uv_layers:
        mesh_data.uv_layers[0].name = "UVMap"
    for m in mat_list:
        mesh_data.materials.append(m)

    obj = bpy.data.objects.new(name, mesh_data)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _normalize_objects_bounds(objs, target_size, mode="height", center_all=False):
    """Center objects in XY (or XYZ for center_all) with Z min at 0 (unless center_all), and scale."""
    min_v = Vector((1e9, 1e9, 1e9))
    max_v = Vector((-1e9, -1e9, -1e9))
    for obj in objs:
        for v in obj.data.vertices:
            co = v.co
            min_v.x = min(min_v.x, co.x)
            min_v.y = min(min_v.y, co.y)
            min_v.z = min(min_v.z, co.z)
            max_v.x = max(max_v.x, co.x)
            max_v.y = max(max_v.y, co.y)
            max_v.z = max(max_v.z, co.z)

    dims = max_v - min_v
    if mode == "height":
        ref = max(dims.z, 1e-4)
    else:
        ref = max(dims.x, dims.y, dims.z, 1e-4)
    scale = float(target_size) / ref

    cx = 0.5 * (min_v.x + max_v.x)
    cy = 0.5 * (min_v.y + max_v.y)
    cz = 0.5 * (min_v.z + max_v.z) if center_all else min_v.z
    offset = Vector((-cx, -cy, -cz))

    for obj in objs:
        for v in obj.data.vertices:
            v.co = (v.co + offset) * scale
        obj.data.update()

    return (dims * scale), (min_v + offset) * scale, (max_v + offset) * scale


def _assign_unity_character_weights(joined_obj, part_ranges, height, width):
    """Assign clean skinning weights across 14 HUMANOID_BONE_NAMES for Unity part meshes."""
    for bname in cl.HUMANOID_BONE_NAMES:
        if bname not in joined_obj.vertex_groups:
            joined_obj.vertex_groups.new(name=bname)

    def _add(v_idx, bone, w=1.0):
        joined_obj.vertex_groups[bone].add([v_idx], float(w), "REPLACE")

    # Classify each part's vertex index slice
    for start_v, end_v, part_name in part_ranges:
        low = part_name.lower()
        if any(k in low for k in ("head", "hair", "hat", "bow", "jaw", "helmet")):
            for vi in range(start_v, end_v):
                _add(vi, "Head", 1.0)
        elif "handleft" in low or "armleft" in low:
            for vi in range(start_v, end_v):
                _add(vi, "Forearm_L", 1.0)
        elif "handright" in low or "armright" in low:
            for vi in range(start_v, end_v):
                _add(vi, "Forearm_R", 1.0)
        elif any(k in low for k in ("weapon", "axe", "cleaver", "sabre")):
            for vi in range(start_v, end_v):
                _add(vi, "WeaponSocket", 1.0)
        else:
            # Body mesh: find its local Z span for accurate limb segmentation
            zs = [joined_obj.data.vertices[vi].co.z for vi in range(start_v, end_v)]
            xs = [joined_obj.data.vertices[vi].co.x for vi in range(start_v, end_v)]
            b_min_z = min(zs) if zs else 0.0
            b_max_z = max(zs) if zs else height * 0.5
            b_h = max(b_max_z - b_min_z, 1e-4)
            half_w = max(max(abs(x) for x in xs), 0.15) if xs else 0.35

            for vi in range(start_v, end_v):
                co = joined_obj.data.vertices[vi].co
                nz = (co.z - b_min_z) / b_h
                nx = co.x / half_w
                if nz >= 0.42 and nx > 0.48:
                    bone = "Forearm_L" if nx > 0.72 else "Arm_L"
                elif nz >= 0.42 and nx < -0.48:
                    bone = "Forearm_R" if nx < -0.72 else "Arm_R"
                elif nz >= 0.72:
                    bone = "Chest"
                elif nz >= 0.50:
                    bone = "Spine"
                elif nz >= 0.34:
                    bone = "Pelvis"
                elif co.x >= 0.0:
                    bone = "Thigh_L" if nz >= 0.17 else "Shin_L"
                else:
                    bone = "Thigh_R" if nz >= 0.17 else "Shin_R"
                _add(vi, bone, 1.0)


def import_rigged_character(
    out_id,
    category,
    prefab_rel,
    target_height,
    anim_style,
    guids,
    extra_filter=None,
    rot_z_deg=0.0,
):
    """Import a Unity character/zombie/boss prefab, rig it to 14 bones, animate, and export LODs."""
    cl.reset_scene()
    prefab_path = os.path.join(VENDOR_ASSETS, prefab_rel)
    parts = parse_unity_prefab(prefab_path, guids)
    mat_cache = {}

    rot_mat = Matrix.Rotation(math.radians(rot_z_deg), 4, "Z") if rot_z_deg != 0.0 else Matrix.Identity(4)

    part_objs = []
    for p in parts:
        pname = p["name"]
        if extra_filter and not extra_filter(pname):
            continue
        parsed = parse_unity_mesh(p["mesh_path"])
        if parsed is None or not parsed["tris"]:
            continue
        mats = [
            get_or_create_material_from_unity(mp, guids, mat_cache, metallic=0.0, roughness=0.66)
            for mp in (p["mat_paths"] or [None])
        ]
        obj = build_blender_mesh_object(pname, parsed, rot_mat @ p["blender_mat"], mats)
        part_objs.append((obj, pname))

    if not part_objs:
        raise RuntimeError(f"No mesh parts imported for {out_id} from {prefab_rel}")

    dims, _, _ = _normalize_objects_bounds(
        [o for o, _ in part_objs], target_height, mode="height", center_all=False
    )

    # Track vertex ranges prior to joining
    ranges = []
    cursor = 0
    for obj, pname in part_objs:
        vc = len(obj.data.vertices)
        ranges.append((cursor, cursor + vc, pname))
        cursor += vc

    bpy.ops.object.select_all(action="DESELECT")
    for obj, _ in part_objs:
        obj.select_set(True)
    base_obj = part_objs[0][0]
    bpy.context.view_layer.objects.active = base_obj
    if len(part_objs) > 1:
        bpy.ops.object.join()
    base_obj.name = out_id + "_Mesh"
    base_obj.data.name = out_id + "_MeshData"
    if base_obj.data.uv_layers:
        base_obj.data.uv_layers[0].name = "UVMap"

    arm_scale = target_height / 1.66
    arm_obj = cl.build_humanoid_armature(out_id, scale=arm_scale)
    _assign_unity_character_weights(base_obj, ranges, target_height, dims.x)

    base_obj.parent = arm_obj
    arm_mod = base_obj.modifiers.new(name="Armature", type="ARMATURE")
    arm_mod.object = arm_obj
    arm_mod.use_vertex_groups = True

    anims = cl.generate_character_animations(arm_obj, style=anim_style)
    entry = cl.export_character_lods(
        out_id, category, arm_obj, base_obj, anims, decimate_ratio=0.45
    )
    print(f"Imported rigged {out_id} ({category}): LOD0={entry['poly_count_lod0']} LOD1={entry['poly_count_lod1']}")
    return entry


def import_static_prefab(
    out_id,
    asset_category,
    blend_category,
    prefab_rel,
    target_size,
    size_mode,
    center_all,
    guids,
    part_filter=None,
    metallic=0.0,
    roughness=0.62,
    rot_z_deg=0.0,
):
    """Import a static Unity prefab (weapon, loot, tree, torch) cleanly into GLB + .blend."""
    cl.reset_scene()
    prefab_path = os.path.join(VENDOR_ASSETS, prefab_rel)
    parts = parse_unity_prefab(prefab_path, guids)
    mat_cache = {}
    rot_mat = Matrix.Rotation(math.radians(rot_z_deg), 4, "Z") if rot_z_deg != 0.0 else Matrix.Identity(4)

    objs = []
    for p in parts:
        pname = p["name"]
        if part_filter and not part_filter(pname):
            continue
        parsed = parse_unity_mesh(p["mesh_path"])
        if parsed is None or not parsed["tris"]:
            continue
        mats = [
            get_or_create_material_from_unity(
                mp, guids, mat_cache, metallic=metallic, roughness=roughness
            )
            for mp in (p["mat_paths"] or [None])
        ]
        objs.append(build_blender_mesh_object(pname, parsed, rot_mat @ p["blender_mat"], mats))

    if not objs:
        raise RuntimeError(f"No static parts imported for {out_id} from {prefab_rel}")

    _normalize_objects_bounds(objs, target_size, mode=size_mode, center_all=center_all)
    entry = cl.export_static_asset(out_id, asset_category, objs, blend_category=blend_category)
    print(f"Imported static {out_id} ({asset_category}): tris={entry['poly_count']}")
    return entry


def import_single_mesh_prop(
    out_id,
    mesh_rel,
    mat_rel,
    target_height,
    guids,
    rot_z_deg=0.0,
):
    """Import a standalone Unity .asset prop mesh (grave, rock, fence, dead tree)."""
    cl.reset_scene()
    mesh_path = os.path.join(VENDOR_ASSETS, mesh_rel)
    mat_path = os.path.join(VENDOR_ASSETS, mat_rel)
    parsed = parse_unity_mesh(mesh_path)
    if parsed is None or not parsed["tris"]:
        raise RuntimeError(f"Failed to parse {mesh_rel}")
    mat = get_or_create_material_from_unity(mat_path, guids, {}, metallic=0.0, roughness=0.78)

    rot_mat = Matrix.Rotation(math.radians(rot_z_deg), 4, "Z") if rot_z_deg != 0.0 else Matrix.Identity(4)
    obj = build_blender_mesh_object(out_id, parsed, rot_mat @ M_UNITY_TO_BLENDER, [mat])
    _normalize_objects_bounds([obj], target_height, mode="height", center_all=False)
    entry = cl.export_static_asset(out_id, "environments", [obj], blend_category="props")
    print(f"Imported prop {out_id}: tris={entry['poly_count']}")
    return entry


def build_unity_arena_env(
    name,
    albedo_png,
    has_fence=True,
    rock_tex="stone_cliff.png",
    top_tex=None,
    bush_tex=None,
):
    """Build a navigable 60x60m arena with 1:1 UV-mapped Minigore 2 terrain, bushes, and cliffs."""
    cl.reset_scene()
    m_ground = cl.make_textured_material(f"{name}_Ground", albedo_png, roughness=0.86)
    m_plank = cl.make_textured_material(f"{name}_Plank", "wood_plank.png", roughness=0.74)
    m_cliff = cl.make_textured_material(f"{name}_Cliff", rock_tex, roughness=0.86)
    m_top = cl.make_textured_material(f"{name}_Top", top_tex, roughness=0.68) if top_tex else None

    ground = cl.add_box(
        "Ground", (60.0, 60.0, 1.0), (0.0, 0.0, -0.5), bevel=0.05, material=m_ground, uv_scale=1.0
    )
    bm = bmesh.new()
    bm.from_mesh(ground.data)
    uv_layer = bm.loops.layers.uv.verify()
    for face in bm.faces:
        for loop in face.loops:
            co = loop.vert.co
            u = (co.x / 60.0) + 0.5
            v = (-co.y / 60.0) + 0.5
            loop[uv_layer].uv = (u, v)
    bm.to_mesh(ground.data)
    bm.free()

    objs = [ground]
    if bush_tex is not None:
        m_bush = cl.make_textured_material(f"{name}_Bush", bush_tex, roughness=0.78)
        for i in range(16):
            ang = i * (2.0 * math.pi / 16.0) + (0.14 if i % 2 == 0 else -0.10)
            rad = 17.5 + (i % 3) * 2.6
            bx = rad * math.cos(ang)
            by = rad * math.sin(ang)
            objs.append(
                cl.add_sphere(
                    f"BushMain_{i}",
                    radius=1.25 + (i % 2) * 0.25,
                    subdivisions=2,
                    location=(bx, by, 0.72),
                    scale=(1.2, 1.1, 0.88),
                    material=m_bush,
                    uv_scale=0.6,
                    smooth=True,
                )
            )
            objs.append(
                cl.add_sphere(
                    f"BushSideA_{i}",
                    radius=0.88,
                    subdivisions=2,
                    location=(bx + math.cos(ang + 1.1) * 1.05, by + math.sin(ang + 1.1) * 1.05, 0.52),
                    scale=(1.05, 1.0, 0.85),
                    material=m_bush,
                    uv_scale=0.65,
                    smooth=True,
                )
            )
            objs.append(
                cl.add_sphere(
                    f"BushSideB_{i}",
                    radius=0.78,
                    subdivisions=2,
                    location=(bx + math.cos(ang - 1.2) * 0.95, by + math.sin(ang - 1.2) * 0.95, 0.48),
                    scale=(1.0, 1.05, 0.85),
                    material=m_bush,
                    uv_scale=0.65,
                    smooth=True,
                )
            )
    if has_fence:
        build_environments._add_fence_ring(objs, 16, 25.0, m_plank, skip_quadrant=False)
    build_environments._add_perimeter_cliffs(objs, 18, 28.0, 2.5, 3.4, m_cliff, top_mat=m_top, uv_scale=0.45)
    return cl.export_static_asset(name, "environments", objs, blend_category="environments")


def _weapon_part_keep(name):
    low = name.lower()
    excluded = ("handleft", "handright", "hand_", "handl", "handr", "body", "head", "outline", "glow", "strap", "muzzle")
    return not any(tok in low for tok in excluded)


def _loot_part_keep(name):
    low = name.lower()
    return not any(tok in low for tok in ("glow", "bloom", "outline", "hand"))


def main():
    t0 = time.time()
    if not os.path.isdir(VENDOR_ASSETS):
        raise FileNotFoundError(f"Vendor assets missing: {VENDOR_ASSETS}")

    guids = build_guid_index(VENDOR_ASSETS)
    print(f"Indexed {len(guids)} Unity GUIDs from {VENDOR_ASSETS}")

    # Copy authentic Minigore 2 biome/prop textures into textures dirs
    sync_terrain_and_prop_textures()

    entries = []
    groups = {}

    def _run_group(gname, items):
        entries.extend(items)
        groups[gname] = {"count": len(items), "elapsed_sec": 0.0}

    # 1. Playable Characters (4)
    gt = time.time()
    chars = [
        import_rigged_character("john_hero", "characters", "Models/JohnGore1st/JohnGore1st.prefab", 1.78, "hero", guids),
        build_ibrahim_character.build_ibrahim_hero(),
        import_rigged_character("jenny_hunter", "characters", "Models/JennyGore1st/JennyGore1st.prefab", 1.72, "hero", guids),
        import_rigged_character("ranger_warden", "characters", "Models/BikeBaron1st/BikeBaron1st.prefab", 1.80, "hero", guids),
    ]
    _run_group("characters", chars)
    groups["characters"]["elapsed_sec"] = round(time.time() - gt, 2)

    # 2. Zombies (16)
    gt = time.time()
    zombies = [
        import_rigged_character("zombie_basic", "zombies", "Models/Zombie_Jake1st/Zombie_Jake1st.prefab", 1.76, "zombie_walker", guids),
        import_rigged_character("zombie_fast", "zombies", "Models/ZombieAggressive1st/ZombieAggressive1st.prefab", 1.66, "zombie_runner", guids),
        import_rigged_character("zombie_heavy", "zombies", "Models/LumberjackGuard1st/LumberjackGuard1st.prefab", 2.08, "zombie_brute", guids),
        import_rigged_character("zombie_ranged", "zombies", "Models/Zombie_Sensei1st/Zombie_Sensei1st.prefab", 1.75, "zombie_walker", guids),
        import_rigged_character("zombie_explosive", "zombies", "Models/Zombie_Santa1st/Zombie_Santa1st.prefab", 1.74, "zombie_runner", guids),
        import_rigged_character("zombie_armored", "zombies", "Models/CossackGuard1st/CossackGuard1st.prefab", 1.90, "zombie_brute", guids),
        import_rigged_character("zombie_elite", "zombies", "Models/ZombieGore1st/ZombieGore1st.prefab", 1.98, "zombie_walker", guids),
        import_rigged_character("zombie_giant", "zombies", "Models/ChefGiant1st/ChefGiant1st.prefab", 2.68, "zombie_brute", guids),
        import_rigged_character("zombie_chef_minion", "zombies", "Models/ChefGuard1st/ChefGuard1st.prefab", 1.58, "zombie_walker", guids),
        import_rigged_character("zombie_pork_guard", "zombies", "Models/PorkGuard1st/PorkGuard1st.prefab", 1.38, "zombie_runner", guids),
        import_rigged_character("zombie_pork_druid", "zombies", "Models/PorkDruid1st/PorkDruid1st.prefab", 1.62, "zombie_walker", guids),
        import_rigged_character("zombie_moose", "zombies", "Models/Moose1st/Moose1st.prefab", 1.88, "zombie_runner", guids),
        import_rigged_character("zombie_furry_imp", "zombies", "Models/FurrySmall1st/FurrySmall1st.prefab", 1.12, "zombie_runner", guids),
        import_rigged_character("zombie_penguin", "zombies", "Models/Penguin1st/Penguin1st.prefab", 1.22, "zombie_walker", guids),
        import_rigged_character("zombie_bunny_beast", "zombies", "Models/BunnyGiant1st/BunnyGiant1st.prefab", 2.45, "zombie_brute", guids),
        import_rigged_character("zombie_grim_reaper", "zombies", "Models/GrimReaper1st/GrimReaper1st.prefab", 2.05, "zombie_walker", guids),
    ]
    _run_group("zombies", zombies)
    groups["zombies"]["elapsed_sec"] = round(time.time() - gt, 2)

    # 3. Bosses (4)
    gt = time.time()
    bosses = [
        import_rigged_character("boss_lumberjack_titan", "bosses", "Models/LumberjackGiant1st/LumberjackGiant1st.prefab", 3.10, "boss", guids),
        import_rigged_character("boss_necromancer_lord", "bosses", "Models/MetusalemCarryingJenny/MetusalemCarryingJenny.prefab", 3.25, "boss", guids),
        import_rigged_character("boss_frankenstein", "bosses", "Models/Monstrosity1st/Monstrosity1st.prefab", 3.20, "boss", guids),
        import_rigged_character("boss_winter_general", "bosses", "Models/CossackGeneral1st/CossackGeneral1st.prefab", 3.15, "boss", guids),
    ]
    _run_group("bosses", bosses)
    groups["bosses"]["elapsed_sec"] = round(time.time() - gt, 2)

    # 4. Weapons (6) + Loot (5)
    gt = time.time()
    weapons_and_loot = [
        import_static_prefab("weapon_pistol", "weapons", "weapons", "Models/Weapons/MachineGun/WeaponMachineGun/WeaponMachineGun.prefab", 0.52, "max", True, guids, part_filter=_weapon_part_keep, metallic=0.45, roughness=0.42),
        import_static_prefab("weapon_shotgun", "weapons", "weapons", "Models/Weapons/Shotgun/WeaponShotgun/WeaponShotgun.prefab", 0.86, "max", True, guids, part_filter=_weapon_part_keep, metallic=0.42, roughness=0.46),
        import_static_prefab("weapon_assault_rifle", "weapons", "weapons", "Models/Weapons/M60/WeaponM60/WeaponM60.prefab", 0.98, "max", True, guids, part_filter=_weapon_part_keep, metallic=0.45, roughness=0.44),
        import_static_prefab("weapon_minigun", "weapons", "weapons", "Models/Weapons/Minigun/WeaponMinigun/WeaponMinigun.prefab", 1.08, "max", True, guids, part_filter=_weapon_part_keep, metallic=0.52, roughness=0.38),
        import_static_prefab("weapon_grenade_launcher", "weapons", "weapons", "Models/Weapons/GrenadeLauncher/WeaponGrenadeLauncher/WeaponGrenadeLauncher.prefab", 0.84, "max", True, guids, part_filter=_weapon_part_keep, metallic=0.40, roughness=0.48),
        import_static_prefab("weapon_chainsaw", "weapons", "weapons", "Models/ItemMeleeChainsaw/ItemMeleeChainsaw.prefab", 0.96, "max", True, guids, part_filter=_weapon_part_keep, metallic=0.48, roughness=0.40),
        import_static_prefab("loot_coin", "weapons", "weapons", "Models/ChallengeGoldCoin/ChallengeGoldCoin.prefab", 0.52, "max", True, guids, part_filter=_loot_part_keep, metallic=0.65, roughness=0.28),
        import_static_prefab("loot_medkit", "weapons", "weapons", "Models/ItemHealthpack/ItemHealthpack.prefab", 0.56, "max", True, guids, part_filter=_loot_part_keep, metallic=0.05, roughness=0.55),
        import_static_prefab("loot_ammo_crate", "weapons", "weapons", "Models/AmmoBoxSpecial/AmmoBoxSpecial.prefab", 0.68, "max", True, guids, part_filter=_loot_part_keep, metallic=0.20, roughness=0.60),
        import_static_prefab("loot_clover_powerup", "weapons", "weapons", "Models/ItemClover/ItemClover.prefab", 0.62, "max", True, guids, part_filter=_loot_part_keep, metallic=0.0, roughness=0.48),
        import_static_prefab("loot_chest", "weapons", "weapons", "Models/VictoryChest/VictoryChest.prefab", 0.92, "max", False, guids, part_filter=_loot_part_keep, metallic=0.40, roughness=0.45),
    ]
    _run_group("weapons", weapons_and_loot)
    groups["weapons"]["elapsed_sec"] = round(time.time() - gt, 2)

    # 5. Props (10: authentic Unity prop meshes + Minigore-textured barrels/crates/cabins/cactus)
    gt = time.time()
    props = [
        import_static_prefab("prop_pine_tree", "environments", "props", "Models/ChallengeTreeLarge/ChallengeTreeLarge.prefab", 4.6, "height", False, guids, roughness=0.78),
        build_props.build_prop_dead_tree(),
        build_props.build_prop_rock_cluster(),
        import_single_mesh_prop("prop_gravestone", "Models/TerrainGraveyard/Meshes/(237) TerrainProps_Grave01.asset", "Models/TerrainGraveyard/Materials/TerrainProps.mat", 1.45, guids),
        import_single_mesh_prop("prop_wooden_fence", "Models/TerrainFrozenPlains/Meshes/(287) TerrainProps_FenceLow01.asset", "Models/TerrainFrozenPlains/Materials/Fence01.mat", 1.15, guids),
        build_props.build_prop_explosive_barrel(),
        build_props.build_prop_crate(),
        build_props.build_prop_cabin(),
        build_props.build_prop_cactus(),
        import_static_prefab("prop_lantern_post", "environments", "props", "Models/ItemTorch/ItemTorch.prefab", 2.2, "height", False, guids, part_filter=lambda n: "hand" not in n.lower(), roughness=0.52),
    ]
    _run_group("props", props)
    groups["props"]["elapsed_sec"] = round(time.time() - gt, 2)

    # 6. Environments (5 authentic 1:1 Minigore 2 ground maps + 2 themed arenas)
    gt = time.time()
    envs = [
        build_unity_arena_env("env_forest", "forest_albedo.png", has_fence=True, bush_tex="bush_foliage.png"),
        build_unity_arena_env("env_graveyard", "graveyard_albedo.png", has_fence=True, rock_tex="cobble_stone.png", bush_tex="night_bush.png"),
        build_unity_arena_env("env_snowy_wilderness", "snowy_wilderness_albedo.png", has_fence=False, top_tex="snowy_wilderness_albedo.png"),
        build_unity_arena_env("env_desert", "desert_albedo.png", has_fence=True, rock_tex="cobble_stone.png"),
        build_environments.build_env_abandoned_village(),
        build_unity_arena_env("env_dark_forest", "dark_forest_albedo.png", has_fence=False, bush_tex="night_bush.png"),
        build_environments.build_env_boss_arena(),
    ]
    _run_group("environments", envs)
    groups["environments"]["elapsed_sec"] = round(time.time() - gt, 2)

    total_elapsed = round(time.time() - t0, 3)
    manifest = {
        "schema_version": 1,
        "blender_version": "5.2",
        "total_assets": len(entries),
        "assets": [
            {
                "id": e["id"],
                "category": e["category"],
                "lod0": e["lod0"],
                "lod1": e["lod1"],
                "poly_count": e["poly_count"],
                "poly_count_lod0": e["poly_count_lod0"],
                "poly_count_lod1": e["poly_count_lod1"],
                "bones": e["bones"],
                "animations": e["animations"],
            }
            for e in entries
        ],
    }
    manifest_path = os.path.join(cl.ASSETS_DIR, "asset_manifest.json")
    with open(manifest_path, "w", encoding="utf-8") as fp:
        json.dump(manifest, fp, indent=2)

    report = {
        "total_assets": len(entries),
        "total_elapsed_sec": total_elapsed,
        "groups": groups,
        "manifest_path": cl.rel_asset_path(manifest_path),
        "entries": entries,
    }
    report_path = os.path.join(cl.EXPORTS_DIR, "export_report.json")
    cl.ensure_dir(os.path.dirname(report_path))
    with open(report_path, "w", encoding="utf-8") as fp:
        json.dump(report, fp, indent=2)

    print(f"IMPORT_UNITY_ASSETS COMPLETE: {len(entries)} assets in {total_elapsed}s")


if __name__ == "__main__":
    main()
