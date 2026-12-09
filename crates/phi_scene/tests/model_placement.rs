mod gltf_fixture;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Name, World};
use phi_scene::{load_scene_into_world, Children, GltfLoader, Model, SceneDocument};
use serde_json::json;

const FILE: &str = "assets/models/assembly.glb";

fn model_world() -> World {
    model_world_with_name("Body")
}

fn model_world_with_name(name: &str) -> World {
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
        {"name": name, "mesh": 0, "translation": [1, 2, 3], "children": [1]},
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

#[test]
fn model_nodes_keep_the_local_transforms_and_primitive_materials() {
    use phi_core::{Transform3D, Vec3};
    use phi_scene::{AlphaMode, Mesh3D, ModelInstance};

    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 15,
        "entities": [{
            "model": format!("{FILE}#Scene0"),
            "tag": "prop",
            "transform3d": {"position": [3, 0, 0]},
            "hidden": true
        }]
    }))
    .unwrap();
    let mut world = model_world();
    let entities = load_scene_into_world(&mut world, &scene).unwrap();
    assert_eq!(entities.len(), 6);
    assert_eq!(
        world
            .get_component::<ModelInstance>(entities[0])
            .unwrap()
            .path
            .to_string(),
        format!("{FILE}#Scene0")
    );
    assert_eq!(
        world
            .get_component::<Transform3D>(entities[0])
            .unwrap()
            .position,
        Vec3::new(3.0, 0.0, 0.0)
    );
    assert_eq!(
        world
            .get_component::<Transform3D>(entities[1])
            .unwrap()
            .position,
        Vec3::new(1.0, 2.0, 3.0)
    );
    assert_eq!(
        world
            .get_component::<Transform3D>(entities[2])
            .unwrap()
            .scale,
        Vec3::splat(2.0)
    );
    let body = world.get_component::<Mesh3D>(entities[1]).unwrap();
    assert!(!body.visible);
    assert_eq!(body.material.alpha_mode, AlphaMode::Mask);
    assert_eq!(body.material.alpha_cutoff, 0.25);
    assert_eq!(body.material.albedo.to_array(), [0.2, 0.4, 0.6, 0.8]);
    assert!(world.get_component::<Mesh3D>(entities[2]).is_none());
    let children = world
        .get_component::<Children>(entities[2])
        .unwrap()
        .as_slice();
    assert_eq!(children, &entities[3..5]);
    for (index, &entity) in children.iter().enumerate() {
        assert_eq!(
            world.get_component::<Name>(entity).unwrap().0,
            format!("Arm.primitive{index}")
        );
        let mesh = world.get_component::<Mesh3D>(entity).unwrap();
        assert!(!mesh.visible);
        assert_eq!(mesh.material.metallic, 1.0);
        assert_eq!(mesh.material.roughness, 1.0);
        assert_eq!(mesh.material.emissive_strength, 1.0);
    }
}

#[test]
fn export_keeps_the_model_path_and_the_changed_root_values() {
    use phi_core::{Tag, Transform3D, Vec3};
    use phi_scene::export_scene;

    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 15,
        "entities": [{"model": FILE, "name": "Assembly", "hidden": true}]
    }))
    .unwrap();
    let mut world = model_world();
    let root = load_scene_into_world(&mut world, &scene).unwrap()[0];
    world.insert_component(root, Name("Changed".into()));
    world.insert_component(root, Tag("model".into()));
    world.insert_component(root, Transform3D::from_xyz(4.0, 1.0, -2.0));
    let exported = export_scene(&world).unwrap();
    let json = serde_json::to_value(&exported).unwrap();
    assert_eq!(json["version"], 16);
    let node = &json["entities"][0];
    assert_eq!(node["model"], FILE);
    assert_eq!(node["name"], "Changed");
    assert_eq!(node["tag"], "model");
    assert_eq!(node["transform3d"]["position"], json!([4.0, 1.0, -2.0]));
    assert_eq!(node["hidden"], true);
    assert!(node.get("children").is_none());
    assert!(node.get("mesh3d").is_none());
    let exported: SceneDocument = serde_json::from_value(json).unwrap();
    let tree = load_scene_into_world(&mut world, &exported).unwrap();
    assert_eq!(tree.len(), 6);
    assert_eq!(
        world
            .get_component::<Transform3D>(tree[0])
            .unwrap()
            .position,
        Vec3::new(4.0, 1.0, -2.0)
    );
}

#[test]
fn model_nodes_refuse_entity_fields_and_non_model_paths() {
    for (field, value) in [
        ("children", json!([])),
        ("scripts", json!([])),
        ("props", json!({})),
        ("transform2d", json!({})),
    ] {
        let mut node = json!({"model": FILE});
        node[field] = value;
        let error =
            serde_json::from_value::<SceneDocument>(json!({"version": 15, "entities": [node]}))
                .unwrap_err()
                .to_string();
        assert!(error.contains(&format!("entities[0].{field}")), "{error}");
    }
    for path in [
        "assets/image.png",
        "assets/models/assembly.glb#Mesh0/Primitive0",
    ] {
        let error = serde_json::from_value::<SceneDocument>(
            json!({"version": 15, "entities": [{"model": path}]}),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("entities[0].model") && error.contains(path),
            "{error}"
        );
    }
}

#[test]
fn a_not_ready_model_cannot_change_the_world() {
    use phi_scene::{spawn_model, ModelInstanceNode, SceneError};
    let node: ModelInstanceNode = serde_json::from_value(json!({"model": FILE})).unwrap();
    let mut world = World::new();
    let previous = world.spawn();
    let error = spawn_model(&mut world, &node, None).unwrap_err();
    assert!(matches!(error, SceneError::AssetNotReady(path) if path == FILE));
    let scene =
        serde_json::from_value(json!({"version": 15, "entities": [{"model": FILE}]})).unwrap();
    assert!(
        matches!(load_scene_into_world(&mut world, &scene), Err(phi_scene::ScenePrepareError::Assets(SceneError::AssetNotReady(path))) if path == FILE)
    );
    assert_eq!(world.entities(), [previous]);
}

#[test]
fn a_model_in_a_prefab_is_held_and_expanded() {
    use phi_asset::AssetPath;
    use phi_scene::{ModelInstance, PrefabDocument, PrefabLibrary};
    use std::collections::BTreeMap;
    let path = format!("{FILE}#Scene0");
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 15,
        "root": {"name": "Holder", "children": [{"model": path, "name": "Model"}]}
    }))
    .unwrap();
    assert_eq!(
        prefab.asset_paths(),
        [AssetPath::new(&path).unwrap()].into_iter().collect()
    );
    let library = PrefabLibrary::new(BTreeMap::from([(
        "prefabs/assembly.pfb".to_owned(),
        prefab,
    )]))
    .unwrap();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 15,
        "entities": [{"prefab": "prefabs/assembly.pfb"}]
    }))
    .unwrap();
    assert_eq!(
        scene.asset_paths(&library).unwrap(),
        [AssetPath::new(&path).unwrap()].into_iter().collect()
    );
    let mut world = model_world();
    world.insert_resource(library);
    let tree = load_scene_into_world(&mut world, &scene).unwrap();
    assert_eq!(tree.len(), 7);
    assert_eq!(world.get_component::<Name>(tree[0]).unwrap().0, "Holder");
    assert_eq!(
        world.get_component::<Children>(tree[0]).unwrap().as_slice(),
        &[tree[1]]
    );
    assert_eq!(
        world
            .get_component::<ModelInstance>(tree[1])
            .unwrap()
            .path
            .to_string(),
        path
    );
}

#[test]
fn a_model_can_be_the_root_of_a_prefab() {
    use phi_scene::{ModelInstance, PrefabDocument, PrefabLibrary};
    use std::collections::BTreeMap;
    let prefab: PrefabDocument =
        serde_json::from_value(json!({"version": 15, "root": {"model": FILE}})).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(
        "prefabs/assembly.pfb".to_owned(),
        prefab,
    )]))
    .unwrap();
    let scene: SceneDocument = serde_json::from_value(
        json!({"version": 15, "entities": [{"prefab":"prefabs/assembly.pfb", "name":"Placed"}]}),
    )
    .unwrap();
    let mut world = model_world();
    world.insert_resource(library);
    let entities = load_scene_into_world(&mut world, &scene).unwrap();
    assert_eq!(entities.len(), 6);
    assert_eq!(
        world.get_component::<Name>(entities[0]).unwrap().0,
        "Placed"
    );
    assert!(world.get_component::<ModelInstance>(entities[0]).is_some());
}

#[test]
fn a_prepared_model_must_match_the_target_asset_store() {
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 16,
        "entities": [{"model": FILE}]
    }))
    .unwrap();
    let mut source = model_world();
    let prepared = scene.prepare(&mut source).unwrap();
    let mut target = model_world_with_name("Different model");
    let kept = target.spawn();

    let error = prepared.load(&mut target).unwrap_err();
    assert!(matches!(error, phi_scene::SceneError::PreparedModelMismatch(path) if path == FILE));
    assert_eq!(target.entities(), vec![kept]);
}
