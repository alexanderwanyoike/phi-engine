use glam::Mat3;
use phi_core::{Entity, Quat};

/// The rest of a free bone of a piece, calculated one time from the rest pose of the model.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FreeBoneRest {
    /// The place of the bone in the bones of its piece.
    pub index: usize,
    pub parent: Entity,
    /// The frame of the rest positions in the space of the parent in its rest pose. `None` if
    /// the rest grid gives no frame, and then the bone keeps its rotation.
    pub frame: Option<Mat3>,
    /// The local rotation of the bone in the rest pose.
    pub rotation: Quat,
}
