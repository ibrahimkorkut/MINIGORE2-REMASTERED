//! Skeletal animation sampling, pose cross-fade blending, and GPU skinning matrix palettes.

pub mod blender;
pub mod clip;
pub mod skeleton;
pub mod skinning;

pub use blender::{blend_poses, AnimationPlayer};
pub use clip::sample_clip;
pub use skeleton::{rest_pose, LocalTransform, MAX_JOINTS};
pub use skinning::compute_skin_matrices;
