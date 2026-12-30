use phi_core::{Entity, Transform2D, Transform3D, World};

use super::dimension::has_body;
use super::{physics_dimension, Joint, JointFile, JointPose, JointRest, PhysicsDimension};
use crate::ancestors;
use crate::world_transform::{pose_below_2d, pose_below_3d};

/// The `joint` field of a live entity. It has the rest pose only if the entity is not in it.
pub(crate) fn live_joint_file(world: &World, entity: Entity) -> Option<JointFile> {
    let rest = moved_from_rest(world, entity);
    joint_fields(world, entity).map(|joint| JointFile { rest, ..joint })
}

/// The `joint` field of a live entity without its rest pose, for a tool that changes the fields.
pub fn joint_fields(world: &World, entity: Entity) -> Option<JointFile> {
    let joint = world.get_component::<Joint>(entity)?;
    // Without a body, only the transforms tell the dimension.
    let dimension = physics_dimension(world, entity).unwrap_or_else(|| {
        let has_2d = world.get_component::<Transform2D>(entity).is_some();
        let has_3d = world.get_component::<Transform3D>(entity).is_some();
        if has_2d && !has_3d {
            PhysicsDimension::Two
        } else {
            PhysicsDimension::Three
        }
    });
    Some(joint.to_file(dimension))
}

/// `file` can be a file that nobody checked. A wrong value is a change.
pub(crate) fn changes_joint(world: &World, entity: Entity, file: &JointFile) -> bool {
    let present = world.get_component::<Joint>(entity);
    let Some((joint, dimension)) = present.zip(physics_dimension(world, entity)) else {
        return true;
    };
    if file.check(dimension).is_err() || file.to_joint() != *joint {
        return true;
    }
    let rest = world
        .get_component::<JointRest>(entity)
        .map(|rest| rest.pose);
    file.rest
        .is_some_and(|pose| Some(pose.normalized()) != rest)
}

/// Gives a live entity the joint of a checked `file`. A new joint rests in the pose of this moment,
/// and a changed joint keeps its rest pose, if the file gives no other.
pub(crate) fn insert_joint(world: &mut World, entity: Entity, file: &JointFile) {
    let is_new = world.get_component::<Joint>(entity).is_none();
    world.insert_component(entity, file.to_joint());
    if let Some(pose) = file.rest {
        let pose = pose.normalized();
        world.insert_component(entity, JointRest { pose, body: None });
    } else if is_new {
        world.remove_component::<JointRest>(entity);
    }
    set_joint_rests(world, &[entity]);
}

/// The rest pose, if the entity still joins the same body and is not in this pose.
fn moved_from_rest(world: &World, entity: Entity) -> Option<JointPose> {
    let rest = world.get_component::<JointRest>(entity)?;
    let pose = joint_pose_now(world, entity)?;
    (rest.body == joined_body(world, entity)
        && rest.pose.dimension() == pose.dimension()
        && rest.pose != pose)
        .then_some(rest.pose)
}

/// Keeps the rest pose of each joint in the space of its other body. A joint that got another body,
/// and a joint from Rust code with no `JointRest`, rests in its pose now.
pub fn update_joint_rests(world: &mut World) {
    let joints = world.query::<Joint>().into_iter();
    let joints: Vec<_> = joints.map(|(entity, _)| entity).collect();
    set_joint_rests(world, &joints);
}

/// Sets the rest poses of a new tree. A bone mount gets its parent last, so call this when the tree
/// is complete.
pub(crate) fn set_joint_rests(world: &mut World, entities: &[Entity]) {
    for &entity in entities {
        if let Some(rest) = new_joint_rest(world, entity) {
            world.insert_component(entity, rest);
        }
    }
}

/// `None` if the rest pose is still correct or if there is no other body.
fn new_joint_rest(world: &World, entity: Entity) -> Option<JointRest> {
    world.get_component::<Joint>(entity)?;
    let old = world.get_component::<JointRest>(entity);
    let body = Some(joined_body(world, entity)?);
    let pose = match old {
        Some(rest) if rest.body == body => return None,
        // A rest pose from a file has no body until now.
        Some(JointRest { pose, body: None }) => *pose,
        _ => joint_pose_now(world, entity)?,
    };
    Some(JointRest { pose, body })
}

/// The pose of a joined entity in the space of its other body, from the transforms.
pub fn joint_pose_now(world: &World, entity: Entity) -> Option<JointPose> {
    let dimension = physics_dimension(world, entity)?;
    let body = joined_body(world, entity)?;
    Some(match dimension {
        PhysicsDimension::Two => {
            let (position, rotation) = pose_below_2d(world, entity, body)?;
            JointPose::In2D { position, rotation }
        }
        PhysicsDimension::Three => {
            let (position, rotation) = pose_below_3d(world, entity, body)?;
            JointPose::In3D { position, rotation }
        }
    })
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
