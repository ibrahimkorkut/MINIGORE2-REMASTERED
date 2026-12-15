//! Main wgpu 22 forward-PBR, MRT G-Buffer, planar reflection, 2-cascade shadow, hybrid RTX
//! (SSAO + SSR + SSGI), instancing, skinning, bloom, Tilt-Shift DoF, and egui renderer.

use crate::camera::TopDownCamera;
use crate::instancing::{
    create_skinning_bind_group_layout, mesh_vertex_buffer_layout, InstanceBatcher, InstanceRaw,
};
use crate::lighting::{GlobalLightingUniform, PointLightGpu, RenderQualitySettings};
use crate::materials::{
    create_material_bind_group_layout, create_material_sampler, GpuMaterial, GpuTexture,
    MaterialUniform,
};
use crate::post_processing::{PostProcessFrameParams, PostProcessor};
use crate::shaders::PBR_WGSL;
use crate::shadows::{
    ShadowMapSystem, CASCADE_FAR_DIST, CASCADE_SPLIT_DIST, SHADOW_CASCADE_COUNT,
};
use crate::ui_overlay::EguiOverlay;
use anyhow::Context;
use engine_animation::MAX_JOINTS;
use engine_assets::{LoadedModel, LoadedTexture};
use engine_core::EngineConfig;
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
    /// Up to 16 dynamic point lights active this frame.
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

/// Full 3D renderer managing `wgpu` surface, PBR + planar reflection + shadow + hybrid RTX pipelines,
/// asset GPU cache, post-processing bloom/tone-mapping/DoF, and `egui` overlay.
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

    planar_refl_tex: wgpu::Texture,
    planar_refl_view: wgpu::TextureView,
    planar_refl_depth: wgpu::Texture,
    planar_refl_depth_view: wgpu::TextureView,
    _planar_dummy_tex: wgpu::Texture,
    planar_dummy_view: wgpu::TextureView,
    planar_refl_sampler: wgpu::Sampler,

    global_bgl: wgpu::BindGroupLayout,
    global_buffer: wgpu::Buffer,
    global_bg: wgpu::BindGroup,
    planar_global_buffer: wgpu::Buffer,
    planar_global_bg: wgpu::BindGroup,

    material_bgl: wgpu::BindGroupLayout,
    material_sampler: wgpu::Sampler,
    anisotropy: u16,
    pbr_pipeline: wgpu::RenderPipeline,
    planar_refl_pipeline: wgpu::RenderPipeline,

    shadows: ShadowMapSystem,
    batcher: InstanceBatcher,
    post: PostProcessor,
    ui_overlay: EguiOverlay,

    quality: RenderQualitySettings,
    textures: HashMap<String, Arc<GpuTexture>>,
    models: HashMap<String, GpuModel>,
    default_white: Arc<GpuTexture>,
    default_flat_normal: Arc<GpuTexture>,
    default_orm_white: Arc<GpuTexture>,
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
        let (planar_refl_tex, planar_refl_view, planar_refl_depth, planar_refl_depth_view) =
            create_planar_targets(&device, width, height);
        let (_planar_dummy_tex, planar_dummy_view) = create_planar_dummy(&device, &queue);
        let planar_refl_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("planar_refl_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let skinning_bgl = create_skinning_bind_group_layout(&device);
        let material_bgl = create_material_bind_group_layout(&device);
        let anisotropy = 16u16;
        let material_sampler = create_material_sampler(&device, "shared_pbr_sampler", anisotropy);

        let shadows = ShadowMapSystem::new(&device, &skinning_bgl);

        let global_bgl = create_global_bind_group_layout(&device);
        let global_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("global_lighting_uniform"),
            contents: bytemuck::bytes_of(&GlobalLightingUniform::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let planar_global_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("planar_global_lighting_uniform"),
            contents: bytemuck::bytes_of(&GlobalLightingUniform::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let global_bg = create_global_bind_group(
            &device,
            &global_bgl,
            &global_buffer,
            &shadows,
            &planar_refl_view,
            &planar_refl_sampler,
        );
        let planar_global_bg = create_global_bind_group(
            &device,
            &global_bgl,
            &planar_global_buffer,
            &shadows,
            &planar_dummy_view,
            &planar_refl_sampler,
        );

        let (pbr_pipeline, planar_refl_pipeline) =
            create_pbr_pipelines(&device, &global_bgl, &skinning_bgl, &material_bgl);

        let batcher = InstanceBatcher::new(&device, skinning_bgl);
        let post = PostProcessor::new(
            &device,
            surface_format,
            width,
            height,
            bloom_enabled,
            &depth_view,
        );
        let ui_overlay = EguiOverlay::new(&device, surface_format, &window);

        let default_white = Arc::new(GpuTexture::default_white(&device, &queue));
        let default_flat_normal = Arc::new(GpuTexture::default_flat_normal(&device, &queue));
        let default_orm_white = Arc::new(GpuTexture::default_orm_white(&device, &queue));

        let mut textures = HashMap::new();
        textures.insert("white".to_string(), default_white.clone());
        textures.insert("flat_normal".to_string(), default_flat_normal.clone());
        textures.insert("orm_white".to_string(), default_orm_white.clone());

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
            planar_refl_tex,
            planar_refl_view,
            planar_refl_depth,
            planar_refl_depth_view,
            _planar_dummy_tex,
            planar_dummy_view,
            planar_refl_sampler,
            global_bgl,
            global_buffer,
            global_bg,
            planar_global_buffer,
            planar_global_bg,
            material_bgl,
            material_sampler,
            anisotropy,
            pbr_pipeline,
            planar_refl_pipeline,
            shadows,
            batcher,
            post,
            ui_overlay,
            quality: RenderQualitySettings::default(),
            textures,
            models: HashMap::new(),
            default_white,
            default_flat_normal,
            default_orm_white,
            time_sec: 0.0,
            pending_screenshot: None,
            surface_supports_copy_dst,
        })
    }

    /// Convenience constructor reading all graphics & RTX options from `engine_core::EngineConfig`.
    pub fn from_engine_config(
        window: Arc<Window>,
        config: &EngineConfig,
    ) -> anyhow::Result<Self> {
        let mut renderer = Self::new(window, config.vsync, config.bloom_enabled)?;
        renderer.apply_graphics_config(config);
        Ok(renderer)
    }

    /// Applies runtime graphics & RTX configuration changes immediately without restarting.
    pub fn apply_graphics_config(&mut self, config: &EngineConfig) {
        self.post.bloom_enabled = config.bloom_enabled;
        self.quality = RenderQualitySettings {
            shadow_quality: config.shadow_quality,
            reflection_quality: config.reflection_quality,
            rtx_gi_enabled: config.rtx_gi_enabled,
            ssao_enabled: config.ssao_enabled,
            clay_detail_enabled: config.clay_detail_enabled,
            water_quality: config.water_quality,
            tilt_shift_dof: config.tilt_shift_dof,
            volumetric_atmosphere: config.volumetric_atmosphere,
        };

        let target_shadow_size = config.shadow_map_resolution();
        if self.shadows.resize(&self.device, target_shadow_size) {
            self.rebuild_global_bind_groups();
        }

        let target_aniso = u16::from(config.anisotropic_filtering).clamp(1, 16);
        if target_aniso != self.anisotropy {
            self.anisotropy = target_aniso;
            self.material_sampler =
                create_material_sampler(&self.device, "shared_pbr_sampler", self.anisotropy);
            for (model_id, model) in &mut self.models {
                for (idx, prim) in model.primitives.iter_mut().enumerate() {
                    prim.material.rebuild_with_sampler(
                        &self.device,
                        &self.material_bgl,
                        &format!("{model_id}_prim_{idx}_mat"),
                        &self.material_sampler,
                    );
                }
            }
        }
    }

    fn rebuild_global_bind_groups(&mut self) {
        self.global_bg = create_global_bind_group(
            &self.device,
            &self.global_bgl,
            &self.global_buffer,
            &self.shadows,
            &self.planar_refl_view,
            &self.planar_refl_sampler,
        );
        self.planar_global_bg = create_global_bind_group(
            &self.device,
            &self.global_bgl,
            &self.planar_global_buffer,
            &self.shadows,
            &self.planar_dummy_view,
            &self.planar_refl_sampler,
        );
    }

    /// Uploads all mesh primitives and embedded PBR materials (albedo, normal, ORM) under `id`.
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
                Arc::new(GpuTexture::from_loaded_texture_ex(
                    &self.device,
                    &self.queue,
                    &format!("{id}_prim_{idx}_albedo"),
                    tex,
                    true,
                    true,
                    self.anisotropy,
                ))
            } else {
                self.default_white.clone()
            };

            let normal = if let Some(ref tex) = prim.material.normal_texture {
                Arc::new(GpuTexture::from_loaded_texture_ex(
                    &self.device,
                    &self.queue,
                    &format!("{id}_prim_{idx}_normal"),
                    tex,
                    false,
                    true,
                    self.anisotropy,
                ))
            } else {
                self.default_flat_normal.clone()
            };

            let orm_loaded = combine_orm_textures(
                prim.material.occlusion_texture.as_ref(),
                prim.material.metallic_roughness_texture.as_ref(),
            );
            let orm = if let Some(ref tex) = orm_loaded {
                Arc::new(GpuTexture::from_loaded_texture_ex(
                    &self.device,
                    &self.queue,
                    &format!("{id}_prim_{idx}_orm"),
                    tex,
                    false,
                    true,
                    self.anisotropy,
                ))
            } else {
                self.default_orm_white.clone()
            };

            let material = GpuMaterial::new_pbr(
                &self.device,
                &self.material_bgl,
                &format!("{id}_prim_{idx}_mat"),
                MaterialUniform::from(&prim.material),
                albedo,
                normal,
                orm,
                &self.material_sampler,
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
        let is_srgb = !id.contains("normal") && !id.contains("orm");
        let gpu_tex = Arc::new(GpuTexture::from_loaded_texture_ex(
            &self.device,
            &self.queue,
            id,
            tex,
            is_srgb,
            true,
            self.anisotropy,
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

    /// Sets elapsed scene time in seconds for animated shader effects (ripples, drifting cloud shadows).
    pub fn set_time_sec(&mut self, time_sec: f32) {
        self.time_sec = time_sec;
    }

    /// Requests saving the next rendered frame (including egui HUD) as a PNG at `path`.
    pub fn request_screenshot(&mut self, path: impl AsRef<std::path::Path>) {
        self.pending_screenshot = Some(path.as_ref().to_path_buf());
    }

    /// Handles window resize by reconfiguring the swapchain surface, depth, planar, and post targets.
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

        let (planar_refl_tex, planar_refl_view, planar_refl_depth, planar_refl_depth_view) =
            create_planar_targets(&self.device, width, height);
        self.planar_refl_tex = planar_refl_tex;
        self.planar_refl_view = planar_refl_view;
        self.planar_refl_depth = planar_refl_depth;
        self.planar_refl_depth_view = planar_refl_depth_view;

        self.post
            .resize(&self.device, &self.queue, width, height, &self.depth_view);
        self.rebuild_global_bind_groups();
    }

    /// Forwards a `winit` event to `egui-winit`. Returns `true` if `egui` consumed the event.
    pub fn handle_window_event(&mut self, event: &winit::event::WindowEvent) -> bool {
        self.ui_overlay.handle_window_event(&self.window, event)
    }

    /// Renders a complete frame: shadow cascades -> planar reflection -> HDR PBR + G-Buffer ->
    /// hybrid RTX (SSAO/SSR/SSGI) -> bloom/ACES/Tilt-Shift DoF -> egui overlay.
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

        let cascade_matrices = self.shadows.update_cascades(
            &self.queue,
            submission.camera,
            aspect,
            submission.biome.sun_direction,
        );

        let main_vp = submission.camera.view_proj(aspect);
        let refl_vp = submission.camera.reflection_view_proj(aspect, 0.015);
        let cam_pos = submission.camera.position();

        let do_planar =
            self.quality.reflection_quality >= 1 || self.quality.water_quality >= 2;

        if do_planar {
            let planar_u = GlobalLightingUniform::from_scene_ex(
                main_vp,
                refl_vp,
                cam_pos,
                submission.biome,
                cascade_matrices,
                CASCADE_SPLIT_DIST,
                CASCADE_FAR_DIST,
                self.shadows.map_size,
                (self.config.width, self.config.height),
                submission.point_lights,
                self.time_sec,
                self.quality,
                [0.0, 1.0, 0.0, -0.02],
            );
            self.queue
                .write_buffer(&self.planar_global_buffer, 0, bytemuck::bytes_of(&planar_u));
        }

        let global_uniform = GlobalLightingUniform::from_scene_ex(
            main_vp,
            refl_vp,
            cam_pos,
            submission.biome,
            cascade_matrices,
            CASCADE_SPLIT_DIST,
            CASCADE_FAR_DIST,
            self.shadows.map_size,
            (self.config.width, self.config.height),
            submission.point_lights,
            self.time_sec,
            self.quality,
            [0.0; 4],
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
        if self.quality.shadow_quality > 0 {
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
                                    batch.first_instance
                                        ..(batch.first_instance + batch.instance_count),
                                );
                                stats.draw_calls += 1;
                            }
                        }
                    }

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
        }

        let clear_rgb = submission.biome.fog_color;

        // 2. Planar Mirror Reflection Pass (half-res Rgba16Float for water, ice, and rain puddles)
        if do_planar {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("planar_reflection_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.planar_refl_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: f64::from(submission.biome.fog_color[0] * 0.50),
                            g: f64::from(submission.biome.fog_color[1] * 0.50),
                            b: f64::from(submission.biome.fog_color[2] * 0.50),
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.planar_refl_depth_view,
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
                draw_scene_batches(
                    &mut rpass,
                    &self.planar_refl_pipeline,
                    &self.planar_global_bg,
                    &self.batcher,
                    &self.models,
                    &mut stats,
                    true,
                );
            }
        }

        // 3. Main HDR PBR + G-Buffer Normal/Roughness MRT Pass
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hdr_pbr_scene_pass"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment {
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
                    }),
                    Some(wgpu::RenderPassColorAttachment {
                        view: self.post.gbuf_view(),
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.5,
                                g: 1.0,
                                b: 0.5,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    }),
                ],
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
                draw_scene_batches(
                    &mut rpass,
                    &self.pbr_pipeline,
                    &self.global_bg,
                    &self.batcher,
                    &self.models,
                    &mut stats,
                    false,
                );
            }
        }

        let post_params = PostProcessFrameParams {
            view_proj: main_vp,
            camera_pos: cam_pos,
            sky_color: submission.biome.sky_color,
            time_sec: self.time_sec,
            ssao_enabled: self.quality.ssao_enabled,
            ssr_enabled: self.quality.reflection_quality >= 2,
            ssgi_enabled: self.quality.rtx_gi_enabled,
            tilt_shift_dof: self.quality.tilt_shift_dof,
            volumetric_atmosphere: self.quality.volumetric_atmosphere,
        };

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

            self.post.execute_with_rtx(
                &self.queue,
                &mut encoder,
                &cap_view,
                &submission.biome.color_grading,
                &post_params,
            );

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
                self.post.execute_with_rtx(
                    &self.queue,
                    &mut encoder,
                    &surface_view,
                    &submission.biome.color_grading,
                    &post_params,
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
            self.post.execute_with_rtx(
                &self.queue,
                &mut encoder,
                &surface_view,
                &submission.biome.color_grading,
                &post_params,
            );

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

fn draw_scene_batches<'a>(
    rpass: &mut wgpu::RenderPass<'a>,
    pipeline: &'a wgpu::RenderPipeline,
    global_bg: &'a wgpu::BindGroup,
    batcher: &'a InstanceBatcher,
    models: &'a HashMap<String, GpuModel>,
    stats: &mut RenderStats,
    skip_reflective: bool,
) {
    rpass.set_pipeline(pipeline);
    rpass.set_bind_group(0, global_bg, &[]);
    rpass.set_vertex_buffer(1, batcher.instance_buffer().slice(..));

    rpass.set_bind_group(1, batcher.skinning_bind_group(), &[0]);
    for batch in batcher.static_batches() {
        if let Some(model) = models.get(&batch.mesh_id) {
            for prim in &model.primitives {
                if skip_reflective && prim.material.uniform.roughness_params[3] >= 0.5 {
                    continue;
                }
                rpass.set_bind_group(2, &prim.material.bind_group, &[]);
                rpass.set_vertex_buffer(0, prim.vertex_buffer.slice(..));
                rpass.set_index_buffer(prim.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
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

    for draw in batcher.skinned_draws() {
        if let Some(model) = models.get(&draw.mesh_id) {
            rpass.set_bind_group(1, batcher.skinning_bind_group(), &[draw.palette_offset]);
            for prim in &model.primitives {
                rpass.set_bind_group(2, &prim.material.bind_group, &[]);
                rpass.set_vertex_buffer(0, prim.vertex_buffer.slice(..));
                rpass.set_index_buffer(prim.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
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

fn combine_orm_textures(
    occlusion: Option<&LoadedTexture>,
    metallic_roughness: Option<&LoadedTexture>,
) -> Option<LoadedTexture> {
    match (occlusion, metallic_roughness) {
        (None, None) => None,
        (None, Some(mr)) => Some(mr.clone()),
        (Some(occ), None) => {
            let mut rgba8 = occ.rgba8.clone();
            for px in rgba8.chunks_exact_mut(4) {
                px[1] = 255;
                px[2] = 255;
                px[3] = 255;
            }
            LoadedTexture::from_rgba8(occ.width, occ.height, rgba8).ok()
        }
        (Some(occ), Some(mr)) => {
            let mut rgba8 = mr.rgba8.clone();
            if occ.width == mr.width && occ.height == mr.height {
                for (m_px, o_px) in rgba8.chunks_exact_mut(4).zip(occ.rgba8.chunks_exact(4)) {
                    m_px[0] = o_px[0];
                }
            }
            LoadedTexture::from_rgba8(mr.width, mr.height, rgba8).ok()
        }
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
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

fn create_planar_targets(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (
    wgpu::Texture,
    wgpu::TextureView,
    wgpu::Texture,
    wgpu::TextureView,
) {
    let half_w = (width / 2).max(1);
    let half_h = (height / 2).max(1);
    let refl_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("planar_refl_tex"),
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
    let refl_view = refl_tex.create_view(&wgpu::TextureViewDescriptor::default());

    let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("planar_refl_depth"),
        size: wgpu::Extent3d {
            width: half_w,
            height: half_h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let depth_view = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
    (refl_tex, refl_view, depth_tex, depth_view)
}

fn create_planar_dummy(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("planar_dummy_tex"),
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &[0u8; 8],
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(8),
            rows_per_image: Some(1),
        },
        wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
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
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    multisampled: false,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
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
    planar_refl_view: &wgpu::TextureView,
    planar_refl_sampler: &wgpu::Sampler,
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
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(planar_refl_view),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(planar_refl_sampler),
            },
        ],
    })
}

pub(crate) fn create_pbr_pipelines(
    device: &wgpu::Device,
    global_bgl: &wgpu::BindGroupLayout,
    skinning_bgl: &wgpu::BindGroupLayout,
    material_bgl: &wgpu::BindGroupLayout,
) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("pbr_shader"),
        source: wgpu::ShaderSource::Wgsl(PBR_WGSL.into()),
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("pbr_pipeline_layout"),
        bind_group_layouts: &[global_bgl, skinning_bgl, material_bgl],
        push_constant_ranges: &[],
    });

    let main_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pbr_hdr_mrt_pipeline"),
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
            targets: &[
                Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                }),
                Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                }),
            ],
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
    });

    let planar_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pbr_planar_refl_pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_planar_refl",
            buffers: &[mesh_vertex_buffer_layout(), InstanceRaw::buffer_layout()],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_planar_refl",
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
            cull_mode: None,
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
    });

    (main_pipeline, planar_pipeline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shadows::SHADOW_MAP_SIZE;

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

        let (_depth_tex, depth_view) = create_depth_texture(&device, 320, 240);
        let (_refl_tex, refl_view, _refl_depth, refl_depth_view) =
            create_planar_targets(&device, 320, 240);
        let (_dummy_tex, dummy_view) = create_planar_dummy(&device, &queue);
        let refl_sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());

        let skinning_bgl = create_skinning_bind_group_layout(&device);
        let material_bgl = create_material_bind_group_layout(&device);
        let global_bgl = create_global_bind_group_layout(&device);
        let shadows = ShadowMapSystem::new(&device, &skinning_bgl);
        let (pbr_pipeline, planar_pipeline) =
            create_pbr_pipelines(&device, &global_bgl, &skinning_bgl, &material_bgl);
        let post = PostProcessor::new(
            &device,
            wgpu::TextureFormat::Bgra8UnormSrgb,
            320,
            240,
            true,
            &depth_view,
        );
        let white = Arc::new(GpuTexture::default_white(&device, &queue));
        let mut batcher = InstanceBatcher::new(&device, skinning_bgl);

        let global_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("test_global"),
            contents: bytemuck::bytes_of(&GlobalLightingUniform::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let global_bg = create_global_bind_group(
            &device,
            &global_bgl,
            &global_buf,
            &shadows,
            &refl_view,
            &refl_sampler,
        );
        let planar_bg = create_global_bind_group(
            &device,
            &global_bgl,
            &global_buf,
            &shadows,
            &dummy_view,
            &refl_sampler,
        );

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
                label: Some("test_planar"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &refl_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &refl_depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&planar_pipeline);
            rpass.set_bind_group(0, &planar_bg, &[]);
            rpass.set_vertex_buffer(1, batcher.instance_buffer().slice(..));
            rpass.set_bind_group(2, &mat.bind_group, &[]);
            rpass.set_vertex_buffer(0, vb.slice(..));
            rpass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
            rpass.set_bind_group(1, batcher.skinning_bind_group(), &[0]);
            rpass.draw_indexed(0..3, 0, 0..1);
        }

        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("test_pbr"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment {
                        view: post.hdr_view(),
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    }),
                    Some(wgpu::RenderPassColorAttachment {
                        view: post.gbuf_view(),
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    }),
                ],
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

        let post_params = PostProcessFrameParams {
            view_proj: cam.view_proj(320.0 / 240.0),
            camera_pos: cam.position(),
            ..Default::default()
        };
        post.execute_with_rtx(
            &queue,
            &mut encoder,
            &out_view,
            &biome.color_grading,
            &post_params,
        );
        queue.submit(Some(encoder.finish()));
        device.poll(wgpu::Maintain::Wait);
    }
}
