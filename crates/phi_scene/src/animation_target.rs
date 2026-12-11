use phi_core::{Entity, Transform3D};

use crate::BonePathId;

/// A model node driven by its model root's animator, as in Bevy 0.20.0 AnimatedBy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationTarget {
    pub animator: Entity,
    pub path: BonePathId,
    pub rest: Transform3D,
}
