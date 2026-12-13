//! Collision query result types for raycasts and volume overlaps.

use glam::Vec3;
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle};

/// Result of a world raycast query (bullets, line-of-sight).
#[derive(Debug, Clone, Copy)]
pub struct RaycastHit {
    pub collider_handle: ColliderHandle,
    pub body_handle: Option<RigidBodyHandle>,
    pub user_data: u64,
    pub point: Vec3,
    pub normal: Vec3,
    pub distance: f32,
}

/// Result of an overlap sphere/volume query (explosions, pickups, AoE).
#[derive(Debug, Clone, Copy)]
pub struct OverlapHit {
    pub collider_handle: ColliderHandle,
    pub body_handle: Option<RigidBodyHandle>,
    pub user_data: u64,
}
