//! The scene of the tests: the figure with a rig, alone or below a character, and a floor.

// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

use phi_core::Vec3;
use serde_json::{json, Value};

pub const MODEL: &str = "assets/models/figure.glb";
pub const PARTS: [&str; 4] = ["Hips", "Chest", "Arm", "Leg"];
/// The bone between Hips and Chest that has no part. The clip turns it.
pub const SPINE: &str = "Spine";

pub fn transform(position: [f32; 3], scale: f32) -> Value {
    json!({ "position": position, "rotation": [0, 0, 0, 1], "scale": [scale, scale, scale] })
}

/// The bone, the radius of the sphere, its centre in the space of the bone, and the mass of each
/// part.
const SPHERES: [(&str, f32, [f32; 3], f32); 4] = [
    ("Hips", 0.12, [0.0, 0.0, 0.0], 4.0),
    ("Chest", 0.12, [0.0, 0.1, 0.0], 3.0),
    ("Arm", 0.05, [0.0, -0.25, 0.0], 1.0),
    ("Leg", 0.07, [0.0, -0.4, 0.0], 1.5),
];

/// The radius, the centre in the space of the bone, and the mass of the sphere of a part.
pub fn sphere(part: &str) -> (f32, Vec3, f32) {
    let &(_, radius, offset, mass) = SPHERES.iter().find(|sphere| sphere.0 == part).unwrap();
    (radius, Vec3::from_array(offset), mass)
}

/// The centre of the sphere of a part, in the space of its bone.
pub fn offset(part: &str) -> Vec3 {
    sphere(part).1
}

/// A ball joint of Chest.
pub fn ball() -> Value {
    json!({ "kind": "ball", "swing_degrees": 60 })
}

/// A hinge joint of Chest around the axis that the clip turns Spine on.
pub fn hinge() -> Value {
    json!({ "kind": "hinge", "axis": [1, 0, 0], "limits_degrees": [-60, 60] })
}

/// A rig with no damping, so only the velocity and gravity move a part in its first step.
pub fn rig(chest_joint: Value) -> Value {
    let joints = [
        None,
        Some(chest_joint),
        Some(json!({ "kind": "ball", "swing_degrees": 90 })),
        Some(json!({ "kind": "hinge", "axis": [1, 0, 0], "limits_degrees": [-90, 90] })),
    ];
    let parts: Vec<Value> = SPHERES
        .iter()
        .zip(joints)
        .map(|(&(bone, radius, offset, mass), joint)| {
            let mut part = json!({
                "bone": bone,
                "shape": { "sphere": { "radius": radius } },
                "offset": offset,
                "mass": mass
            });
            if let Some(joint) = joint {
                part["joint"] = joint;
            }
            part
        })
        .collect();
    json!({
        "layers": ["parts"],
        "mask": ["world"],
        "linear_damping": 0,
        "angular_damping": 0,
        "parts": parts
    })
}

/// The model `Body` with its rig.
pub fn model(position: [f32; 3], scale: f32, chest_joint: Value) -> Value {
    json!({
        "name": "Body",
        "model": MODEL,
        "transform3d": transform(position, scale),
        "physics_rig": rig(chest_joint)
    })
}

/// The character `Hero`, a capsule from 1 below its entity to 1 above it, with the model at its
/// foot.
pub fn hero(position: [f32; 3], scale: f32, chest_joint: Value) -> Value {
    json!({
        "name": "Hero",
        "transform3d": transform(position, 1.0),
        "character_body": {},
        "collider3d": {
            "shape": { "capsule": { "radius": 0.3, "height": 2 } },
            "layers": ["world"]
        },
        "children": [model([0.0, -1.0, 0.0], scale, chest_joint)]
    })
}

pub fn floor() -> Value {
    json!({
        "name": "Floor",
        "transform3d": transform([0.0, -0.5, 0.0], 1.0),
        "body": { "kind": "static" },
        "collider3d": { "shape": { "box": { "half_extents": [20, 0.5, 20] } }, "layers": ["world"] }
    })
}
