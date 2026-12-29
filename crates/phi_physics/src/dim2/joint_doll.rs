//! The body of a sprite ragdoll: a torso, a head, and two arms and legs, with hinges.

use std::f32::consts::PI;

use phi_core::Vec2;
use serde_json::{json, Value};

use super::joint_panel::at;
use super::joint_scene::JointScene;

/// A part of the body. All places are in the world.
struct Part {
    name: String,
    parent: Option<usize>,
    centre: Vec2,
    half: f32,
    radius: f32,
    mass: f32,
    /// The place of the hinge and its limits.
    hinge: Option<(Vec2, [f32; 2])>,
}

pub(super) struct Doll {
    parts: Vec<Part>,
}

impl Doll {
    pub(super) fn new() -> Self {
        let mut doll = Self { parts: Vec::new() };
        let torso = doll.add("Torso", None, [0.0, 1.2], [0.2, 0.12, 30.0], None);
        let neck = Some(([0.0, 1.52], [-40.0, 40.0]));
        doll.add("Head", Some(torso), [0.0, 1.66], [0.02, 0.12, 5.0], neck);
        for (side, x) in [("Left", -0.1), ("Right", 0.1)] {
            let mut add = |name: &str, parent, y, size, joint_y, limits| {
                let hinge = Some(([x, joint_y], limits));
                doll.add(&format!("{side}{name}"), Some(parent), [x, y], size, hinge)
            };
            let arm = add("Arm", torso, 1.25, [0.1, 0.05, 2.5], 1.4, [-150.0, 60.0]);
            add("Forearm", arm, 0.95, [0.1, 0.04, 2.0], 1.1, [-5.0, 140.0]);
            let leg = add("Leg", torso, 0.73, [0.15, 0.07, 8.0], 0.95, [-40.0, 100.0]);
            add("Shin", leg, 0.27, [0.16, 0.06, 4.5], 0.5, [-140.0, 5.0]);
        }
        doll
    }

    fn add(
        &mut self,
        name: &str,
        parent: Option<usize>,
        centre: [f32; 2],
        [half, radius, mass]: [f32; 3],
        hinge: Option<([f32; 2], [f32; 2])>,
    ) -> usize {
        self.parts.push(Part {
            name: name.to_owned(),
            parent,
            centre: Vec2::from_array(centre),
            half,
            radius,
            mass,
            hinge: hinge.map(|(place, limits)| (Vec2::from_array(place), limits)),
        });
        self.parts.len() - 1
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        self.parts.iter().map(|part| part.name.as_str())
    }

    /// The entity of the torso, with all parts below it.
    pub(super) fn node(&self) -> Value {
        self.node_of(0, Vec2::ZERO)
    }

    fn node_of(&self, index: usize, origin: Vec2) -> Value {
        let part = &self.parts[index];
        let area = PI * part.radius.powi(2) + 4.0 * part.half * part.radius;
        let children: Vec<_> = (0..self.parts.len())
            .filter(|&child| self.parts[child].parent == Some(index))
            .map(|child| self.node_of(child, part.centre))
            .collect();
        let mut node = json!({
            "name": part.name,
            "transform2d": at(part.centre - origin),
            "body": { "kind": "dynamic", "linear_damping": 0.4, "angular_damping": 1.7 },
            "collider2d": {
                "shape": { "capsule": {
                    "radius": part.radius, "height": 2.0 * (part.half + part.radius)
                } },
                "density": part.mass / area,
                "friction": 0.4,
                "layers": ["doll"],
                "mask": ["world"]
            },
            "children": children
        });
        if let Some((place, limits)) = part.hinge {
            node["joint"] = json!({
                "kind": "hinge", "anchor": place - part.centre, "limits_degrees": limits
            });
        }
        node
    }

    /// The largest angle in degrees that a hinge is past its limit, with the name of its part.
    pub(super) fn past_limits(&self, scene: &mut JointScene) -> (f32, &str) {
        let mut largest = (f32::MIN, "");
        for part in &self.parts {
            let Some((_, [min, max])) = part.hinge else {
                continue;
            };
            let angle = scene.angle(&part.name);
            let past = (min - angle).max(angle - max);
            if past > largest.0 {
                largest = (past, &part.name);
            }
        }
        largest
    }

    /// The largest distance between the two sides of a hinge.
    pub(super) fn largest_gap(&self, scene: &JointScene) -> f32 {
        let gap = |part: &Part| {
            let (place, _) = part.hinge?;
            let parent = &self.parts[part.parent?];
            let own = scene.point(&part.name, (place - part.centre).to_array());
            let other = scene.point(&parent.name, (place - parent.centre).to_array());
            Some(own.distance(other))
        };
        self.parts.iter().filter_map(gap).fold(0.0, f32::max)
    }
}
