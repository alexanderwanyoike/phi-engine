use phi_core::{Entity, Transform2D, Transform3D, World};

use super::dimension::has_body;
use super::{physics_dimension, Joint, JointFile, JointPose, JointRest, PhysicsDimension};
use crate::ancestors;
use crate::world_transform::{pose_below_2d, pose_below_3d};

/// The `joint` field of a live entity. It has the rest pose only if the entity is not in it.
pub(crate) fn live_joint_file(world: &World, entity: Entity) -> Option<JointFile> {
    let joint = world.get_component::<Joint>(entity)?;
    let dimension = physics_dimension(world, entity).unwrap_or(PhysicsDimension::Three);
    Some(joint.to_file(dimension, moved_from_rest(world, entity)))
}

/// The rest pose, if the entity still joins the same body and is not in this pose.
fn moved_from_rest(world: &World, entity: Entity) -> Option<JointPose> {
    let rest = world.get_component::<JointRest>(entity)?;
    let (body, pose) = joined_pose(world, entity)?;
    (rest.body == Some(body) && rest.pose.dimension() == pose.dimension() && rest.pose != pose)
        .then_some(rest.pose)
}

/// Completes the rest pose of each new joint. A joint without a pose from its file rests in its
/// pose now. A bone mount gets its parent last, so call this when the new tree is complete.
pub(crate) fn set_joint_rests(world: &mut World, entities: &[Entity]) {
    for &entity in entities {
        if world.get_component::<Joint>(entity).is_none() {
            continue;
        }
        let from_file = world.get_component::<JointRest>(entity).copied();
        if let Some((body, pose)) = joined_pose(world, entity) {
            let rest = JointRest {
                pose: from_file.map_or(pose, |rest| rest.pose),
                body: Some(body),
            };
            world.insert_component(entity, rest);
        }
    }
}

/// The other body of the joint, and the pose of the entity in its space now.
fn joined_pose(world: &World, entity: Entity) -> Option<(Entity, JointPose)> {
    let dimension = physics_dimension(world, entity)?;
    let body = joined_body(world, entity, dimension)?;
    let pose = match dimension {
        PhysicsDimension::Two => {
            let (position, rotation) = pose_below_2d(world, entity, body)?;
            JointPose::In2D { position, rotation }
        }
        PhysicsDimension::Three => {
            let (position, rotation) = pose_below_3d(world, entity, body)?;
            JointPose::In3D { position, rotation }
        }
    };
    Some((body, pose))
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
