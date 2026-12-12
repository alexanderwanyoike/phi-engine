use phi_scene::gltf_bone_names;
use serde_json::json;

#[path = "gltf_fixture/clip_only.rs"]
mod clip_only;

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
