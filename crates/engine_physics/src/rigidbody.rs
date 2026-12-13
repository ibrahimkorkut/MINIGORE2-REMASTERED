//! Rigid body and collider descriptor types.

use glam::Vec3;
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle};
use serde::{Deserialize, Serialize};

/// Wrapper around Rapier's `RigidBodyHandle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyHandle(pub RigidBodyHandle);

/// Wrapper around Rapier's `ColliderHandle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicsColliderHandle(pub ColliderHandle);

/// Physics body simulation mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyType {
    Static,
    Dynamic,
    KinematicPosition,
}

/// Supported primitive collider geometries.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PhysicsColliderShape {
    Cuboid { half_extents: Vec3 },
    Cylinder { half_height: f32, radius: f32 },
    CapsuleY { half_height: f32, radius: f32 },
    Ball { radius: f32 },
}
