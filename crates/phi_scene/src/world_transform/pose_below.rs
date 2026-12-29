use phi_core::{Entity, Quat, Transform2D, Transform3D, Vec2, Vec3, World};

use super::local_transform::LocalTransform;
use super::{mirrored_angle, mirrored_rotation, GlobalTransform2D, GlobalTransform3D};
use crate::hierarchy::ancestors;

/// The position and the rotation of `entity` in the space of `ancestor`. The rotation comes from
/// the rotations of the chain, as in the physics. The matrix has a shear below a scaled entity.
/// `None` if an entity between the two has no transform.
pub(crate) fn pose_below_3d(
    world: &World,
    entity: Entity,
    ancestor: Entity,
) -> Option<(Vec3, Quat)> {
    let local = world.get_component::<Transform3D>(entity)?;
    pose_below_3d_from(world, local, entity, Some(ancestor))
}

/// The pose of `entity` in the space of `ancestor`, or in the world, if its local transform were
/// `local`.
pub(crate) fn pose_below_3d_from(
    world: &World,
    local: &Transform3D,
    entity: Entity,
    ancestor: Option<Entity>,
) -> Option<(Vec3, Quat)> {
    pose_below_3d_with(world, local, entity, ancestor, |above| {
        world.get_component::<Transform3D>(above).copied()
    })
}

/// The pose of `entity` in the space of `ancestor`, with `transform` as the local transform of
/// each entity above it.
pub(crate) fn pose_below_3d_with(
    world: &World,
    local: &Transform3D,
    entity: Entity,
    ancestor: Option<Entity>,
    mut transform: impl FnMut(Entity) -> Option<Transform3D>,
) -> Option<(Vec3, Quat)> {
    ancestors(world, entity)
        .take_while(|&above| Some(above) != ancestor)
        .try_fold(
            (local.position, local.rotation),
            |(position, rotation), above| {
                let above = transform(above)?;
                Some((
                    GlobalTransform3D::from(above).0.transform_point3(position),
                    above.rotation * mirrored_rotation(above.scale_signs(), rotation),
                ))
            },
        )
}

/// The 2D form of `pose_below_3d`. The angle does not wrap.
pub(crate) fn pose_below_2d(
    world: &World,
    entity: Entity,
    ancestor: Entity,
) -> Option<(Vec2, f32)> {
    let local = world.get_component::<Transform2D>(entity)?;
    ancestors(world, entity)
        .take_while(|&above| above != ancestor)
        .try_fold(
            (local.position, local.rotation),
            |(position, rotation), above| {
                let above = *world.get_component::<Transform2D>(above)?;
                Some((
                    GlobalTransform2D::from(above)
                        .affine
                        .transform_point2(position),
                    above.rotation + mirrored_angle(above.scale_signs(), rotation),
                ))
            },
        )
}
