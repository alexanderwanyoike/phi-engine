//! A scene file with joints in the 3D physics, for the tests.

use phi_core::{Entity, Name, Quat, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, load_scene_into_world, world_transform_3d, CollisionLayerNames, Joint,
    SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

use super::dim::rapier::dynamics::{ImpulseJointHandle, RigidBody};
use crate::{PhysicsSettings, PhysicsWorld3D};

pub(super) struct JointScene {
    pub(super) world: World,
    pub(super) physics: PhysicsWorld3D,
}

pub(super) fn at(position: [f32; 3]) -> Value {
    placed(position, Quat::IDENTITY, [1.0; 3])
}

pub(super) fn placed(position: [f32; 3], rotation: Quat, scale: [f32; 3]) -> Value {
    json!({ "position": position, "rotation": rotation, "scale": scale })
}

/// A kinematic root with the name `Base`, and the entity below it.
pub(super) fn on_a_base(child: Value) -> Value {
    json!([{
        "name": "Base",
        "transform3d": at([0.0; 3]),
        "body": { "kind": "kinematic" },
        "collider3d": { "shape": { "sphere": { "radius": 0.05 } } },
        "children": [child]
    }])
}

/// A dynamic box with the name `Panel`. Its left edge is at the origin of the base.
pub(super) fn panel(joint: Value) -> Value {
    json!({
        "name": "Panel",
        "transform3d": at([0.5, 0.0, 0.0]),
        "body": { "kind": "dynamic", "linear_damping": 0.4, "angular_damping": 1.7 },
        "collider3d": { "shape": { "box": { "half_extents": [0.4, 0.05, 0.1] } }, "density": 100 },
        "joint": joint
    })
}

impl JointScene {
    pub(super) fn new(entities: Value) -> Self {
        Self::with_gravity(entities, PhysicsSettings::default().gravity)
    }

    pub(super) fn weightless(entities: Value) -> Self {
        Self::with_gravity(entities, Vec3::ZERO)
    }

    fn with_gravity(entities: Value, gravity: Vec3) -> Self {
        let mut world = World::new();
        world.insert_resource(PhysicsSettings {
            gravity,
            ..Default::default()
        });
        let layers = ["world", "doll"].map(str::to_owned).to_vec();
        world.insert_resource(CollisionLayerNames::new(layers).unwrap());
        let scene = json!({ "version": 24, "entities": entities });
        let scene: SceneDocument = serde_json::from_value(scene).unwrap();
        load_scene_into_world(&mut world, &scene).unwrap();
        Self {
            world,
            physics: PhysicsWorld3D::default(),
        }
    }

    pub(super) fn id(&self, name: &str) -> Entity {
        self.world
            .query::<Name>()
            .into_iter()
            .find(|(_, found)| found.0 == name)
            .map(|(entity, _)| entity)
            .unwrap_or_else(|| panic!("no entity has the name {name}"))
    }

    pub(super) fn step(&mut self, count: usize) {
        for _ in 0..count {
            self.physics.prepare_step(&mut self.world);
            self.physics.step(&mut self.world);
        }
    }

    pub(super) fn local(&mut self, name: &str) -> &mut Transform3D {
        let entity = self.id(name);
        self.world.get_component_mut(entity).unwrap()
    }

    pub(super) fn joint(&mut self, name: &str) -> &mut Joint {
        let entity = self.id(name);
        self.world.get_component_mut(entity).unwrap()
    }

    pub(super) fn body(&self, name: &str) -> &RigidBody {
        self.physics.body(self.id(name)).unwrap()
    }

    /// The speed and the spin of the body.
    pub(super) fn speed(&self, name: &str) -> f32 {
        let body = self.body(name);
        body.linvel().length() + body.angvel().length()
    }

    /// The place of a point of the entity in the world.
    pub(super) fn point(&self, name: &str, point: [f32; 3]) -> Vec3 {
        let global = world_transform_3d(&self.world, self.id(name)).unwrap();
        global.0.transform_point3(Vec3::from_array(point))
    }

    /// The angle in degrees of the entity around an axis of its parent.
    pub(super) fn angle(&mut self, name: &str, axis: Vec3) -> f32 {
        let rotation = self.local(name).rotation;
        let half = rotation.xyz().dot(axis).atan2(rotation.w);
        let angle = (2.0 * half).to_degrees();
        (angle + 180.0).rem_euclid(360.0) - 180.0
    }

    pub(super) fn push(&mut self, name: &str, impulse: Vec3, at: Option<Vec3>) {
        let id = self.id(name).to_u64();
        let command = SceneCommand::ApplyImpulse { id, impulse, at };
        apply_scene_command(&mut self.world, command).unwrap();
    }

    pub(super) fn rapier_joints(&self) -> Vec<ImpulseJointHandle> {
        let joints = self.physics.rapier.impulse_joints();
        joints.map(|(handle, _)| handle).collect()
    }
}

#[track_caller]
pub(super) fn assert_near(found: f32, expected: f32, tolerance: f32) {
    assert!(
        (found - expected).abs() <= tolerance,
        "{found} is not {expected}, with a tolerance of {tolerance}"
    );
}

#[track_caller]
pub(super) fn assert_place(found: Vec3, expected: [f32; 3], tolerance: f32) {
    assert!(
        found.abs_diff_eq(Vec3::from_array(expected), tolerance),
        "{found} is not {expected:?}, with a tolerance of {tolerance}"
    );
}
