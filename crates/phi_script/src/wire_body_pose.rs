use std::collections::HashMap;

use phi_core::{Entity, Transform3D, World};
use phi_scene::{Body, BodyKind, BodyPoses3D};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct WireBodyPose3D {
    pub id: i64,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub linear_velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
}

pub(crate) fn read_body_poses(world: &World, ids: &HashMap<Entity, i64>) -> Vec<WireBodyPose3D> {
    let Some(poses) = world.get_resource::<BodyPoses3D>() else {
        return Vec::new();
    };
    poses
        .0
        .iter()
        .filter_map(|pose| {
            let id = *ids.get(&pose.entity)?;
            let body = world.get_component::<Body>(pose.entity)?;
            let transform = world.get_component::<Transform3D>(pose.entity)?;
            if body.kind != BodyKind::Dynamic
                || transform.position != pose.position
                || transform.rotation != pose.rotation
            {
                return None;
            }
            Some(WireBodyPose3D {
                id,
                position: pose.position.to_array(),
                rotation: pose.rotation.to_array(),
                linear_velocity: pose.linear_velocity.to_array(),
                angular_velocity: pose.angular_velocity.to_array(),
            })
        })
        .collect()
}
