//! The body of 15 parts of the joint study: hips, spine, head, and two arms and legs.

use std::f32::consts::PI;

use phi_core::Vec3;
use serde_json::{json, Value};

use super::joint_panel::at;
use super::joint_scene::JointScene;

/// A part of the body. All places are in the world.
struct Part {
    name: String,
    parent: Option<usize>,
    centre: Vec3,
    /// The half length of the capsule without its ends.
    half: f32,
    radius: f32,
    mass: f32,
    joint: Option<PartJoint>,
}

struct PartJoint {
    place: Vec3,
    /// The swing of a ball. A joint with no swing is a hinge around x.
    swing: Option<f32>,
    /// The angles of the hinge, or of the twist around y.
    limits: [f32; 2],
}

pub(super) struct Doll {
    parts: Vec<Part>,
}

impl Doll {
    pub(super) fn new() -> Self {
        let mut doll = Self { parts: Vec::new() };
        let hips = doll.add("Hips", None, [0.0, 1.1, 0.0], [0.06, 0.16, 14.0], None);
        let ball = |place: [f32; 3], swing, limits| {
            Some(PartJoint {
                place: Vec3::from_array(place),
                swing: Some(swing),
                limits,
            })
        };
        let hinge = |place: [f32; 3], limits| {
            Some(PartJoint {
                place: Vec3::from_array(place),
                swing: None,
                limits,
            })
        };
        let spine = doll.add(
            "Spine",
            Some(hips),
            [0.0, 1.4, 0.0],
            [0.1, 0.18, 14.0],
            ball([0.0, 1.2, 0.0], 25.0, [-20.0, 20.0]),
        );
        doll.add(
            "Head",
            Some(spine),
            [0.0, 1.85, 0.0],
            [0.04, 0.12, 5.0],
            ball([0.0, 1.68, 0.0], 40.0, [-50.0, 50.0]),
        );
        for (side, sign) in [("Left", -1.0), ("Right", 1.0)] {
            let mut add = |name: &str, parent, centre, size, joint| {
                doll.add(&format!("{side}{name}"), Some(parent), centre, size, joint)
            };
            let x = sign * 0.28;
            let shoulder = ball([x, 1.58, 0.0], 80.0, [-60.0, 60.0]);
            let arm = add("Arm", spine, [x, 1.4, 0.0], [0.13, 0.06, 2.5], shoulder);
            let elbow = hinge([x, 1.22, 0.0], [-140.0, 5.0]);
            let forearm = add("Forearm", arm, [x, 1.06, 0.0], [0.12, 0.05, 1.5], elbow);
            let wrist = ball([x, 0.9, 0.0], 40.0, [-30.0, 30.0]);
            add("Hand", forearm, [x, 0.82, 0.0], [0.04, 0.04, 0.5], wrist);
            let x = sign * 0.12;
            let hip = ball([x, 1.02, 0.0], 60.0, [-30.0, 30.0]);
            let leg = add("Leg", hips, [x, 0.8, 0.0], [0.16, 0.08, 8.0], hip);
            let knee = hinge([x, 0.58, 0.0], [-5.0, 140.0]);
            let shin = add("Shin", leg, [x, 0.36, 0.0], [0.15, 0.06, 3.5], knee);
            let ankle = ball([x, 0.14, 0.0], 30.0, [-20.0, 20.0]);
            add("Foot", shin, [x, 0.1, 0.06], [0.02, 0.05, 1.0], ankle);
        }
        doll
    }

    fn add(
        &mut self,
        name: &str,
        parent: Option<usize>,
        centre: [f32; 3],
        [half, radius, mass]: [f32; 3],
        joint: Option<PartJoint>,
    ) -> usize {
        self.parts.push(Part {
            name: name.to_owned(),
            parent,
            centre: Vec3::from_array(centre),
            half,
            radius,
            mass,
            joint,
        });
        self.parts.len() - 1
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        self.parts.iter().map(|part| part.name.as_str())
    }

    /// The entity of the hips, with all parts below it.
    pub(super) fn node(&self) -> Value {
        self.node_of(0, Vec3::ZERO)
    }

    fn node_of(&self, index: usize, origin: Vec3) -> Value {
        let part = &self.parts[index];
        let volume = PI * part.radius.powi(2) * (2.0 * part.half + part.radius * 4.0 / 3.0);
        let children: Vec<_> = (0..self.parts.len())
            .filter(|&child| self.parts[child].parent == Some(index))
            .map(|child| self.node_of(child, -part.centre))
            .collect();
        let mut node = json!({
            "name": part.name,
            "transform3d": at((part.centre + origin).to_array()),
            "body": { "kind": "dynamic", "linear_damping": 0.4, "angular_damping": 1.7 },
            "collider3d": {
                "shape": { "capsule": {
                    "radius": part.radius, "height": 2.0 * (part.half + part.radius)
                } },
                "density": part.mass / volume,
                "friction": 0.7,
                "layers": ["doll"],
                "mask": ["world"]
            },
            "children": children
        });
        if let Some(joint) = &part.joint {
            let anchor = joint.place - part.centre;
            node["joint"] = match joint.swing {
                Some(swing) => json!({
                    "kind": "ball", "anchor": anchor, "swing_degrees": swing,
                    "twist_degrees": joint.limits
                }),
                None => json!({
                    "kind": "hinge", "anchor": anchor, "axis": [1, 0, 0],
                    "limits_degrees": joint.limits
                }),
            };
        }
        node
    }

    /// The largest angle in degrees that a joint is past its limit, with the name of its part.
    pub(super) fn past_limits(&self, scene: &mut JointScene) -> (f32, &str) {
        let mut largest = (f32::MIN, "");
        for part in &self.parts {
            let Some(joint) = &part.joint else { continue };
            let axis = joint.swing.map_or(Vec3::X, |_| Vec3::Y);
            let angle = scene.angle(&part.name, axis);
            let swing = (scene.local(&part.name).rotation * axis).angle_between(axis);
            let past = (joint.limits[0] - angle).max(angle - joint.limits[1]).max(
                joint
                    .swing
                    .map_or(f32::MIN, |limit| swing.to_degrees() - limit),
            );
            if past > largest.0 {
                largest = (past, &part.name);
            }
        }
        largest
    }

    /// The largest distance between the two sides of a joint.
    pub(super) fn largest_gap(&self, scene: &JointScene) -> f32 {
        let gap = |part: &Part| {
            let joint = part.joint.as_ref()?;
            let parent = &self.parts[part.parent?];
            let own = scene.point(&part.name, (joint.place - part.centre).to_array());
            let other = scene.point(&parent.name, (joint.place - parent.centre).to_array());
            Some(own.distance(other))
        };
        self.parts.iter().filter_map(gap).fold(0.0, f32::max)
    }
}
