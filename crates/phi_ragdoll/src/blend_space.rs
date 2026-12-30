use phi_core::{Entity, Mat4, Transform3D, World};
use phi_scene::{ancestors, world_transform_3d, RigPart};

use crate::physics_pose::PhysicsPose;

/// The space of the blend of a part: the part above it, or the parent bone if it has none.
pub(crate) struct BlendSpace {
    pub above: Option<Entity>,
    /// The pose of the parent bone of the part in that space, from the bones between them.
    pub chain: Mat4,
}

impl BlendSpace {
    pub fn of(world: &World, part: Entity) -> Self {
        let model = world.get_component::<RigPart>(part).map(|part| part.model);
        let mut between = Vec::new();
        for bone in ancestors(world, part) {
            if Some(bone) == model {
                break;
            }
            if world
                .get_component::<RigPart>(bone)
                .is_some_and(|part| Some(part.model) == model)
            {
                let chain = between.iter().rev().fold(Mat4::IDENTITY, |chain, &bone| {
                    let local = world
                        .get_component::<Transform3D>(bone)
                        .copied()
                        .unwrap_or_default();
                    chain * local.matrix()
                });
                return Self {
                    above: Some(bone),
                    chain,
                };
            }
            between.push(bone);
        }
        Self {
            above: None,
            chain: Mat4::IDENTITY,
        }
    }

    /// The pose of the last physics step in this space, and in the world.
    pub fn kept_from_physics(&self, world: &World, part: Entity) -> Option<(Mat4, Transform3D)> {
        let PhysicsPose(pose) = *world.get_component::<PhysicsPose>(part)?;
        let space = match self.above {
            Some(above) => world
                .get_component::<PhysicsPose>(above)
                .map(|PhysicsPose(pose)| pose.matrix())
                .or_else(|| world_matrix(world, above))?,
            None => match ancestors(world, part).next() {
                Some(parent) => world_matrix(world, parent)?,
                None => Mat4::IDENTITY,
            },
        };
        Some((space.inverse() * pose.matrix(), pose))
    }
}

fn world_matrix(world: &World, entity: Entity) -> Option<Mat4> {
    world_transform_3d(world, entity).map(|global| Mat4::from(global.0))
}
