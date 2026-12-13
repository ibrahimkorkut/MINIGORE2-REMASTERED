//! HDR `Rgba16Float` render target, half-resolution separable bloom, ACES tone mapping, and biome color grading.

use crate::shaders::{BLOOM_BLUR_WGSL, BLOOM_EXTRACT_WGSL, COMPOSITE_WGSL};
use bytemuck::{Pod, Zeroable};
use engine_scene::ColorGrading;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct BloomParamsUniform {
    threshold_knee_intensity: [f32; 4],
    texel_dir: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct CompositeUniform {
    tint_bloom: [f32; 4],
    grade_params: [f32; 4],
}

/// Manages the HDR scene color target, half-res bloom ping-pong buffers, and composite pass.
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
    bloom_tex_a: wgpu::Texture,
    bloom_view_a: wgpu::TextureView,
    bloom_tex_b: wgpu::Texture,
    bloom_view_b: wgpu::TextureView,

    linear_sampler: wgpu::Sampler,
    bloom_bgl: wgpu::BindGroupLayout,
    composite_bgl: wgpu::BindGroupLayout,

    extract_uniform_buf: wgpu::Buffer,
    blur_h_uniform_buf: wgpu::Buffer,
    blur_v_uniform_buf: wgpu::Buffer,
    composite_uniform_buf: wgpu::Buffer,

    extract_bg: wgpu::BindGroup,
    blur_h_bg: wgpu::BindGroup,
    blur_v_bg: wgpu::BindGroup,
    composite_bg: wgpu::BindGroup,

    extract_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
}

impl PostProcessor {
    /// Creates HDR and half-res bloom targets along with extract, blur, and composite pipelines.
    pub fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        bloom_enabled: bool,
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

        let bloom_threshold = 0.82;
        let bloom_knee = 0.45;
        let bloom_intensity = 0.68;
        let vignette_strength = 0.34;

        let half_w = (width / 2).max(1) as f32;
        let half_h = (height / 2).max(1) as f32;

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
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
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

        let (hdr_texture, hdr_view, bloom_tex_a, bloom_view_a, bloom_tex_b, bloom_view_b) =
            create_targets(device, width, height);

        let (extract_bg, blur_h_bg, blur_v_bg, composite_bg) = create_bind_groups(
            device,
            &bloom_bgl,
            &composite_bgl,
            &linear_sampler,
            &hdr_view,
            &bloom_view_a,
            &bloom_view_b,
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
            hdr_texture,
            hdr_view,
            bloom_tex_a,
            bloom_view_a,
            bloom_tex_b,
            bloom_view_b,
            linear_sampler,
            bloom_bgl,
            composite_bgl,
            extract_uniform_buf,
            blur_h_uniform_buf,
            blur_v_uniform_buf,
            composite_uniform_buf,
            extract_bg,
            blur_h_bg,
            blur_v_bg,
            composite_bg,
            extract_pipeline,
            blur_pipeline,
            composite_pipeline,
        }
    }

    /// Returns the HDR scene render target view (`Rgba16Float`).
    pub fn hdr_view(&self) -> &wgpu::TextureView {
        &self.hdr_view
    }

    /// Recreates full-res HDR and half-res bloom targets on window resize.
    pub fn resize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;

        let (hdr_texture, hdr_view, bloom_tex_a, bloom_view_a, bloom_tex_b, bloom_view_b) =
            create_targets(device, width, height);
        self.hdr_texture = hdr_texture;
        self.hdr_view = hdr_view;
        self.bloom_tex_a = bloom_tex_a;
        self.bloom_view_a = bloom_view_a;
        self.bloom_tex_b = bloom_tex_b;
        self.bloom_view_b = bloom_view_b;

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

        let (extract_bg, blur_h_bg, blur_v_bg, composite_bg) = create_bind_groups(
            device,
            &self.bloom_bgl,
            &self.composite_bgl,
            &self.linear_sampler,
            &self.hdr_view,
            &self.bloom_view_a,
            &self.bloom_view_b,
            &self.extract_uniform_buf,
            &self.blur_h_uniform_buf,
            &self.blur_v_uniform_buf,
            &self.composite_uniform_buf,
        );
        self.extract_bg = extract_bg;
        self.blur_h_bg = blur_h_bg;
        self.blur_v_bg = blur_v_bg;
        self.composite_bg = composite_bg;
    }

    /// Executes optional bloom passes followed by ACES tone mapping & biome color grading
    /// directly into `target_view` (swapchain frame).
    pub fn execute(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        color_grading: &ColorGrading,
    ) {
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
        };
        queue.write_buffer(&self.composite_uniform_buf, 0, bytemuck::bytes_of(&comp_u));

        if self.bloom_enabled {
            // 1. Bright-pass extract: HDR -> bloom_a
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
                rpass.set_bind_group(0, &self.extract_bg, &[]);
                rpass.draw(0..3, 0..1);
            }

            // 2. Separable Gaussian blur (2 iterations for soft glow)
            for _ in 0..2 {
                // Horizontal: bloom_a -> bloom_b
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

                // Vertical: bloom_b -> bloom_a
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

        // 3. Final ACES + color-grading composite -> swapchain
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
            rpass.set_bind_group(0, &self.composite_bg, &[]);
            rpass.draw(0..3, 0..1);
        }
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

fn create_targets(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (
    wgpu::Texture,
    wgpu::TextureView,
    wgpu::Texture,
    wgpu::TextureView,
    wgpu::Texture,
    wgpu::TextureView,
) {
    let hdr_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("hdr_scene_target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let hdr_view = hdr_texture.create_view(&wgpu::TextureViewDescriptor::default());

    let half_w = (width / 2).max(1);
    let half_h = (height / 2).max(1);

    let bloom_tex_a = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bloom_half_a"),
        size: wgpu::Extent3d {
            width: half_w,
            height: half_h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let bloom_view_a = bloom_tex_a.create_view(&wgpu::TextureViewDescriptor::default());

    let bloom_tex_b = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bloom_half_b"),
        size: wgpu::Extent3d {
            width: half_w,
            height: half_h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let bloom_view_b = bloom_tex_b.create_view(&wgpu::TextureViewDescriptor::default());

    (
        hdr_texture,
        hdr_view,
        bloom_tex_a,
        bloom_view_a,
        bloom_tex_b,
        bloom_view_b,
    )
}

#[allow(clippy::too_many_arguments)]
fn create_bind_groups(
    device: &wgpu::Device,
    bloom_bgl: &wgpu::BindGroupLayout,
    composite_bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    hdr_view: &wgpu::TextureView,
    bloom_view_a: &wgpu::TextureView,
    bloom_view_b: &wgpu::TextureView,
    extract_buf: &wgpu::Buffer,
    blur_h_buf: &wgpu::Buffer,
    blur_v_buf: &wgpu::Buffer,
    composite_buf: &wgpu::Buffer,
) -> (
    wgpu::BindGroup,
    wgpu::BindGroup,
    wgpu::BindGroup,
    wgpu::BindGroup,
) {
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

    let extract_bg = make_bloom_bg("bloom_extract_bg", hdr_view, extract_buf);
    let blur_h_bg = make_bloom_bg("bloom_blur_h_bg", bloom_view_a, blur_h_buf);
    let blur_v_bg = make_bloom_bg("bloom_blur_v_bg", bloom_view_b, blur_v_buf);

    let composite_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("composite_bg"),
        layout: composite_bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(hdr_view),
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
    });

    (extract_bg, blur_h_bg, blur_v_bg, composite_bg)
}
