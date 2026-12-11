mod gltf_fixture;
#[path = "gltf_fixture/vertex_colors.rs"]
mod vertex_colors;

use vertex_colors::add_colors;

use phi_asset::{AssetError, AssetServer, LoadState, MemoryReader};
use phi_scene::{GltfLoader, Mesh};
use serde_json::{json, Value};

const FILE: &str = "assets/models/colors.glb";
const MESH: &str = "assets/models/colors.glb#Mesh0/Primitive0";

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

fn load_mesh(root: Value, bin: Vec<u8>) -> Mesh {
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    server
        .assets::<Mesh>()
        .get(handle)
        .unwrap()
        .as_ref()
        .clone()
}

#[test]
fn a_mesh_without_colors_keeps_the_optional_attribute_empty() {
    let (root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    assert!(load_mesh(root, bin).colors.is_none());
}

#[test]
fn float_rgb_colors_get_alpha_one_and_clamp_to_the_color_range() {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let colors: Vec<_> = [1.5_f32, -0.25, 0.5, 1.0, 0.0, 0.25, 0.0, 0.5, 1.0]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    add_colors(
        &mut root,
        &mut bin,
        &colors,
        json!({"componentType": 5126, "count": 3, "type": "VEC3"}),
    );
    assert_eq!(
        load_mesh(root, bin).colors.unwrap(),
        [
            [1.0, 0.0, 0.5, 1.0],
            [1.0, 0.0, 0.25, 1.0],
            [0.0, 0.5, 1.0, 1.0]
        ]
    );
}

#[test]
fn normalized_short_rgba_colors_keep_linear_values() {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let color = [65535_u16, 32768, 0, 16384];
    let data: Vec<_> = [color; 3]
        .into_iter()
        .flatten()
        .flat_map(u16::to_le_bytes)
        .collect();
    add_colors(
        &mut root,
        &mut bin,
        &data,
        json!({"componentType": 5123, "count": 3, "type": "VEC4", "normalized": true}),
    );
    let expected = color.map(|component| component as f32 / u16::MAX as f32);
    assert_eq!(load_mesh(root, bin).colors.unwrap(), [expected; 3]);
}

#[test]
fn flat_normal_generation_expands_the_colors_in_index_order() {
    let (mut root, mut bin) = gltf_fixture::indexed_mesh(4, &[0, 1, 2, 1, 0, 3]);
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("NORMAL");
    bin[36..48].copy_from_slice(
        &[0.0_f32, 0.0, 1.0]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    root["accessors"][0]["max"] = json!([1, 1, 1]);
    let colors = [
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 0, 0],
    ];
    let data: Vec<_> = colors.into_iter().flatten().collect();
    add_colors(
        &mut root,
        &mut bin,
        &data,
        json!({"componentType": 5121, "count": 4, "type": "VEC4", "normalized": true}),
    );
    let expected = colors.map(|color| color.map(|component| component as f32 / 255.0));
    let mesh = load_mesh(root, bin);
    assert_eq!(mesh.positions.len(), 6);
    assert_eq!(
        mesh.colors.unwrap(),
        [
            expected[0],
            expected[1],
            expected[2],
            expected[1],
            expected[0],
            expected[3]
        ]
    );
}
