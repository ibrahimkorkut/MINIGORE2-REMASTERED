//! Core ECS components shared across engine and gameplay crates.

use bevy_ecs::prelude::Component;
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// 3D spatial transform in world space.
#[derive(Component, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn from_position(position: Vec3) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }

    pub fn from_xyz(x: f32, y: f32, z: f32) -> Self {
        Self::from_position(Vec3::new(x, y, z))
    }

    /// Computes the column-major 4x4 TRS model matrix.
    pub fn to_mat4(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}

/// Linear velocity in world units per second.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Velocity(pub Vec3);

/// Renderable mesh instance descriptor.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderMesh {
    pub mesh_id: String,
    pub tint: [f32; 4],
    pub hit_flash: f32,
    pub cast_shadow: bool,
    pub visible: bool,
}

impl Default for RenderMesh {
    fn default() -> Self {
        Self {
            mesh_id: String::new(),
            tint: [1.0, 1.0, 1.0, 1.0],
            hit_flash: 0.0,
            cast_shadow: true,
            visible: true,
        }
    }
}

impl RenderMesh {
    pub fn new(mesh_id: impl Into<String>) -> Self {
        Self {
            mesh_id: mesh_id.into(),
            ..Default::default()
        }
    }
}

/// Skeletal animation playback state component.
#[derive(Component, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimatedRig {
    pub clip_name: String,
    pub time: f32,
    pub speed: f32,
    pub looping: bool,
}

impl Default for AnimatedRig {
    fn default() -> Self {
        Self {
            clip_name: String::from("idle"),
            time: 0.0,
            speed: 1.0,
            looping: true,
        }
    }
}

/// Primitive collider shape description attached to ECS entities.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ColliderShape {
    Box { half_extents: Vec3 },
    Cylinder { half_height: f32, radius: f32 },
    Capsule { half_height: f32, radius: f32 },
    Sphere { radius: f32 },
}

/// Physics collider metadata component.
#[derive(Component, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ColliderDesc {
    pub shape: ColliderShape,
    pub is_sensor: bool,
    pub is_static: bool,
    pub offset: Vec3,
}

impl Default for ColliderDesc {
    fn default() -> Self {
        Self {
            shape: ColliderShape::Capsule {
                half_height: 0.5,
                radius: 0.4,
            },
            is_sensor: false,
            is_static: false,
            offset: Vec3::ZERO,
        }
    }
}

/// Dynamic point light emitter (muzzle flashes, explosions, lanterns).
#[derive(Component, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PointLight {
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
}

impl Default for PointLight {
    fn default() -> Self {
        Self {
            color: [1.0, 0.85, 0.6],
            intensity: 2.0,
            range: 8.0,
        }
    }
}

/// Remaining lifetime in seconds before automatic despawn.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Lifetime(pub f32);

/// Human-readable debug name tag.
#[derive(Component, Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameTag(pub String);

/// Local-space bounding sphere for frustum culling and broad checks.
#[derive(Component, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoundingSphere {
    pub center_offset: Vec3,
    pub radius: f32,
}

impl Default for BoundingSphere {
    fn default() -> Self {
        Self {
            center_offset: Vec3::ZERO,
            radius: 1.0,
        }
    }
}

/// Lightweight marker component for tracking active enemy count in `DebugMetrics`.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct EnemyMarker;
