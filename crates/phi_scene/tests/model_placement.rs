mod gltf_fixture;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Name, World};
use phi_scene::{load_scene_into_world, Children, GltfLoader, Model, SceneDocument};
use serde_json::json;

const FILE: &str = "assets/models/assembly.glb";

fn model_world() -> World {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    let primitive = root["meshes"][0]["primitives"][0].clone();
    root["materials"] = json!([{
        "pbrMetallicRoughness": {"baseColorFactor": [0.2, 0.4, 0.6, 0.8]},
        "alphaMode": "MASK",
        "alphaCutoff": 0.25
    }]);
    root["meshes"] = json!([
        {"primitives": [primitive.clone()]},
        {"primitives": [primitive.clone(), primitive.clone()]}
    ]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    root["scenes"] = json!([{"nodes": [0, 2]}]);
    root["nodes"] = json!([
        {"name": "Body", "mesh": 0, "translation": [1, 2, 3], "children": [1]},
        {"name": "Arm", "mesh": 1, "scale": [2, 2, 2]},
        {"name": "Other"}
    ]);
    let reader = MemoryReader::default();
    reader.insert(FILE, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world
}

#[test]
fn a_model_scene_node_places_its_gltf_tree_under_one_root() {
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 15,
        "entities": [{"model": FILE, "name": "Assembly"}]
    }))
    .unwrap();
    let mut world = model_world();
    let entities = load_scene_into_world(&mut world, &scene).unwrap();

    let root = entities[0];
    assert_eq!(world.get_component::<Name>(root).unwrap().0, "Assembly");
    let children = world.get_component::<Children>(root).unwrap().as_slice();
    let names: Vec<_> = children
        .iter()
        .map(|&child| world.get_component::<Name>(child).unwrap().0.as_str())
        .collect();
    assert_eq!(names, ["Body", "Other"]);
}
