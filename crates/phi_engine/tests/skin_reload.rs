#[path = "skin_reload_fixture/mod.rs"]
mod fixture;

use fixture::{mesh, placed, reload};
use phi_render::FrameDesc;
use serde_json::json;

#[test]
fn a_new_unrelated_node_does_not_break_the_live_skin_binding() {
    let (mut root, bin) = mesh::skinned_mesh();
    let (mut world, reader, _) = placed(&root, &bin);
    let before = FrameDesc::extract(&world);
    let nodes = root["nodes"].as_array_mut().unwrap();
    let index = nodes.len();
    nodes.push(json!({"name": "Unrelated"}));
    root["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!(index));
    reload(&mut world, &reader, root, bin);
    let after = FrameDesc::extract(&world);
    assert_eq!(after.meshes, before.meshes);
    assert_eq!(after.joint_matrices, before.joint_matrices);
}

#[test]
fn a_changed_joint_order_is_detected_even_for_duplicate_joint_paths() {
    let (mut root, bin) = mesh::skinned_mesh();
    root["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "Root"}));
    root["nodes"][2]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!(4));
    root["skins"][0]["joints"] = json!([3, 4]);
    let (mut world, reader, _) = placed(&root, &bin);
    assert_eq!(FrameDesc::extract(&world).meshes.len(), 1);
    root["skins"][0]["joints"] = json!([4, 3]);
    reload(&mut world, &reader, root, bin);
    assert!(FrameDesc::extract(&world).meshes.is_empty());
}
