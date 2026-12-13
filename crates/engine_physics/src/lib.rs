//! Rapier3D physics world (colliders, raycasts, sphere overlaps, move-and-slide)
//! plus a fast 2D spatial hash grid for O(1) zombie swarm neighbor queries.

pub mod collision;
pub mod physics_world;
pub mod rigidbody;
pub mod spatial_queries;

pub use collision::{OverlapHit, RaycastHit};
pub use physics_world::PhysicsWorld;
pub use rigidbody::{BodyHandle, BodyType, PhysicsColliderShape};
pub use spatial_queries::SpatialGrid;
