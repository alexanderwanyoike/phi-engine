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

pub fn add_animation(root: &mut Value, name: Option<&str>) -> usize {
    let animations = root
        .as_object_mut()
        .unwrap()
        .entry("animations")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .unwrap();
    let mut animation = json!({"channels": [], "samplers": []});
    if let Some(name) = name {
        animation["name"] = json!(name);
    }
    let index = animations.len();
    animations.push(animation);
    index
}

pub struct Track<'a, const N: usize> {
    pub node: usize,
    pub property: &'a str,
    pub interpolation: &'a str,
    pub times: &'a [f32],
    pub values: &'a [[f32; N]],
}

pub fn add_track<const N: usize>(
    root: &mut Value,
    bin: &mut Vec<u8>,
    animation: usize,
    track: Track<'_, N>,
) {
    let times = append_accessor(
        root,
        bin,
        "SCALAR",
        track.times.len(),
        track.times.iter().copied(),
    );
    root["accessors"][times]["min"] = json!([0]);
    root["accessors"][times]["max"] = json!([10]);
    let kind = match N {
        1 => "SCALAR",
        3 => "VEC3",
        4 => "VEC4",
        _ => panic!("unsupported fixture track width"),
    };
    let output = append_accessor(
        root,
        bin,
        kind,
        track.values.len(),
        track.values.iter().flatten().copied(),
    );
    let animation = &mut root["animations"][animation];
    let samplers = animation["samplers"].as_array_mut().unwrap();
    let sampler = samplers.len();
    samplers.push(json!({"input": times, "output": output, "interpolation": track.interpolation}));
    animation["channels"].as_array_mut().unwrap().push(json!({
        "sampler": sampler, "target": {"node": track.node, "path": track.property}
    }));
}

fn append_accessor(
    root: &mut Value,
    bin: &mut Vec<u8>,
    kind: &str,
    count: usize,
    values: impl Iterator<Item = f32>,
) -> usize {
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let offset = bin.len();
    bin.extend(values.flat_map(f32::to_le_bytes));
    let views = root["bufferViews"].as_array_mut().unwrap();
    let view = views.len();
    views.push(json!({"buffer": 0, "byteOffset": offset, "byteLength": bin.len() - offset}));
    let accessors = root["accessors"].as_array_mut().unwrap();
    let accessor = accessors.len();
    accessors
        .push(json!({"bufferView": view, "componentType": 5126, "count": count, "type": kind}));
    root["buffers"][0]["byteLength"] = json!(bin.len());
    accessor
}
