use crate::{MeshInstanceDesc, PointLightDesc};

/// The 3D pass sends this many point lights of a frame to the GPU, so that an 8-bit index
/// can name each one.
pub const MAX_FRAME_POINT_LIGHTS: usize = 256;

/// A mesh gets this many point lights at most.
pub const MAX_MESH_POINT_LIGHTS: usize = 16;

/// The point lights that reach one mesh, as indices into the point lights of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LightList {
    len: u8,
    indices: [u8; MAX_MESH_POINT_LIGHTS],
}

impl LightList {
    /// The light list of each mesh, in the order of the meshes.
    pub fn for_each_mesh(meshes: &[MeshInstanceDesc], lights: &[PointLightDesc]) -> Vec<Self> {
        let _ = (meshes, lights);
        todo!()
    }

    /// The indices of the lights, in the order of the frame.
    pub fn indices(&self) -> &[u8] {
        todo!()
    }
}
