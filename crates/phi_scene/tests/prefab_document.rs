use phi_scene::PrefabDocument;

#[test]
fn prefab_nodes_keep_depth_first_order_and_parent_indices() {
    let prefab: PrefabDocument = serde_json::from_str(
        r#"{
            "version": 4,
            "root": {
                "name": "room",
                "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
                "children": [
                    {"name": "door", "children": [{"name": "handle"}]},
                    {"name": "light"}
                ]
            }
        }"#,
    )
    .expect("a prefab uses the same entities as a scene");

    assert_eq!(prefab.version, 4);
    assert!(prefab.root.transform3d.is_some());
    let nodes = prefab.nodes();
    let order: Vec<_> = nodes
        .iter()
        .map(|node| (node.entity.name.as_deref(), node.parent_index))
        .collect();
    assert_eq!(
        order,
        [
            (Some("room"), None),
            (Some("door"), Some(0)),
            (Some("handle"), Some(1)),
            (Some("light"), Some(0)),
        ]
    );
}
