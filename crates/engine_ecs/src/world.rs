//! High-level `EcsWorld` owning a `bevy_ecs::world::World` and fixed/update schedules.

use crate::resources::{DebugMetrics, InputResource, TimeResource};
use bevy_ecs::prelude::{IntoSystemConfigs, Resource, Schedule, World};
use engine_core::InputState;

/// Container owning the ECS `World` alongside `fixed_schedule` and `update_schedule`.
pub struct EcsWorld {
    pub world: World,
    pub fixed_schedule: Schedule,
    pub update_schedule: Schedule,
}

impl Default for EcsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl EcsWorld {
    /// Creates an `EcsWorld` pre-populated with `TimeResource`, `InputResource`, and `DebugMetrics`.
    pub fn new() -> Self {
        let mut world = World::new();
        world.insert_resource(TimeResource::default());
        world.insert_resource(InputResource(InputState::new_without_gamepad(1280, 720)));
        world.insert_resource(DebugMetrics::default());

        Self {
            world,
            fixed_schedule: Schedule::default(),
            update_schedule: Schedule::default(),
        }
    }

    pub fn insert_resource<R: Resource>(&mut self, resource: R) {
        self.world.insert_resource(resource);
    }

    pub fn resource<R: Resource>(&self) -> &R {
        self.world.resource::<R>()
    }

    pub fn resource_mut<R: Resource>(&mut self) -> bevy_ecs::world::Mut<'_, R> {
        self.world.resource_mut::<R>()
    }

    pub fn add_fixed_systems<M>(&mut self, systems: impl IntoSystemConfigs<M>) {
        self.fixed_schedule.add_systems(systems);
    }

    pub fn add_update_systems<M>(&mut self, systems: impl IntoSystemConfigs<M>) {
        self.update_schedule.add_systems(systems);
    }

    /// Runs all systems registered in `fixed_schedule`.
    pub fn run_fixed(&mut self) {
        self.fixed_schedule.run(&mut self.world);
    }

    /// Runs all systems registered in `update_schedule`.
    pub fn run_update(&mut self) {
        self.update_schedule.run(&mut self.world);
    }

    /// Returns total live entities in the world.
    pub fn entity_count(&self) -> usize {
        self.world.entities().len() as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{EnemyMarker, Lifetime, Transform, Velocity};
    use crate::systems::{integrate_velocities, sync_debug_entity_count, tick_lifetimes};
    use glam::Vec3;

    #[test]
    fn velocity_lifetime_and_debug_sync_systems() {
        let mut ecs = EcsWorld::new();
        use bevy_ecs::schedule::IntoSystemConfigs;
        ecs.add_fixed_systems(integrate_velocities);
        ecs.add_update_systems((tick_lifetimes, sync_debug_entity_count).chain());

        let moving = ecs
            .world
            .spawn((
                Transform::from_xyz(1.0, 0.0, 2.0),
                Velocity(Vec3::new(10.0, 0.0, -4.0)),
                EnemyMarker,
            ))
            .id();

        let ephemeral = ecs
            .world
            .spawn((Transform::default(), Lifetime(0.05)))
            .id();

        ecs.resource_mut::<TimeResource>().advance(0.1);
        ecs.run_fixed();
        ecs.run_update();

        let tf = ecs.world.get::<Transform>(moving).expect("moving entity");
        assert!((tf.position - Vec3::new(2.0, 0.0, 1.6)).length() < 1e-4);
        assert!(ecs.world.get_entity(ephemeral).is_none());

        let metrics = ecs.resource::<DebugMetrics>();
        assert_eq!(metrics.entity_count, 1);
        assert_eq!(metrics.enemy_count, 1);
    }

    #[test]
    fn transform_to_mat4_applies_trs() {
        let tf = Transform {
            position: Vec3::new(3.0, 4.0, 5.0),
            rotation: glam::Quat::IDENTITY,
            scale: Vec3::splat(2.0),
        };
        let m = tf.to_mat4();
        let p = m.transform_point3(Vec3::new(1.0, 0.0, 0.0));
        assert!((p - Vec3::new(5.0, 4.0, 5.0)).length() < 1e-5);
    }
}
