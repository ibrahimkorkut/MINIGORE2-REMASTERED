//! HDR `Rgba16Float` render target, G-Buffer Normal/Roughness, Hybrid RTX (SSAO + SSR + SSGI),
//! half-resolution separable bloom, ACES tone mapping, and Tilt-Shift diorama compositing.

use crate::shaders::{BLOOM_BLUR_WGSL, BLOOM_EXTRACT_WGSL, COMPOSITE_WGSL, RTX_FX_WGSL};
use bytemuck::{Pod, Zeroable};
use engine_scene::ColorGrading;
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct BloomParamsUniform {
    threshold_knee_intensity: [f32; 4],
    texel_dir: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct RtxUniform {
    view_proj: [[f32; 4]; 4],
    inv_view_proj: [[f32; 4]; 4],
    camera_pos_time: [f32; 4],
    screen_size_inv: [f32; 4],
    flags: [f32; 4],
    sky_color_pad: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct CompositeUniform {
    tint_bloom: [f32; 4],
    grade_params: [f32; 4],
    fx_params: [f32; 4],
}

/// Parameters controlling the Hybrid RTX pass and composite pass per frame.
#[derive(Debug, Clone, Copy)]
pub struct PostProcessFrameParams {
    pub view_proj: Mat4,
    pub camera_pos: Vec3,
    pub sky_color: [f32; 3],
    pub time_sec: f32,
    pub ssao_enabled: bool,
    pub ssr_enabled: bool,
    pub ssgi_enabled: bool,
    pub tilt_shift_dof: bool,
    pub volumetric_atmosphere: bool,
}

impl Default for PostProcessFrameParams {
    fn default() -> Self {
        Self {
            view_proj: Mat4::IDENTITY,
            camera_pos: Vec3::new(0.0, 15.0, 15.0),
            sky_color: [0.2, 0.3, 0.4],
            time_sec: 0.0,
            ssao_enabled: true,
            ssr_enabled: true,
            ssgi_enabled: true,
            tilt_shift_dof: true,
            volumetric_atmosphere: true,
        }
    }
}

/// Manages HDR scene color, G-buffer normal/roughness, Hybrid RTX target, half-res bloom, and composite pass.
pub struct PostProcessor {
    pub bloom_enabled: bool,
    pub bloom_threshold: f32,
    pub bloom_knee: f32,
    pub bloom_intensity: f32,
    pub vignette_strength: f32,

    surface_format: wgpu::TextureFormat,
    width: u32,
    height: u32,

    hdr_texture: wgpu::Texture,
    hdr_view: wgpu::TextureView,
    gbuf_texture: wgpu::Texture,
    gbuf_view: wgpu::TextureView,
    hdr_lit_texture: wgpu::Texture,
    hdr_lit_view: wgpu::TextureView,

    bloom_tex_a: wgpu::Texture,
    bloom_view_a: wgpu::TextureView,
    bloom_tex_b: wgpu::Texture,
    bloom_view_b: wgpu::TextureView,

    linear_sampler: wgpu::Sampler,
    rtx_bgl: wgpu::BindGroupLayout,
    bloom_bgl: wgpu::BindGroupLayout,
    composite_bgl: wgpu::BindGroupLayout,

    rtx_uniform_buf: wgpu::Buffer,
    extract_uniform_buf: wgpu::Buffer,
    blur_h_uniform_buf: wgpu::Buffer,
    blur_v_uniform_buf: wgpu::Buffer,
    composite_uniform_buf: wgpu::Buffer,

    rtx_bg: wgpu::BindGroup,
    extract_bg_raw: wgpu::BindGroup,
    extract_bg_lit: wgpu::BindGroup,
    blur_h_bg: wgpu::BindGroup,
    blur_v_bg: wgpu::BindGroup,
    composite_bg_raw: wgpu::BindGroup,
    composite_bg_lit: wgpu::BindGroup,

    rtx_pipeline: wgpu::RenderPipeline,
    extract_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
}

impl PostProcessor {
    /// Creates HDR, G-Buffer, Hybrid RTX, and half-res bloom targets along with all fullscreen pipelines.
    pub fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        bloom_enabled: bool,
        depth_view: &wgpu::TextureView,
    ) -> Self {
        let width = width.max(1);
        let height = height.max(1);

        let linear_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("post_linear_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let rtx_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rtx_fx_bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Depth,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<RtxUniform>() as u64,
                        ),
                    },
                    count: None,
                },
            ],
        });

        let bloom_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bloom_bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<BloomParamsUniform>() as u64,
                        ),
                    },
                    count: None,
                },
            ],
        });

        let composite_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("composite_bind_group_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<CompositeUniform>() as u64,
                        ),
                    },
                    count: None,
                },
            ],
        });

        let bloom_threshold = 0.80;
        let bloom_knee = 0.45;
        let bloom_intensity = 0.72;
        let vignette_strength = 0.30;

        let half_w = (width / 2).max(1) as f32;
        let half_h = (height / 2).max(1) as f32;

        let rtx_uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("rtx_fx_uniform"),
            contents: bytemuck::bytes_of(&RtxUniform {
                view_proj: Mat4::IDENTITY.to_cols_array_2d(),
                inv_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
                camera_pos_time: [0.0, 15.0, 15.0, 0.0],
                screen_size_inv: [width as f32, height as f32, 1.0 / width as f32, 1.0 / height as f32],
                flags: [1.0, 1.0, 1.0, 0.85],
                sky_color_pad: [0.2, 0.3, 0.4, 0.0],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let extract_uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("bloom_extract_uniform"),
            contents: bytemuck::bytes_of(&BloomParamsUniform {
                threshold_knee_intensity: [bloom_threshold, bloom_knee, bloom_intensity, 0.0],
                texel_dir: [0.0; 4],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let blur_h_uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("bloom_blur_h_uniform"),
            contents: bytemuck::bytes_of(&BloomParamsUniform {
                threshold_knee_intensity: [bloom_threshold, bloom_knee, bloom_intensity, 0.0],
                texel_dir: [1.0 / half_w, 0.0, 0.0, 0.0],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let blur_v_uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("bloom_blur_v_uniform"),
            contents: bytemuck::bytes_of(&BloomParamsUniform {
                threshold_knee_intensity: [bloom_threshold, bloom_knee, bloom_intensity, 0.0],
                texel_dir: [0.0, 1.0 / half_h, 0.0, 0.0],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let composite_uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("composite_uniform"),
            contents: bytemuck::bytes_of(&CompositeUniform {
                tint_bloom: [1.0, 1.0, 1.0, if bloom_enabled { bloom_intensity } else { 0.0 }],
                grade_params: [
                    1.05,
                    1.0,
                    vignette_strength,
                    if surface_format.is_srgb() { 0.0 } else { 1.0 },
                ],
                fx_params: [1.0, 1.0, 1.0 / width as f32, 1.0 / height as f32],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let rtx_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rtx_fx_shader"),
            source: wgpu::ShaderSource::Wgsl(RTX_FX_WGSL.into()),
        });
        let extract_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom_extract_shader"),
            source: wgpu::ShaderSource::Wgsl(BLOOM_EXTRACT_WGSL.into()),
        });
        let blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom_blur_shader"),
            source: wgpu::ShaderSource::Wgsl(BLOOM_BLUR_WGSL.into()),
        });
        let composite_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("composite_shader"),
            source: wgpu::ShaderSource::Wgsl(COMPOSITE_WGSL.into()),
        });

        let rtx_pl_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rtx_fx_pipeline_layout"),
            bind_group_layouts: &[&rtx_bgl],
            push_constant_ranges: &[],
        });
        let bloom_pl_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bloom_pipeline_layout"),
            bind_group_layouts: &[&bloom_bgl],
            push_constant_ranges: &[],
        });
        let composite_pl_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("composite_pipeline_layout"),
            bind_group_layouts: &[&composite_bgl],
            push_constant_ranges: &[],
        });

        let rtx_pipeline = create_fullscreen_pipeline(
            device,
            "rtx_fx_pipeline",
            &rtx_pl_layout,
            &rtx_shader,
            "fs_rtx_fx",
            wgpu::TextureFormat::Rgba16Float,
        );
        let extract_pipeline = create_fullscreen_pipeline(
            device,
            "bloom_extract_pipeline",
            &bloom_pl_layout,
            &extract_shader,
            "fs_extract",
            wgpu::TextureFormat::Rgba16Float,
        );
        let blur_pipeline = create_fullscreen_pipeline(
            device,
            "bloom_blur_pipeline",
            &bloom_pl_layout,
            &blur_shader,
            "fs_blur",
            wgpu::TextureFormat::Rgba16Float,
        );
        let composite_pipeline = create_fullscreen_pipeline(
            device,
            "composite_pipeline",
            &composite_pl_layout,
            &composite_shader,
            "fs_composite",
            surface_format,
        );

        let targets = create_targets(device, width, height);
        let bgs = create_bind_groups(
            device,
            &rtx_bgl,
            &bloom_bgl,
            &composite_bgl,
            &linear_sampler,
            &targets.hdr_view,
            &targets.gbuf_view,
            &targets.hdr_lit_view,
            depth_view,
            &targets.bloom_view_a,
            &targets.bloom_view_b,
            &rtx_uniform_buf,
            &extract_uniform_buf,
            &blur_h_uniform_buf,
            &blur_v_uniform_buf,
            &composite_uniform_buf,
        );

        Self {
            bloom_enabled,
            bloom_threshold,
            bloom_knee,
            bloom_intensity,
            vignette_strength,
            surface_format,
            width,
            height,
            hdr_texture: targets.hdr_texture,
            hdr_view: targets.hdr_view,
            gbuf_texture: targets.gbuf_texture,
            gbuf_view: targets.gbuf_view,
            hdr_lit_texture: targets.hdr_lit_texture,
            hdr_lit_view: targets.hdr_lit_view,
            bloom_tex_a: targets.bloom_tex_a,
            bloom_view_a: targets.bloom_view_a,
            bloom_tex_b: targets.bloom_tex_b,
            bloom_view_b: targets.bloom_view_b,
            linear_sampler,
            rtx_bgl,
            bloom_bgl,
            composite_bgl,
            rtx_uniform_buf,
            extract_uniform_buf,
            blur_h_uniform_buf,
            blur_v_uniform_buf,
            composite_uniform_buf,
            rtx_bg: bgs.rtx_bg,
            extract_bg_raw: bgs.extract_bg_raw,
            extract_bg_lit: bgs.extract_bg_lit,
            blur_h_bg: bgs.blur_h_bg,
            blur_v_bg: bgs.blur_v_bg,
            composite_bg_raw: bgs.composite_bg_raw,
            composite_bg_lit: bgs.composite_bg_lit,
            rtx_pipeline,
            extract_pipeline,
            blur_pipeline,
            composite_pipeline,
        }
    }

    /// Returns the HDR scene render target view (`Rgba16Float`).
    pub fn hdr_view(&self) -> &wgpu::TextureView {
        &self.hdr_view
    }

    /// Returns the G-Buffer Normal+Roughness render target view (`Rgba16Float`).
    pub fn gbuf_view(&self) -> &wgpu::TextureView {
        &self.gbuf_view
    }

    /// Recreates full-res HDR/G-Buffer/RTX and half-res bloom targets on window resize.
    pub fn resize(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        depth_view: &wgpu::TextureView,
    ) {
        let width = width.max(1);
        let height = height.max(1);
        self.width = width;
        self.height = height;

        let targets = create_targets(device, width, height);
        self.hdr_texture = targets.hdr_texture;
        self.hdr_view = targets.hdr_view;
        self.gbuf_texture = targets.gbuf_texture;
        self.gbuf_view = targets.gbuf_view;
        self.hdr_lit_texture = targets.hdr_lit_texture;
        self.hdr_lit_view = targets.hdr_lit_view;
        self.bloom_tex_a = targets.bloom_tex_a;
        self.bloom_view_a = targets.bloom_view_a;
        self.bloom_tex_b = targets.bloom_tex_b;
        self.bloom_view_b = targets.bloom_view_b;

        let half_w = (width / 2).max(1) as f32;
        let half_h = (height / 2).max(1) as f32;
        queue.write_buffer(
            &self.blur_h_uniform_buf,
            0,
            bytemuck::bytes_of(&BloomParamsUniform {
                threshold_knee_intensity: [
                    self.bloom_threshold,
                    self.bloom_knee,
                    self.bloom_intensity,
                    0.0,
                ],
                texel_dir: [1.0 / half_w, 0.0, 0.0, 0.0],
            }),
        );
        queue.write_buffer(
            &self.blur_v_uniform_buf,
            0,
            bytemuck::bytes_of(&BloomParamsUniform {
                threshold_knee_intensity: [
                    self.bloom_threshold,
                    self.bloom_knee,
                    self.bloom_intensity,
                    0.0,
                ],
                texel_dir: [0.0, 1.0 / half_h, 0.0, 0.0],
            }),
        );

        let bgs = create_bind_groups(
            device,
            &self.rtx_bgl,
            &self.bloom_bgl,
            &self.composite_bgl,
            &self.linear_sampler,
            &self.hdr_view,
            &self.gbuf_view,
            &self.hdr_lit_view,
            depth_view,
            &self.bloom_view_a,
            &self.bloom_view_b,
            &self.rtx_uniform_buf,
            &self.extract_uniform_buf,
            &self.blur_h_uniform_buf,
            &self.blur_v_uniform_buf,
            &self.composite_uniform_buf,
        );
        self.rtx_bg = bgs.rtx_bg;
        self.extract_bg_raw = bgs.extract_bg_raw;
        self.extract_bg_lit = bgs.extract_bg_lit;
        self.blur_h_bg = bgs.blur_h_bg;
        self.blur_v_bg = bgs.blur_v_bg;
        self.composite_bg_raw = bgs.composite_bg_raw;
        self.composite_bg_lit = bgs.composite_bg_lit;
    }

    /// Executes Hybrid RTX (SSAO/SSR/SSGI), optional bloom, and ACES + Tilt-Shift composite -> `target_view`.
    pub fn execute_with_rtx(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        color_grading: &ColorGrading,
        params: &PostProcessFrameParams,
    ) {
        let use_rtx_pass = params.ssao_enabled || params.ssr_enabled || params.ssgi_enabled;

        if use_rtx_pass {
            let inv_vp = if params.view_proj.determinant().abs() > 1e-8 {
                params.view_proj.inverse()
            } else {
                Mat4::IDENTITY
            };
            let rtx_u = RtxUniform {
                view_proj: params.view_proj.to_cols_array_2d(),
                inv_view_proj: inv_vp.to_cols_array_2d(),
                camera_pos_time: [
                    params.camera_pos.x,
                    params.camera_pos.y,
                    params.camera_pos.z,
                    params.time_sec,
                ],
                screen_size_inv: [
                    self.width as f32,
                    self.height as f32,
                    1.0 / self.width.max(1) as f32,
                    1.0 / self.height.max(1) as f32,
                ],
                flags: [
                    if params.ssao_enabled { 1.0 } else { 0.0 },
                    if params.ssr_enabled { 1.0 } else { 0.0 },
                    if params.ssgi_enabled { 1.0 } else { 0.0 },
                    0.85,
                ],
                sky_color_pad: [
                    params.sky_color[0],
                    params.sky_color[1],
                    params.sky_color[2],
                    0.0,
                ],
            };
            queue.write_buffer(&self.rtx_uniform_buf, 0, bytemuck::bytes_of(&rtx_u));

            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rtx_hybrid_fx_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.hdr_lit_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&self.rtx_pipeline);
            rpass.set_bind_group(0, &self.rtx_bg, &[]);
            rpass.draw(0..3, 0..1);
        }

        let bloom_weight = if self.bloom_enabled {
            self.bloom_intensity
        } else {
            0.0
        };
        let comp_u = CompositeUniform {
            tint_bloom: [
                color_grading.tint[0],
                color_grading.tint[1],
                color_grading.tint[2],
                bloom_weight,
            ],
            grade_params: [
                color_grading.contrast,
                color_grading.saturation,
                self.vignette_strength,
                if self.surface_format.is_srgb() { 0.0 } else { 1.0 },
            ],
            fx_params: [
                if params.tilt_shift_dof { 1.0 } else { 0.0 },
                if params.volumetric_atmosphere { 1.0 } else { 0.0 },
                1.0 / self.width.max(1) as f32,
                1.0 / self.height.max(1) as f32,
            ],
        };
        queue.write_buffer(&self.composite_uniform_buf, 0, bytemuck::bytes_of(&comp_u));

        if self.bloom_enabled {
            let extract_bg = if use_rtx_pass {
                &self.extract_bg_lit
            } else {
                &self.extract_bg_raw
            };
            {
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("bloom_extract_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.bloom_view_a,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                rpass.set_pipeline(&self.extract_pipeline);
                rpass.set_bind_group(0, extract_bg, &[]);
                rpass.draw(0..3, 0..1);
            }

            for _ in 0..2 {
                {
                    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("bloom_blur_h_pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &self.bloom_view_b,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    rpass.set_pipeline(&self.blur_pipeline);
                    rpass.set_bind_group(0, &self.blur_h_bg, &[]);
                    rpass.draw(0..3, 0..1);
                }

                {
                    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("bloom_blur_v_pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &self.bloom_view_a,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    rpass.set_pipeline(&self.blur_pipeline);
                    rpass.set_bind_group(0, &self.blur_v_bg, &[]);
                    rpass.draw(0..3, 0..1);
                }
            }
        }

        let composite_bg = if use_rtx_pass {
            &self.composite_bg_lit
        } else {
            &self.composite_bg_raw
        };
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("post_composite_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&self.composite_pipeline);
            rpass.set_bind_group(0, composite_bg, &[]);
            rpass.draw(0..3, 0..1);
        }
    }

    /// Backwards-compatible wrapper running post-processing with RTX disabled (direct HDR -> composite).
    pub fn execute(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        color_grading: &ColorGrading,
    ) {
        let params = PostProcessFrameParams {
            ssao_enabled: false,
            ssr_enabled: false,
            ssgi_enabled: false,
            tilt_shift_dof: false,
            volumetric_atmosphere: false,
            ..Default::default()
        };
        self.execute_with_rtx(queue, encoder, target_view, color_grading, &params);
    }
}

fn create_fullscreen_pipeline(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    fs_entry: &str,
    target_format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: "vs_fullscreen",
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: fs_entry,
            targets: &[Some(wgpu::ColorTargetState {
                format: target_format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

struct PostTargets {
    hdr_texture: wgpu::Texture,
    hdr_view: wgpu::TextureView,
    gbuf_texture: wgpu::Texture,
    gbuf_view: wgpu::TextureView,
    hdr_lit_texture: wgpu::Texture,
    hdr_lit_view: wgpu::TextureView,
    bloom_tex_a: wgpu::Texture,
    bloom_view_a: wgpu::TextureView,
    bloom_tex_b: wgpu::Texture,
    bloom_view_b: wgpu::TextureView,
}

fn create_targets(device: &wgpu::Device, width: u32, height: u32) -> PostTargets {
    let make_rgba16 = |label: &str, w: u32, h: u32| {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        (tex, view)
    };

    let (hdr_texture, hdr_view) = make_rgba16("hdr_scene_target", width, height);
    let (gbuf_texture, gbuf_view) = make_rgba16("gbuf_normal_rough_target", width, height);
    let (hdr_lit_texture, hdr_lit_view) = make_rgba16("hdr_rtx_lit_target", width, height);

    let half_w = (width / 2).max(1);
    let half_h = (height / 2).max(1);
    let (bloom_tex_a, bloom_view_a) = make_rgba16("bloom_half_a", half_w, half_h);
    let (bloom_tex_b, bloom_view_b) = make_rgba16("bloom_half_b", half_w, half_h);

    PostTargets {
        hdr_texture,
        hdr_view,
        gbuf_texture,
        gbuf_view,
        hdr_lit_texture,
        hdr_lit_view,
        bloom_tex_a,
        bloom_view_a,
        bloom_tex_b,
        bloom_view_b,
    }
}

struct PostBindGroups {
    rtx_bg: wgpu::BindGroup,
    extract_bg_raw: wgpu::BindGroup,
    extract_bg_lit: wgpu::BindGroup,
    blur_h_bg: wgpu::BindGroup,
    blur_v_bg: wgpu::BindGroup,
    composite_bg_raw: wgpu::BindGroup,
    composite_bg_lit: wgpu::BindGroup,
}

#[allow(clippy::too_many_arguments)]
fn create_bind_groups(
    device: &wgpu::Device,
    rtx_bgl: &wgpu::BindGroupLayout,
    bloom_bgl: &wgpu::BindGroupLayout,
    composite_bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    hdr_view: &wgpu::TextureView,
    gbuf_view: &wgpu::TextureView,
    hdr_lit_view: &wgpu::TextureView,
    depth_view: &wgpu::TextureView,
    bloom_view_a: &wgpu::TextureView,
    bloom_view_b: &wgpu::TextureView,
    rtx_buf: &wgpu::Buffer,
    extract_buf: &wgpu::Buffer,
    blur_h_buf: &wgpu::Buffer,
    blur_v_buf: &wgpu::Buffer,
    composite_buf: &wgpu::Buffer,
) -> PostBindGroups {
    let rtx_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("rtx_fx_bg"),
        layout: rtx_bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(hdr_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(gbuf_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(depth_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: rtx_buf.as_entire_binding(),
            },
        ],
    });

    let make_bloom_bg = |label: &str, tex: &wgpu::TextureView, buf: &wgpu::Buffer| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: bloom_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(tex),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: buf.as_entire_binding(),
                },
            ],
        })
    };

    let extract_bg_raw = make_bloom_bg("bloom_extract_raw_bg", hdr_view, extract_buf);
    let extract_bg_lit = make_bloom_bg("bloom_extract_lit_bg", hdr_lit_view, extract_buf);
    let blur_h_bg = make_bloom_bg("bloom_blur_h_bg", bloom_view_a, blur_h_buf);
    let blur_v_bg = make_bloom_bg("bloom_blur_v_bg", bloom_view_b, blur_v_buf);

    let make_comp_bg = |label: &str, tex: &wgpu::TextureView| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: composite_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(tex),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(bloom_view_a),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: composite_buf.as_entire_binding(),
                },
            ],
        })
    };

    let composite_bg_raw = make_comp_bg("composite_raw_bg", hdr_view);
    let composite_bg_lit = make_comp_bg("composite_lit_bg", hdr_lit_view);

    PostBindGroups {
        rtx_bg,
        extract_bg_raw,
        extract_bg_lit,
        blur_h_bg,
        blur_v_bg,
        composite_bg_raw,
        composite_bg_lit,
    }
}
