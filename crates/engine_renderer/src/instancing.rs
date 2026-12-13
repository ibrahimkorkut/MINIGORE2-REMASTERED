//! GPU instancing, vertex buffer layouts, dynamic draw batching, and skeletal joint palettes.

use bytemuck::{Pod, Zeroable};
use engine_animation::MAX_JOINTS;
use engine_assets::Vertex;
use glam::Mat4;
use std::collections::HashMap;
use std::mem::offset_of;

/// Per-instance GPU transform, color tint, and hit-flash intensity.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable, PartialEq)]
pub struct InstanceRaw {
    pub model: [[f32; 4]; 4],
    pub tint: [f32; 4],
    pub hit_flash: f32,
    pub _pad: [f32; 3],
}

impl Default for InstanceRaw {
    fn default() -> Self {
        Self {
            model: Mat4::IDENTITY.to_cols_array_2d(),
            tint: [1.0, 1.0, 1.0, 1.0],
            hit_flash: 0.0,
            _pad: [0.0; 3],
        }
    }
}

impl InstanceRaw {
    /// Creates an untinted instance from a world transform matrix.
    pub fn from_matrix(model: Mat4) -> Self {
        Self {
            model: model.to_cols_array_2d(),
            tint: [1.0, 1.0, 1.0, 1.0],
            hit_flash: 0.0,
            _pad: [0.0; 3],
        }
    }

    /// Creates an instance with custom `tint` RGBA and `hit_flash` `[0, 1]`.
    pub fn new(model: Mat4, tint: [f32; 4], hit_flash: f32) -> Self {
        Self {
            model: model.to_cols_array_2d(),
            tint,
            hit_flash: hit_flash.clamp(0.0, 2.0),
            _pad: [0.0; 3],
        }
    }

    /// Vertex buffer layout for slot 1 (`VertexStepMode::Instance`).
    pub fn buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRS: [wgpu::VertexAttribute; 6] = [
            wgpu::VertexAttribute {
                offset: offset_of!(InstanceRaw, model) as u64,
                shader_location: 5,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: (offset_of!(InstanceRaw, model) + 16) as u64,
                shader_location: 6,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: (offset_of!(InstanceRaw, model) + 32) as u64,
                shader_location: 7,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: (offset_of!(InstanceRaw, model) + 48) as u64,
                shader_location: 8,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: offset_of!(InstanceRaw, tint) as u64,
                shader_location: 9,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: offset_of!(InstanceRaw, hit_flash) as u64,
                shader_location: 10,
                format: wgpu::VertexFormat::Float32,
            },
        ];

        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<InstanceRaw>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTRS,
        }
    }
}

/// Vertex buffer layout for `engine_assets::Vertex` at slot 0 (`VertexStepMode::Vertex`).
pub fn mesh_vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRS: [wgpu::VertexAttribute; 5] = [
        wgpu::VertexAttribute {
            offset: offset_of!(Vertex, position) as u64,
            shader_location: 0,
            format: wgpu::VertexFormat::Float32x3,
        },
        wgpu::VertexAttribute {
            offset: offset_of!(Vertex, normal) as u64,
            shader_location: 1,
            format: wgpu::VertexFormat::Float32x3,
        },
        wgpu::VertexAttribute {
            offset: offset_of!(Vertex, uv) as u64,
            shader_location: 2,
            format: wgpu::VertexFormat::Float32x2,
        },
        wgpu::VertexAttribute {
            offset: offset_of!(Vertex, joints) as u64,
            shader_location: 3,
            format: wgpu::VertexFormat::Uint16x4,
        },
        wgpu::VertexAttribute {
            offset: offset_of!(Vertex, weights) as u64,
            shader_location: 4,
            format: wgpu::VertexFormat::Float32x4,
        },
    ];

    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRS,
    }
}

/// Uniform block for GPU skeletal skinning (`MAX_JOINTS = 64`).
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct JointPaletteGpu {
    pub is_skinned: u32,
    pub _pad: [u32; 3],
    pub joints: [[f32; 16]; MAX_JOINTS],
}

impl Default for JointPaletteGpu {
    fn default() -> Self {
        Self::unskinned()
    }
}

impl JointPaletteGpu {
    /// Returns a palette with `is_skinned = 0` and identity joint matrices.
    pub fn unskinned() -> Self {
        let id = Mat4::IDENTITY.to_cols_array();
        Self {
            is_skinned: 0,
            _pad: [0; 3],
            joints: [id; MAX_JOINTS],
        }
    }

    /// Returns a skinned palette (`is_skinned = 1`) populated with `palette`.
    pub fn from_palette(palette: &[[f32; 16]; MAX_JOINTS]) -> Self {
        Self {
            is_skinned: 1,
            _pad: [0; 3],
            joints: *palette,
        }
    }
}

/// One instanced draw batch sharing a single model ID.
#[derive(Debug, Clone)]
pub struct StaticDrawBatch {
    pub mesh_id: String,
    pub first_instance: u32,
    pub instance_count: u32,
}

/// One skinned draw call referencing an instance slot and dynamic joint palette offset.
#[derive(Debug, Clone)]
pub struct SkinnedDrawCall {
    pub mesh_id: String,
    pub instance_index: u32,
    pub palette_offset: u32,
}

/// Creates the Group 1 bind group layout for dynamic-offset `JointPaletteGpu` uniforms.
pub fn create_skinning_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("skinning_bind_group_layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: true,
                min_binding_size: wgpu::BufferSize::new(
                    std::mem::size_of::<JointPaletteGpu>() as u64,
                ),
            },
            count: None,
        }],
    })
}

/// Batches static instances by mesh ID and stages dynamic skeletal joint palettes for the frame.
pub struct InstanceBatcher {
    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
    palette_buffer: wgpu::Buffer,
    palette_capacity_bytes: usize,
    palette_stride: usize,
    skinning_bind_group_layout: wgpu::BindGroupLayout,
    skinning_bind_group: wgpu::BindGroup,
    cpu_instances: Vec<InstanceRaw>,
    cpu_palette_bytes: Vec<u8>,
    static_batches: Vec<StaticDrawBatch>,
    skinned_draws: Vec<SkinnedDrawCall>,
}

impl InstanceBatcher {
    /// Creates an `InstanceBatcher` with pre-allocated GPU buffers.
    pub fn new(device: &wgpu::Device, skinning_bind_group_layout: wgpu::BindGroupLayout) -> Self {
        let min_align = device.limits().min_uniform_buffer_offset_alignment.max(256) as usize;
        let palette_size = std::mem::size_of::<JointPaletteGpu>();
        let palette_stride = align_up(palette_size, min_align);

        let initial_instances = 512usize;
        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instance_batch_buffer"),
            size: (initial_instances * std::mem::size_of::<InstanceRaw>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Slot 0 = unskinned, slots 1..64 = initial skinned pool
        let initial_palette_slots = 64usize;
        let palette_capacity_bytes = initial_palette_slots * palette_stride;
        let palette_buffer = create_palette_buffer(device, palette_capacity_bytes);
        let skinning_bind_group =
            create_skinning_bind_group(device, &skinning_bind_group_layout, &palette_buffer);

        Self {
            instance_buffer,
            instance_capacity: initial_instances,
            palette_buffer,
            palette_capacity_bytes,
            palette_stride,
            skinning_bind_group_layout,
            skinning_bind_group,
            cpu_instances: Vec::with_capacity(initial_instances),
            cpu_palette_bytes: Vec::with_capacity(palette_capacity_bytes),
            static_batches: Vec::new(),
            skinned_draws: Vec::new(),
        }
    }

    /// Groups static instances by `mesh_id`, builds skinned draw entries, and uploads both
    /// instance and joint-palette buffers to the GPU.
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        static_instances: &[(&str, InstanceRaw)],
        skinned_draws: &[(&str, InstanceRaw, &[[f32; 16]; MAX_JOINTS])],
    ) {
        self.cpu_instances.clear();
        self.static_batches.clear();
        self.skinned_draws.clear();

        // Deterministic grouping preserving first-seen mesh_id order.
        let mut group_order: Vec<&str> = Vec::new();
        let mut grouped: HashMap<&str, Vec<InstanceRaw>> = HashMap::new();
        for &(mesh_id, inst) in static_instances {
            let entry = grouped.entry(mesh_id).or_insert_with(|| {
                group_order.push(mesh_id);
                Vec::new()
            });
            entry.push(inst);
        }

        for mesh_id in group_order {
            if let Some(list) = grouped.get(mesh_id) {
                let first = self.cpu_instances.len() as u32;
                let count = list.len() as u32;
                self.cpu_instances.extend_from_slice(list);
                self.static_batches.push(StaticDrawBatch {
                    mesh_id: mesh_id.to_string(),
                    first_instance: first,
                    instance_count: count,
                });
            }
        }

        // Slot 0 is always the unskinned identity palette.
        let total_palette_slots = 1 + skinned_draws.len();
        let needed_palette_bytes = total_palette_slots * self.palette_stride;
        self.cpu_palette_bytes.clear();
        self.cpu_palette_bytes.resize(needed_palette_bytes, 0);

        let unskinned = JointPaletteGpu::unskinned();
        let palette_struct_size = std::mem::size_of::<JointPaletteGpu>();
        self.cpu_palette_bytes[..palette_struct_size]
            .copy_from_slice(bytemuck::bytes_of(&unskinned));

        for (i, &(mesh_id, inst, palette)) in skinned_draws.iter().enumerate() {
            let inst_idx = self.cpu_instances.len() as u32;
            self.cpu_instances.push(inst);

            let slot_offset = (1 + i) * self.palette_stride;
            let gpu_palette = JointPaletteGpu::from_palette(palette);
            self.cpu_palette_bytes[slot_offset..slot_offset + palette_struct_size]
                .copy_from_slice(bytemuck::bytes_of(&gpu_palette));

            self.skinned_draws.push(SkinnedDrawCall {
                mesh_id: mesh_id.to_string(),
                instance_index: inst_idx,
                palette_offset: slot_offset as u32,
            });
        }

        if !self.cpu_instances.is_empty() {
            if self.cpu_instances.len() > self.instance_capacity {
                self.instance_capacity = (self.cpu_instances.len() * 3 / 2).max(512);
                self.instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("instance_batch_buffer"),
                    size: (self.instance_capacity * std::mem::size_of::<InstanceRaw>()) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
            }
            queue.write_buffer(
                &self.instance_buffer,
                0,
                bytemuck::cast_slice(&self.cpu_instances),
            );
        }

        if needed_palette_bytes > self.palette_capacity_bytes {
            self.palette_capacity_bytes = (needed_palette_bytes * 3 / 2).max(needed_palette_bytes);
            self.palette_buffer = create_palette_buffer(device, self.palette_capacity_bytes);
            self.skinning_bind_group = create_skinning_bind_group(
                device,
                &self.skinning_bind_group_layout,
                &self.palette_buffer,
            );
        }
        queue.write_buffer(&self.palette_buffer, 0, &self.cpu_palette_bytes);
    }

    pub fn instance_buffer(&self) -> &wgpu::Buffer {
        &self.instance_buffer
    }

    pub fn skinning_bind_group(&self) -> &wgpu::BindGroup {
        &self.skinning_bind_group
    }

    pub fn static_batches(&self) -> &[StaticDrawBatch] {
        &self.static_batches
    }

    pub fn skinned_draws(&self) -> &[SkinnedDrawCall] {
        &self.skinned_draws
    }
}

fn align_up(value: usize, align: usize) -> usize {
    debug_assert!(align.is_power_of_two());
    (value + align - 1) & !(align - 1)
}

fn create_palette_buffer(device: &wgpu::Device, byte_size: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("joint_palette_dynamic_buffer"),
        size: byte_size as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn create_skinning_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    palette_buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("skinning_bind_group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: palette_buffer,
                offset: 0,
                size: wgpu::BufferSize::new(std::mem::size_of::<JointPaletteGpu>() as u64),
            }),
        }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_raw_and_joint_palette_layouts_match_expected_sizes() {
        assert_eq!(std::mem::size_of::<InstanceRaw>(), 96);
        assert_eq!(offset_of!(InstanceRaw, model), 0);
        assert_eq!(offset_of!(InstanceRaw, tint), 64);
        assert_eq!(offset_of!(InstanceRaw, hit_flash), 80);

        assert_eq!(std::mem::size_of::<JointPaletteGpu>(), 16 + 64 * 64);
        assert_eq!(offset_of!(JointPaletteGpu, is_skinned), 0);
        assert_eq!(offset_of!(JointPaletteGpu, joints), 16);

        assert_eq!(std::mem::size_of::<Vertex>(), 56);
        assert_eq!(offset_of!(Vertex, position), 0);
        assert_eq!(offset_of!(Vertex, normal), 12);
        assert_eq!(offset_of!(Vertex, uv), 24);
        assert_eq!(offset_of!(Vertex, joints), 32);
        assert_eq!(offset_of!(Vertex, weights), 40);
    }

    #[test]
    fn instance_batcher_groups_static_meshes_deterministically() {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
        let Some(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            }))
        else {
            return;
        };
        let Ok((device, queue)) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None))
        else {
            return;
        };

        let bgl = create_skinning_bind_group_layout(&device);
        let mut batcher = InstanceBatcher::new(&device, bgl);
        let a = InstanceRaw::from_matrix(Mat4::IDENTITY);
        let b = InstanceRaw::from_matrix(Mat4::from_translation(glam::Vec3::X));
        let pal = [Mat4::IDENTITY.to_cols_array(); MAX_JOINTS];

        batcher.prepare(
            &device,
            &queue,
            &[("tree", a), ("rock", b), ("tree", b)],
            &[("zombie", a, &pal)],
        );

        assert_eq!(batcher.static_batches().len(), 2);
        assert_eq!(batcher.static_batches()[0].mesh_id, "tree");
        assert_eq!(batcher.static_batches()[0].first_instance, 0);
        assert_eq!(batcher.static_batches()[0].instance_count, 2);
        assert_eq!(batcher.static_batches()[1].mesh_id, "rock");
        assert_eq!(batcher.static_batches()[1].first_instance, 2);
        assert_eq!(batcher.static_batches()[1].instance_count, 1);

        assert_eq!(batcher.skinned_draws().len(), 1);
        assert_eq!(batcher.skinned_draws()[0].mesh_id, "zombie");
        assert_eq!(batcher.skinned_draws()[0].instance_index, 3);
        assert!(batcher.skinned_draws()[0].palette_offset > 0);
    }
}
