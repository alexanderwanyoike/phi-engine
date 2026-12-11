mod gltf_fixture;

use phi_asset::{AssetError, AssetServer, LoadState, MemoryReader};
use phi_scene::{GltfLoader, Mesh};
use serde_json::{json, Value};

const FILE: &str = "assets/models/colors.glb";
const MESH: &str = "assets/models/colors.glb#Mesh0/Primitive0";

fn add_colors(root: &mut Value, bin: &mut Vec<u8>, data: &[u8], mut accessor: Value) {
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

fn load_fixture(root: Value, bin: Vec<u8>) -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server
}

#[test]
fn a_nonfinite_vertex_color_reports_its_mesh_path() {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let colors: Vec<_> = [
        f32::NAN,
        0.0,
        0.0,
        1.0,
        0.0,
        1.0,
        0.0,
        1.0,
        0.0,
        0.0,
        1.0,
        1.0,
    ]
    .into_iter()
    .flat_map(f32::to_le_bytes)
    .collect();
    add_colors(
        &mut root,
        &mut bin,
        &colors,
        json!({"componentType": 5126, "count": 3, "type": "VEC4"}),
    );
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    let state = server.handle_state(handle);
    assert!(
        matches!(&state, Some(LoadState::Failed(AssetError::Parse { path, cause, .. }))
            if path == MESH && cause.contains("Colors(0)")),
        "{state:?}",
    );
}

#[test]
fn the_color_count_must_match_the_vertex_count() {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    add_colors(
        &mut root,
        &mut bin,
        &[255; 8],
        json!({"componentType": 5121, "count": 2, "type": "VEC4", "normalized": true}),
    );
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    let state = server.handle_state(handle);
    assert!(
        matches!(&state, Some(LoadState::Failed(AssetError::Parse { path, cause, .. }))
        if path == MESH && cause.contains("Colors(0)")),
        "{state:?}"
    );
}

#[test]
fn integer_vertex_colors_must_be_normalized() {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    add_colors(
        &mut root,
        &mut bin,
        &[255; 12],
        json!({"componentType": 5121, "count": 3, "type": "VEC4"}),
    );
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    let state = server.handle_state(handle);
    assert!(
        matches!(&state, Some(LoadState::Failed(AssetError::Parse { path, cause, .. }))
        if path == MESH && cause.contains("COLOR_0")),
        "{state:?}"
    );
}
