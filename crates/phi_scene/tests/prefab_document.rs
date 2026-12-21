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
    assert!(prefab.root().as_entity().unwrap().transform3d.is_some());
    let nodes = prefab.nodes();
    let order: Vec<_> = nodes
        .iter()
        .map(|node| {
            (
                node.node.as_entity().unwrap().name.as_deref(),
                node.parent_index,
            )
        })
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

#[test]
fn prefab_version_must_match_the_entity_format() {
    let current = phi_scene::export_scene(&phi_core::World::new())
        .unwrap()
        .version;
    for version in [3, current + 1] {
        let text = format!(r#"{{"version": {version}, "root": {{}}}}"#);
        let error = serde_json::from_str::<PrefabDocument>(&text)
            .expect_err("the prefab version is outside the supported range")
            .to_string();
        assert!(
            error.contains(&format!("the prefab has version {version}")),
            "{error}"
        );
    }
}

#[test]
fn prefab_references_are_refused_at_the_root_and_in_children() {
    for text in [
        r#"{"version":4,"root":{"prefab":"prefabs/other.pfb"}}"#,
        r#"{"version":4,"root":{"children":[{"children":[{"prefab":null}]}]}}"#,
    ] {
        let error = serde_json::from_str::<PrefabDocument>(text)
            .expect_err("prefabs cannot contain prefab references")
            .to_string();
        assert!(
            error.contains("Prefabs inside prefabs are not in this version"),
            "{error}"
        );
    }
}

#[test]
fn prefab_errors_name_the_bad_entity_field() {
    let error = serde_json::from_str::<PrefabDocument>(
        r#"{"version":4,"root":{"children":[{"name":false}]}}"#,
    )
    .expect_err("the name must be a string")
    .to_string();
    assert!(error.contains("root.children[0].name"), "{error}");
}

#[test]
fn duplicate_fields_cannot_hide_a_prefab_reference() {
    for text in [
        r#"{"version":4,"root":{"prefab":"prefabs/other.pfb"},"root":{}}"#,
        r#"{"version":4,"root":{"children":[{"prefab":"prefabs/other.pfb"}],"children":[]}}"#,
    ] {
        let error = serde_json::from_str::<PrefabDocument>(text)
            .expect_err("a repeated field must not overwrite a prefab reference");
        let message = error.to_string();
        assert!(
            message.contains("duplicate field")
                || message.contains("two times")
                || message.contains("prefab"),
            "{error}"
        );
    }
}

#[test]
fn a_prefab_requires_named_top_level_fields() {
    let error = serde_json::from_str::<PrefabDocument>(r#"[4,{}]"#)
        .expect_err("a prefab document must be an object with a version and a root");
    assert!(error.to_string().contains("object"), "{error}");
}

#[test]
fn a_prefab_keeps_the_json_nesting_limit_for_its_children() {
    let tree = format!("{}{{}}{}", r#"{"children":["#.repeat(80), "]}".repeat(80));
    let text = format!(r#"{{"version":4,"root":{tree}}}"#);
    let Err(error) = serde_json::from_str::<PrefabDocument>(&text) else {
        panic!("the prefab exceeds the JSON nesting limit");
    };
    assert!(
        error.to_string().contains("recursion limit exceeded"),
        "{error}"
    );
}

#[test]
fn a_prefab_reports_the_first_bad_field() {
    let text = r#"{"version":4,"root":{"name":false,"children":[{"prefab":null}]}}"#;
    let error = serde_json::from_str::<PrefabDocument>(text).unwrap_err();
    assert!(
        error.to_string().contains("root.name: invalid type"),
        "{error}"
    );
}

#[test]
fn prefab_physics_fields_need_version_seven_at_the_root_and_in_children() {
    for (root, path) in [
        (serde_json::json!({"body":{}}), "root.body"),
        (
            serde_json::json!({"children":[{"collider3d":{"sensor":true}}]}),
            "root.children[0].collider3d",
        ),
        (
            serde_json::json!({"children":[{"children":[{"collider2d":{}}]}]}),
            "root.children[0].children[0].collider2d",
        ),
        (
            serde_json::json!({"character_body":{}}),
            "root.character_body",
        ),
    ] {
        let text = serde_json::json!({"version":4,"root":root}).to_string();
        let error = serde_json::from_str::<PrefabDocument>(&text)
            .expect_err("physics fields need prefab version 7")
            .to_string();
        assert!(
            error.contains(path) && error.contains("version 7"),
            "{error}"
        );
    }
}

#[test]
fn prefab_physics_fields_use_the_scene_checks_and_report_the_node_path() {
    for (root, path) in [
        (
            serde_json::json!({"body":{"linear_damping":-1}}),
            "root.body.linear_damping",
        ),
        (
            serde_json::json!({"children":[{"collider3d":{"density":-1}}]}),
            "root.children[0].collider3d.density",
        ),
        (
            serde_json::json!({"children":[{"collider2d":{},"collider3d":{}}]}),
            "root.children[0].collider3d",
        ),
    ] {
        let text = serde_json::json!({"version":7,"root":root}).to_string();
        let error = serde_json::from_str::<PrefabDocument>(&text)
            .expect_err("prefabs use the scene physics rules")
            .to_string();
        assert!(error.contains(path), "{error}");
    }
}
