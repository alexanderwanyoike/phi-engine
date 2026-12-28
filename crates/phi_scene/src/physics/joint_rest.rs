use phi_core::Entity;

use super::JointPose;

/// The rest pose of a live joint. The pose is in the space of `body`, so it does not count when the
/// joint joins another body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JointRest {
    pub pose: JointPose,
    /// The other body of the joint. The load sets it when the tree of the file is complete.
    pub body: Option<Entity>,
}
