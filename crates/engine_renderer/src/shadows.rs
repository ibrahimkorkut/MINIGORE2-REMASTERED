//! 2-cascade directional shadow map (`Depth32Float`, configurable 512..4096) with orthographic frustum fitting.

use crate::camera::TopDownCamera;
use crate::instancing::{mesh_vertex_buffer_layout, InstanceRaw};
use crate::shaders::SHADOW_WGSL;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};

pub const SHADOW_MAP_SIZE: u32 = 2048;
pub const SHADOW_CASCADE_COUNT: usize = 2;
pub const CASCADE_SPLIT_DIST: f32 = 24.0;
pub const CASCADE_FAR_DIST: f32 = 68.0;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct ShadowPassUniform {
    light_view_proj: [[f32; 4]; 4],
}

/// Manages the 2-cascade `Depth32Float` shadow texture array, comparison sampler,
/// per-cascade uniforms, and depth-only shadow render pipeline.
pub struct ShadowMapSystem {
    pub map_size: u32,
    pub texture: wgpu::Texture,
    pub array_view: wgpu::TextureView,
    pub cascade_views: [wgpu::TextureView; SHADOW_CASCADE_COUNT],
    pub comparison_sampler: wgpu::Sampler,
    uniform_buffers: [wgpu::Buffer; SHADOW_CASCADE_COUNT],
    bind_groups: [wgpu::BindGroup; SHADOW_CASCADE_COUNT],
    pub pipeline: wgpu::RenderPipeline,
}

impl ShadowMapSystem {
    /// Allocates the 2048x2048x2 `Depth32Float` shadow map array and compiles the shadow pipeline.
    pub fn new(device: &wgpu::Device, skinning_bind_group_layout: &wgpu::BindGroupLayout) -> Self {
        Self::with_size(device, skinning_bind_group_layout, SHADOW_MAP_SIZE)
    }

    /// Allocates a `map_size x map_size x 2` `Depth32Float` shadow map array.
    pub fn with_size(
        device: &wgpu::Device,
        skinning_bind_group_layout: &wgpu::BindGroupLayout,
        map_size: u32,
    ) -> Self {
        let map_size = map_size.clamp(512, 4096);
        let (texture, array_view, cascade_views) = create_shadow_textures(device, map_size);

        let comparison_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow_comparison_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        let shadow_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow_pass_bind_group_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(
                        std::mem::size_of::<ShadowPassUniform>() as u64,
                    ),
                },
                count: None,
            }],
        });

        let uniform_buffers = std::array::from_fn(|i| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("shadow_cascade_{i}_uniform")),
                size: std::mem::size_of::<ShadowPassUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });

        let bind_groups = std::array::from_fn(|i| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(&format!("shadow_cascade_{i}_bind_group")),
                layout: &shadow_bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffers[i].as_entire_binding(),
                }],
            })
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADOW_WGSL.into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow_pipeline_layout"),
            bind_group_layouts: &[&shadow_bgl, skinning_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow_depth_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_shadow",
                buffers: &[mesh_vertex_buffer_layout(), InstanceRaw::buffer_layout()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            map_size,
            texture,
            array_view,
            cascade_views,
            comparison_sampler,
            uniform_buffers,
            bind_groups,
            pipeline,
        }
    }

    /// Reallocates the shadow map array if `new_size` differs from `self.map_size`.
    /// Returns `true` if textures were recreated (caller must rebuild `global_bg`).
    pub fn resize(&mut self, device: &wgpu::Device, new_size: u32) -> bool {
        let clamped = new_size.clamp(512, 4096);
        if clamped == self.map_size {
            return false;
        }
        self.map_size = clamped;
        let (texture, array_view, cascade_views) = create_shadow_textures(device, clamped);
        self.texture = texture;
        self.array_view = array_view;
        self.cascade_views = cascade_views;
        true
    }

    /// Computes texel-snapped orthographic light-space matrices for both cascades and writes
    /// them into the per-cascade GPU uniform buffers.
    pub fn update_cascades(
        &self,
        queue: &wgpu::Queue,
        camera: &TopDownCamera,
        aspect: f32,
        sun_direction: Vec3,
    ) -> [Mat4; SHADOW_CASCADE_COUNT] {
        let matrices = compute_cascade_matrices_for_size(camera, aspect, sun_direction, self.map_size);
        for (i, mat) in matrices.iter().enumerate() {
            let uniform = ShadowPassUniform {
                light_view_proj: mat.to_cols_array_2d(),
            };
            queue.write_buffer(&self.uniform_buffers[i], 0, bytemuck::bytes_of(&uniform));
        }
        matrices
    }

    pub fn cascade_bind_group(&self, cascade_index: usize) -> &wgpu::BindGroup {
        &self.bind_groups[cascade_index]
    }
}

fn create_shadow_textures(
    device: &wgpu::Device,
    map_size: u32,
) -> (
    wgpu::Texture,
    wgpu::TextureView,
    [wgpu::TextureView; SHADOW_CASCADE_COUNT],
) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("directional_shadow_map_array"),
        size: wgpu::Extent3d {
            width: map_size,
            height: map_size,
            depth_or_array_layers: SHADOW_CASCADE_COUNT as u32,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });

    let array_view = texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("shadow_map_array_view"),
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        base_array_layer: 0,
        array_layer_count: Some(SHADOW_CASCADE_COUNT as u32),
        ..Default::default()
    });

    let cascade_views = [
        texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("shadow_cascade_0_view"),
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_array_layer: 0,
            array_layer_count: Some(1),
            ..Default::default()
        }),
        texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("shadow_cascade_1_view"),
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_array_layer: 1,
            array_layer_count: Some(1),
            ..Default::default()
        }),
    ];

    (texture, array_view, cascade_views)
}

/// Computes two texel-snapped orthographic `light_view_proj` matrices using `SHADOW_MAP_SIZE`.
pub fn compute_cascade_matrices(
    camera: &TopDownCamera,
    aspect: f32,
    sun_direction: Vec3,
) -> [Mat4; SHADOW_CASCADE_COUNT] {
    compute_cascade_matrices_for_size(camera, aspect, sun_direction, SHADOW_MAP_SIZE)
}

/// Computes two texel-snapped orthographic `light_view_proj` matrices fitted to the near and far
/// camera sub-frusta for a specific shadow map resolution.
pub fn compute_cascade_matrices_for_size(
    camera: &TopDownCamera,
    aspect: f32,
    sun_direction: Vec3,
    map_size: u32,
) -> [Mat4; SHADOW_CASCADE_COUNT] {
    let dir_to_sun = (-sun_direction).normalize_or(Vec3::new(0.4, 0.85, 0.3).normalize());
    let near = camera.near.max(0.1);
    let split = CASCADE_SPLIT_DIST.max(near + 2.0);
    let far = CASCADE_FAR_DIST.max(split + 5.0);

    let ranges = [(near, split), (split * 0.8, far)];
    let cam_view = camera.view_matrix();
    let safe_aspect = aspect.max(0.01);
    let fov_rad = camera.fov_y_deg.clamp(20.0, 110.0).to_radians();

    [
        fit_cascade_matrix(cam_view, fov_rad, safe_aspect, ranges[0].0, ranges[0].1, dir_to_sun, map_size),
        fit_cascade_matrix(cam_view, fov_rad, safe_aspect, ranges[1].0, ranges[1].1, dir_to_sun, map_size),
    ]
}

fn fit_cascade_matrix(
    cam_view: Mat4,
    fov_rad: f32,
    aspect: f32,
    z_near: f32,
    z_far: f32,
    dir_to_sun: Vec3,
    map_size: u32,
) -> Mat4 {
    let sub_proj = Mat4::perspective_rh(fov_rad, aspect, z_near, z_far);
    let inv_vp = (sub_proj * cam_view).inverse();

    let mut corners = [Vec3::ZERO; 8];
    let mut center = Vec3::ZERO;
    let mut idx = 0;
    for &z in &[0.0f32, 1.0f32] {
        for &y in &[-1.0f32, 1.0f32] {
            for &x in &[-1.0f32, 1.0f32] {
                let p = inv_vp * Vec4::new(x, y, z, 1.0);
                let world = p.truncate() / p.w;
                corners[idx] = world;
                center += world;
                idx += 1;
            }
        }
    }
    center /= 8.0;

    let mut radius = 0.0f32;
    for c in corners {
        radius = radius.max((c - center).length());
    }
    radius = (radius * 4.0).ceil() / 4.0;
    radius = radius.max(4.0);

    let up = if dir_to_sun.y.abs() > 0.98 {
        Vec3::Z
    } else {
        Vec3::Y
    };

    let pullback = 45.0;
    let light_eye = center + dir_to_sun * (radius + pullback);
    let light_view = Mat4::look_at_rh(light_eye, center, up);

    // Snap orthographic center to shadow-map texel grid to prevent shadow swimming.
    let texel_world = (radius * 2.0) / map_size.max(512) as f32;
    let center_ls = light_view.transform_point3(center);
    let snapped_x = (center_ls.x / texel_world).round() * texel_world;
    let snapped_y = (center_ls.y / texel_world).round() * texel_world;
    let snap_offset = Vec3::new(snapped_x - center_ls.x, snapped_y - center_ls.y, 0.0);
    let snapped_view = Mat4::from_translation(snap_offset) * light_view;

    let ortho = Mat4::orthographic_rh(
        -radius,
        radius,
        -radius,
        radius,
        0.5,
        radius * 2.0 + pullback + 30.0,
    );

    ortho * snapped_view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cascade_matrices_contain_camera_target_in_ndc() {
        let cam = TopDownCamera::new(Vec3::new(5.0, 0.0, -3.0));
        let sun_dir = Vec3::new(-0.45, -0.82, -0.35).normalize();
        let mats = compute_cascade_matrices(&cam, 16.0 / 9.0, sun_dir);

        for (i, mat) in mats.iter().enumerate() {
            let clip = *mat * cam.target.extend(1.0);
            let ndc = clip.truncate() / clip.w;
            assert!(
                ndc.x.abs() <= 1.0 && ndc.y.abs() <= 1.0 && ndc.z >= 0.0 && ndc.z <= 1.0,
                "cascade {i} ndc out of bounds: {ndc:?}"
            );
        }
    }
}
