//! GPU textures, PBR material uniforms, and material bind groups.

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
    /// `x` = roughness factor `[0.04, 1]`, `yzw` = reserved.
    pub roughness_pad: [f32; 4],
}

impl Default for MaterialUniform {
    fn default() -> Self {
        Self {
            base_color: [1.0, 1.0, 1.0, 1.0],
            emissive_metallic: [0.0, 0.0, 0.0, 0.0],
            roughness_pad: [0.8, 0.0, 0.0, 0.0],
        }
    }
}

impl From<&MaterialData> for MaterialUniform {
    fn from(data: &MaterialData) -> Self {
        Self {
            base_color: data.base_color_factor,
            emissive_metallic: [
                data.emissive_factor[0],
                data.emissive_factor[1],
                data.emissive_factor[2],
                data.metallic_factor.clamp(0.0, 1.0),
            ],
            roughness_pad: [data.roughness_factor.clamp(0.04, 1.0), 0.0, 0.0, 0.0],
        }
    }
}

/// Uploaded 2D texture and filtering sampler on the GPU.
pub struct GpuTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub width: u32,
    pub height: u32,
}

impl GpuTexture {
    /// Uploads an RGBA8 `LoadedTexture` to a `wgpu::Texture`.
    pub fn from_loaded_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        label: &str,
        tex: &LoadedTexture,
        srgb: bool,
    ) -> Self {
        let width = tex.width.max(1);
        let height = tex.height.max(1);
        let format = if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };

        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &tex.rgba8,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },
            size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(&format!("{label}_sampler")),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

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
        Self::from_loaded_texture(device, queue, "default_white", &white_1x1(), true)
    }

    /// Creates the default 1x1 flat tangent-space normal fallback texture (linear).
    pub fn default_flat_normal(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self::from_loaded_texture(device, queue, "default_flat_normal", &flat_normal_1x1(), false)
    }
}

/// Returns the Group 2 bind group layout used by `PBR_WGSL` for material uniforms & albedo texture.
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
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

/// GPU-ready PBR material holding uniform parameters, albedo texture reference, and bind group.
pub struct GpuMaterial {
    pub uniform: MaterialUniform,
    pub uniform_buffer: wgpu::Buffer,
    pub albedo: Arc<GpuTexture>,
    pub bind_group: wgpu::BindGroup,
}

impl GpuMaterial {
    /// Creates a new `GpuMaterial` bound to `albedo`.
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

        let bind_group = build_material_bind_group(device, layout, label, &uniform_buffer, &albedo);

        Self {
            uniform,
            uniform_buffer,
            albedo,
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
        self.bind_group =
            build_material_bind_group(device, layout, label, &self.uniform_buffer, &self.albedo);
    }

    /// Updates the GPU uniform buffer with new material parameters.
    pub fn update_uniform(&mut self, queue: &wgpu::Queue, uniform: MaterialUniform) {
        self.uniform = uniform;
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&self.uniform));
    }
}

fn build_material_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    label: &str,
    uniform_buffer: &wgpu::Buffer,
    albedo: &GpuTexture,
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
                resource: wgpu::BindingResource::Sampler(&albedo.sampler),
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_uniform_alignment_and_conversion() {
        assert_eq!(std::mem::size_of::<MaterialUniform>(), 48);
        assert_eq!(std::mem::size_of::<MaterialUniform>() % 16, 0);

        let data = MaterialData {
            name: Some("Test".into()),
            base_color_factor: [0.5, 0.25, 0.75, 1.0],
            metallic_factor: 0.9,
            roughness_factor: 0.2,
            emissive_factor: [1.0, 0.4, 0.1],
            base_color_texture: None,
        };
        let u = MaterialUniform::from(&data);
        assert_eq!(u.base_color, [0.5, 0.25, 0.75, 1.0]);
        assert!((u.emissive_metallic[3] - 0.9).abs() < 1e-6);
        assert!((u.roughness_pad[0] - 0.2).abs() < 1e-6);
    }
}
