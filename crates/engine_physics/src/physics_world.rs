//! Rapier3D physics simulation world, static obstacle builders, move-and-slide, raycast, and sphere overlap.

use crate::collision::{OverlapHit, RaycastHit};
use crate::rigidbody::{BodyType, PhysicsColliderShape};
use glam::{Vec2, Vec3};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

/// Encapsulates Rapier3D simulation state and spatial query pipelines.
pub struct PhysicsWorld {
    pub gravity: Vector<Real>,
    pub integration_parameters: IntegrationParameters,
    pub physics_pipeline: PhysicsPipeline,
    pub island_manager: IslandManager,
    pub broad_phase: DefaultBroadPhase,
    pub narrow_phase: NarrowPhase,
    pub rigid_body_set: RigidBodySet,
    pub collider_set: ColliderSet,
    pub impulse_joint_set: ImpulseJointSet,
    pub multibody_joint_set: MultibodyJointSet,
    pub ccd_solver: CCDSolver,
    pub query_pipeline: QueryPipeline,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new(Vec3::new(0.0, -9.81, 0.0))
    }
}

impl PhysicsWorld {
    /// Initializes an empty Rapier3D world with the specified gravity vector.
    pub fn new(gravity: Vec3) -> Self {
        Self {
            gravity: vector![gravity.x, gravity.y, gravity.z],
            integration_parameters: IntegrationParameters::default(),
            physics_pipeline: PhysicsPipeline::new(),
            island_manager: IslandManager::new(),
            broad_phase: DefaultBroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            rigid_body_set: RigidBodySet::new(),
            collider_set: ColliderSet::new(),
            impulse_joint_set: ImpulseJointSet::new(),
            multibody_joint_set: MultibodyJointSet::new(),
            ccd_solver: CCDSolver::new(),
            query_pipeline: QueryPipeline::new(),
        }
    }

    /// Advances the Rapier simulation by `dt` seconds and refreshes `query_pipeline`.
    pub fn step(&mut self, dt: f32) {
        if dt > 0.0 {
            self.integration_parameters.dt = dt;
            self.physics_pipeline.step(
                &self.gravity,
                &self.integration_parameters,
                &mut self.island_manager,
                &mut self.broad_phase,
                &mut self.narrow_phase,
                &mut self.rigid_body_set,
                &mut self.collider_set,
                &mut self.impulse_joint_set,
                &mut self.multibody_joint_set,
                &mut self.ccd_solver,
                Some(&mut self.query_pipeline),
                &(),
                &(),
            );
        }
        self.sync_queries();
    }

    /// Rebuilds/updates the query acceleration structure without advancing dynamics.
    pub fn sync_queries(&mut self) {
        self.query_pipeline.update(&self.collider_set);
    }

    /// Adds a static axis-aligned box collider and returns its `ColliderHandle`.
    pub fn add_static_box(
        &mut self,
        center: Vec3,
        half_extents: Vec3,
        user_data: u64,
    ) -> ColliderHandle {
        let collider = ColliderBuilder::cuboid(
            half_extents.x.max(0.01),
            half_extents.y.max(0.01),
            half_extents.z.max(0.01),
        )
        .translation(vector![center.x, center.y, center.z])
        .user_data(u128::from(user_data))
        .build();
        let handle = self.collider_set.insert(collider);
        self.sync_queries();
        handle
    }

    /// Adds a static vertical cylinder collider and returns its `ColliderHandle`.
    pub fn add_static_cylinder(
        &mut self,
        center: Vec3,
        half_height: f32,
        radius: f32,
        user_data: u64,
    ) -> ColliderHandle {
        let collider = ColliderBuilder::cylinder(half_height.max(0.01), radius.max(0.01))
            .translation(vector![center.x, center.y, center.z])
            .user_data(u128::from(user_data))
            .build();
        let handle = self.collider_set.insert(collider);
        self.sync_queries();
        handle
    }

    /// Builds 4 surrounding static perimeter wall colliders bounding `[-half_extents.x, +half_extents.x]` x `[-half_extents.y, +half_extents.y]`.
    pub fn add_arena_bounds(
        &mut self,
        half_extents_xz: Vec2,
        wall_height: f32,
        wall_thickness: f32,
        user_data: u64,
    ) -> [ColliderHandle; 4] {
        let hx = half_extents_xz.x.max(1.0);
        let hz = half_extents_xz.y.max(1.0);
        let hy = (wall_height * 0.5).max(0.5);
        let t = (wall_thickness * 0.5).max(0.1);

        let north = self.add_static_box(
            Vec3::new(0.0, hy, -(hz + t)),
            Vec3::new(hx + wall_thickness, hy, t),
            user_data,
        );
        let south = self.add_static_box(
            Vec3::new(0.0, hy, hz + t),
            Vec3::new(hx + wall_thickness, hy, t),
            user_data,
        );
        let west = self.add_static_box(
            Vec3::new(-(hx + t), hy, 0.0),
            Vec3::new(t, hy, hz + wall_thickness),
            user_data,
        );
        let east = self.add_static_box(
            Vec3::new(hx + t, hy, 0.0),
            Vec3::new(t, hy, hz + wall_thickness),
            user_data,
        );
        [north, south, west, east]
    }

    /// Spawns a rigid body with an attached collider.
    pub fn add_body(
        &mut self,
        body_type: BodyType,
        position: Vec3,
        shape: PhysicsColliderShape,
        user_data: u64,
    ) -> (RigidBodyHandle, ColliderHandle) {
        let rb_builder = match body_type {
            BodyType::Static => RigidBodyBuilder::fixed(),
            BodyType::Dynamic => RigidBodyBuilder::dynamic(),
            BodyType::KinematicPosition => RigidBodyBuilder::kinematic_position_based(),
        };
        let rb = rb_builder
            .translation(vector![position.x, position.y, position.z])
            .user_data(u128::from(user_data))
            .build();
        let rb_handle = self.rigid_body_set.insert(rb);

        let col_builder = match shape {
            PhysicsColliderShape::Cuboid { half_extents } => {
                ColliderBuilder::cuboid(half_extents.x, half_extents.y, half_extents.z)
            }
            PhysicsColliderShape::Cylinder {
                half_height,
                radius,
            } => ColliderBuilder::cylinder(half_height, radius),
            PhysicsColliderShape::CapsuleY {
                half_height,
                radius,
            } => ColliderBuilder::capsule_y(half_height, radius),
            PhysicsColliderShape::Ball { radius } => ColliderBuilder::ball(radius),
        };
        let collider = col_builder.user_data(u128::from(user_data)).build();
        let col_handle =
            self.collider_set
                .insert_with_parent(collider, rb_handle, &mut self.rigid_body_set);
        self.sync_queries();
        (rb_handle, col_handle)
    }

    /// Updates the position of a rigid body and refreshes queries.
    pub fn set_body_position(&mut self, handle: RigidBodyHandle, position: Vec3) {
        if let Some(body) = self.rigid_body_set.get_mut(handle) {
            body.set_translation(vector![position.x, position.y, position.z], true);
            self.sync_queries();
        }
    }

    /// Moves a vertical capsule character by `desired_delta` with iterative wall-sliding
    /// against static and solid colliders in the world.
    pub fn move_and_slide(
        &self,
        current_pos: Vec3,
        desired_delta: Vec3,
        radius: f32,
        half_height: f32,
        ignore_collider: Option<ColliderHandle>,
    ) -> Vec3 {
        if desired_delta.length_squared() < 1e-12 {
            return current_pos;
        }

        let capsule = Capsule::new_y(half_height.max(0.05), radius.max(0.05));
        let mut filter = QueryFilter::default().exclude_sensors();
        if let Some(col) = ignore_collider {
            filter = filter.exclude_collider(col);
        }

        let skin_width = 0.01;
        let mut pos = current_pos;
        let mut remaining = desired_delta;

        for _ in 0..3 {
            let dist = remaining.length();
            if dist < 1e-6 {
                break;
            }
            let dir = remaining / dist;
            let shape_pos = Isometry::translation(pos.x, pos.y, pos.z);
            let vel = vector![dir.x, dir.y, dir.z];
            let options = ShapeCastOptions::with_max_time_of_impact(dist + skin_width);

            if let Some((_hit_col, hit)) = self.query_pipeline.cast_shape(
                &self.rigid_body_set,
                &self.collider_set,
                &shape_pos,
                &vel,
                &capsule,
                options,
                filter,
            ) {
                let travel = (hit.time_of_impact - skin_width).max(0.0).min(dist);
                pos += dir * travel;

                let normal = Vec3::new(hit.normal1.x, hit.normal1.y, hit.normal1.z);
                let leftover = remaining - dir * travel;
                let into_wall = leftover.dot(normal);
                if into_wall < 0.0 {
                    remaining = leftover - normal * into_wall;
                } else {
                    remaining = leftover;
                }
            } else {
                pos += remaining;
                break;
            }
        }

        pos
    }

    /// Casts a ray from `origin` along `dir` up to `max_toi` units.
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_toi: f32) -> Option<RaycastHit> {
        let len_sq = dir.length_squared();
        if len_sq < 1e-10 || max_toi <= 0.0 {
            return None;
        }
        let unit_dir = dir / len_sq.sqrt();
        let ray = Ray::new(
            point![origin.x, origin.y, origin.z],
            vector![unit_dir.x, unit_dir.y, unit_dir.z],
        );
        let filter = QueryFilter::default().exclude_sensors();

        let (collider_handle, intersection) = self.query_pipeline.cast_ray_and_get_normal(
            &self.rigid_body_set,
            &self.collider_set,
            &ray,
            max_toi,
            true,
            filter,
        )?;

        let collider = self.collider_set.get(collider_handle)?;
        let hit_point = origin + unit_dir * intersection.time_of_impact;
        Some(RaycastHit {
            collider_handle,
            body_handle: collider.parent(),
            user_data: collider.user_data as u64,
            point: hit_point,
            normal: Vec3::new(
                intersection.normal.x,
                intersection.normal.y,
                intersection.normal.z,
            ),
            distance: intersection.time_of_impact,
        })
    }

    /// Finds all colliders overlapping a sphere of `radius` centered at `center`.
    pub fn overlap_sphere(&self, center: Vec3, radius: f32) -> Vec<OverlapHit> {
        let mut hits = Vec::new();
        if radius <= 0.0 {
            return hits;
        }
        let shape = Ball::new(radius);
        let shape_pos = Isometry::translation(center.x, center.y, center.z);
        let filter = QueryFilter::default();

        self.query_pipeline.intersections_with_shape(
            &self.rigid_body_set,
            &self.collider_set,
            &shape_pos,
            &shape,
            filter,
            |collider_handle| {
                if let Some(col) = self.collider_set.get(collider_handle) {
                    hits.push(OverlapHit {
                        collider_handle,
                        body_handle: col.parent(),
                        user_data: col.user_data as u64,
                    });
                }
                true
            },
        );

        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raycast_and_overlap_sphere_detect_static_obstacles() {
        let mut physics = PhysicsWorld::default();
        physics.add_static_box(Vec3::new(5.0, 1.0, 0.0), Vec3::new(1.0, 1.0, 1.0), 42);
        physics.add_static_cylinder(Vec3::new(-4.0, 1.0, 0.0), 1.0, 0.75, 77);

        let hit = physics
            .raycast(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 20.0)
            .expect("should hit box");
        assert_eq!(hit.user_data, 42);
        assert!((hit.distance - 4.0).abs() < 0.02);

        let overlap = physics.overlap_sphere(Vec3::new(-4.2, 1.0, 0.0), 1.5);
        assert!(overlap.iter().any(|h| h.user_data == 77));
    }

    #[test]
    fn move_and_slide_clamps_against_arena_wall() {
        let mut physics = PhysicsWorld::default();
        physics.add_arena_bounds(Vec2::new(10.0, 10.0), 4.0, 1.0, 1);

        let start = Vec3::new(9.0, 1.0, 0.0);
        let end = physics.move_and_slide(start, Vec3::new(5.0, 0.0, 3.0), 0.5, 0.5, None);
        assert!(end.x <= 9.55, "should stop at +X wall, got x={}", end.x);
        assert!(end.z > 2.5, "should slide along +Z, got z={}", end.z);
    }
}
