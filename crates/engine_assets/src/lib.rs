//! Asset loading (glTF/GLB meshes, skeletons, animations, textures) and LOD asset registry.

pub mod animation_loader;
pub mod asset_loader;
pub mod asset_registry;
pub mod model_loader;
pub mod texture_loader;

use thiserror::Error;

/// Errors returned while loading or registering game assets.
#[derive(Debug, Error)]
pub enum AssetError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("glTF import error: {0}")]
    Gltf(#[from] gltf::Error),
    #[error("Image decode error: {0}")]
    Image(#[from] image::ImageError),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid asset data: {0}")]
    InvalidData(String),
}

pub use animation_loader::{
    load_animations_from_glb, load_animations_from_slice, AnimationChannel, AnimationClip,
    KeyframeQuat, KeyframeVec3,
};
pub use asset_loader::load_manifest_assets;
pub use asset_registry::{
    AssetManifest, AssetRegistry, ClipHandle, ManifestAudioEntry, ManifestModelEntry,
    ManifestTextureEntry, ModelHandle, TextureHandle,
};
pub use model_loader::{
    load_glb, load_glb_from_slice, Aabb, Joint, LoadedModel, MaterialData, MeshPrimitive,
    ModelBoundingSphere, Skeleton, Vertex,
};
pub use texture_loader::{
    checkerboard, flat_normal_1x1, load_texture, load_texture_from_bytes, white_1x1, LoadedTexture,
};
