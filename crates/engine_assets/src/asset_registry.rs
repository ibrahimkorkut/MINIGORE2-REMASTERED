//! Asset manifest schema and central `AssetRegistry` with LOD0/LOD1 lookup.

use crate::animation_loader::AnimationClip;
use crate::model_loader::LoadedModel;
use crate::texture_loader::{flat_normal_1x1, white_1x1, LoadedTexture};
use crate::AssetError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Numeric handle referencing a registered `LoadedModel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModelHandle(pub u32);

/// Numeric handle referencing a registered `LoadedTexture`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureHandle(pub u32);

/// Numeric handle referencing a registered `AnimationClip`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClipHandle(pub u32);

/// Model entry inside `assets/asset_manifest.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ManifestModelEntry {
    pub id: String,
    pub path: Option<String>,
    pub lod0: Option<String>,
    pub lod1: Option<String>,
    pub category: Option<String>,
    pub animations_source: Option<String>,
}

/// Texture entry inside `assets/asset_manifest.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ManifestTextureEntry {
    pub id: String,
    pub path: String,
}

/// Audio entry inside `assets/asset_manifest.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ManifestAudioEntry {
    pub id: String,
    pub path: String,
    pub category: Option<String>,
}

/// Root manifest structure matching `assets/asset_manifest.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetManifest {
    pub version: Option<String>,
    pub lod_switch_distance: Option<f32>,
    #[serde(alias = "assets")]
    pub models: Vec<ManifestModelEntry>,
    pub textures: Vec<ManifestTextureEntry>,
    pub audio: Vec<ManifestAudioEntry>,
}

impl AssetManifest {
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, AssetError> {
        let raw = fs::read_to_string(path.as_ref())?;
        Ok(serde_json::from_str(&raw)?)
    }
}

/// Central runtime storage for loaded models, textures, and animation clips.
pub struct AssetRegistry {
    models: Vec<LoadedModel>,
    model_by_id: HashMap<String, ModelHandle>,
    model_lod1_by_id: HashMap<String, ModelHandle>,
    textures: Vec<LoadedTexture>,
    texture_by_id: HashMap<String, TextureHandle>,
    clips: Vec<AnimationClip>,
    clip_by_id: HashMap<String, ClipHandle>,
    pub lod_switch_distance: f32,
}

impl Default for AssetRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetRegistry {
    /// Creates an `AssetRegistry` seeded with default `"white"` and `"flat_normal"` textures.
    pub fn new() -> Self {
        let mut reg = Self {
            models: Vec::new(),
            model_by_id: HashMap::new(),
            model_lod1_by_id: HashMap::new(),
            textures: Vec::new(),
            texture_by_id: HashMap::new(),
            clips: Vec::new(),
            clip_by_id: HashMap::new(),
            lod_switch_distance: 28.0,
        };
        reg.register_texture("white", white_1x1());
        reg.register_texture("flat_normal", flat_normal_1x1());
        reg
    }

    /// Registers a primary (LOD0) model under `id`.
    pub fn register_model(&mut self, id: impl Into<String>, model: LoadedModel) -> ModelHandle {
        let id = id.into();
        if let Some(&handle) = self.model_by_id.get(&id) {
            self.models[handle.0 as usize] = model;
            return handle;
        }
        let handle = ModelHandle(self.models.len() as u32);
        self.models.push(model);
        self.model_by_id.insert(id, handle);
        handle
    }

    /// Registers an optional LOD1 simplified mesh for an existing or future `id`.
    pub fn register_model_lod1(&mut self, id: impl Into<String>, model: LoadedModel) -> ModelHandle {
        let id = id.into();
        if let Some(&handle) = self.model_lod1_by_id.get(&id) {
            self.models[handle.0 as usize] = model;
            return handle;
        }
        let handle = ModelHandle(self.models.len() as u32);
        self.models.push(model);
        self.model_lod1_by_id.insert(id, handle);
        handle
    }

    /// Looks up a model by string ID.
    pub fn get_model(&self, id: &str) -> Option<&LoadedModel> {
        self.model_by_id
            .get(id)
            .and_then(|h| self.models.get(h.0 as usize))
    }

    /// Looks up a model by numeric `ModelHandle`.
    pub fn get_model_by_handle(&self, handle: ModelHandle) -> Option<&LoadedModel> {
        self.models.get(handle.0 as usize)
    }

    /// Selects LOD1 when `distance >= lod_switch_distance` and LOD1 is registered; otherwise LOD0.
    pub fn get_mesh_lod(&self, id: &str, distance: f32) -> Option<&LoadedModel> {
        if distance >= self.lod_switch_distance {
            if let Some(lod1_handle) = self.model_lod1_by_id.get(id) {
                return self.models.get(lod1_handle.0 as usize);
            }
        }
        self.get_model(id)
    }

    /// Registers a texture under `id`.
    pub fn register_texture(
        &mut self,
        id: impl Into<String>,
        texture: LoadedTexture,
    ) -> TextureHandle {
        let id = id.into();
        if let Some(&handle) = self.texture_by_id.get(&id) {
            self.textures[handle.0 as usize] = texture;
            return handle;
        }
        let handle = TextureHandle(self.textures.len() as u32);
        self.textures.push(texture);
        self.texture_by_id.insert(id, handle);
        handle
    }

    pub fn get_texture(&self, id: &str) -> Option<&LoadedTexture> {
        self.texture_by_id
            .get(id)
            .and_then(|h| self.textures.get(h.0 as usize))
    }

    pub fn get_texture_by_handle(&self, handle: TextureHandle) -> Option<&LoadedTexture> {
        self.textures.get(handle.0 as usize)
    }

    /// Registers an animation clip under `id` (e.g. `"hero/walk"` or `"walk"`).
    pub fn register_clip(&mut self, id: impl Into<String>, clip: AnimationClip) -> ClipHandle {
        let id = id.into();
        if let Some(&handle) = self.clip_by_id.get(&id) {
            self.clips[handle.0 as usize] = clip;
            return handle;
        }
        let handle = ClipHandle(self.clips.len() as u32);
        self.clips.push(clip);
        self.clip_by_id.insert(id, handle);
        handle
    }

    pub fn get_clip(&self, id: &str) -> Option<&AnimationClip> {
        self.clip_by_id
            .get(id)
            .and_then(|h| self.clips.get(h.0 as usize))
    }

    pub fn get_clip_by_handle(&self, handle: ClipHandle) -> Option<&AnimationClip> {
        self.clips.get(handle.0 as usize)
    }

    pub fn model_count(&self) -> usize {
        self.model_by_id.len()
    }

    pub fn texture_count(&self) -> usize {
        self.texture_by_id.len()
    }

    pub fn clip_count(&self) -> usize {
        self.clip_by_id.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_loader::{Aabb, ModelBoundingSphere};

    fn dummy_model(name: &str) -> LoadedModel {
        LoadedModel {
            name: name.to_string(),
            primitives: Vec::new(),
            skeleton: None,
            aabb: Aabb::default(),
            bounding_sphere: ModelBoundingSphere::default(),
        }
    }

    #[test]
    fn lod_lookup_switches_by_distance() {
        let mut reg = AssetRegistry::new();
        reg.lod_switch_distance = 25.0;
        reg.register_model("zombie", dummy_model("zombie_lod0"));
        reg.register_model_lod1("zombie", dummy_model("zombie_lod1"));

        assert_eq!(reg.get_mesh_lod("zombie", 10.0).unwrap().name, "zombie_lod0");
        assert_eq!(reg.get_mesh_lod("zombie", 30.0).unwrap().name, "zombie_lod1");
        assert_eq!(reg.get_model("zombie").unwrap().name, "zombie_lod0");
    }
}
