use phi_core::Mat4;
use phi_render::RenderLevel;
use phi_scene::MAX_JOINTS;

pub(crate) type JointMatrix = [[f32; 4]; 4];
const MATRIX_BYTES: usize = std::mem::size_of::<JointMatrix>();
const JOINTS_PER_ALIGNMENT: usize = 256 / MATRIX_BYTES;
pub(crate) const BLOCK_BYTES: u64 = (MAX_JOINTS * MATRIX_BYTES) as u64;
const BINDING: u32 = 5;

/// Bevy 0.20.0 prepare_skins aligns the palette starts and reserves a full joint
/// block after the data so the final dynamic binding always fits.
pub(crate) fn append_palette(matrices: &mut Vec<JointMatrix>, joints: &[Mat4]) -> u32 {
    let start = matrices.len().next_multiple_of(JOINTS_PER_ALIGNMENT);
    matrices.resize(start, Mat4::IDENTITY.to_cols_array_2d());
    matrices.extend(joints.iter().map(Mat4::to_cols_array_2d));
    (start * MATRIX_BYTES) as u32
}

pub(crate) struct JointBuffer {
    buffer: wgpu::Buffer,
    level: RenderLevel,
}

impl JointBuffer {
    pub(crate) fn new(device: &wgpu::Device, level: RenderLevel) -> Self {
        Self {
            buffer: make_buffer(device, level, BLOCK_BYTES),
            level,
        }
    }

    pub(crate) fn layout_entry(level: RenderLevel) -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry {
            binding: BINDING,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: if level == RenderLevel::Standard {
                    wgpu::BufferBindingType::Uniform
                } else {
                    wgpu::BufferBindingType::Storage { read_only: true }
                },
                has_dynamic_offset: true,
                min_binding_size: wgpu::BufferSize::new(BLOCK_BYTES),
            },
            count: None,
        }
    }

    pub(crate) fn entry(&self) -> wgpu::BindGroupEntry<'_> {
        wgpu::BindGroupEntry {
            binding: BINDING,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &self.buffer,
                offset: 0,
                size: wgpu::BufferSize::new(BLOCK_BYTES),
            }),
        }
    }

    /// Returns true if the buffer changed and its bind groups must be replaced.
    pub(crate) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        matrices: &[JointMatrix],
    ) -> bool {
        if matrices.is_empty() {
            return false;
        }
        let needed = (matrices.len() * MATRIX_BYTES) as u64 + BLOCK_BYTES;
        let resized = needed > self.buffer.size();
        if resized {
            let grown = (self.buffer.size() * 3 / 2).next_multiple_of(256);
            let capacity = needed.max(grown.min(device.limits().max_buffer_size));
            self.buffer = make_buffer(device, self.level, capacity);
        }
        queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(matrices));
        resized
    }
}

fn make_buffer(device: &wgpu::Device, level: RenderLevel, size: u64) -> wgpu::Buffer {
    let binding = if level == RenderLevel::Standard {
        wgpu::BufferUsages::UNIFORM
    } else {
        wgpu::BufferUsages::STORAGE
    };
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("phi_joint_matrices"),
        size,
        usage: binding | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
