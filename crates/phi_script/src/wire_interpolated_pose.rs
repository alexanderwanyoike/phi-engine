use phi_core::{Entity, EntityHashMap, Transform2D, Transform3D, World};
use phi_scene::{
    has_root_body_2d, has_root_body_3d, Body, CharacterBody, InterpolatedPose2D,
    InterpolatedPose3D, PhysicsInterpolationEnabled,
};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct WireInterpolatedPose2D {
    pub id: i64,
    pub previous_position: [f32; 2],
    pub current_position: [f32; 2],
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct WireInterpolatedPose3D {
    pub id: i64,
    pub previous_position: [f32; 3],
    pub current_position: [f32; 3],
}

/// The poses of the root bodies of each dimension, in the order of their IDs.
#[derive(Default)]
pub(crate) struct WireInterpolatedPoses {
    pub(crate) two: Vec<WireInterpolatedPose2D>,
    pub(crate) three: Vec<WireInterpolatedPose3D>,
}

pub(crate) fn read_interpolated_poses(
    world: &World,
    ids: &EntityHashMap<i64>,
) -> WireInterpolatedPoses {
    let enabled = world
        .get_resource::<PhysicsInterpolationEnabled>()
        .copied()
        .unwrap_or_default()
        .0;
    let bodies = world.query::<Body>().into_iter().map(|(entity, _)| entity);
    let characters = world
        .query::<CharacterBody>()
        .into_iter()
        .map(|(entity, _)| entity);
    let mut candidates: Vec<(i64, Entity)> = bodies
        .chain(characters)
        .filter_map(|entity| Some((*ids.get(&entity)?, entity)))
        .collect();
    candidates.sort_unstable_by_key(|(id, _)| *id);
    candidates.dedup_by_key(|(id, _)| *id);

    let mut poses = WireInterpolatedPoses::default();
    for (id, entity) in candidates {
        if has_root_body_3d(world, entity) {
            let pose = world
                .get_component::<InterpolatedPose3D>(entity)
                .filter(|_| enabled)
                .copied()
                .unwrap_or_else(|| {
                    let transform = world.get_component::<Transform3D>(entity).copied();
                    InterpolatedPose3D::new(transform.unwrap_or_default())
                });
            poses.three.push(WireInterpolatedPose3D {
                id,
                previous_position: pose.previous_position.to_array(),
                current_position: pose.current_position.to_array(),
            });
        } else if has_root_body_2d(world, entity) {
            let pose = world
                .get_component::<InterpolatedPose2D>(entity)
                .filter(|_| enabled)
                .copied()
                .unwrap_or_else(|| {
                    let transform = world.get_component::<Transform2D>(entity).copied();
                    InterpolatedPose2D::new(transform.unwrap_or_default())
                });
            poses.two.push(WireInterpolatedPose2D {
                id,
                previous_position: pose.previous_position.to_array(),
                current_position: pose.current_position.to_array(),
            });
        }
    }
    poses
}
