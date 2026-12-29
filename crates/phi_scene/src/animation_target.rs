use phi_core::{Entity, Transform3D, World};

use crate::BonePathId;

/// A model node driven by its model root's animator, as in Bevy 0.20.0 AnimatedBy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationTarget {
    pub animator: Entity,
    pub path: BonePathId,
    pub rest: Transform3D,
}

/// The local transform of `entity` in the rest pose of its model: the transform of the model file
/// for a node of an animated model, because a clip moves it, or else the local transform.
pub fn rest_transform(world: &World, entity: Entity) -> Option<Transform3D> {
    world
        .get_component::<AnimationTarget>(entity)
        .map(|target| target.rest)
        .or_else(|| world.get_component::<Transform3D>(entity).copied())
}
