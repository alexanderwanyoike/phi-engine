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

/// Keeps the rest pose of each joint in the space of its other body. A joint that got another body,
/// and a joint from Rust code with no `JointRest`, rests in its pose now. A bone mount gets its
/// parent last, so call this when a new tree is complete.
pub fn update_joint_rests(world: &mut World) {
    let changed: Vec<_> = world
        .query::<Joint>()
        .into_iter()
        .filter_map(|(entity, _)| {
            let old = world.get_component::<JointRest>(entity);
            let body = joined_body(world, entity)?;
            if old.is_some_and(|rest| rest.body == Some(body)) {
                return None;
            }
            // A rest pose from a file has no body until now.
            let pose = match old {
                Some(JointRest { pose, body: None }) => *pose,
                _ => joined_pose(world, entity)?.1,
            };
            let body = Some(body);
            Some((entity, JointRest { pose, body }))
        })
        .collect();
    for (entity, rest) in changed {
        world.insert_component(entity, rest);
    }
}

/// The other body of the joint, and the pose of the entity in its space now.
fn joined_pose(world: &World, entity: Entity) -> Option<(Entity, JointPose)> {
    let dimension = physics_dimension(world, entity)?;
    let body = joined_body(world, entity)?;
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

/// The body that a joint on `entity` joins: the nearest body above in the chain of transforms, if
/// it is in the same physics world.
pub fn joined_body(world: &World, entity: Entity) -> Option<Entity> {
    let dimension = physics_dimension(world, entity)?;
    ancestors(world, entity)
        .take_while(|&above| match dimension {
            PhysicsDimension::Two => world.get_component::<Transform2D>(above).is_some(),
            PhysicsDimension::Three => world.get_component::<Transform3D>(above).is_some(),
        })
        .find(|&above| has_body(world, above))
        .filter(|&above| physics_dimension(world, above) == Some(dimension))
}
