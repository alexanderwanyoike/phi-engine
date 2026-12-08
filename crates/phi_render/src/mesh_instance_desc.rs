use phi_core::Mat4;
use phi_scene::{Material3D, MeshShape3D};

/// A visible mesh of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshInstanceDesc {
    pub shape: MeshShape3D,
    /// From the space of the mesh to the world.
    pub transform: Mat4,
    pub material: Material3D,
    pub not_shadow_caster: bool,
    pub not_shadow_receiver: bool,
}
