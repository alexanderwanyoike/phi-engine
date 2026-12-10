use glam::Mat4;

use crate::BonePathId;

// Bevy 0.20's joint limit fits one WebGL2 uniform block (MIT or Apache-2.0).
pub const MAX_JOINTS: usize = 256;

/// Inverse bind matrices and joint indices into the nodes of a model scene.
#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    pub inverse_binds: Vec<Mat4>,
    pub joints: Vec<usize>,
    pub(crate) joint_paths: Vec<BonePathId>,
    pub(crate) joint_paths_are_unique: bool,
}

impl Skin {
    pub(crate) fn same_binding(&self, current: &Skin) -> bool {
        self.joint_paths == current.joint_paths
            && ((self.joint_paths_are_unique && current.joint_paths_are_unique)
                || self.joints == current.joints)
    }
}
