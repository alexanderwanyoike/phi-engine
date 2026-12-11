use phi_render::SkinningError;
use phi_scene::Mesh;
use wgpu::util::DeviceExt;

use crate::skin_vertex::SkinVertex;

pub(crate) struct GpuSkinBuffer {
    pub(crate) buffer: wgpu::Buffer,
    max_joint_index: u16,
}

impl GpuSkinBuffer {
    pub(crate) fn upload(device: &wgpu::Device, mesh: &Mesh) -> Option<Self> {
        let vertices = SkinVertex::from_mesh(mesh)?;
        let max_joint_index = SkinVertex::max_joint_index(&vertices)?;
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_skin_vb"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Some(Self {
            buffer,
            max_joint_index,
        })
    }

    pub(crate) fn validate_range(&self, count: usize) -> Result<(), SkinningError> {
        if usize::from(self.max_joint_index) >= count {
            return Err(SkinningError::InvalidJointIndex {
                index: self.max_joint_index,
                count,
            });
        }
        Ok(())
    }
}
