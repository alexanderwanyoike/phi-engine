//! The bones and the bodies of the model `Body` at three moments of each fixed step.

// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

use std::collections::BTreeMap;

use phi_core::{App, Entity, Mat4, Name, Quat, Transform3D, Vec3, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{ancestors, descendants, world_transform_3d, InterpolatedPose3D, RigPart};

use super::ragdoll_app::find_named;

/// A bone at one moment of a fixed step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    pub local: Transform3D,
    pub world: Transform3D,
}

/// All bones of the model at one moment, and the Rapier centre of mass, rotation and velocity of
/// each part.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub bones: BTreeMap<String, Bone>,
    pub centres: BTreeMap<String, Vec3>,
    pub rotations: BTreeMap<String, Quat>,
    pub linear: BTreeMap<String, Vec3>,
    pub angular: BTreeMap<String, Vec3>,
}

/// The snapshots of each fixed step: after the script, after the clips and after the physics step.
#[derive(Default)]
pub struct Probes {
    pub after_script: Vec<Snapshot>,
    pub after_clip: Vec<Snapshot>,
    pub after_step: Vec<Snapshot>,
}

/// A world with no model, after a despawn or a scene change, has an empty snapshot.
pub fn snapshot(world: &World) -> Snapshot {
    let mut snapshot = Snapshot::default();
    let Some(model) = find_named(world, "Body") else {
        return snapshot;
    };
    let physics = world.get_resource::<PhysicsWorld3D>();
    for entity in descendants(world, model) {
        let Some(name) = world
            .get_component::<Name>(entity)
            .map(|name| name.0.clone())
        else {
            continue;
        };
        let local = *world.get_component::<Transform3D>(entity).unwrap();
        let (scale, rotation, position) = world_transform_3d(world, entity)
            .unwrap()
            .0
            .to_scale_rotation_translation();
        let world_pose = Transform3D {
            position,
            rotation,
            scale,
        };
        snapshot.bones.insert(
            name.clone(),
            Bone {
                local,
                world: world_pose,
            },
        );
        if world.get_component::<RigPart>(entity).is_some() {
            if let Some(body) = physics.and_then(|physics| physics.body(entity)) {
                let (centre, linear, angular) =
                    (body.center_of_mass(), body.linvel(), body.angvel());
                snapshot
                    .centres
                    .insert(name.clone(), Vec3::new(centre.x, centre.y, centre.z));
                let rotation = body.rotation();
                snapshot.rotations.insert(
                    name.clone(),
                    Quat::from_xyzw(rotation.x, rotation.y, rotation.z, rotation.w),
                );
                snapshot
                    .linear
                    .insert(name.clone(), Vec3::new(linear.x, linear.y, linear.z));
                snapshot
                    .angular
                    .insert(name, Vec3::new(angular.x, angular.y, angular.z));
            }
        }
    }
    snapshot
}

pub fn probes(app: &App) -> &Probes {
    app.world.get_resource::<Probes>().unwrap()
}

/// The world position of `entity` in the picture at `fraction` of the last fixed step, from the
/// pose histories of the entity and the entities above it.
pub fn drawn(world: &World, entity: Entity, fraction: f32) -> Vec3 {
    let chain: Vec<Entity> = std::iter::once(entity)
        .chain(ancestors(world, entity))
        .collect();
    let mut matrix = Mat4::IDENTITY;
    for &node in chain.iter().rev() {
        let local = *world.get_component::<Transform3D>(node).unwrap();
        let pose = world
            .get_component::<InterpolatedPose3D>(node)
            .map_or(local, |pose| pose.transform(fraction, local.scale));
        matrix *= Mat4::from_scale_rotation_translation(pose.scale, pose.rotation, pose.position);
    }
    matrix.w_axis.truncate()
}

/// The pose of `part` in the space of `above`, in the world of `snapshot`.
pub fn relative(snapshot: &Snapshot, part: &str, above: &str) -> (Quat, Vec3) {
    let world = |bone: &str| {
        let pose = snapshot.bones[bone].world;
        Mat4::from_scale_rotation_translation(pose.scale, pose.rotation, pose.position)
    };
    let (_, rotation, position) =
        (world(above).inverse() * world(part)).to_scale_rotation_translation();
    (rotation, position)
}
