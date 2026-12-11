use phi_core::{Mat4, Vec3};
use phi_scene::MAX_JOINTS;

use crate::SkinningError;

/// A range of world-space joint matrices and the posed bounds of one mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinDesc {
    pub first_joint: u32,
    pub joint_count: u32,
    pub world_box: (Vec3, Vec3),
    /// True when the transform of the model root reverses winding.
    pub mirrored: bool,
}

impl SkinDesc {
    /// Returns the matrices of this skin from the joint array of the frame.
    ///
    /// # Errors
    /// Returns an error if the joint count is outside the supported limit or the
    /// array does not contain the full range.
    pub fn matrices<'a>(&self, all: &'a [Mat4]) -> Result<&'a [Mat4], SkinningError> {
        let start = self.first_joint as usize;
        let count = self.joint_count as usize;
        if count == 0 || count > MAX_JOINTS {
            return Err(SkinningError::InvalidJointCount {
                count: self.joint_count,
                limit: MAX_JOINTS,
            });
        }
        start
            .checked_add(count)
            .and_then(|end| all.get(start..end))
            .ok_or(SkinningError::InvalidRange {
                first_joint: self.first_joint,
                joint_count: self.joint_count,
            })
    }
}
