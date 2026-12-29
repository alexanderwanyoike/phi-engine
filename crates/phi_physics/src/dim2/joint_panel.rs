//! The 2D parts of the scenes with joints, for the tests.

use phi_core::Vec2;
use phi_scene::{apply_scene_command, world_transform_2d, SceneCommand};
use serde_json::{json, Value};

use super::joint_scene::JointScene;

/// The left edge of the panel.
pub(super) const EDGE: [f32; 2] = [-0.5, 0.0];

pub(super) fn at(position: Vec2) -> Value {
    placed(position, 0.0)
}

pub(super) fn placed(position: Vec2, rotation: f32) -> Value {
    json!({ "position": position, "rotation": rotation, "scale": [1, 1], "z": 0 })
}

/// A kinematic root with the name `Base`, and the entity below it.
pub(super) fn on_a_base(child: Value) -> Value {
    json!([{
        "name": "Base",
        "transform2d": at(Vec2::ZERO),
        "body": { "kind": "kinematic" },
        "collider2d": { "shape": { "circle": { "radius": 0.05 } } },
        "children": [child]
    }])
}

/// A dynamic rectangle with the name `Panel`. Its left edge is at the origin of the base.
pub(super) fn panel(joint: Value) -> Value {
    json!({
        "name": "Panel",
        "transform2d": at(Vec2::X * 0.5),
        "body": { "kind": "dynamic", "linear_damping": 0.4, "angular_damping": 1.7 },
        "collider2d": { "shape": { "rectangle": { "half_extents": [0.4, 0.05] } }, "density": 100 },
        "joint": joint
    })
}

impl JointScene {
    /// The place of a point of the entity in the world.
    pub(super) fn point(&self, name: &str, point: [f32; 2]) -> Vec2 {
        let global = world_transform_2d(&self.world, self.id(name)).unwrap();
        global.affine.transform_point2(Vec2::from_array(point))
    }

    /// The angle in degrees of the entity in the space of its parent, from -180 to 180.
    pub(super) fn angle(&mut self, name: &str) -> f32 {
        let angle = self.local(name).rotation.to_degrees();
        (angle + 180.0).rem_euclid(360.0) - 180.0
    }

    pub(super) fn push(&mut self, name: &str, impulse: Vec2, at: Option<Vec2>) {
        let id = self.id(name).to_u64();
        let command = SceneCommand::ApplyImpulse2D { id, impulse, at };
        apply_scene_command(&mut self.world, command).unwrap();
    }
}

#[track_caller]
pub(super) fn assert_place(found: Vec2, expected: [f32; 2], tolerance: f32) {
    assert!(
        found.abs_diff_eq(Vec2::from_array(expected), tolerance),
        "{found} is not {expected:?}, with a tolerance of {tolerance}"
    );
}
