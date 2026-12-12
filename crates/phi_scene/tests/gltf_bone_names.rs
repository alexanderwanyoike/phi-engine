use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_scene::{gltf_bone_names, GltfLoader, Model};
use serde_json::json;

#[path = "gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "gltf_fixture/animation.rs"]
mod fixture;
#[path = "gltf_fixture/glb.rs"]
mod glb;

fn names_of(root: &serde_json::Value) -> Option<Vec<String>> {
    gltf_bone_names(&serde_json::to_vec(root).unwrap()).unwrap()
}

#[test]
fn a_model_with_a_clip_lists_its_nodes_in_depth_first_order() {
    let (mut root, _) = clip_only::clip_only();
    root["animations"] = json!([{"channels": [], "samplers": []}]);
    assert_eq!(names_of(&root).unwrap(), ["Armature", "Root", "Tip"]);
}

#[test]
fn a_model_with_a_skin_lists_each_name_once_and_names_a_node_with_no_name() {
    let (mut root, _) = clip_only::clip_only();
    root["skins"] = json!([{"joints": [0]}]);
    root["nodes"][2]["name"] = json!("Tip");
    root["nodes"][0] = json!({"translation": [0, 1, 0]});
    root["nodes"][1]["children"] = json!([2, 3]);
    root["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "Tip"}));
    assert_eq!(names_of(&root).unwrap(), ["Armature", "Tip", "Node0"]);
}

#[test]
fn the_names_come_from_the_default_scene() {
    let (mut root, _) = clip_only::clip_only();
    root["animations"] = json!([{"channels": [], "samplers": []}]);
    root["scenes"] = json!([{"nodes": [2]}, {"nodes": [1]}]);
    root["scene"] = json!(1);
    assert_eq!(names_of(&root).unwrap(), ["Armature", "Root", "Tip"]);
}

#[test]
fn a_model_with_no_skin_and_no_clip_has_no_animator_bones() {
    let (root, _) = clip_only::clip_only();
    assert_eq!(names_of(&root), None);
}

#[test]
fn a_node_cycle_gives_an_error() {
    let (mut root, _) = clip_only::clip_only();
    root["animations"] = json!([{"channels": [], "samplers": []}]);
    root["nodes"][0]["children"] = json!([1]);
    assert!(gltf_bone_names(&serde_json::to_vec(&root).unwrap()).is_err());
}

#[test]
fn the_names_are_the_bone_names_that_the_loaded_model_accepts() {
    const FILE: &str = "assets/models/actor.glb";
    let (mut root, mut bin) = clip_only::clip_only();
    root["nodes"][2]["children"] = json!([0, 3]);
    let nodes = root["nodes"].as_array_mut().unwrap();
    nodes.push(json!({"translation": [1, 0, 0], "children": [4]}));
    nodes.push(json!({"name": "Tip", "children": [5]}));
    nodes.push(json!({"name": ""}));
    let clip = fixture::add_animation(&mut root, Some("Move"));
    fixture::add_track(
        &mut root,
        &mut bin,
        clip,
        fixture::Track {
            node: 0,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0; 3], [0.0; 3]],
        },
    );
    let bytes = glb::glb(root, bin);
    let names = gltf_bone_names(&bytes).unwrap().unwrap();

    let reader = MemoryReader::default();
    reader.insert(FILE, bytes).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(FILE).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let models = server.assets::<Model>();
    let model = models.get(handle).unwrap();
    let mut accepted: Vec<String> = Vec::new();
    for node in model.nodes() {
        if !node.name.is_empty() && !accepted.contains(&node.name) {
            accepted.push(node.name.clone());
        }
    }
    assert_eq!(names, accepted);
    assert_eq!(names, ["Armature", "Root", "Tip", "Node3"]);
}
