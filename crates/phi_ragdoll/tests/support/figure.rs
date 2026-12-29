//! A figure of bones with no mesh. Depth first: Figure, Hips (0, 1, 0), Spine (0, 0.2, 0) above
//! Hips, Chest (0, 0.3, 0) above Spine, Arm (0.25, 0.2, 0) at the side of Chest, and Leg
//! (0.15, -0.1, 0) below Hips. The one-second clips turn bones around x, with keys each 0.25
//! seconds. `Walk` turns Arm and Leg, each around its own origin. `Sway` also turns Spine and
//! moves Spine and Hips forward and back by 5 cm, so it moves Chest away from its rest place in
//! Hips.

use phi_core::Quat;
use serde_json::{json, Value};

use super::{animation, glb};

const HIPS: usize = 1;
const SPINE: usize = 2;
const ARM: usize = 4;
const LEG: usize = 5;
const TIMES: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const SWAY: f32 = 0.05;

pub fn figure() -> Vec<u8> {
    let node = |name: &str, translation: [f32; 3], children: &[usize]| json!({ "name": name, "translation": translation, "children": children });
    let mut root: Value = json!({
        "asset": { "version": "2.0" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            node("Figure", [0.0, 0.0, 0.0], &[1]),
            node("Hips", [0.0, 1.0, 0.0], &[SPINE, LEG]),
            node("Spine", [0.0, 0.2, 0.0], &[3]),
            node("Chest", [0.0, 0.3, 0.0], &[ARM]),
            node("Arm", [0.25, 0.2, 0.0], &[]),
            node("Leg", [0.15, -0.1, 0.0], &[]),
        ],
        "buffers": [{ "byteLength": 0 }],
        "bufferViews": [],
        "accessors": []
    });
    let mut bytes = Vec::new();
    let limbs = [(ARM, -25.0), (LEG, 30.0)];
    for (name, tracks) in [
        ("Walk", limbs.to_vec()),
        ("Sway", [&limbs[..], &[(SPINE, 20.0)]].concat()),
    ] {
        let clip = animation::add_animation(&mut root, Some(name));
        for (node, degrees) in tracks {
            let values = [0.0, degrees, 0.0, -degrees, 0.0]
                .map(|angle: f32| Quat::from_rotation_x(angle.to_radians()).to_array());
            animation::add_track(
                &mut root,
                &mut bytes,
                clip,
                animation::Track {
                    node,
                    property: "rotation",
                    interpolation: "LINEAR",
                    times: &TIMES,
                    values: &values,
                },
            );
        }
        if name == "Sway" {
            for (node, rest) in [(HIPS, [0.0, 1.0, 0.0]), (SPINE, [0.0, 0.2, 0.0])] {
                let values = [0.0, SWAY, 0.0, -SWAY, 0.0].map(|z| [rest[0], rest[1], rest[2] + z]);
                animation::add_track(
                    &mut root,
                    &mut bytes,
                    clip,
                    animation::Track {
                        node,
                        property: "translation",
                        interpolation: "LINEAR",
                        times: &TIMES,
                        values: &values,
                    },
                );
            }
        }
    }
    glb::glb(root, bytes)
}
