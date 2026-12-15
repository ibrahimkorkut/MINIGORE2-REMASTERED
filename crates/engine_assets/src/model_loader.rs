//! glTF 2.0 / GLB mesh, PBR material, bounding volume, and skeletal rig loader.

use crate::texture_loader::LoadedTexture;
use crate::AssetError;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3};
use gltf::image::Format as GltfImageFormat;
use std::collections::HashMap;
use std::path::Path;

/// Interleaved GPU-ready vertex layout with skeletal skinning weights.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub joints: [u16; 4],
    pub weights: [f32; 4],
}

impl Default for Vertex {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
            joints: [0; 4],
            weights: [0.0; 4],
        }
    }
}

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Default for Aabb {
    fn default() -> Self {
        Self {
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        }
    }
}

impl Aabb {
    /// Computes an AABB enclosing all points (or zero AABB if empty).
    pub fn from_points(points: impl Iterator<Item = Vec3>) -> Self {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        let mut any = false;
        for p in points {
            any = true;
            min = min.min(p);
            max = max.max(p);
        }
        if any {
            Self { min, max }
        } else {
            Self::default()
        }
    }

    pub fn merge(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn half_extents(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }
}

/// Bounding sphere computed around a mesh or model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelBoundingSphere {
    pub center: Vec3,
    pub radius: f32,
}

impl Default for ModelBoundingSphere {
    fn default() -> Self {
        Self {
            center: Vec3::ZERO,
            radius: 0.0,
        }
    }
}

impl ModelBoundingSphere {
    pub fn from_points(points: &[Vec3], center: Vec3) -> Self {
        let mut max_r2 = 0.0f32;
        for &p in points {
            max_r2 = max_r2.max(p.distance_squared(center));
        }
        Self {
            center,
            radius: max_r2.sqrt(),
        }
    }
}

/// Extracted PBR material properties and optional embedded base color, normal, metallic-roughness,
/// and occlusion textures.
#[derive(Debug, Clone)]
pub struct MaterialData {
    pub name: Option<String>,
    pub base_color_factor: [f32; 4],
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub emissive_factor: [f32; 3],
    pub base_color_texture: Option<LoadedTexture>,
    pub normal_texture: Option<LoadedTexture>,
    pub normal_scale: f32,
    pub metallic_roughness_texture: Option<LoadedTexture>,
    pub occlusion_texture: Option<LoadedTexture>,
    pub occlusion_strength: f32,
    pub is_reflective_surface: bool,
}

impl Default for MaterialData {
    fn default() -> Self {
        Self {
            name: None,
            base_color_factor: [1.0, 1.0, 1.0, 1.0],
            metallic_factor: 0.0,
            roughness_factor: 0.8,
            emissive_factor: [0.0, 0.0, 0.0],
            base_color_texture: None,
            normal_texture: None,
            normal_scale: 1.0,
            metallic_roughness_texture: None,
            occlusion_texture: None,
            occlusion_strength: 1.0,
            is_reflective_surface: false,
        }
    }
}

/// Single renderable primitive inside a loaded GLB model.
#[derive(Debug, Clone)]
pub struct MeshPrimitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub material: MaterialData,
    pub aabb: Aabb,
    pub bounding_sphere: ModelBoundingSphere,
}

/// Single skeletal joint extracted from a glTF skin.
#[derive(Debug, Clone)]
pub struct Joint {
    pub node_index: usize,
    pub parent_index: Option<usize>,
    pub name: String,
    pub rest_translation: Vec3,
    pub rest_rotation: Quat,
    pub rest_scale: Vec3,
    pub inverse_bind_matrix: Mat4,
}

/// Skeletal hierarchy extracted from a glTF skin.
#[derive(Debug, Clone, Default)]
pub struct Skeleton {
    pub joints: Vec<Joint>,
    pub node_to_joint: HashMap<usize, usize>,
}

impl Skeleton {
    pub fn joint_count(&self) -> usize {
        self.joints.len()
    }

    pub fn joint_index_by_name(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|j| j.name == name)
    }
}

/// Complete loaded 3D asset with all primitives, bounds, and optional skeleton.
#[derive(Debug, Clone)]
pub struct LoadedModel {
    pub name: String,
    pub primitives: Vec<MeshPrimitive>,
    pub skeleton: Option<Skeleton>,
    pub aabb: Aabb,
    pub bounding_sphere: ModelBoundingSphere,
}

/// Loads a `.glb` / `.gltf` file from disk.
pub fn load_glb(path: impl AsRef<Path>) -> Result<LoadedModel, AssetError> {
    let path = path.as_ref();
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("model")
        .to_string();
    let (document, buffers, images) = gltf::import(path)?;
    parse_gltf_document(&document, &buffers, &images, name)
}

/// Loads a `.glb` binary asset from an in-memory byte slice.
pub fn load_glb_from_slice(bytes: &[u8], name: impl Into<String>) -> Result<LoadedModel, AssetError> {
    let (document, buffers, images) = gltf::import_slice(bytes)?;
    parse_gltf_document(&document, &buffers, &images, name.into())
}

pub(crate) fn parse_gltf_document(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
    name: String,
) -> Result<LoadedModel, AssetError> {
    let skeleton = extract_skeleton(document, buffers);
    let mut primitives = Vec::new();
    let mut all_positions = Vec::new();

    for mesh in document.meshes() {
        for prim in mesh.primitives() {
            let reader = prim.reader(|buffer| buffers.get(buffer.index()).map(|d| d.0.as_slice()));

            let positions: Vec<[f32; 3]> = match reader.read_positions() {
                Some(iter) => iter.collect(),
                None => continue,
            };
            if positions.is_empty() {
                continue;
            }

            let normals: Vec<[f32; 3]> = reader
                .read_normals()
                .map(|iter| iter.collect())
                .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);

            let uvs: Vec<[f32; 2]> = reader
                .read_tex_coords(0)
                .map(|tc| tc.into_f32().collect())
                .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);

            let joints: Vec<[u16; 4]> = reader
                .read_joints(0)
                .map(|j| j.into_u16().collect())
                .unwrap_or_else(|| vec![[0; 4]; positions.len()]);

            let weights: Vec<[f32; 4]> = reader
                .read_weights(0)
                .map(|w| w.into_f32().collect())
                .unwrap_or_else(|| vec![[0.0; 4]; positions.len()]);

            let mut vertices = Vec::with_capacity(positions.len());
            let mut prim_points = Vec::with_capacity(positions.len());

            for i in 0..positions.len() {
                let pos = positions[i];
                let norm = normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
                let uv = uvs.get(i).copied().unwrap_or([0.0, 0.0]);
                let j = joints.get(i).copied().unwrap_or([0; 4]);
                let mut w = weights.get(i).copied().unwrap_or([0.0; 4]);
                let sum = w[0] + w[1] + w[2] + w[3];
                if sum > 1e-6 {
                    w[0] /= sum;
                    w[1] /= sum;
                    w[2] /= sum;
                    w[3] /= sum;
                }

                vertices.push(Vertex {
                    position: pos,
                    normal: norm,
                    uv,
                    joints: j,
                    weights: w,
                });
                let p = Vec3::from_array(pos);
                prim_points.push(p);
                all_positions.push(p);
            }

            let indices: Vec<u32> = reader
                .read_indices()
                .map(|idx| idx.into_u32().collect())
                .unwrap_or_else(|| (0..vertices.len() as u32).collect());

            let material = extract_material(&prim.material(), images);
            let aabb = Aabb::from_points(prim_points.iter().copied());
            let bounding_sphere = ModelBoundingSphere::from_points(&prim_points, aabb.center());

            primitives.push(MeshPrimitive {
                vertices,
                indices,
                material,
                aabb,
                bounding_sphere,
            });
        }
    }

    let aabb = Aabb::from_points(all_positions.iter().copied());
    let bounding_sphere = ModelBoundingSphere::from_points(&all_positions, aabb.center());

    Ok(LoadedModel {
        name,
        primitives,
        skeleton,
        aabb,
        bounding_sphere,
    })
}

pub(crate) fn extract_skeleton(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
) -> Option<Skeleton> {
    let skin = document
        .nodes()
        .find_map(|n| n.skin())
        .or_else(|| document.skins().next())?;

    let mut parent_node_map: HashMap<usize, usize> = HashMap::new();
    for node in document.nodes() {
        for child in node.children() {
            parent_node_map.insert(child.index(), node.index());
        }
    }

    let joint_nodes: Vec<gltf::Node<'_>> = skin.joints().collect();
    if joint_nodes.is_empty() {
        return None;
    }

    let mut node_to_joint = HashMap::with_capacity(joint_nodes.len());
    for (joint_idx, node) in joint_nodes.iter().enumerate() {
        node_to_joint.insert(node.index(), joint_idx);
    }

    let reader = skin.reader(|buffer| buffers.get(buffer.index()).map(|d| d.0.as_slice()));
    let ibms: Vec<Mat4> = reader
        .read_inverse_bind_matrices()
        .map(|iter| iter.map(|m| Mat4::from_cols_array_2d(&m)).collect())
        .unwrap_or_else(|| vec![Mat4::IDENTITY; joint_nodes.len()]);

    let mut joints = Vec::with_capacity(joint_nodes.len());
    for (joint_idx, node) in joint_nodes.iter().enumerate() {
        let mut parent_joint = None;
        let mut cur = parent_node_map.get(&node.index()).copied();
        while let Some(parent_node_idx) = cur {
            if let Some(&pj) = node_to_joint.get(&parent_node_idx) {
                parent_joint = Some(pj);
                break;
            }
            cur = parent_node_map.get(&parent_node_idx).copied();
        }

        let (t, r, s) = node.transform().decomposed();
        let ibm = ibms.get(joint_idx).copied().unwrap_or(Mat4::IDENTITY);
        let name = node
            .name()
            .map(ToString::to_string)
            .unwrap_or_else(|| format!("joint_{joint_idx}"));

        joints.push(Joint {
            node_index: node.index(),
            parent_index: parent_joint,
            name,
            rest_translation: Vec3::from_array(t),
            rest_rotation: Quat::from_array(r).normalize(),
            rest_scale: Vec3::from_array(s),
            inverse_bind_matrix: ibm,
        });
    }

    Some(Skeleton {
        joints,
        node_to_joint,
    })
}

fn extract_material(material: &gltf::Material<'_>, images: &[gltf::image::Data]) -> MaterialData {
    let pbr = material.pbr_metallic_roughness();
    let base_color_texture = pbr
        .base_color_texture()
        .and_then(|info| images.get(info.texture().source().index()))
        .and_then(convert_gltf_image_to_rgba8);
    let normal_info = material.normal_texture();
    let normal_scale = normal_info.as_ref().map(|i| i.scale()).unwrap_or(1.0);
    let normal_texture = normal_info
        .and_then(|info| images.get(info.texture().source().index()))
        .and_then(convert_gltf_image_to_rgba8);
    let metallic_roughness_texture = pbr
        .metallic_roughness_texture()
        .and_then(|info| images.get(info.texture().source().index()))
        .and_then(convert_gltf_image_to_rgba8);
    let occlusion_info = material.occlusion_texture();
    let occlusion_strength = occlusion_info.as_ref().map(|i| i.strength()).unwrap_or(1.0);
    let occlusion_texture = occlusion_info
        .and_then(|info| images.get(info.texture().source().index()))
        .and_then(convert_gltf_image_to_rgba8);

    let name_str = material.name().map(ToString::to_string);
    let name_lower = name_str.as_deref().unwrap_or("").to_ascii_lowercase();
    let roughness_factor = pbr.roughness_factor();
    let metallic_factor = pbr.metallic_factor();
    let is_reflective_surface = name_lower.contains("reflective")
        || name_lower.contains("water")
        || name_lower.contains("ice")
        || name_lower.contains("puddle")
        || (roughness_factor <= 0.16 && metallic_factor >= 0.05);

    MaterialData {
        name: name_str,
        base_color_factor: pbr.base_color_factor(),
        metallic_factor,
        roughness_factor,
        emissive_factor: material.emissive_factor(),
        base_color_texture,
        normal_texture,
        normal_scale,
        metallic_roughness_texture,
        occlusion_texture,
        occlusion_strength,
        is_reflective_surface,
    }
}

fn convert_gltf_image_to_rgba8(img: &gltf::image::Data) -> Option<LoadedTexture> {
    let pixel_count = (img.width as usize).checked_mul(img.height as usize)?;
    let mut rgba8 = Vec::with_capacity(pixel_count * 4);

    match img.format {
        GltfImageFormat::R8 => {
            for &r in &img.pixels {
                rgba8.extend_from_slice(&[r, r, r, 255]);
            }
        }
        GltfImageFormat::R8G8 => {
            for px in img.pixels.chunks_exact(2) {
                rgba8.extend_from_slice(&[px[0], px[1], 0, 255]);
            }
        }
        GltfImageFormat::R8G8B8 => {
            for px in img.pixels.chunks_exact(3) {
                rgba8.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
        GltfImageFormat::R8G8B8A8 => {
            rgba8.extend_from_slice(&img.pixels);
        }
        GltfImageFormat::R16 => {
            for px in img.pixels.chunks_exact(2) {
                let v = px[1];
                rgba8.extend_from_slice(&[v, v, v, 255]);
            }
        }
        GltfImageFormat::R16G16 => {
            for px in img.pixels.chunks_exact(4) {
                rgba8.extend_from_slice(&[px[1], px[3], 0, 255]);
            }
        }
        GltfImageFormat::R16G16B16 => {
            for px in img.pixels.chunks_exact(6) {
                rgba8.extend_from_slice(&[px[1], px[3], px[5], 255]);
            }
        }
        GltfImageFormat::R16G16B16A16 => {
            for px in img.pixels.chunks_exact(8) {
                rgba8.extend_from_slice(&[px[1], px[3], px[5], px[7]]);
            }
        }
        GltfImageFormat::R32G32B32FLOAT => {
            for px in img.pixels.chunks_exact(12) {
                let r = (f32::from_le_bytes(px[0..4].try_into().ok()?).clamp(0.0, 1.0) * 255.0) as u8;
                let g = (f32::from_le_bytes(px[4..8].try_into().ok()?).clamp(0.0, 1.0) * 255.0) as u8;
                let b = (f32::from_le_bytes(px[8..12].try_into().ok()?).clamp(0.0, 1.0) * 255.0) as u8;
                rgba8.extend_from_slice(&[r, g, b, 255]);
            }
        }
        GltfImageFormat::R32G32B32A32FLOAT => {
            for px in img.pixels.chunks_exact(16) {
                let r = (f32::from_le_bytes(px[0..4].try_into().ok()?).clamp(0.0, 1.0) * 255.0) as u8;
                let g = (f32::from_le_bytes(px[4..8].try_into().ok()?).clamp(0.0, 1.0) * 255.0) as u8;
                let b = (f32::from_le_bytes(px[8..12].try_into().ok()?).clamp(0.0, 1.0) * 255.0) as u8;
                let a = (f32::from_le_bytes(px[12..16].try_into().ok()?).clamp(0.0, 1.0) * 255.0) as u8;
                rgba8.extend_from_slice(&[r, g, b, a]);
            }
        }
    }

    LoadedTexture::from_rgba8(img.width, img.height, rgba8).ok()
}

#[cfg(test)]
pub(crate) mod test_helpers {
    pub fn build_test_glb(json: &str, bin: &[u8]) -> Vec<u8> {
        let mut json_bytes = json.as_bytes().to_vec();
        while json_bytes.len() % 4 != 0 {
            json_bytes.push(b' ');
        }
        let mut bin_bytes = bin.to_vec();
        while bin_bytes.len() % 4 != 0 {
            bin_bytes.push(0);
        }

        let total_len = 12 + 8 + json_bytes.len() + 8 + bin_bytes.len();
        let mut out = Vec::with_capacity(total_len);
        out.extend_from_slice(&0x46546C67u32.to_le_bytes()); // "glTF"
        out.extend_from_slice(&2u32.to_le_bytes()); // version 2
        out.extend_from_slice(&(total_len as u32).to_le_bytes());

        out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&0x4E4F534Au32.to_le_bytes()); // "JSON"
        out.extend_from_slice(&json_bytes);

        out.extend_from_slice(&(bin_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&0x004E4942u32.to_le_bytes()); // "BIN\0"
        out.extend_from_slice(&bin_bytes);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_skinned_glb_with_skeleton_and_bounds() {
        // 3 vertices (pos + norm + uv + joints + weights), 3 u16 indices, 2 inverse bind matrices
        let mut bin = Vec::new();
        let positions: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        let normals: [[f32; 3]; 3] = [[0.0, 0.0, 1.0]; 3];
        let uvs: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let joints: [[u16; 4]; 3] = [[0, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0]];
        let weights: [[f32; 4]; 3] = [[1.0, 0.0, 0.0, 0.0]; 3];
        let indices: [u16; 3] = [0, 1, 2];

        let pos_off = bin.len();
        for p in positions {
            for f in p {
                bin.extend_from_slice(&f.to_le_bytes());
            }
        }
        let norm_off = bin.len();
        for n in normals {
            for f in n {
                bin.extend_from_slice(&f.to_le_bytes());
            }
        }
        let uv_off = bin.len();
        for u in uvs {
            for f in u {
                bin.extend_from_slice(&f.to_le_bytes());
            }
        }
        let joint_off = bin.len();
        for j in joints {
            for v in j {
                bin.extend_from_slice(&v.to_le_bytes());
            }
        }
        let weight_off = bin.len();
        for w in weights {
            for f in w {
                bin.extend_from_slice(&f.to_le_bytes());
            }
        }
        let idx_off = bin.len();
        for i in indices {
            bin.extend_from_slice(&i.to_le_bytes());
        }
        while bin.len() % 4 != 0 {
            bin.push(0);
        }
        let ibm_off = bin.len();
        let ibm0 = Mat4::IDENTITY.to_cols_array();
        let ibm1 = Mat4::from_translation(Vec3::new(0.0, -1.0, 0.0)).to_cols_array();
        for f in ibm0.into_iter().chain(ibm1.into_iter()) {
            bin.extend_from_slice(&f.to_le_bytes());
        }

        let json = format!(
            r#"{{
  "asset": {{"version": "2.0"}},
  "scene": 0,
  "scenes": [{{"nodes": [0, 1]}}],
  "nodes": [
    {{"mesh": 0, "skin": 0}},
    {{"name": "root", "children": [2]}},
    {{"name": "spine", "translation": [0.0, 1.0, 0.0]}}
  ],
  "skins": [{{"joints": [1, 2], "inverseBindMatrices": 6}}],
  "materials": [{{
    "name": "HeroMat",
    "pbrMetallicRoughness": {{
      "baseColorFactor": [0.8, 0.2, 0.1, 1.0],
      "metallicFactor": 0.3,
      "roughnessFactor": 0.6
    }}
  }}],
  "meshes": [{{
    "primitives": [{{
      "attributes": {{
        "POSITION": 0,
        "NORMAL": 1,
        "TEXCOORD_0": 2,
        "JOINTS_0": 3,
        "WEIGHTS_0": 4
      }},
      "indices": 5,
      "material": 0
    }}]
  }}],
  "buffers": [{{"byteLength": {}}}],
  "bufferViews": [
    {{"buffer": 0, "byteOffset": {}, "byteLength": 36}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 36}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 24}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 24}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 48}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 6}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 128}}
  ],
  "accessors": [
    {{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0,0,0], "max": [1,2,0]}},
    {{"bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC3"}},
    {{"bufferView": 2, "componentType": 5126, "count": 3, "type": "VEC2"}},
    {{"bufferView": 3, "componentType": 5123, "count": 3, "type": "VEC4"}},
    {{"bufferView": 4, "componentType": 5126, "count": 3, "type": "VEC4"}},
    {{"bufferView": 5, "componentType": 5123, "count": 3, "type": "SCALAR"}},
    {{"bufferView": 6, "componentType": 5126, "count": 2, "type": "MAT4"}}
  ]
}}"#,
            bin.len(),
            pos_off,
            norm_off,
            uv_off,
            joint_off,
            weight_off,
            idx_off,
            ibm_off
        );

        let glb = test_helpers::build_test_glb(&json, &bin);
        let model = load_glb_from_slice(&glb, "hero_test").expect("load test glb");

        assert_eq!(model.name, "hero_test");
        assert_eq!(model.primitives.len(), 1);
        let prim = &model.primitives[0];
        assert_eq!(prim.vertices.len(), 3);
        assert_eq!(prim.indices, vec![0, 1, 2]);
        assert_eq!(prim.vertices[1].joints, [1, 0, 0, 0]);
        assert!((prim.material.metallic_factor - 0.3).abs() < 1e-5);
        assert_eq!(model.aabb.min, Vec3::ZERO);
        assert_eq!(model.aabb.max, Vec3::new(1.0, 2.0, 0.0));
        assert!(model.bounding_sphere.radius > 1.0);

        let skel = model.skeleton.expect("skeleton present");
        assert_eq!(skel.joints.len(), 2);
        assert_eq!(skel.joints[0].name, "root");
        assert_eq!(skel.joints[0].parent_index, None);
        assert_eq!(skel.joints[1].name, "spine");
        assert_eq!(skel.joints[1].parent_index, Some(0));
        assert!((skel.joints[1].rest_translation - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-5);
    }
}
