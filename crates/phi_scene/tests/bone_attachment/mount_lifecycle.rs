use super::{model_node, model_world, named, scene_with_children, PrefabDocument};
use phi_scene::{despawn_tree, load_scene_into_world, SceneDocument};
use serde_json::json;

#[test]
fn a_mount_cannot_have_a_2d_transform_in_a_scene_or_prefab() {
    for collider in [false, true] {
        let mut mount = json!({
            "name": "Mount",
            "bone_attachment": {"model": "Body", "bone": "Tip"},
            "transform2d": {"position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0}
        });
        if collider {
            mount["collider2d"] = json!({"shape": {"circle": {"radius": 1}}});
        }
        let children = json!([mount, model_node("Body")]);
        let scene = json!({"version": 17, "entities": [{"children": children.clone()}]});
        let error = serde_json::from_value::<SceneDocument>(scene)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("entities[0].children[0].transform2d"),
            "{error}"
        );
        let prefab = json!({"version": 17, "root": {"children": children}});
        let error = serde_json::from_value::<PrefabDocument>(prefab)
            .unwrap_err()
            .to_string();
        assert!(error.contains("root.children[0].transform2d"), "{error}");
    }
}

#[test]
fn despawning_the_model_despawns_the_mount_and_its_children() {
    let scene = scene_with_children(json!([
        {
            "name": "Mount",
            "bone_attachment": {"model": "Body", "bone": "Tip"},
            "children": [{"name": "Box"}]
        },
        model_node("Body"),
        {"name": "Other"}
    ]));
    let mut world = model_world();
    load_scene_into_world(&mut world, &scene).unwrap();
    let root = named(&world, "Body");
    let mount = named(&world, "Mount");
    let child = named(&world, "Box");
    let other = named(&world, "Other");
    assert!(despawn_tree(&mut world, root));
    for entity in [root, mount, child] {
        assert!(!world.is_alive(entity));
    }
    assert!(world.is_alive(other));
}
