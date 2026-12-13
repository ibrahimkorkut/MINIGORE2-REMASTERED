//! Dynamic point lights and global PBR + shadow + fog lighting uniform buffer.

use bytemuck::{Pod, Zeroable};
use engine_scene::BiomeConfig;
use glam::{Mat4, Vec3};

/// Maximum number of dynamic point lights evaluated per frame in `PBR_WGSL`.
pub const MAX_POINT_LIGHTS: usize = 8;

/// GPU representation of a dynamic point light (muzzle flashes, explosions, lanterns, portals).
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable, PartialEq)]
pub struct PointLightGpu {
    /// `xyz` = world-space position, `w` = effective attenuation range in world units.
    pub position_range: [f32; 4],
    /// `rgb` = linear light color, `w` = luminous intensity multiplier.
    pub color_intensity: [f32; 4],
}

impl Default for PointLightGpu {
    fn default() -> Self {
        Self {
            position_range: [0.0, 0.0, 0.0, 1.0],
            color_intensity: [0.0, 0.0, 0.0, 0.0],
        }
    }
}

impl PointLightGpu {
    /// Constructs a point light at `position` with given `range`, linear `color`, and `intensity`.
    pub fn new(position: Vec3, range: f32, color: [f32; 3], intensity: f32) -> Self {
        Self {
            position_range: [position.x, position.y, position.z, range.max(0.01)],
            color_intensity: [color[0], color[1], color[2], intensity.max(0.0)],
        }
    }
}

/// Frame-global camera, directional sun, 2-cascade shadow, fog, and point-light uniform block.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GlobalLightingUniform {
    pub view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[[f32; 4]; 4]; 2],
    /// `xyz` = camera world position, `w` = exponential fog density.
    pub camera_pos_fog_density: [f32; 4],
    /// `xyz` = normalized direction *toward* the sun (`-sun_direction`), `w` = sun intensity.
    pub sun_dir_intensity: [f32; 4],
    /// `rgb` = linear sun color, `w` = distance from camera to cascade 0->1 split.
    pub sun_color_cascade_split: [f32; 4],
    /// `rgb` = linear ambient color, `w` = shadow receiver normal/depth bias.
    pub ambient_color_shadow_bias: [f32; 4],
    /// `rgb` = linear fog color, `w` = far distance of cascade 1.
    pub fog_color_far_cascade: [f32; 4],
    /// `rgb` = linear sky hemisphere color, `w` = reserved.
    pub sky_color_pad: [f32; 4],
    /// `[active_point_lights, shadow_map_size, 0, 0]`.
    pub counts: [u32; 4],
    pub point_lights: [PointLightGpu; MAX_POINT_LIGHTS],
}

impl Default for GlobalLightingUniform {
    fn default() -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            light_view_proj: [
                Mat4::IDENTITY.to_cols_array_2d(),
                Mat4::IDENTITY.to_cols_array_2d(),
            ],
            camera_pos_fog_density: [0.0, 15.0, 15.0, 0.014],
            sun_dir_intensity: [0.45, 0.82, 0.35, 2.5],
            sun_color_cascade_split: [1.0, 0.94, 0.82, 24.0],
            ambient_color_shadow_bias: [0.18, 0.24, 0.20, 0.0015],
            fog_color_far_cascade: [0.14, 0.22, 0.19, 65.0],
            sky_color_pad: [0.16, 0.24, 0.22, 0.0],
            counts: [0, 2048, 0, 0],
            point_lights: [PointLightGpu::default(); MAX_POINT_LIGHTS],
        }
    }
}

impl GlobalLightingUniform {
    /// Populates a `GlobalLightingUniform` from camera matrices, biome lighting config,
    /// cascade matrices/splits, and up to [`MAX_POINT_LIGHTS`] active point lights.
    pub fn from_scene(
        view_proj: Mat4,
        camera_pos: Vec3,
        biome: &BiomeConfig,
        cascade_matrices: [Mat4; 2],
        cascade_split: f32,
        cascade_far: f32,
        shadow_map_size: u32,
        lights: &[PointLightGpu],
        time_sec: f32,
    ) -> Self {
        let dir_to_sun = (-biome.sun_direction).normalize_or(Vec3::new(0.4, 0.85, 0.3).normalize());
        let active_count = lights.len().min(MAX_POINT_LIGHTS);
        let mut point_lights = [PointLightGpu::default(); MAX_POINT_LIGHTS];
        point_lights[..active_count].copy_from_slice(&lights[..active_count]);

        Self {
            view_proj: view_proj.to_cols_array_2d(),
            light_view_proj: [
                cascade_matrices[0].to_cols_array_2d(),
                cascade_matrices[1].to_cols_array_2d(),
            ],
            camera_pos_fog_density: [
                camera_pos.x,
                camera_pos.y,
                camera_pos.z,
                biome.fog_density.max(0.0),
            ],
            sun_dir_intensity: [
                dir_to_sun.x,
                dir_to_sun.y,
                dir_to_sun.z,
                biome.sun_intensity.max(0.0),
            ],
            sun_color_cascade_split: [
                biome.sun_color[0],
                biome.sun_color[1],
                biome.sun_color[2],
                cascade_split,
            ],
            ambient_color_shadow_bias: [
                biome.ambient_color[0],
                biome.ambient_color[1],
                biome.ambient_color[2],
                0.0012,
            ],
            fog_color_far_cascade: [
                biome.fog_color[0],
                biome.fog_color[1],
                biome.fog_color[2],
                cascade_far,
            ],
            sky_color_pad: [
                biome.sky_color[0],
                biome.sky_color[1],
                biome.sky_color[2],
                time_sec,
            ],
            counts: [active_count as u32, shadow_map_size, 0, 0],
            point_lights,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighting_uniform_sizes_are_16_byte_aligned() {
        assert_eq!(std::mem::size_of::<PointLightGpu>(), 32);
        assert_eq!(std::mem::size_of::<GlobalLightingUniform>(), 560);
        assert_eq!(std::mem::size_of::<GlobalLightingUniform>() % 16, 0);
    }
}
