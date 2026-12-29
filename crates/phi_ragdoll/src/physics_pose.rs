use std::collections::HashSet;

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{world_transform_3d, ClipPose, RigPart};

/// The world pose that the last physics step gave a part of a rig with limp parts, also a
/// kinematic one. A blend back to the clip starts there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PhysicsPose(pub Transform3D);

/// Keeps the pose of each part of a rig that has a part that is dynamic in Rapier. It reads Rapier
/// and not `Transform3D`, because a script can move the character after the step, and a part that
/// a stop in `onTriggerEnter` made kinematic is still dynamic in Rapier until the next sync. The
/// kinematic parts of such a rig keep their pose too, because a limp part below one blends in its
/// space.
pub(crate) fn keep_physics_poses(world: &mut World) {
    let stale: Vec<Entity> = world
        .query::<PhysicsPose>()
        .into_iter()
        .map(|(part, _)| part)
        .collect();
    for part in stale {
        world.remove_component::<PhysicsPose>(part);
    }
    let Some(physics) = world.get_resource::<PhysicsWorld3D>() else {
        return;
    };
    let limp_rigs: HashSet<Entity> = world
        .query::<ClipPose>()
        .into_iter()
        .filter(|&(part, _)| physics.body(part).is_some_and(|body| body.is_dynamic()))
        .filter_map(|(part, _)| world.get_component::<RigPart>(part).map(|part| part.model))
        .collect();
    if limp_rigs.is_empty() {
        return;
    }
    let poses: Vec<_> = world
        .query::<RigPart>()
        .into_iter()
        .filter(|(_, part)| limp_rigs.contains(&part.model))
        .filter_map(|(part, _)| {
            let body = physics.body(part)?;
            let (position, rotation) = (body.translation(), body.rotation());
            let (scale, _, _) = world_transform_3d(world, part)?
                .0
                .to_scale_rotation_translation();
            let pose = Transform3D {
                position: Vec3::new(position.x, position.y, position.z),
                rotation: Quat::from_xyzw(rotation.x, rotation.y, rotation.z, rotation.w),
                scale,
            };
            Some((part, PhysicsPose(pose)))
        })
        .collect();
    for (part, pose) in poses {
        world.insert_component(part, pose);
    }
}
