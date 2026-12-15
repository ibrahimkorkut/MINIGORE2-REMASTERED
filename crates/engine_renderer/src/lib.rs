//! Custom wgpu 22 PBR, 2-Cascade Shadow, Instancing, Skinning, Bloom & egui Renderer.

pub mod camera;
pub mod instancing;
pub mod lighting;
pub mod materials;
pub mod post_processing;
pub mod renderer;
pub mod shaders;
pub mod shadows;
pub mod ui_overlay;

pub use camera::TopDownCamera;
pub use instancing::{
    InstanceBatcher, InstanceRaw, JointPaletteGpu, SkinnedDrawCall, StaticDrawBatch,
};
pub use lighting::{GlobalLightingUniform, PointLightGpu, RenderQualitySettings, MAX_POINT_LIGHTS};
pub use materials::{GpuMaterial, GpuTexture, MaterialUniform};
pub use post_processing::{PostProcessFrameParams, PostProcessor};
pub use renderer::{RenderStats, RenderSubmission, Renderer};
pub use shadows::{
    compute_cascade_matrices, ShadowMapSystem, CASCADE_FAR_DIST, CASCADE_SPLIT_DIST,
    SHADOW_CASCADE_COUNT, SHADOW_MAP_SIZE,
};
pub use ui_overlay::EguiOverlay;
