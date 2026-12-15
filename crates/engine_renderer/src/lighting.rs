//! Dynamic point lights and global PBR + shadow + planar/SSR/GI + fog lighting uniform buffer.

use bytemuck::{Pod, Zeroable};
use engine_scene::BiomeConfig;
use glam::{Mat4, Vec3};

/// Maximum number of dynamic point lights evaluated per frame in `PBR_WGSL`.
pub const MAX_POINT_LIGHTS: usize = 16;

/// Runtime graphics quality flags passed to WGSL shaders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderQualitySettings {
    pub shadow_quality: u8,
    pub reflection_quality: u8,
    pub rtx_gi_enabled: bool,
    pub ssao_enabled: bool,
    pub clay_detail_enabled: bool,
    pub water_quality: u8,
    pub tilt_shift_dof: bool,
    pub volumetric_atmosphere: bool,
}

impl Default for RenderQualitySettings {
    fn default() -> Self {
        Self {
            shadow_quality: 3,
            reflection_quality: 2,
            rtx_gi_enabled: true,
            ssao_enabled: true,
            clay_detail_enabled: true,
            water_quality: 2,
            tilt_shift_dof: true,
            volumetric_atmosphere: true,
        }
    }
}

/// GPU representation of a dynamic point light (muzzle flashes, explosions, lanterns, runes, fireflies).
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

/// Frame-global camera, directional sun, 2-cascade shadow, planar reflection, RTX flags, fog, and point-light uniform block.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GlobalLightingUniform {
    pub view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub refl_view_proj: [[f32; 4]; 4],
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
    /// `rgb` = linear sky hemisphere color, `w` = elapsed scene time in seconds.
    pub sky_color_pad: [f32; 4],
    /// `[active_point_lights, shadow_map_size, screen_w, screen_h]`.
    pub counts: [u32; 4],
    /// `[reflection_quality, rtx_gi_enabled, ssao_enabled, clay_detail_enabled]`.
    pub graphics_flags: [u32; 4],
    /// `[water_quality, tilt_shift_dof, volumetric_atmosphere, shadow_quality]`.
    pub fx_params: [f32; 4],
    /// `[0.0, clip_enable (>0.5 clips y < w), 0.0, clip_y_threshold]`.
    pub clip_plane: [f32; 4],
    pub point_lights: [PointLightGpu; MAX_POINT_LIGHTS],
}

impl Default for GlobalLightingUniform {
    fn default() -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            inv_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            refl_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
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
            counts: [0, 2048, 1280, 720],
            graphics_flags: [2, 1, 1, 1],
            fx_params: [2.0, 1.0, 1.0, 3.0],
            clip_plane: [0.0; 4],
            point_lights: [PointLightGpu::default(); MAX_POINT_LIGHTS],
        }
    }
}

impl GlobalLightingUniform {
    /// Populates a `GlobalLightingUniform` from camera matrices, biome lighting config,
    /// cascade matrices/splits, reflection matrix, quality settings, and active point lights.
    #[allow(clippy::too_many_arguments)]
    pub fn from_scene_ex(
        view_proj: Mat4,
        refl_view_proj: Mat4,
        camera_pos: Vec3,
        biome: &BiomeConfig,
        cascade_matrices: [Mat4; 2],
        cascade_split: f32,
        cascade_far: f32,
        shadow_map_size: u32,
        screen_size: (u32, u32),
        lights: &[PointLightGpu],
        time_sec: f32,
        quality: RenderQualitySettings,
        clip_plane: [f32; 4],
    ) -> Self {
        let dir_to_sun = (-biome.sun_direction).normalize_or(Vec3::new(0.4, 0.85, 0.3).normalize());
        let active_count = lights.len().min(MAX_POINT_LIGHTS);
        let mut point_lights = [PointLightGpu::default(); MAX_POINT_LIGHTS];
        point_lights[..active_count].copy_from_slice(&lights[..active_count]);

        let inv_vp = if view_proj.determinant().abs() > 1e-8 {
            view_proj.inverse()
        } else {
            Mat4::IDENTITY
        };

        Self {
            view_proj: view_proj.to_cols_array_2d(),
            inv_view_proj: inv_vp.to_cols_array_2d(),
            refl_view_proj: refl_view_proj.to_cols_array_2d(),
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
            counts: [
                active_count as u32,
                shadow_map_size,
                screen_size.0.max(1),
                screen_size.1.max(1),
            ],
            graphics_flags: [
                u32::from(quality.reflection_quality),
                u32::from(quality.rtx_gi_enabled),
                u32::from(quality.ssao_enabled),
                u32::from(quality.clay_detail_enabled),
            ],
            fx_params: [
                f32::from(quality.water_quality),
                if quality.tilt_shift_dof { 1.0 } else { 0.0 },
                if quality.volumetric_atmosphere { 1.0 } else { 0.0 },
                f32::from(quality.shadow_quality),
            ],
            clip_plane,
            point_lights,
        }
    }

    /// Backwards-compatible helper using default high-quality settings.
    #[allow(clippy::too_many_arguments)]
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
        Self::from_scene_ex(
            view_proj,
            view_proj,
            camera_pos,
            biome,
            cascade_matrices,
            cascade_split,
            cascade_far,
            shadow_map_size,
            (1280, 720),
            lights,
            time_sec,
            RenderQualitySettings::default(),
            [0.0; 4],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighting_uniform_sizes_are_16_byte_aligned() {
        assert_eq!(std::mem::size_of::<PointLightGpu>(), 32);
        assert_eq!(std::mem::size_of::<GlobalLightingUniform>() % 16, 0);
    }
}
