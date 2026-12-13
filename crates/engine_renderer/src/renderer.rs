//! Main wgpu 22 forward-PBR, 2-cascade shadow, instancing, skinning, bloom, and egui renderer.

use crate::camera::TopDownCamera;
use crate::instancing::{
    create_skinning_bind_group_layout, mesh_vertex_buffer_layout, InstanceBatcher, InstanceRaw,
};
use crate::lighting::{GlobalLightingUniform, PointLightGpu};
use crate::materials::{
    create_material_bind_group_layout, GpuMaterial, GpuTexture, MaterialUniform,
};
use crate::post_processing::PostProcessor;
use crate::shaders::PBR_WGSL;
use crate::shadows::{
    ShadowMapSystem, CASCADE_FAR_DIST, CASCADE_SPLIT_DIST, SHADOW_CASCADE_COUNT, SHADOW_MAP_SIZE,
};
use crate::ui_overlay::EguiOverlay;
use anyhow::Context;
use engine_animation::MAX_JOINTS;
use engine_assets::{LoadedModel, LoadedTexture};
use engine_scene::BiomeConfig;
use std::collections::HashMap;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

/// Per-frame rendering telemetry returned by [`Renderer::render_frame`].
#[derive(Debug, Clone, Default)]
pub struct RenderStats {
    pub draw_calls: u32,
    pub triangle_count: u32,
    pub gpu_name: String,
    pub gpu_backend: String,
}

/// High-level per-frame draw submission passed from `crates/game` into [`Renderer::render_frame`].
pub struct RenderSubmission<'a> {
    pub camera: &'a TopDownCamera,
    pub biome: &'a BiomeConfig,
    /// `(mesh_id, instance)` pairs automatically grouped into GPU instanced batches.
    pub static_instances: &'a [(&'a str, InstanceRaw)],
    /// `(mesh_id, instance, joint_palette)` draws for skeletal-animated characters/bosses.
    pub skinned_draws: &'a [(&'a str, InstanceRaw, &'a [[f32; 16]; MAX_JOINTS])],
    /// Up to 8 dynamic point lights active this frame.
    pub point_lights: &'a [PointLightGpu],
}

struct GpuPrimitive {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
    material: GpuMaterial,
}

struct GpuModel {
    primitives: Vec<GpuPrimitive>,
}

/// Full 3D renderer managing `wgpu` surface, PBR + shadow pipelines, asset GPU cache,
/// post-processing bloom/tone-mapping, and `egui` overlay.
pub struct Renderer {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    gpu_name: String,
    gpu_backend: String,

    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,

    global_buffer: wgpu::Buffer,
    global_bg: wgpu::BindGroup,

    material_bgl: wgpu::BindGroupLayout,
    pbr_pipeline: wgpu::RenderPipeline,

    shadows: ShadowMapSystem,
    batcher: InstanceBatcher,
    post: PostProcessor,
    ui_overlay: EguiOverlay,

    textures: HashMap<String, Arc<GpuTexture>>,
    models: HashMap<String, GpuModel>,
    default_white: Arc<GpuTexture>,
    default_flat_normal: Arc<GpuTexture>,
    time_sec: f32,
    pending_screenshot: Option<std::path::PathBuf>,
    surface_supports_copy_dst: bool,
}

impl Renderer {
    /// Initializes `wgpu` 22 device/surface, compiles all pipelines, and sets up `egui` & post-processing.
    pub fn new(window: Arc<Window>, vsync: bool, bloom_enabled: bool) -> anyhow::Result<Self> {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance
            .create_surface(window.clone())
            .context("Failed to create wgpu surface")?;

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .context("No compatible GPU adapter found")?;

        let adapter_info = adapter.get_info();
        let gpu_name = adapter_info.name.clone();
        let gpu_backend = format!("{:?}", adapter_info.backend);
        tracing::info!(
            "Selected GPU adapter: {} (backend: {}, type: {:?})",
            gpu_name,
            gpu_backend,
            adapter_info.device_type
        );

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("minigore2_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        ))
        .context("Failed to create wgpu device")?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let present_mode = if vsync {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        };

        let surface_supports_copy_dst = surface_caps.usages.contains(wgpu::TextureUsages::COPY_DST);
        let usage = if surface_supports_copy_dst {
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST
        } else {
            wgpu::TextureUsages::RENDER_ATTACHMENT
        };

        let config = wgpu::SurfaceConfiguration {
            usage,
            format: surface_format,
            width,
            height,
            present_mode,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let (depth_texture, depth_view) = create_depth_texture(&device, width, height);

        let skinning_bgl = create_skinning_bind_group_layout(&device);
        let material_bgl = create_material_bind_group_layout(&device);
        let shadows = ShadowMapSystem::new(&device, &skinning_bgl);

        let global_bgl = create_global_bind_group_layout(&device);
        let global_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("global_lighting_uniform"),
            contents: bytemuck::bytes_of(&GlobalLightingUniform::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let global_bg = create_global_bind_group(&device, &global_bgl, &global_buffer, &shadows);

        let pbr_pipeline =
            create_pbr_pipeline(&device, &global_bgl, &skinning_bgl, &material_bgl);

        let batcher = InstanceBatcher::new(&device, skinning_bgl);
        let post = PostProcessor::new(&device, surface_format, width, height, bloom_enabled);
        let ui_overlay = EguiOverlay::new(&device, surface_format, &window);

        let default_white = Arc::new(GpuTexture::default_white(&device, &queue));
        let default_flat_normal = Arc::new(GpuTexture::default_flat_normal(&device, &queue));

        let mut textures = HashMap::new();
        textures.insert("white".to_string(), default_white.clone());
        textures.insert("flat_normal".to_string(), default_flat_normal.clone());

        Ok(Self {
            window,
            surface,
            device,
            queue,
            config,
            gpu_name,
            gpu_backend,
            depth_texture,
            depth_view,
            global_buffer,
            global_bg,
            material_bgl,
            pbr_pipeline,
            shadows,
            batcher,
            post,
            ui_overlay,
            textures,
            models: HashMap::new(),
            default_white,
            default_flat_normal,
            time_sec: 0.0,
            pending_screenshot: None,
            surface_supports_copy_dst,
        })
    }

    /// Convenience constructor reading `vsync` and `bloom_enabled` from `engine_core::EngineConfig`.
    pub fn from_engine_config(
        window: Arc<Window>,
        config: &engine_core::EngineConfig,
    ) -> anyhow::Result<Self> {
        Self::new(window, config.vsync, config.bloom_enabled)
    }

    /// Uploads all mesh primitives and embedded PBR materials of a `LoadedModel` under `id`.
    pub fn upload_model(&mut self, id: &str, model: &LoadedModel) {
        let mut gpu_primitives = Vec::with_capacity(model.primitives.len());

        for (idx, prim) in model.primitives.iter().enumerate() {
            if prim.vertices.is_empty() || prim.indices.is_empty() {
                continue;
            }

            let vertex_buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("{id}_prim_{idx}_vb")),
                    contents: bytemuck::cast_slice(&prim.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                });

            let index_buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("{id}_prim_{idx}_ib")),
                    contents: bytemuck::cast_slice(&prim.indices),
                    usage: wgpu::BufferUsages::INDEX,
                });

            let albedo = if let Some(ref tex) = prim.material.base_color_texture {
                Arc::new(GpuTexture::from_loaded_texture(
                    &self.device,
                    &self.queue,
                    &format!("{id}_prim_{idx}_albedo"),
                    tex,
                    true,
                ))
            } else {
                self.default_white.clone()
            };

            let material = GpuMaterial::new(
                &self.device,
                &self.material_bgl,
                &format!("{id}_prim_{idx}_mat"),
                MaterialUniform::from(&prim.material),
                albedo,
            );

            gpu_primitives.push(GpuPrimitive {
                vertex_buffer,
                index_buffer,
                index_count: prim.indices.len() as u32,
                material,
            });
        }

        self.models.insert(
            id.to_string(),
            GpuModel {
                primitives: gpu_primitives,
            },
        );
    }

    /// Uploads an RGBA8 texture to the GPU texture cache under `id`.
    pub fn upload_texture(&mut self, id: &str, tex: &LoadedTexture) {
        let is_srgb = !id.contains("normal");
        let gpu_tex = Arc::new(GpuTexture::from_loaded_texture(
            &self.device,
            &self.queue,
            id,
            tex,
            is_srgb,
        ));
        self.textures.insert(id.to_string(), gpu_tex);
    }

    /// Binds a previously uploaded texture `tex_id` to all primitives of `model_id`.
    pub fn bind_model_texture(&mut self, model_id: &str, tex_id: &str) {
        let Some(tex) = self.textures.get(tex_id).cloned() else {
            tracing::warn!(
                "bind_model_texture: texture '{tex_id}' not found for model '{model_id}'"
            );
            return;
        };
        let Some(model) = self.models.get_mut(model_id) else {
            tracing::warn!("bind_model_texture: model '{model_id}' not uploaded yet");
            return;
        };
        for (idx, prim) in model.primitives.iter_mut().enumerate() {
            prim.material.set_albedo(
                &self.device,
                &self.material_bgl,
                &format!("{model_id}_prim_{idx}_mat"),
                tex.clone(),
            );
        }
    }

    /// Toggles the bloom post-processing pass at runtime.
    pub fn set_bloom_enabled(&mut self, enabled: bool) {
        self.post.bloom_enabled = enabled;
    }

    /// Returns whether bloom post-processing is currently enabled.
    pub fn is_bloom_enabled(&self) -> bool {
        self.post.bloom_enabled
    }

    /// Returns `(gpu_name, gpu_backend)` strings for the active adapter.
    pub fn gpu_info(&self) -> (&str, &str) {
        (&self.gpu_name, &self.gpu_backend)
    }

    /// Returns a reference to the `egui::Context` for inspecting or configuring styles/fonts.
    pub fn egui_context(&self) -> &egui::Context {
        self.ui_overlay.context()
    }

    /// Returns the default 1x1 flat tangent-space normal fallback texture.
    pub fn default_flat_normal_texture(&self) -> &Arc<GpuTexture> {
        &self.default_flat_normal
    }

    /// Sets elapsed scene time in seconds for animated shader effects (drifting cloud shadows).
    pub fn set_time_sec(&mut self, time_sec: f32) {
        self.time_sec = time_sec;
    }

    /// Requests saving the next rendered frame (including egui HUD) as a PNG at `path`.
    pub fn request_screenshot(&mut self, path: impl AsRef<std::path::Path>) {
        self.pending_screenshot = Some(path.as_ref().to_path_buf());
    }

    /// Handles window resize by reconfiguring the swapchain surface, depth buffer, and post targets.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if width == self.config.width && height == self.config.height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        let (depth_texture, depth_view) = create_depth_texture(&self.device, width, height);
        self.depth_texture = depth_texture;
        self.depth_view = depth_view;
        self.post.resize(&self.device, &self.queue, width, height);
    }

    /// Forwards a `winit` event to `egui-winit`. Returns `true` if `egui` consumed the event.
    pub fn handle_window_event(&mut self, event: &winit::event::WindowEvent) -> bool {
        self.ui_overlay.handle_window_event(&self.window, event)
    }

    /// Renders a complete frame: shadow cascades -> HDR PBR scene -> bloom/ACES composite -> egui overlay.
    pub fn render_frame(
        &mut self,
        submission: &RenderSubmission<'_>,
        ui_cb: impl FnMut(&egui::Context),
    ) -> anyhow::Result<RenderStats> {
        let mut stats = RenderStats {
            draw_calls: 0,
            triangle_count: 0,
            gpu_name: self.gpu_name.clone(),
            gpu_backend: self.gpu_backend.clone(),
        };

        if self.config.width == 0 || self.config.height == 0 {
            return Ok(stats);
        }

        let output_frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                match self.surface.get_current_texture() {
                    Ok(frame) => frame,
                    Err(wgpu::SurfaceError::Timeout) => return Ok(stats),
                    Err(e) => return Err(anyhow::anyhow!("Swapchain error after reconfigure: {e}")),
                }
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(stats),
            Err(e) => return Err(anyhow::anyhow!("Swapchain acquire error: {e}")),
        };

        let surface_view = output_frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let aspect = self.config.width as f32 / self.config.height.max(1) as f32;

        // Prepare instanced batches and dynamic skeletal joint palettes.
        self.batcher.prepare(
            &self.device,
            &self.queue,
            submission.static_instances,
            submission.skinned_draws,
        );

        // Update 2-cascade shadow matrices and global PBR lighting uniform.
        let cascade_matrices = self.shadows.update_cascades(
            &self.queue,
            submission.camera,
            aspect,
            submission.biome.sun_direction,
        );

        let global_uniform = GlobalLightingUniform::from_scene(
            submission.camera.view_proj(aspect),
            submission.camera.position(),
            submission.biome,
            cascade_matrices,
            CASCADE_SPLIT_DIST,
            CASCADE_FAR_DIST,
            SHADOW_MAP_SIZE,
            submission.point_lights,
            self.time_sec,
        );
        self.queue
            .write_buffer(&self.global_buffer, 0, bytemuck::bytes_of(&global_uniform));

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame_command_encoder"),
            });

        let has_geometry = !self.batcher.static_batches().is_empty()
            || !self.batcher.skinned_draws().is_empty();

        // 1. Directional Shadow Map Cascades (0 = near, 1 = far)
        for cascade_idx in 0..SHADOW_CASCADE_COUNT {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(if cascade_idx == 0 {
                    "shadow_cascade_0_pass"
                } else {
                    "shadow_cascade_1_pass"
                }),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadows.cascade_views[cascade_idx],
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            if has_geometry {
                rpass.set_pipeline(&self.shadows.pipeline);
                rpass.set_bind_group(0, self.shadows.cascade_bind_group(cascade_idx), &[]);
                rpass.set_vertex_buffer(1, self.batcher.instance_buffer().slice(..));

                // Static instanced batches
                rpass.set_bind_group(1, self.batcher.skinning_bind_group(), &[0]);
                for batch in self.batcher.static_batches() {
                    if let Some(model) = self.models.get(&batch.mesh_id) {
                        for prim in &model.primitives {
                            rpass.set_vertex_buffer(0, prim.vertex_buffer.slice(..));
                            rpass.set_index_buffer(
                                prim.index_buffer.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            rpass.draw_indexed(
                                0..prim.index_count,
                                0,
                                batch.first_instance..(batch.first_instance + batch.instance_count),
                            );
                            stats.draw_calls += 1;
                        }
                    }
                }

                // Skinned character/boss draws
                for draw in self.batcher.skinned_draws() {
                    if let Some(model) = self.models.get(&draw.mesh_id) {
                        rpass.set_bind_group(
                            1,
                            self.batcher.skinning_bind_group(),
                            &[draw.palette_offset],
                        );
                        for prim in &model.primitives {
                            rpass.set_vertex_buffer(0, prim.vertex_buffer.slice(..));
                            rpass.set_index_buffer(
                                prim.index_buffer.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            rpass.draw_indexed(
                                0..prim.index_count,
                                0,
                                draw.instance_index..(draw.instance_index + 1),
                            );
                            stats.draw_calls += 1;
                        }
                    }
                }
            }
        }

        // 2. Main HDR PBR Forward Pass -> Rgba16Float target
        let clear_rgb = submission.biome.fog_color;
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hdr_pbr_scene_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: self.post.hdr_view(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: f64::from(clear_rgb[0]),
                            g: f64::from(clear_rgb[1]),
                            b: f64::from(clear_rgb[2]),
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            if has_geometry {
                rpass.set_pipeline(&self.pbr_pipeline);
                rpass.set_bind_group(0, &self.global_bg, &[]);
                rpass.set_vertex_buffer(1, self.batcher.instance_buffer().slice(..));

                // Static instanced batches
                rpass.set_bind_group(1, self.batcher.skinning_bind_group(), &[0]);
                for batch in self.batcher.static_batches() {
                    if let Some(model) = self.models.get(&batch.mesh_id) {
                        for prim in &model.primitives {
                            rpass.set_bind_group(2, &prim.material.bind_group, &[]);
                            rpass.set_vertex_buffer(0, prim.vertex_buffer.slice(..));
                            rpass.set_index_buffer(
                                prim.index_buffer.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            rpass.draw_indexed(
                                0..prim.index_count,
                                0,
                                batch.first_instance..(batch.first_instance + batch.instance_count),
                            );
                            stats.draw_calls += 1;
                            stats.triangle_count += (prim.index_count / 3) * batch.instance_count;
                        }
                    }
                }

                // Skinned character/boss draws
                for draw in self.batcher.skinned_draws() {
                    if let Some(model) = self.models.get(&draw.mesh_id) {
                        rpass.set_bind_group(
                            1,
                            self.batcher.skinning_bind_group(),
                            &[draw.palette_offset],
                        );
                        for prim in &model.primitives {
                            rpass.set_bind_group(2, &prim.material.bind_group, &[]);
                            rpass.set_vertex_buffer(0, prim.vertex_buffer.slice(..));
                            rpass.set_index_buffer(
                                prim.index_buffer.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            rpass.draw_indexed(
                                0..prim.index_count,
                                0,
                                draw.instance_index..(draw.instance_index + 1),
                            );
                            stats.draw_calls += 1;
                            stats.triangle_count += prim.index_count / 3;
                        }
                    }
                }
            }
        }

        let capture_path = self.pending_screenshot.take();
        if let Some(ref png_path) = capture_path {
            let cap_tex = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("screenshot_capture_tex"),
                size: wgpu::Extent3d {
                    width: self.config.width,
                    height: self.config.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.config.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let cap_view = cap_tex.create_view(&wgpu::TextureViewDescriptor::default());

            // 3. Bloom Extract + Separable Blur + ACES Tone Mapping + Color Grading -> Capture Texture
            self.post.execute(
                &self.queue,
                &mut encoder,
                &cap_view,
                &submission.biome.color_grading,
            );

            // 4. egui HUD / Menu Overlay -> Capture Texture
            self.ui_overlay.render(
                &self.device,
                &self.queue,
                &mut encoder,
                &self.window,
                &cap_view,
                self.config.width,
                self.config.height,
                ui_cb,
            );

            if self.surface_supports_copy_dst {
                encoder.copy_texture_to_texture(
                    wgpu::ImageCopyTexture {
                        texture: &cap_tex,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::ImageCopyTexture {
                        texture: &output_frame.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::Extent3d {
                        width: self.config.width,
                        height: self.config.height,
                        depth_or_array_layers: 1,
                    },
                );
            } else {
                self.post.execute(
                    &self.queue,
                    &mut encoder,
                    &surface_view,
                    &submission.biome.color_grading,
                );
            }

            let bytes_per_pixel = 4u32;
            let unpadded_bytes_per_row = self.config.width * bytes_per_pixel;
            let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
            let padded_bytes_per_row = unpadded_bytes_per_row.div_ceil(align) * align;
            let buffer_size = u64::from(padded_bytes_per_row) * u64::from(self.config.height);

            let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("screenshot_staging_buf"),
                size: buffer_size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });

            encoder.copy_texture_to_buffer(
                wgpu::ImageCopyTexture {
                    texture: &cap_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::ImageCopyBuffer {
                    buffer: &staging,
                    layout: wgpu::ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(padded_bytes_per_row),
                        rows_per_image: Some(self.config.height),
                    },
                },
                wgpu::Extent3d {
                    width: self.config.width,
                    height: self.config.height,
                    depth_or_array_layers: 1,
                },
            );

            self.queue.submit(Some(encoder.finish()));
            output_frame.present();

            let slice = staging.slice(..);
            let (tx, rx) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |res| {
                let _ = tx.send(res);
            });
            self.device.poll(wgpu::Maintain::Wait);
            if let Ok(Ok(())) = rx.recv() {
                let mapped = slice.get_mapped_range();
                let mut rgba = Vec::with_capacity(
                    (self.config.width * self.config.height * bytes_per_pixel) as usize,
                );
                let is_bgra = matches!(
                    self.config.format,
                    wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
                );
                for row in 0..self.config.height as usize {
                    let start = row * padded_bytes_per_row as usize;
                    let end = start + unpadded_bytes_per_row as usize;
                    let row_slice = &mapped[start..end];
                    if is_bgra {
                        for px in row_slice.chunks_exact(4) {
                            rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
                        }
                    } else {
                        rgba.extend_from_slice(row_slice);
                    }
                }
                drop(mapped);
                staging.unmap();

                if let Some(parent) = png_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                image::save_buffer(
                    png_path,
                    &rgba,
                    self.config.width,
                    self.config.height,
                    image::ColorType::Rgba8,
                )
                .context("Failed to write GPU screenshot PNG")?;
                tracing::info!("Saved GPU screenshot to {}", png_path.display());
            }
        } else {
            // 3. Bloom Extract + Separable Blur + ACES Tone Mapping + Color Grading -> Swapchain
            self.post.execute(
                &self.queue,
                &mut encoder,
                &surface_view,
                &submission.biome.color_grading,
            );

            // 4. egui HUD / Menu Overlay -> Swapchain
            self.ui_overlay.render(
                &self.device,
                &self.queue,
                &mut encoder,
                &self.window,
                &surface_view,
                self.config.width,
                self.config.height,
                ui_cb,
            );

            self.queue.submit(Some(encoder.finish()));
            output_frame.present();
        }

        Ok(stats)
    }
}

fn create_depth_texture(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("scene_depth_texture"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

pub(crate) fn create_global_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("global_lighting_bind_group_layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(
                        std::mem::size_of::<GlobalLightingUniform>() as u64,
                    ),
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    multisampled: false,
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    sample_type: wgpu::TextureSampleType::Depth,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                count: None,
            },
        ],
    })
}

pub(crate) fn create_global_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    global_buffer: &wgpu::Buffer,
    shadows: &ShadowMapSystem,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("global_lighting_bind_group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: global_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&shadows.array_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&shadows.comparison_sampler),
            },
        ],
    })
}

pub(crate) fn create_pbr_pipeline(
    device: &wgpu::Device,
    global_bgl: &wgpu::BindGroupLayout,
    skinning_bgl: &wgpu::BindGroupLayout,
    material_bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("pbr_shader"),
        source: wgpu::ShaderSource::Wgsl(PBR_WGSL.into()),
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("pbr_pipeline_layout"),
        bind_group_layouts: &[global_bgl, skinning_bgl, material_bgl],
        push_constant_ranges: &[],
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pbr_hdr_pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_main",
            buffers: &[mesh_vertex_buffer_layout(), InstanceRaw::buffer_layout()],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_main",
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba16Float,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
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
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_wgpu_pipelines_compile_and_validate() {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        let Some(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })) else {
            // Gracefully skip in headless CI without any GPU or software adapter.
            return;
        };

        let Ok((device, queue)) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("test_headless_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        )) else {
            return;
        };

        let skinning_bgl = create_skinning_bind_group_layout(&device);
        let material_bgl = create_material_bind_group_layout(&device);
        let global_bgl = create_global_bind_group_layout(&device);
        let shadows = ShadowMapSystem::new(&device, &skinning_bgl);
        let pbr_pipeline = create_pbr_pipeline(&device, &global_bgl, &skinning_bgl, &material_bgl);
        let post = PostProcessor::new(
            &device,
            wgpu::TextureFormat::Bgra8UnormSrgb,
            320,
            240,
            true,
        );
        let white = Arc::new(GpuTexture::default_white(&device, &queue));
        let mut batcher = InstanceBatcher::new(&device, skinning_bgl);

        let global_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("test_global"),
            contents: bytemuck::bytes_of(&GlobalLightingUniform::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let global_bg = create_global_bind_group(&device, &global_bgl, &global_buf, &shadows);

        let verts = [
            engine_assets::Vertex {
                position: [-1.0, 0.0, -1.0],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 0.0],
                joints: [0; 4],
                weights: [1.0, 0.0, 0.0, 0.0],
            },
            engine_assets::Vertex {
                position: [1.0, 0.0, -1.0],
                normal: [0.0, 1.0, 0.0],
                uv: [1.0, 0.0],
                joints: [0; 4],
                weights: [1.0, 0.0, 0.0, 0.0],
            },
            engine_assets::Vertex {
                position: [0.0, 0.0, 1.0],
                normal: [0.0, 1.0, 0.0],
                uv: [0.5, 1.0],
                joints: [0; 4],
                weights: [1.0, 0.0, 0.0, 0.0],
            },
        ];
        let indices = [0u32, 1, 2];
        let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("test_vb"),
            contents: bytemuck::cast_slice(&verts),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("test_ib"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let mat = GpuMaterial::new(
            &device,
            &material_bgl,
            "test_mat",
            MaterialUniform::default(),
            white,
        );

        let palette = [glam::Mat4::IDENTITY.to_cols_array(); MAX_JOINTS];
        let inst = InstanceRaw::from_matrix(glam::Mat4::IDENTITY);
        batcher.prepare(
            &device,
            &queue,
            &[("tri", inst)],
            &[("tri", inst, &palette)],
        );

        let cam = TopDownCamera::default();
        let biome = engine_scene::biome_config(engine_scene::BiomeId::Forest);
        let cascades = shadows.update_cascades(&queue, &cam, 320.0 / 240.0, biome.sun_direction);
        let global_u = GlobalLightingUniform::from_scene(
            cam.view_proj(320.0 / 240.0),
            cam.position(),
            &biome,
            cascades,
            CASCADE_SPLIT_DIST,
            CASCADE_FAR_DIST,
            SHADOW_MAP_SIZE,
            &[PointLightGpu::new(glam::Vec3::Y, 8.0, [1.0, 0.8, 0.4], 2.0)],
            0.0,
        );
        queue.write_buffer(&global_buf, 0, bytemuck::bytes_of(&global_u));

        let (_depth_tex, depth_view) = create_depth_texture(&device, 320, 240);
        let out_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("test_out"),
            size: wgpu::Extent3d {
                width: 320,
                height: 240,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Bgra8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let out_view = out_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        for c in 0..SHADOW_CASCADE_COUNT {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("test_shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &shadows.cascade_views[c],
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&shadows.pipeline);
            rpass.set_bind_group(0, shadows.cascade_bind_group(c), &[]);
            rpass.set_vertex_buffer(1, batcher.instance_buffer().slice(..));
            rpass.set_bind_group(1, batcher.skinning_bind_group(), &[0]);
            rpass.set_vertex_buffer(0, vb.slice(..));
            rpass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            rpass.draw_indexed(0..3, 0, 0..1);
        }

        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("test_pbr"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: post.hdr_view(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&pbr_pipeline);
            rpass.set_bind_group(0, &global_bg, &[]);
            rpass.set_vertex_buffer(1, batcher.instance_buffer().slice(..));
            rpass.set_bind_group(2, &mat.bind_group, &[]);
            rpass.set_vertex_buffer(0, vb.slice(..));
            rpass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            rpass.set_bind_group(1, batcher.skinning_bind_group(), &[0]);
            rpass.draw_indexed(0..3, 0, 0..1);
            rpass.set_bind_group(
                1,
                batcher.skinning_bind_group(),
                &[batcher.skinned_draws()[0].palette_offset],
            );
            rpass.draw_indexed(0..3, 0, 1..2);
        }

        post.execute(&queue, &mut encoder, &out_view, &biome.color_grading);
        queue.submit(Some(encoder.finish()));
        device.poll(wgpu::Maintain::Wait);
    }
}
