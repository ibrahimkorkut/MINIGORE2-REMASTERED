//! Deterministic procedural scene layout generation and visibility/LOD management.

use crate::scene_graph::{
    is_sphere_visible, select_lod, BiomeConfig, BiomeId, FrustumPlanes, PropPlacement,
};
use crate::scene_loader::biome_config;
use glam::{Vec2, Vec3};

/// Materialized scene layout ready to spawn into ECS and `PhysicsWorld`.
#[derive(Debug, Clone)]
pub struct LoadedScene {
    pub biome: BiomeConfig,
    pub props: Vec<PropPlacement>,
    pub spawn_portals: Vec<Vec3>,
}

/// Manages the active biome scene, deterministic prop generation, and culling/LOD queries.
#[derive(Debug, Clone)]
pub struct SceneManager {
    pub active_scene: LoadedScene,
    pub lod1_distance: f32,
}

impl Default for SceneManager {
    fn default() -> Self {
        Self::new(BiomeId::Forest)
    }
}

impl SceneManager {
    /// Creates a `SceneManager` loaded with `biome_id`.
    pub fn new(biome_id: BiomeId) -> Self {
        Self {
            active_scene: Self::build_scene(biome_config(biome_id), 0x9E37_79B9_7F4A_7C15),
            lod1_distance: 28.0,
        }
    }

    /// Switches to `biome_id` and regenerates deterministic props and portals.
    pub fn load_biome(&mut self, biome_id: BiomeId) -> &LoadedScene {
        self.active_scene = Self::build_scene(biome_config(biome_id), 0x9E37_79B9_7F4A_7C15);
        &self.active_scene
    }

    /// Generates a deterministic prop and spawn-portal layout for `config`.
    pub fn build_scene(config: BiomeConfig, base_seed: u64) -> LoadedScene {
        let mut rng = Xorshift64::new(
            base_seed ^ ((config.id as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9)),
        );
        let mut props = Vec::new();
        let margin = 3.0;
        let max_x = (config.arena_half_extents.x - margin).max(4.0);
        let max_z = (config.arena_half_extents.y - margin).max(4.0);

        for rule in &config.prop_scatter {
            let mut placed = 0usize;
            let mut attempts = 0usize;
            let max_attempts = rule.count.saturating_mul(24).max(24);

            while placed < rule.count && attempts < max_attempts {
                attempts += 1;
                let x = rng.range_f32(-max_x, max_x);
                let z = rng.range_f32(-max_z, max_z);
                let xz = Vec2::new(x, z);

                if xz.length() < rule.min_dist_from_center {
                    continue;
                }

                let near_portal = config
                    .spawn_portal_positions
                    .iter()
                    .any(|p| Vec2::new(p.x, p.z).distance(xz) < 3.0);
                if near_portal {
                    continue;
                }

                let radius = rule.collider_radius.unwrap_or(0.6);
                let overlaps_existing = props.iter().any(|existing: &PropPlacement| {
                    let other_r = existing.collider_radius.unwrap_or(0.6);
                    let min_sep = radius + other_r + 1.25;
                    Vec2::new(existing.position.x, existing.position.z).distance(xz) < min_sep
                });
                if overlaps_existing {
                    continue;
                }

                let scale_s = rng.range_f32(rule.min_scale, rule.max_scale);
                let rot_y = rng.range_f32(0.0, std::f32::consts::TAU);
                props.push(PropPlacement {
                    mesh_id: rule.mesh_id.clone(),
                    position: Vec3::new(x, 0.0, z),
                    rotation_y: rot_y,
                    scale: Vec3::splat(scale_s),
                    collider_radius: rule.collider_radius.map(|r| r * scale_s),
                });
                placed += 1;
            }
        }

        let spawn_portals = config.spawn_portal_positions.clone();
        LoadedScene {
            biome: config,
            props,
            spawn_portals,
        }
    }

    /// Frustum sphere culling helper.
    pub fn is_sphere_visible(&self, frustum: &FrustumPlanes, center: Vec3, radius: f32) -> bool {
        is_sphere_visible(frustum, center, radius)
    }

    /// LOD tier selection helper (`0` or `1`).
    pub fn select_lod(&self, distance: f32) -> u8 {
        select_lod(distance, self.lod1_distance)
    }
}

struct Xorshift64 {
    state: u64,
}

impl Xorshift64 {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / ((1u64 << 24) as f32)
    }

    fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_seven_biomes_build_deterministically() {
        for biome in BiomeId::all() {
            let s1 = SceneManager::build_scene(biome_config(biome), 12345);
            let s2 = SceneManager::build_scene(biome_config(biome), 12345);
            assert_eq!(s1.props, s2.props);
            assert!(!s1.props.is_empty(), "biome {:?} should place props", biome);
            assert_eq!(s1.spawn_portals.len(), 8);

            for prop in &s1.props {
                assert!(prop.position.x.abs() < s1.biome.arena_half_extents.x);
                assert!(prop.position.z.abs() < s1.biome.arena_half_extents.y);
            }
        }
    }

    #[test]
    fn scene_manager_switches_biomes() {
        let mut mgr = SceneManager::new(BiomeId::Forest);
        assert_eq!(mgr.active_scene.biome.id, BiomeId::Forest);
        mgr.load_biome(BiomeId::BossArena);
        assert_eq!(mgr.active_scene.biome.id, BiomeId::BossArena);
    }
}
