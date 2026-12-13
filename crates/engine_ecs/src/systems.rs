//! Standard ECS utility systems.

use crate::components::{EnemyMarker, Lifetime, Transform, Velocity};
use crate::resources::{DebugMetrics, TimeResource};
use bevy_ecs::prelude::{Commands, Entity, Query, Res, ResMut, With};

/// Integrates `Velocity` into `Transform::position` using `TimeResource::dt`.
pub fn integrate_velocities(
    time: Res<TimeResource>,
    mut query: Query<(&mut Transform, &Velocity)>,
) {
    let dt = time.dt;
    if dt <= 0.0 {
        return;
    }
    for (mut transform, velocity) in &mut query {
        transform.position += velocity.0 * dt;
    }
}

/// Counts down `Lifetime` and despawns entities whose timer reaches zero or below.
pub fn tick_lifetimes(
    mut commands: Commands,
    time: Res<TimeResource>,
    mut query: Query<(Entity, &mut Lifetime)>,
) {
    let dt = time.dt;
    if dt <= 0.0 {
        return;
    }
    for (entity, mut lifetime) in &mut query {
        lifetime.0 -= dt;
        if lifetime.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Synchronizes `DebugMetrics` timing, total entity count, and active enemy count.
pub fn sync_debug_entity_count(
    mut metrics: ResMut<DebugMetrics>,
    time: Res<TimeResource>,
    all_entities: Query<Entity>,
    enemies: Query<Entity, With<EnemyMarker>>,
) {
    metrics.fps = time.fps;
    metrics.frame_time_ms = time.frame_time_ms;
    metrics.entity_count = all_entities.iter().count();
    metrics.enemy_count = enemies.iter().count();
}
