//! Local joint transforms and rest pose extraction from `engine_assets::Skeleton`.

use engine_assets::Skeleton;
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Maximum number of skeletal bones supported by the GPU skinning uniform palette.
pub const MAX_JOINTS: usize = 64;

/// Local TRS transform of a single skeletal joint relative to its parent.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocalTransform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for LocalTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl LocalTransform {
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };

    pub fn to_mat4(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation.normalize(), self.translation)
    }

    pub fn lerp(self, other: Self, weight: f32) -> Self {
        let t = weight.clamp(0.0, 1.0);
        Self {
            translation: self.translation.lerp(other.translation, t),
            rotation: self.rotation.normalize().slerp(other.rotation.normalize(), t),
            scale: self.scale.lerp(other.scale, t),
        }
    }
}

/// Builds a pose initialized to each joint's bind/rest local transform.
pub fn rest_pose(skeleton: &Skeleton) -> Vec<LocalTransform> {
    skeleton
        .joints
        .iter()
        .map(|j| LocalTransform {
            translation: j.rest_translation,
            rotation: j.rest_rotation.normalize(),
            scale: j.rest_scale,
        })
        .collect()
}
