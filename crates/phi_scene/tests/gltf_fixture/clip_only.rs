use serde_json::{json, Value};

pub fn clip_only() -> (Value, Vec<u8>) {
    (
        json!({
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": [1]}],
            "nodes": [
                {"name": "Tip", "translation": [0, 1, 0]},
                {"name": "Armature", "children": [2]},
                {"name": "Root", "children": [0]}
            ],
            "buffers": [{"byteLength": 0}],
            "bufferViews": [],
            "accessors": []
        }),
        Vec::new(),
    )
}
