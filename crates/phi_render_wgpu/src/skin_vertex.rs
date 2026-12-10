use bytemuck::{Pod, Zeroable};
use phi_scene::Mesh;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct SkinVertex {
    joints: [u16; 4],
    weights: [f32; 4],
}

impl SkinVertex {
    pub(crate) fn from_mesh(mesh: &Mesh) -> Option<Vec<Self>> {
        let joints = mesh.joints.as_ref()?;
        let weights = mesh.weights.as_ref()?;
        if joints.len() != mesh.positions.len()
            || weights.len() != mesh.positions.len()
            || mesh.normals.len() != mesh.positions.len()
        {
            return None;
        }
        Some(
            joints
                .iter()
                .zip(weights)
                .map(|(&joints, &weights)| Self { joints, weights })
                .collect(),
        )
    }

    pub(crate) fn max_joint_index(vertices: &[Self]) -> Option<u16> {
        vertices.iter().flat_map(|vertex| vertex.joints).max()
    }

    pub(crate) const fn layout() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
            wgpu::vertex_attr_array![14 => Uint16x4, 15 => Float32x4];
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        }
    }
}
