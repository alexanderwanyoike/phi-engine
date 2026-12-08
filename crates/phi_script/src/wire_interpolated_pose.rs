use std::collections::HashMap;

use phi_core::{Entity, World};
use phi_scene::{has_interpolated_body_3d, InterpolatedPose3D};
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct WireInterpolatedPose3D {
    pub id: i64,
    pub previous_position: [f32; 3],
    pub current_position: [f32; 3],
}

pub(crate) fn read_interpolated_poses(
    world: &World,
    ids: &HashMap<Entity, i64>,
) -> Vec<WireInterpolatedPose3D> {
    let mut poses: Vec<_> = world
        .query::<InterpolatedPose3D>()
        .into_iter()
        .filter_map(|(entity, pose)| {
            if !has_interpolated_body_3d(world, entity) {
                return None;
            }
            Some(WireInterpolatedPose3D {
                id: *ids.get(&entity)?,
                previous_position: pose.previous_position.to_array(),
                current_position: pose.current_position.to_array(),
            })
        })
        .collect();
    poses.sort_unstable_by_key(|pose| pose.id);
    poses
}
