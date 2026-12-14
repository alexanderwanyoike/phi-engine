use phi_core::{Entity, Mat4, Vec3};
use phi_scene::{AlphaMode, Material3D, MeshSource3D};

use crate::{primitive_bounds, RenderAssets, SkinDesc};

/// A visible mesh of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshInstanceDesc {
    /// The source entity, if the frame came from a world.
    pub entity: Option<Entity>,
    pub mesh: MeshSource3D,
    /// From the space of the mesh to the world.
    pub transform: Mat4,
    pub material: Material3D,
    pub not_shadow_caster: bool,
    pub not_shadow_receiver: bool,
    pub skin: Option<SkinDesc>,
    /// The bit of the mesh entity's view layer.
    pub layer_bit: u32,
}

impl MeshInstanceDesc {
    /// The winding of a rigid mesh or of the whole skinned model.
    pub fn mirrored(&self) -> bool {
        self.skin
            .map_or_else(|| self.transform.determinant() < 0.0, |skin| skin.mirrored)
    }

    /// Only opaque material coverage can cast a shadow.
    pub fn casts_shadow(&self) -> bool {
        !self.not_shadow_caster
            && self.material.alpha_mode != AlphaMode::Blend
            && !self.material.is_masked_out()
    }

    /// Local bounds of a rigid mesh, or world bounds of a skin whose transform is identity.
    pub fn bounds(&self, assets: &RenderAssets) -> Option<(Vec3, Vec3)> {
        if let Some(skin) = self.skin {
            return Some(skin.world_box);
        }
        match self.mesh {
            MeshSource3D::Shape(shape) => Some(primitive_bounds(shape)),
            MeshSource3D::Asset(handle) => assets.meshes.get(handle).map(|mesh| mesh.bounds),
        }
    }
}

/// The axis-aligned box that encloses the transformed box.
pub(crate) fn transform_box((min, max): (Vec3, Vec3), transform: Mat4) -> (Vec3, Vec3) {
    let centre = transform.transform_point3((min + max) * 0.5);
    let axes = glam::Mat3::from_mat4(transform);
    let half = axes.abs() * ((max - min) * 0.5);
    (centre - half, centre + half)
}
