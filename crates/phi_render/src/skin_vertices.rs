use phi_core::{Mat4, Vec3};
use phi_scene::Mesh;

use crate::SkinningError;

/// The positions and normals of a posed mesh in world coordinates.
#[derive(Debug)]
pub struct SkinnedVertices {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
}

/// Applies the four joint weights of each vertex, in the same way as Bevy 0.20.0
/// skin_model and skin_normals (MIT or Apache-2.0).
///
/// The weights must be finite and normalized, as supplied by the glTF loader.
///
/// # Errors
/// Returns an error if the skin attributes are absent or have different lengths,
/// or if a joint index is outside the supplied matrix slice.
pub fn skin_vertices(mesh: &Mesh, joints: &[Mat4]) -> Result<SkinnedVertices, SkinningError> {
    let indices = mesh
        .joints
        .as_ref()
        .ok_or(SkinningError::InvalidAttributes)?;
    let weights = mesh
        .weights
        .as_ref()
        .ok_or(SkinningError::InvalidAttributes)?;
    let count = mesh.positions.len();
    if mesh.normals.len() != count || indices.len() != count || weights.len() != count {
        return Err(SkinningError::InvalidAttributes);
    }
    let mut positions = Vec::with_capacity(count);
    let mut normals = Vec::with_capacity(count);
    for (((&position, &normal), &indices), &weights) in mesh
        .positions
        .iter()
        .zip(&mesh.normals)
        .zip(indices)
        .zip(weights)
    {
        let mut blended = Mat4::ZERO;
        for (index, weight) in indices.into_iter().zip(weights) {
            let joint = joints
                .get(usize::from(index))
                .ok_or(SkinningError::InvalidJointIndex {
                    index,
                    count: joints.len(),
                })?;
            blended += *joint * weight;
        }
        positions.push((blended * Vec3::from_array(position).extend(1.0)).truncate());
        let axes = glam::Mat3::from_mat4(blended);
        let determinant = axes.determinant();
        // A collapsed pose has no well-defined surface normal.
        let normal = if determinant == 0.0 || !determinant.is_finite() {
            Vec3::ZERO
        } else {
            (axes.inverse().transpose() * Vec3::from_array(normal)).normalize_or_zero()
        };
        normals.push(normal);
    }
    Ok(SkinnedVertices { positions, normals })
}
