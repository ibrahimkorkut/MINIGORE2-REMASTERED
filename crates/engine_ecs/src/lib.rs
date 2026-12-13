//! Bevy ECS 0.14 world wrapper, core gameplay/rendering components, resources, and utility systems.

pub mod components;
pub mod resources;
pub mod systems;
pub mod world;

pub use components::{
    AnimatedRig, BoundingSphere, ColliderDesc, ColliderShape, EnemyMarker, Lifetime, NameTag,
    PointLight, RenderMesh, Transform, Velocity,
};
pub use resources::{DebugMetrics, InputResource, TimeResource};
pub use systems::{integrate_velocities, sync_debug_entity_count, tick_lifetimes};
pub use world::EcsWorld;
