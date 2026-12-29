use serde_json::{json, Value};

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
