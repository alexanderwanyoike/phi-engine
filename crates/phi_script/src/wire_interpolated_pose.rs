use std::collections::HashMap;

use phi_core::{Entity, Transform3D, World};
use phi_scene::{
    has_root_body_3d, Body, CharacterBody, InterpolatedPose3D, PhysicsInterpolationEnabled,
};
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
    let enabled = world
        .get_resource::<PhysicsInterpolationEnabled>()
        .copied()
        .unwrap_or_default()
        .0;
    let candidates = world
        .query::<Body>()
        .into_iter()
        .map(|(entity, _)| entity)
        .chain(
            world
                .query::<CharacterBody>()
                .into_iter()
                .map(|(entity, _)| entity),
        );
    let mut poses: Vec<_> = candidates
        .filter_map(|entity| {
            if !has_root_body_3d(world, entity) {
                return None;
            }
            let current = || {
                InterpolatedPose3D::new(
                    world
                        .get_component::<Transform3D>(entity)
                        .copied()
                        .unwrap_or_default(),
                )
            };
            let pose = if enabled {
                world
                    .get_component::<InterpolatedPose3D>(entity)
                    .copied()
                    .unwrap_or_else(current)
            } else {
                current()
            };
            Some(WireInterpolatedPose3D {
                id: *ids.get(&entity)?,
                previous_position: pose.previous_position.to_array(),
                current_position: pose.current_position.to_array(),
            })
        })
        .collect();
    poses.sort_unstable_by_key(|pose| pose.id);
    poses.dedup_by_key(|pose| pose.id);
    poses
}
