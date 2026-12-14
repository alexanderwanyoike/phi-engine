use serde_json::{json, Value};

pub fn add_colors(root: &mut Value, bin: &mut Vec<u8>, data: &[u8], mut accessor: Value) {
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let offset = bin.len();
    bin.extend_from_slice(data);
    let views = root["bufferViews"].as_array_mut().unwrap();
    accessor["bufferView"] = json!(views.len());
    views.push(json!({"buffer": 0, "byteOffset": offset, "byteLength": data.len()}));
    let accessors = root["accessors"].as_array_mut().unwrap();
    let index = accessors.len();
    accessors.push(accessor);
    root["meshes"][0]["primitives"][0]["attributes"]["COLOR_0"] = json!(index);
    root["buffers"][0]["byteLength"] = json!(bin.len());
}
