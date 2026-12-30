//! The overlap of two colliders in a pose that the physics world does not have, such as the rest
//! pose of a rig.

use phi_core::Transform3D;
use phi_scene::Collider3D;

use super::compound_colliders::collider_pose;
use super::dim::rapier::dynamics::IntegrationParameters;
use super::dim::rapier::parry::query;
use super::dim::{chain_transform, shape};

/// Whether two colliders overlap, touch or are nearer than the prediction distance of Rapier. Each
/// collider comes with the local transforms of its entity, root first. The shapes and the poses
/// come from the functions of the physics world, so a scaled or a mirrored shape is the same.
pub fn colliders_overlap(
    first: (&Collider3D, &[Transform3D]),
    second: (&Collider3D, &[Transform3D]),
) -> bool {
    // Rapier makes contacts for shapes nearer than this distance, so these act from the first step
    // when the parts move toward each other.
    let near = IntegrationParameters::default().prediction_distance();
    let placed = |(data, chain): (&Collider3D, &[Transform3D])| {
        let transform = chain_transform(chain.iter().copied());
        Some((
            shape(&data.shape, transform.scale)?,
            collider_pose(transform, data),
        ))
    };
    let (Some((first, first_pose)), Some((second, second_pose))) = (placed(first), placed(second))
    else {
        return false;
    };
    query::distance(&first_pose, first.as_ref(), &second_pose, second.as_ref())
        .is_ok_and(|found| found.distance <= near)
}
