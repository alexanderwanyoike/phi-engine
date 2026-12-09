use phi_core::{Mat4, Vec3};
use phi_scene::{AlphaMode, Material3D, MeshSource3D};

use crate::{primitive_bounds, RenderAssets};

/// A visible mesh of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshInstanceDesc {
    pub mesh: MeshSource3D,
    /// From the space of the mesh to the world.
    pub transform: Mat4,
    pub material: Material3D,
    pub not_shadow_caster: bool,
    pub not_shadow_receiver: bool,
}

impl MeshInstanceDesc {
    /// Only opaque material coverage can cast a shadow.
    pub fn casts_shadow(&self) -> bool {
        !self.not_shadow_caster
            && self.material.alpha_mode != AlphaMode::Blend
            && !self.material.is_masked_out()
    }

    /// Local bounds of a mesh that is ready to draw.
    pub fn bounds(&self, assets: &RenderAssets) -> Option<(Vec3, Vec3)> {
        match self.mesh {
            MeshSource3D::Shape(shape) => Some(primitive_bounds(shape)),
            MeshSource3D::Asset(handle) => assets.meshes.get(handle).map(|mesh| mesh.bounds),
        }
    }
}
