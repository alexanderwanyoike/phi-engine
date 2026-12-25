use phi_core::{Entity, World};
use phi_scene::{physics_dimension, Collider2D, Collider3D, PhysicsDimension};

use super::dim;
use super::joined_dimension::entity_path;

/// A mix of 2D and 3D on an entity with a collider of this physics world. The loader and the
/// commands refuse it, and physics passes over the entity. Rust code or a tool can make it in a
/// running game.
pub(crate) enum RefusedMix {
    BothColliders,
    OtherTransform,
}

impl RefusedMix {
    pub(crate) fn of(world: &World, entity: Entity) -> Option<Self> {
        if physics_dimension(world, entity).is_some() {
            return None;
        }
        let both = world.get_component::<Collider2D>(entity).is_some()
            && world.get_component::<Collider3D>(entity).is_some();
        match (dim::DIMENSION, both) {
            // Only the 3D world tells of both colliders, so a game with both worlds warns once.
            (PhysicsDimension::Two, true) => None,
            (PhysicsDimension::Three, true) => Some(Self::BothColliders),
            (_, false) => Some(Self::OtherTransform),
        }
    }

    pub(crate) fn warning(&self, world: &World, entity: Entity) -> String {
        let reason = match (self, dim::DIMENSION) {
            (Self::BothColliders, _) => {
                "it has both a 2D collider and a 3D collider. Remove one of them"
            }
            (Self::OtherTransform, PhysicsDimension::Two) => {
                "its 2D collider has a 3D transform and no 2D transform. Give it a transform2d, \
                 or change its collider2d to a collider3d"
            }
            (Self::OtherTransform, PhysicsDimension::Three) => {
                "its 3D collider has a 2D transform and no 3D transform. Give it a transform3d, \
                 or change its collider3d to a collider2d"
            }
        };
        format!(
            "Physics passes over \"{}\" (entity {}), because {reason}",
            entity_path(world, entity),
            entity.to_u64()
        )
    }
}
