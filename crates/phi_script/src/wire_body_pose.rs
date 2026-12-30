use std::collections::{HashMap, HashSet};

use phi_core::{Entity, EntityHashMap, Transform2D, Transform3D, World};
use phi_scene::{Body, BodyKind, BodyPoses2D, BodyPoses3D, CharacterBody};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct WireBodyPose2D {
    pub id: i64,
    pub position: [f32; 2],
    pub rotation: f32,
    pub linear_velocity: [f32; 2],
    pub angular_velocity: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct WireBodyPose3D {
    pub id: i64,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub linear_velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
}

/// The poses that the last step of each physics world gave to the entities of the scripts.
#[derive(Debug, Default)]
pub(crate) struct WireBodyPoses {
    pub two: Vec<WireBodyPose2D>,
    pub three: Vec<WireBodyPose3D>,
}

impl WireBodyPoses {
    pub(crate) fn read(world: &World, ids: &EntityHashMap<i64>) -> Self {
        Self {
            two: read_2d(world, ids),
            three: read_3d(world, ids),
        }
    }

    /// The poses that are not the same in `last`.
    pub(crate) fn changed_since(&self, last: &Self) -> Self {
        Self {
            two: changed(&self.two, &last.two, |pose| pose.id),
            three: changed(&self.three, &last.three, |pose| pose.id),
        }
    }

    /// Removes the poses that a failed step sent, so the next step sends them again, also when
    /// they went back.
    pub(crate) fn forget(&mut self, two: &[WireBodyPose2D], three: &[WireBodyPose3D]) {
        let two: HashSet<i64> = two.iter().map(|pose| pose.id).collect();
        let three: HashSet<i64> = three.iter().map(|pose| pose.id).collect();
        self.two.retain(|pose| !two.contains(&pose.id));
        self.three.retain(|pose| !three.contains(&pose.id));
    }
}

fn changed<P: Copy + PartialEq>(current: &[P], last: &[P], id: fn(&P) -> i64) -> Vec<P> {
    let last: HashMap<i64, &P> = last.iter().map(|pose| (id(pose), pose)).collect();
    current
        .iter()
        .filter(|pose| last.get(&id(pose)) != Some(pose))
        .copied()
        .collect()
}

fn read_2d(world: &World, ids: &EntityHashMap<i64>) -> Vec<WireBodyPose2D> {
    let Some(poses) = world.get_resource::<BodyPoses2D>() else {
        return Vec::new();
    };
    poses
        .0
        .iter()
        .filter(|pose| physics_moves(world, pose.entity))
        .filter(|pose| {
            world
                .get_component::<Transform2D>(pose.entity)
                .is_some_and(|transform| {
                    transform.position == pose.position && transform.rotation == pose.rotation
                })
        })
        .filter_map(|pose| {
            Some(WireBodyPose2D {
                id: *ids.get(&pose.entity)?,
                position: pose.position.to_array(),
                rotation: pose.rotation,
                linear_velocity: pose.linear_velocity.to_array(),
                angular_velocity: pose.angular_velocity,
            })
        })
        .collect()
}

fn read_3d(world: &World, ids: &EntityHashMap<i64>) -> Vec<WireBodyPose3D> {
    let Some(poses) = world.get_resource::<BodyPoses3D>() else {
        return Vec::new();
    };
    poses
        .0
        .iter()
        .filter(|pose| physics_moves(world, pose.entity))
        .filter(|pose| {
            world
                .get_component::<Transform3D>(pose.entity)
                .is_some_and(|transform| {
                    transform.position == pose.position && transform.rotation == pose.rotation
                })
        })
        .filter_map(|pose| {
            Some(WireBodyPose3D {
                id: *ids.get(&pose.entity)?,
                position: pose.position.to_array(),
                rotation: pose.rotation.to_array(),
                linear_velocity: pose.linear_velocity.to_array(),
                angular_velocity: pose.angular_velocity.to_array(),
            })
        })
        .collect()
}

/// A tool can change the kind of a body after the physics step.
fn physics_moves(world: &World, entity: Entity) -> bool {
    world
        .get_component::<Body>(entity)
        .is_some_and(|body| body.kind == BodyKind::Dynamic)
        || world.get_component::<CharacterBody>(entity).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(id: i64, y: f32) -> WireBodyPose2D {
        WireBodyPose2D {
            id,
            position: [0.0, y],
            rotation: 0.0,
            linear_velocity: [0.0; 2],
            angular_velocity: 0.0,
        }
    }

    fn poses(two: &[WireBodyPose2D]) -> WireBodyPoses {
        WireBodyPoses {
            two: two.to_vec(),
            ..WireBodyPoses::default()
        }
    }

    #[test]
    fn only_a_new_or_changed_pose_goes_to_the_scripts() {
        let last = poses(&[pose(1, 0.0), pose(2, 0.0)]);
        let current = poses(&[pose(1, 0.0), pose(2, 5.0), pose(3, 0.0)]);
        assert_eq!(
            current.changed_since(&last).two,
            [pose(2, 5.0), pose(3, 0.0)]
        );
    }
}
