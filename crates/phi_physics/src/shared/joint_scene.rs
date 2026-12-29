//! A scene file with joints, for the tests.

use phi_core::{Entity, Name, World};
use phi_scene::{load_scene_into_world, CollisionLayerNames, Joint, SceneDocument};
use serde_json::{json, Value};

use super::dim::rapier::dynamics::{ImpulseJointHandle, RigidBody};
use super::dim::Transform;
use super::physics_world::PhysicsWorld;
use crate::PhysicsSettings;

pub(super) struct JointScene {
    pub(super) world: World,
    pub(super) physics: PhysicsWorld,
}

impl JointScene {
    pub(super) fn new(entities: Value) -> Self {
        Self::with_settings(entities, PhysicsSettings::default())
    }

    pub(super) fn weightless(entities: Value) -> Self {
        let settings = PhysicsSettings {
            gravity: Default::default(),
            gravity_2d: Default::default(),
            ..Default::default()
        };
        Self::with_settings(entities, settings)
    }

    fn with_settings(entities: Value, settings: PhysicsSettings) -> Self {
        let mut world = World::new();
        world.insert_resource(settings);
        let layers = ["world", "doll"].map(str::to_owned).to_vec();
        world.insert_resource(CollisionLayerNames::new(layers).unwrap());
        let scene = json!({ "version": 24, "entities": entities });
        let scene: SceneDocument = serde_json::from_value(scene).unwrap();
        load_scene_into_world(&mut world, &scene).unwrap();
        Self {
            world,
            physics: PhysicsWorld::default(),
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

    pub(super) fn local(&mut self, name: &str) -> &mut Transform {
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
