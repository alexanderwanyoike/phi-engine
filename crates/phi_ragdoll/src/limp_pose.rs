use phi_core::{Transform3D, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{world_transform_3d, ClipPose};

/// The world pose that the last physics step gave a limp part. A blend back to the clip starts
/// there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LimpPose(pub Transform3D);

/// Keeps the pose of each part that is dynamic in Rapier. It reads Rapier and not `Transform3D`,
/// because a script can move the character after the step, and a part that a stop in
/// `onTriggerEnter` made kinematic is still dynamic in Rapier until the next sync.
pub(crate) fn keep_limp_poses(world: &mut World) {
    let Some(physics) = world.get_resource::<PhysicsWorld3D>() else {
        return;
    };
    let poses: Vec<_> = world
        .query::<ClipPose>()
        .into_iter()
        .filter_map(|(part, _)| {
            let body = physics.body(part).filter(|body| body.is_dynamic())?;
            let (position, rotation) = (body.translation(), body.rotation());
            let (scale, _, _) = world_transform_3d(world, part)?
                .0
                .to_scale_rotation_translation();
            let pose = Transform3D {
                position: phi_core::Vec3::new(position.x, position.y, position.z),
                rotation: phi_core::Quat::from_xyzw(rotation.x, rotation.y, rotation.z, rotation.w),
                scale,
            };
            Some((part, LimpPose(pose)))
        })
        .collect();
    for (part, pose) in poses {
        world.insert_component(part, pose);
    }
}
