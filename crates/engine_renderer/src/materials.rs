//! GPU textures with mipmaps & anisotropic filtering, PBR material uniforms, and material bind groups.

use bytemuck::{Pod, Zeroable};
use engine_assets::{flat_normal_1x1, white_1x1, LoadedTexture, MaterialData};
use std::sync::Arc;
use wgpu::util::DeviceExt;

/// GPU-side uniform payload matching `MaterialUniform` in `PBR_WGSL`.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable, PartialEq)]
pub struct MaterialUniform {
    pub base_color: [f32; 4],
    /// `xyz` = emissive RGB, `w` = metallic factor `[0, 1]`.
    pub emissive_metallic: [f32; 4],
    /// `x` = roughness factor `[0.04, 1]`, `y` = normal scale, `z` = occlusion strength, `w` = surface type (`0` clay/std, `1` water/puddle, `2` ice).
    pub roughness_params: [f32; 4],
    /// `x` = clay subsurface weight, `y` = wetness boost, `zw` = reserved.
    pub extra_flags: [f32; 4],
}

impl Default for MaterialUniform {
    fn default() -> Self {
        Self {
            base_color: [1.0, 1.0, 1.0, 1.0],
            emissive_metallic: [0.0, 0.0, 0.0, 0.0],
            roughness_params: [0.8, 1.0, 1.0, 0.0],
            extra_flags: [0.35, 0.0, 0.0, 0.0],
        }
    }
}

impl From<&MaterialData> for MaterialUniform {
    fn from(data: &MaterialData) -> Self {
        let name_lower = data.name.as_deref().unwrap_or("").to_ascii_lowercase();
        let surface_type = if name_lower.contains("ice") {
            2.0
        } else if data.is_reflective_surface {
            1.0
        } else {
            0.0
        };
        let clay_weight = if surface_type > 0.5 || data.metallic_factor > 0.45 {
            0.0
        } else {
            0.42
        };

        Self {
            base_color: data.base_color_factor,
            emissive_metallic: [
                data.emissive_factor[0],
                data.emissive_factor[1],
                data.emissive_factor[2],
                data.metallic_factor.clamp(0.0, 1.0),
            ],
            roughness_params: [
                data.roughness_factor.clamp(0.04, 1.0),
                data.normal_scale.clamp(0.0, 2.5),
                data.occlusion_strength.clamp(0.0, 1.0),
                surface_type,
            ],
            extra_flags: [clay_weight, if surface_type > 0.5 { 1.0 } else { 0.0 }, 0.0, 0.0],
        }
    }
}

/// Uploaded 2D texture (with optional mipmap chain) and filtering sampler on the GPU.
pub struct GpuTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub width: u32,
    pub height: u32,
}

impl GpuTexture {
    /// Uploads an RGBA8 `LoadedTexture` to a `wgpu::Texture` with mipmaps and 8x anisotropic filtering.
    pub fn from_loaded_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        label: &str,
        tex: &LoadedTexture,
        srgb: bool,
    ) -> Self {
        Self::from_loaded_texture_ex(device, queue, label, tex, srgb, true, 8)
    }

    /// Uploads an RGBA8 `LoadedTexture` with explicit mipmap generation and anisotropy clamp.
    pub fn from_loaded_texture_ex(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        label: &str,
        tex: &LoadedTexture,
        srgb: bool,
        generate_mips: bool,
        anisotropy: u16,
    ) -> Self {
        let width = tex.width.max(1);
        let height = tex.height.max(1);
        let format = if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };

        let mip_level_count = if generate_mips && width >= 4 && height >= 4 {
            (width.max(height) as f32).log2().floor() as u32 + 1
        } else {
            1
        };

        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        // Upload mip level 0 and CPU box-downsampled mips (linear/sRGB safe enough for stylized clay).
        let mut cur_w = width;
        let mut cur_h = height;
        let mut cur_data = tex.rgba8.clone();

        for level in 0..mip_level_count {
            queue.write_texture(
                wgpu::ImageCopyTexture {
                    texture: &texture,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &cur_data,
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * cur_w),
                    rows_per_image: Some(cur_h),
                },
                wgpu::Extent3d {
                    width: cur_w,
                    height: cur_h,
                    depth_or_array_layers: 1,
                },
            );

            if level + 1 < mip_level_count {
                let next_w = (cur_w / 2).max(1);
                let next_h = (cur_h / 2).max(1);
                cur_data = downsample_rgba8_box(&cur_data, cur_w, cur_h, next_w, next_h);
                cur_w = next_w;
                cur_h = next_h;
            }
        }

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = create_material_sampler(device, &format!("{label}_sampler"), anisotropy);

        Self {
            texture,
            view,
            sampler,
            width,
            height,
        }
    }

    /// Creates the default 1x1 opaque white sRGB fallback texture.
    pub fn default_white(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self::from_loaded_texture_ex(device, queue, "default_white", &white_1x1(), true, false, 1)
    }

    /// Creates the default 1x1 flat tangent-space normal fallback texture (linear).
    pub fn default_flat_normal(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self::from_loaded_texture_ex(
            device,
            queue,
            "default_flat_normal",
            &flat_normal_1x1(),
            false,
            false,
            1,
        )
    }

    /// Creates the default 1x1 linear white ORM fallback texture (`AO=1, Roughness=1, Metallic=1`).
    pub fn default_orm_white(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self::from_loaded_texture_ex(
            device,
            queue,
            "default_orm_white",
            &white_1x1(),
            false,
            false,
            1,
        )
    }
}

/// Creates a repeat linear+mipmap sampler with the requested anisotropic clamp (`1`, `4`, `8`, or `16`).
pub fn create_material_sampler(
    device: &wgpu::Device,
    label: &str,
    anisotropy: u16,
) -> wgpu::Sampler {
    let clamped = anisotropy.clamp(1, 16);
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some(label),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::FilterMode::Linear,
        anisotropy_clamp: clamped,
        ..Default::default()
    })
}

fn downsample_rgba8_box(src: &[u8], src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> Vec<u8> {
    let mut out = vec![0u8; (dst_w * dst_h * 4) as usize];
    for y in 0..dst_h {
        let sy0 = (y * 2).min(src_h - 1);
        let sy1 = (sy0 + 1).min(src_h - 1);
        for x in 0..dst_w {
            let sx0 = (x * 2).min(src_w - 1);
            let sx1 = (sx0 + 1).min(src_w - 1);
            let idx00 = ((sy0 * src_w + sx0) * 4) as usize;
            let idx10 = ((sy0 * src_w + sx1) * 4) as usize;
            let idx01 = ((sy1 * src_w + sx0) * 4) as usize;
            let idx11 = ((sy1 * src_w + sx1) * 4) as usize;
            let dst_idx = ((y * dst_w + x) * 4) as usize;
            for c in 0..4 {
                let sum = u16::from(src[idx00 + c])
                    + u16::from(src[idx10 + c])
                    + u16::from(src[idx01 + c])
                    + u16::from(src[idx11 + c]);
                out[dst_idx + c] = (sum / 4) as u8;
            }
        }
    }
    out
}

/// Returns the Group 2 bind group layout used by `PBR_WGSL` for material uniforms & albedo/normal/ORM textures.
pub fn create_material_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("material_bind_group_layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(
                        std::mem::size_of::<MaterialUniform>() as u64,
                    ),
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
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                },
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

/// GPU-ready PBR material holding uniform parameters, albedo/normal/ORM textures, and bind group.
pub struct GpuMaterial {
    pub uniform: MaterialUniform,
    pub uniform_buffer: wgpu::Buffer,
    pub albedo: Arc<GpuTexture>,
    pub normal: Arc<GpuTexture>,
    pub orm: Arc<GpuTexture>,
    pub bind_group: wgpu::BindGroup,
}

impl GpuMaterial {
    /// Creates a new `GpuMaterial` bound to `albedo` (using `albedo` as fallback for normal/ORM).
    pub fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        label: &str,
        uniform: MaterialUniform,
        albedo: Arc<GpuTexture>,
    ) -> Self {
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&format!("{label}_uniform")),
            contents: bytemuck::bytes_of(&uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let normal = albedo.clone();
        let orm = albedo.clone();
        let bind_group = build_material_bind_group(
            device,
            layout,
            label,
            &uniform_buffer,
            &albedo,
            &normal,
            &orm,
            &albedo.sampler,
        );

        Self {
            uniform,
            uniform_buffer,
            albedo,
            normal,
            orm,
            bind_group,
        }
    }

    /// Creates a full PBR `GpuMaterial` with explicit albedo, normal, ORM textures, and sampler.
    #[allow(clippy::too_many_arguments)]
    pub fn new_pbr(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        label: &str,
        uniform: MaterialUniform,
        albedo: Arc<GpuTexture>,
        normal: Arc<GpuTexture>,
        orm: Arc<GpuTexture>,
        sampler: &wgpu::Sampler,
    ) -> Self {
        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(&format!("{label}_uniform")),
            contents: bytemuck::bytes_of(&uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = build_material_bind_group(
            device,
            layout,
            label,
            &uniform_buffer,
            &albedo,
            &normal,
            &orm,
            sampler,
        );

        Self {
            uniform,
            uniform_buffer,
            albedo,
            normal,
            orm,
            bind_group,
        }
    }

    /// Rebinds this material's albedo texture and recreates its bind group.
    pub fn set_albedo(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        label: &str,
        albedo: Arc<GpuTexture>,
    ) {
        self.albedo = albedo;
        self.bind_group = build_material_bind_group(
            device,
            layout,
            label,
            &self.uniform_buffer,
            &self.albedo,
            &self.normal,
            &self.orm,
            &self.albedo.sampler,
        );
    }

    /// Rebinds this material's filtering sampler (e.g. when anisotropic filtering changes at runtime).
    pub fn rebuild_with_sampler(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        label: &str,
        sampler: &wgpu::Sampler,
    ) {
        self.bind_group = build_material_bind_group(
            device,
            layout,
            label,
            &self.uniform_buffer,
            &self.albedo,
            &self.normal,
            &self.orm,
            sampler,
        );
    }

    /// Updates the GPU uniform buffer with new material parameters.
    pub fn update_uniform(&mut self, queue: &wgpu::Queue, uniform: MaterialUniform) {
        self.uniform = uniform;
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&self.uniform));
    }
}

#[allow(clippy::too_many_arguments)]
fn build_material_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    label: &str,
    uniform_buffer: &wgpu::Buffer,
    albedo: &GpuTexture,
    normal: &GpuTexture,
    orm: &GpuTexture,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(&format!("{label}_bind_group")),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&albedo.view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&normal.view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&orm.view),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_uniform_alignment_and_conversion() {
        assert_eq!(std::mem::size_of::<MaterialUniform>(), 64);
        assert_eq!(std::mem::size_of::<MaterialUniform>() % 16, 0);

        let data = MaterialData {
            name: Some("ReflectiveWater_Forest".into()),
            base_color_factor: [0.5, 0.25, 0.75, 1.0],
            metallic_factor: 0.9,
            roughness_factor: 0.2,
            emissive_factor: [1.0, 0.4, 0.1],
            is_reflective_surface: true,
            ..Default::default()
        };
        let u = MaterialUniform::from(&data);
        assert_eq!(u.base_color, [0.5, 0.25, 0.75, 1.0]);
        assert!((u.emissive_metallic[3] - 0.9).abs() < 1e-6);
        assert!((u.roughness_params[0] - 0.2).abs() < 1e-6);
        assert!((u.roughness_params[3] - 1.0).abs() < 1e-6);
    }
}
