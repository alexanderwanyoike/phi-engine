use glam::Mat4;

use crate::BonePathId;

// Bevy 0.20's joint limit fits one WebGL2 uniform block (MIT or Apache-2.0).
pub const MAX_JOINTS: usize = 256;

/// Inverse bind matrices and joint indices into the nodes of a model scene.
#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    pub inverse_binds: Vec<Mat4>,
    pub joints: Vec<usize>,
    pub joint_paths: Vec<BonePathId>,
}
