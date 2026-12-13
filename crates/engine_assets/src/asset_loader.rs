//! High-level manifest-driven batch asset loader.

use crate::animation_loader::load_animations_from_glb;
use crate::asset_registry::{AssetManifest, AssetRegistry};
use crate::model_loader::load_glb;
use crate::texture_loader::load_texture;
use crate::AssetError;
use std::path::Path;

fn resolve_asset_path(assets_root: &Path, rel: &str) -> std::path::PathBuf {
    let direct = assets_root.join(rel);
    if direct.exists() {
        return direct;
    }
    if let Some(parent) = assets_root.parent() {
        let from_parent = parent.join(rel);
        if from_parent.exists() {
            return from_parent;
        }
    }
    direct
}

/// Loads all models, LOD1 variants, animations, and textures listed in `manifest_path`
/// relative to `assets_root`. Missing individual files are logged and skipped rather than
/// crashing partial builds.
pub fn load_manifest_assets(
    assets_root: impl AsRef<Path>,
    manifest_path: impl AsRef<Path>,
) -> Result<AssetRegistry, AssetError> {
    let assets_root = assets_root.as_ref();
    let manifest = AssetManifest::from_file(manifest_path)?;
    let mut registry = AssetRegistry::new();
    if let Some(dist) = manifest.lod_switch_distance {
        registry.lod_switch_distance = dist;
    }

    for entry in &manifest.models {
        let primary_rel = entry.lod0.as_deref().or(entry.path.as_deref());
        if let Some(rel) = primary_rel {
            let full_path = resolve_asset_path(assets_root, rel);
            match load_glb(&full_path) {
                Ok(model) => {
                    registry.register_model(&entry.id, model);
                    if let Ok(clips) = load_animations_from_glb(&full_path) {
                        for clip in clips {
                            let clip_key = format!("{}/{}", entry.id, clip.name);
                            registry.register_clip(clip_key, clip);
                        }
                    }
                }
                Err(err) => {
                    tracing::warn!(
                        "Failed to load model '{}' at {}: {err}",
                        entry.id,
                        full_path.display()
                    );
                }
            }
        }

        if let Some(lod1_rel) = &entry.lod1 {
            let lod1_path = resolve_asset_path(assets_root, lod1_rel);
            match load_glb(&lod1_path) {
                Ok(model) => {
                    registry.register_model_lod1(&entry.id, model);
                }
                Err(err) => {
                    tracing::warn!(
                        "Failed to load LOD1 model '{}' at {}: {err}",
                        entry.id,
                        lod1_path.display()
                    );
                }
            }
        }
    }

    for tex in &manifest.textures {
        let full_path = resolve_asset_path(assets_root, &tex.path);
        match load_texture(&full_path) {
            Ok(loaded) => {
                registry.register_texture(&tex.id, loaded);
            }
            Err(err) => {
                tracing::warn!(
                    "Failed to load texture '{}' at {}: {err}",
                    tex.id,
                    full_path.display()
                );
            }
        }
    }

    Ok(registry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn manifest_json_parses_with_optional_fields() {
        let dir = std::env::temp_dir().join("minigore2_manifest_test");
        let _ = fs::create_dir_all(&dir);
        let manifest_path = dir.join("asset_manifest.json");
        fs::write(
            &manifest_path,
            r#"{"lod_switch_distance": 35.0, "models": [], "textures": [], "audio": []}"#,
        )
        .expect("write manifest");

        let reg = load_manifest_assets(&dir, &manifest_path).expect("load manifest");
        assert!((reg.lod_switch_distance - 35.0).abs() < 1e-5);
        assert!(reg.get_texture("white").is_some());
        let _ = fs::remove_dir_all(&dir);
    }
}
