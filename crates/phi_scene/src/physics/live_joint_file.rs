use phi_core::{Entity, Transform2D, Transform3D, World};

use super::dimension::has_body;
use super::{physics_dimension, Joint, JointFile, JointRest, PhysicsDimension};
use crate::ancestors;
use crate::world_transform::{transform_below_2d, transform_below_3d};

/// The `joint` field of a live entity. It has the rest pose only if the entity is not in it.
pub(crate) fn live_joint_file(world: &World, entity: Entity) -> Option<JointFile> {
    let joint = world.get_component::<Joint>(entity)?;
    let dimension = physics_dimension(world, entity).unwrap_or(PhysicsDimension::Three);
    let rest = world
        .get_component::<JointRest>(entity)
        .copied()
        .filter(|&rest| joint_pose(world, entity) != Some(rest));
    Some(joint.to_file(dimension, rest))
}

/// Makes the pose of each new joint its rest pose, if its file gave none. A bone mount gets its
/// parent last, so call this when the new tree is complete.
pub(crate) fn set_joint_rests(world: &mut World, entities: &[Entity]) {
    for &entity in entities {
        let is_new = world.get_component::<Joint>(entity).is_some()
            && world.get_component::<JointRest>(entity).is_none();
        if let Some(pose) = is_new.then(|| joint_pose(world, entity)).flatten() {
            world.insert_component(entity, pose);
        }
    }
}

/// The pose of the entity below the other body of its joint now.
fn joint_pose(world: &World, entity: Entity) -> Option<JointRest> {
    let dimension = physics_dimension(world, entity)?;
    let body = joined_body(world, entity, dimension)?;
    Some(match dimension {
        PhysicsDimension::Two => {
            let Transform2D {
                position, rotation, ..
            } = transform_below_2d(world, entity, body)?;
            JointRest::In2D { position, rotation }
        }
        PhysicsDimension::Three => {
            let Transform3D {
                position, rotation, ..
            } = transform_below_3d(world, entity, body)?;
            JointRest::In3D { position, rotation }
        }
    })
}

/// The nearest body above in the chain of transforms, if it is in the same physics world.
fn joined_body(world: &World, entity: Entity, dimension: PhysicsDimension) -> Option<Entity> {
    ancestors(world, entity)
        .take_while(|&above| match dimension {
            PhysicsDimension::Two => world.get_component::<Transform2D>(above).is_some(),
            PhysicsDimension::Three => world.get_component::<Transform3D>(above).is_some(),
        })
        .find(|&above| has_body(world, above))
        .filter(|&above| physics_dimension(world, above) == Some(dimension))
}
