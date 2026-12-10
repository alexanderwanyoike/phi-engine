#[path = "gltf_fixture/skinned_mesh.rs"]
mod fixture;
#[path = "gltf_fixture/glb.rs"]
mod glb;

use phi_asset::{AssetError, AssetServer, LoadState, MemoryReader};
use phi_scene::{GltfLoader, Mesh};
use serde_json::{json, Value};

const FILE: &str = "assets/models/strip.glb";
const MESH: &str = "assets/models/strip.glb#Mesh0/Primitive0";

fn load_fixture(root: Value, bin: Vec<u8>) -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(FILE, glb::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server
}

fn expect_load_error(root: Value, bin: Vec<u8>, label: &str, message: &str) {
    let mut server = load_fixture(root, bin);
    let handle = server.load::<Mesh>(MESH).unwrap();
    server.poll();
    assert!(
        matches!(server.handle_state(handle), Some(LoadState::Failed(AssetError::Parse { path, cause, .. })) if path == label && cause.contains(message)),
        "{:?}",
        server.handle_state(handle)
    );
}

#[test]
fn skin_with_a_second_joint_or_weight_set_is_refused() {
    for (attribute, accessor) in [("JOINTS_1", 3), ("WEIGHTS_1", 4)] {
        let (mut root, bin) = fixture::skinned_mesh();
        root["meshes"][0]["primitives"][0]["attributes"][attribute] = json!(accessor);
        expect_load_error(root, bin, MESH, "4 bone");
    }
}

#[test]
fn skin_with_more_than_256_joints_is_refused() {
    let (mut root, bin) = fixture::skinned_mesh();
    root["skins"][0]
        .as_object_mut()
        .unwrap()
        .remove("inverseBindMatrices");
    let mut joints = vec![json!(3), json!(1)];
    for index in 4..259 {
        root["nodes"].as_array_mut().unwrap().push(json!({}));
        root["nodes"][2]["children"]
            .as_array_mut()
            .unwrap()
            .push(json!(index));
        joints.push(json!(index));
    }
    root["skins"][0]["joints"] = json!(joints);
    expect_load_error(root, bin, &format!("{FILE}#Skin0"), "256");
}

#[test]
fn skin_without_joint_indices_is_refused() {
    let (mut root, bin) = fixture::skinned_mesh();
    root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("JOINTS_0");
    expect_load_error(root, bin, MESH, "JOINTS_0");
}

#[test]
fn a_vertex_joint_index_outside_the_skin_is_refused() {
    let (root, mut bin) = fixture::skinned_mesh();
    let offset = root["bufferViews"][3]["byteOffset"].as_u64().unwrap() as usize;
    bin[offset..offset + 2].copy_from_slice(&2_u16.to_le_bytes());
    expect_load_error(root, bin, MESH, "joint index 2");
}
