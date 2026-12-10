use serde_json::{json, Value};

pub fn skinned_mesh() -> (Value, Vec<u8>) {
    skinned_mesh_with_formats(5123, 5126)
}

pub fn skinned_mesh_with_formats(joint_type: u32, weight_type: u32) -> (Value, Vec<u8>) {
    let mut bin = Vec::new();
    let mut views = Vec::new();
    let mut accessors = Vec::new();
    let positions = (0..6).flat_map(|row| {
        [
            [-0.5_f32, row as f32 * 0.5, 0.0],
            [0.5, row as f32 * 0.5, 0.0],
        ]
    });
    let bytes = positions
        .flatten()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    push_accessor(
        &mut bin,
        &mut views,
        &mut accessors,
        bytes,
        5126,
        "VEC3",
        12,
        false,
    );
    accessors[0]["min"] = json!([-0.5, 0., 0.]);
    accessors[0]["max"] = json!([0.5, 2.5, 0.]);
    let normals = [0.0_f32, 0., 1.].repeat(12);
    push_accessor(
        &mut bin,
        &mut views,
        &mut accessors,
        normals.into_iter().flat_map(f32::to_le_bytes).collect(),
        5126,
        "VEC3",
        12,
        false,
    );
    let indices = (0..5_u16).flat_map(|row| {
        let a = row * 2;
        [a, a + 1, a + 3, a, a + 3, a + 2]
    });
    push_accessor(
        &mut bin,
        &mut views,
        &mut accessors,
        indices.flat_map(u16::to_le_bytes).collect(),
        5123,
        "SCALAR",
        30,
        false,
    );

    let joints = [0_u16, 1, 0, 0].repeat(12);
    let joint_bytes = match joint_type {
        5121 => joints.into_iter().map(|joint| joint as u8).collect(),
        5123 => joints.into_iter().flat_map(u16::to_le_bytes).collect(),
        _ => panic!("unsupported fixture joint format"),
    };
    push_accessor(
        &mut bin,
        &mut views,
        &mut accessors,
        joint_bytes,
        joint_type,
        "VEC4",
        12,
        false,
    );
    let weights = (0..12).flat_map(|vertex| match vertex / 2 {
        0 | 1 => [1.0_f32, 0., 0., 0.],
        2 => [0.5, 0.5, 0., 0.],
        _ => [0., 1., 0., 0.],
    });
    let weight_bytes = match weight_type {
        5126 => weights.flat_map(f32::to_le_bytes).collect(),
        5121 => weights
            .map(|weight| (weight * 255.0).round() as u8)
            .collect(),
        5123 => weights
            .flat_map(|weight| ((weight * 65535.0).round() as u16).to_le_bytes())
            .collect(),
        _ => panic!("unsupported fixture weight format"),
    };
    push_accessor(
        &mut bin,
        &mut views,
        &mut accessors,
        weight_bytes,
        weight_type,
        "VEC4",
        12,
        weight_type != 5126,
    );
    let binds = [
        glam::Mat4::IDENTITY,
        glam::Mat4::from_translation(glam::Vec3::new(0., -1., 0.)),
    ];
    push_accessor(
        &mut bin,
        &mut views,
        &mut accessors,
        binds
            .into_iter()
            .flat_map(|matrix| {
                matrix
                    .to_cols_array()
                    .into_iter()
                    .flat_map(f32::to_le_bytes)
            })
            .collect(),
        5126,
        "MAT4",
        2,
        false,
    );
    let file = json!({
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [2, 0]}],
        "nodes": [
            {"name": "Strip", "mesh": 0, "skin": 0},
            {"name": "Tip", "translation": [0, 1, 0]},
            {"name": "Armature", "children": [3]},
            {"name": "Root", "children": [1]}
        ],
        "skins": [{"joints": [3, 1], "inverseBindMatrices": 5, "skeleton": 2}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "JOINTS_0": 3, "WEIGHTS_0": 4}, "indices": 2}]}],
        "buffers": [{"byteLength": bin.len()}],
        "bufferViews": views,
        "accessors": accessors,
    });
    (file, bin)
}

fn push_accessor(
    bin: &mut Vec<u8>,
    views: &mut Vec<Value>,
    accessors: &mut Vec<Value>,
    bytes: Vec<u8>,
    component_type: u32,
    kind: &str,
    count: usize,
    normalized: bool,
) {
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    views.push(json!({"buffer": 0, "byteOffset": bin.len(), "byteLength": bytes.len()}));
    bin.extend(bytes);
    accessors.push(json!({"bufferView": views.len()-1, "componentType": component_type, "count": count, "type": kind, "normalized": normalized}));
}
