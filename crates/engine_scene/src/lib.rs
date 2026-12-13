//! Biome scene definitions, procedural arena prop/spawn layouts, frustum culling, and LOD helpers.

pub mod scene_graph;
pub mod scene_loader;
pub mod scene_manager;

pub use scene_graph::{
    is_sphere_visible, select_lod, BiomeConfig, BiomeId, ColorGrading, FrustumPlanes,
    PropPlacement, PropScatterRule,
};
pub use scene_loader::{biome_config, load_biome_from_json};
pub use scene_manager::{LoadedScene, SceneManager};
