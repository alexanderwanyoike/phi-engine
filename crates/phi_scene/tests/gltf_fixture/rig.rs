use serde_json::{json, Value};

use super::animation;

/// The node of `LeftUpLeg`, which the clip `Walk` moves.
const LEFT_UP_LEG: usize = 8;

/// A skeleton with no mesh. Depth-first: Armature, Hips, Spine, Chest, LeftArm, LeftForeArm,
/// Hand, a second Spine below Hand, LeftUpLeg. At scale 1 the bones are at Hips (0, 1, 0),
/// Spine (0, 1.3, 0), Chest (0, 1.6, 0), LeftArm (0.4, 1.6, 0), LeftForeArm (0.8, 1.6, 0), Hand and
/// the second Spine (1.2, 1.6, 0) and LeftUpLeg (0.2, 0.6, 0). The one-second clip `Walk` moves
/// LeftUpLeg from z 0 to z 1.
pub fn rig() -> (Value, Vec<u8>) {
    let node = |name: &str, translation: [f32; 3], children: &[usize]| json!({ "name": name, "translation": translation, "children": children });
    let mut root = json!({
        "asset": { "version": "2.0" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            node("Armature", [0.0, 0.0, 0.0], &[1]),
            node("Hips", [0.0, 1.0, 0.0], &[2, LEFT_UP_LEG]),
            node("Spine", [0.0, 0.3, 0.0], &[3]),
            node("Chest", [0.0, 0.3, 0.0], &[4]),
            node("LeftArm", [0.4, 0.0, 0.0], &[5]),
            node("LeftForeArm", [0.4, 0.0, 0.0], &[6]),
            node("Hand", [0.4, 0.0, 0.0], &[7]),
            node("Spine", [0.0, 0.0, 0.0], &[]),
            node("LeftUpLeg", [0.2, -0.4, 0.0], &[]),
        ],
        "buffers": [{ "byteLength": 0 }],
        "bufferViews": [],
        "accessors": []
    });
    let mut bytes = Vec::new();
    let walk = animation::add_animation(&mut root, Some("Walk"));
    animation::add_track(
        &mut root,
        &mut bytes,
        walk,
        animation::Track {
            node: LEFT_UP_LEG,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.2, -0.4, 0.0], [0.2, -0.4, 1.0]],
        },
    );
    (root, bytes)
}
