use serde_json::{json, Value};

pub fn indexed_mesh(count: u32, indices: &[u32]) -> (Value, Vec<u8>) {
    let mut bin = Vec::new();
    for i in 0..count {
        let position = match i % 3 {
            0 => [0.0_f32, 0.0, 0.0],
            1 => [1.0, 0.0, 0.0],
            _ => [0.0, 1.0, 0.0],
        };
        bin.extend(position.into_iter().flat_map(f32::to_le_bytes));
    }
    let normals_offset = bin.len();
    for _ in 0..count {
        bin.extend([0.0_f32, 0.0, 1.0].into_iter().flat_map(f32::to_le_bytes));
    }
    let indices_offset = bin.len();
    bin.extend(indices.iter().flat_map(|index| index.to_le_bytes()));
    let root = json!({
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1}, "indices": 2}]}],
        "buffers": [{"byteLength": bin.len()}],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": normals_offset},
            {"buffer": 0, "byteOffset": normals_offset, "byteLength": indices_offset - normals_offset},
            {"buffer": 0, "byteOffset": indices_offset, "byteLength": indices.len() * 4}
        ],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": count, "type": "VEC3", "min": [0,0,0], "max": [1,1,0]},
            {"bufferView": 1, "componentType": 5126, "count": count, "type": "VEC3"},
            {"bufferView": 2, "componentType": 5125, "count": indices.len(), "type": "SCALAR"}
        ]
    });
    (root, bin)
}

mod glb;
pub use glb::glb;
