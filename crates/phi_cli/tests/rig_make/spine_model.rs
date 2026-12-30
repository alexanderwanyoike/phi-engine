use serde_json::{json, Value};

use super::animation;

const SPINE: usize = 2;
const CHEST: usize = 3;
const HEAD: usize = 4;

/// A skeleton with no mesh. Depth-first: Armature, Hips at (0, 1, 0), Spine 0.2 above Hips,
/// Chest 0.2 above Spine, Head 0.3 above Chest, HeadTop 0.2 above Head, LeftArm at
/// (0.5, 0.25, 0) from Chest and LeftUpLeg at (0.1, -0.1, 0) from Hips. LeftArm is farther from
/// Chest than Head, but Head is farther along +Y.
pub fn spine_model() -> (Value, Vec<u8>) {
    let node = |name: &str, translation: [f32; 3], children: &[usize]| json!({ "name": name, "translation": translation, "children": children });
    let root = json!({
        "asset": { "version": "2.0" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            node("Armature", [0.0, 0.0, 0.0], &[1]),
            node("Hips", [0.0, 1.0, 0.0], &[SPINE, 7]),
            node("Spine", [0.0, 0.2, 0.0], &[CHEST]),
            node("Chest", [0.0, 0.2, 0.0], &[HEAD, 6]),
            node("Head", [0.0, 0.3, 0.0], &[5]),
            node("HeadTop", [0.0, 0.2, 0.0], &[]),
            node("LeftArm", [0.5, 0.25, 0.0], &[]),
            node("LeftUpLeg", [0.1, -0.1, 0.0], &[]),
        ],
        "buffers": [{ "byteLength": 0 }],
        "bufferViews": [],
        "accessors": []
    });
    (root, Vec::new())
}

/// The rotation of `degrees` around one axis, as x, y, z, w.
fn turn(axis: [f32; 3], degrees: f32) -> [f32; 4] {
    let (sin, cos) = (degrees.to_radians() / 2.0).sin_cos();
    [axis[0] * sin, axis[1] * sin, axis[2] * sin, cos]
}

fn add_turn(
    root: &mut Value,
    bytes: &mut Vec<u8>,
    clip: usize,
    (node, axis, degrees): (usize, [f32; 3], f32),
    end: f32,
) {
    animation::add_track(
        root,
        bytes,
        clip,
        animation::Track {
            node,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, end],
            values: &[turn(axis, 0.0), turn(axis, degrees)],
        },
    );
}

/// `spine_model` with two clips. `Bend` turns Spine 20 degrees around x in 1 s, Chest 15 degrees
/// around x in 0.5 s and Head 50 degrees around z in 0.25 s. `Turn` turns Chest -30 degrees
/// around y in 1 s. So Chest turns 35 degrees around x from Hips at the last key of Spine, but
/// only 25 degrees at the last key of Chest.
pub fn clip_model() -> (Value, Vec<u8>) {
    let (mut root, mut bytes) = spine_model();
    let x = [1.0, 0.0, 0.0];
    let bend = animation::add_animation(&mut root, Some("Bend"));
    add_turn(&mut root, &mut bytes, bend, (SPINE, x, 20.0), 1.0);
    add_turn(&mut root, &mut bytes, bend, (CHEST, x, 15.0), 0.5);
    add_turn(
        &mut root,
        &mut bytes,
        bend,
        (HEAD, [0.0, 0.0, 1.0], 50.0),
        0.25,
    );
    let turn = animation::add_animation(&mut root, Some("Turn"));
    add_turn(
        &mut root,
        &mut bytes,
        turn,
        (CHEST, [0.0, 1.0, 0.0], -30.0),
        1.0,
    );
    (root, bytes)
}

/// `spine_model` with Spine turned 30 degrees around z in its rest pose. The clip `Bend` turns
/// Spine 20 degrees more around its own x in 1 s. So Chest turns 20 degrees around x from its rest
/// pose, but about 36 degrees from the pose with no rotation.
pub fn bent_spine_model() -> (Value, Vec<u8>) {
    let (mut root, mut bytes) = spine_model();
    let rest = glam::Quat::from_rotation_z(30_f32.to_radians());
    let bent = rest * glam::Quat::from_rotation_x(20_f32.to_radians());
    root["nodes"][SPINE]["rotation"] = json!(rest.to_array());
    let bend = animation::add_animation(&mut root, Some("Bend"));
    animation::add_track(
        &mut root,
        &mut bytes,
        bend,
        animation::Track {
            node: SPINE,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[rest.to_array(), bent.to_array()],
        },
    );
    (root, bytes)
}
