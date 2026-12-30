#[path = "gltf_fixture/clip_name_model.rs"]
mod clip_name_model;
#[path = "gltf_fixture/glb.rs"]
mod glb;

use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Name, Transform3D, Vec3, World};
use phi_scene::{
    spawn_prefab, ChildOf, GltfLoader, Model, PrefabDocument, PrefabInstanceNode, PrefabLibrary,
};
use serde_json::json;

const MODEL: &str = "assets/models/actor.glb";
const PREFAB: &str = "prefabs/actor.pfb";

fn model_world() -> World {
    let (root, bytes) = clip_name_model::model_with_clip_names(&[Some("Move")]);
    load_model(root, bytes)
}

fn load_model(root: serde_json::Value, bytes: Vec<u8>) -> World {
    let reader = MemoryReader::default();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world
}

#[test]
fn a_prefab_entity_attaches_to_its_sibling_models_bone() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 17,
        "root": {
            "name": "Character",
            "children": [
                {
                    "name": "Mount",
                    "bone_attachment": {"model": "Body", "bone": "Tip"},
                    "transform3d": {"position": [0.25, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
                },
                {"model": MODEL, "name": "Body"}
            ]
        }
    }))
    .unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({"prefab": PREFAB})).unwrap();
    let mut world = model_world();
    let root = spawn_prefab(&mut world, &library, &instance, None).unwrap();
    let entities = phi_scene::descendants(&world, root);
    let named = |name: &str| {
        *entities
            .iter()
            .find(|&&entity| {
                world
                    .get_component::<Name>(entity)
                    .is_some_and(|n| n.0 == name)
            })
            .unwrap()
    };
    let mount = named("Mount");
    assert_eq!(
        world.get_component::<ChildOf>(mount).unwrap().parent(),
        named("Tip")
    );
    assert_eq!(
        world.get_component::<Transform3D>(mount).unwrap().position,
        Vec3::new(0.25, 0.0, 0.0)
    );
}

fn attachment_node(name: &str, model: &str, bone: &str) -> serde_json::Value {
    json!({
        "name": name,
        "bone_attachment": {"model": model, "bone": bone},
        "transform3d": {"position": [0.25, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
    })
}

fn model_node(name: &str) -> serde_json::Value {
    json!({
        "model": MODEL, "name": name,
        "transform3d": {"position": [2, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
    })
}

fn scene_with_children(children: serde_json::Value) -> phi_scene::SceneDocument {
    serde_json::from_value(json!({
        "version": 16,
        "entities": [{"name": "Character", "children": children}]
    }))
    .unwrap()
}

fn named(world: &World, name: &str) -> phi_core::Entity {
    world
        .entities()
        .into_iter()
        .find(|&entity| {
            world
                .get_component::<Name>(entity)
                .is_some_and(|n| n.0 == name)
        })
        .unwrap()
}

#[test]
fn a_scene_mount_follows_the_bone_and_exports_in_its_original_sibling_order() {
    use phi_scene::{export_scene, load_scene_into_world, GlobalTransform3D};
    let scene = scene_with_children(json!([
        {"name": "Before"},
        attachment_node("Mount", "Body", "Tip"),
        model_node("Body"),
        {"name": "Between"},
        attachment_node("Second", "Body", "Tip"),
        {"name": "After"}
    ]));
    let mut world = model_world();
    load_scene_into_world(&mut world, &scene).unwrap();
    let mount = named(&world, "Mount");
    let tip = named(&world, "Tip");
    assert_eq!(world.get_component::<ChildOf>(mount).unwrap().parent(), tip);
    let bone_world = world.get_component::<GlobalTransform3D>(tip).unwrap().0;
    let mount_world = world.get_component::<GlobalTransform3D>(mount).unwrap().0;
    assert_eq!(
        mount_world.translation,
        bone_world.transform_point3a(Vec3::new(0.25, 0., 0.).into())
    );
    let expected = serde_json::to_value(&scene).unwrap();
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(exported["entities"], expected["entities"]);
}

#[test]
fn a_scene_root_mount_exports_beside_the_model() {
    use phi_scene::{export_scene, load_scene_into_world, SceneDocument};
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 16,
        "entities": [
            attachment_node("Mount", "Body", "Tip"),
            model_node("Body"),
            {"name": "Other"}
        ]
    }))
    .unwrap();
    let mut world = model_world();
    load_scene_into_world(&mut world, &scene).unwrap();
    assert_eq!(
        world
            .get_component::<ChildOf>(named(&world, "Mount"))
            .unwrap()
            .parent(),
        named(&world, "Tip")
    );
    let expected = serde_json::to_value(&scene).unwrap();
    let exported = export_scene(&world).unwrap();
    assert_eq!(
        serde_json::to_value(&exported).unwrap()["entities"],
        expected["entities"]
    );
    load_scene_into_world(&mut world, &exported).unwrap();
    assert_eq!(
        serde_json::to_value(export_scene(&world).unwrap()).unwrap()["entities"],
        expected["entities"]
    );
}

#[test]
fn invalid_attachment_references_do_not_replace_the_live_scene() {
    use phi_scene::load_scene_into_world;
    for (children, suffix) in [
        (json!([attachment_node("Mount", "Body", "Tip")]), "model"),
        (
            json!([
                attachment_node("Mount", "Body", "Tip"),
                model_node("Body"),
                model_node("Body")
            ]),
            "model",
        ),
        (
            json!([
                attachment_node("Mount", "Body", "Absent"),
                model_node("Body")
            ]),
            "bone",
        ),
        (
            json!([attachment_node("Mount", "Body", "Tip"), {"children":[model_node("Body")]}]),
            "model",
        ),
    ] {
        let scene = scene_with_children(children);
        let mut world = model_world();
        let previous = world.spawn();
        let error = load_scene_into_world(&mut world, &scene)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(&format!("entities[0].children[0].bone_attachment.{suffix}")),
            "{error}"
        );
        assert_eq!(world.entities(), [previous]);
    }
}

#[test]
fn a_prefab_reference_error_has_its_file_node_path_and_leaves_the_world_unchanged() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 16,
        "root": {"children":[attachment_node("Mount", "Body", "Absent"), model_node("Body")]}
    }))
    .unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance = serde_json::from_value(json!({"prefab": PREFAB})).unwrap();
    let mut world = model_world();
    let previous = world.spawn();
    let error = spawn_prefab(&mut world, &library, &instance, None)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("root.children[0].bone_attachment.bone"),
        "{error}"
    );
    assert_eq!(world.entities(), [previous]);
}

#[test]
fn attachment_schema_and_physics_errors_name_the_field() {
    for (field, value) in [
        ("bone_attachment.bones", json!("Tip")),
        ("body", json!({"kind": "dynamic"})),
        ("character_body", json!({})),
    ] {
        let mut mount = attachment_node("Mount", "Body", "Tip");
        if field == "bone_attachment.bones" {
            mount["bone_attachment"]["bones"] = value;
        } else {
            mount[field] = value;
        }
        let children = json!([mount, model_node("Body")]);
        let scene = json!({"version": 16, "entities": [{"children": children.clone()}]});
        let scene_error = serde_json::from_value::<phi_scene::SceneDocument>(scene)
            .unwrap_err()
            .to_string();
        assert!(
            scene_error.contains(&format!("entities[0].children[0].{field}")),
            "{scene_error}"
        );
        let prefab = json!({"version": 16, "root": {"children": children}});
        let prefab_error = serde_json::from_value::<PrefabDocument>(prefab)
            .unwrap_err()
            .to_string();
        assert!(
            prefab_error.contains(&format!("root.children[0].{field}")),
            "{prefab_error}"
        );
    }
}

#[test]
fn expanded_prefab_order_matches_the_live_reparented_tree() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 16,
        "root": {
            "name": "Character",
            "children": [
                attachment_node("FirstMount", "Body", "Tip"),
                model_node("Body"),
                {"name": "Other"},
                attachment_node("LastMount", "Body", "Tip")
            ]
        }
    }))
    .unwrap();
    let mut world = model_world();
    let expanded = prefab.expanded_nodes(&mut world).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance = serde_json::from_value(json!({"prefab": PREFAB})).unwrap();
    let root = spawn_prefab(&mut world, &library, &instance, None).unwrap();
    let entities: Vec<_> = std::iter::once(root)
        .chain(phi_scene::descendants(&world, root))
        .collect();
    assert_eq!(expanded.len(), entities.len());
    for (index, (node, entity)) in expanded.iter().zip(&entities).enumerate() {
        assert_eq!(
            node.entity.name.as_deref(),
            world.get_component::<Name>(*entity).map(|n| n.0.as_str())
        );
        let actual = world.get_component::<ChildOf>(*entity).map(ChildOf::parent);
        assert_eq!(
            node.parent_index.map(|parent| entities[parent]),
            actual,
            "expanded node {index}"
        );
        assert!(node.parent_index.is_none_or(|parent| parent < index));
    }
}

#[test]
fn an_attachment_without_an_offset_has_an_identity_transform() {
    use phi_scene::{export_scene, load_scene_into_world, world_transform_3d};
    let scene = scene_with_children(json!([
        {"name":"Mount", "bone_attachment":{"model":"Body", "bone":"Tip"}},
        model_node("Body")
    ]));
    let mut world = model_world();
    load_scene_into_world(&mut world, &scene).unwrap();
    let mount = named(&world, "Mount");
    let tip = named(&world, "Tip");
    assert_eq!(
        world.get_component::<Transform3D>(mount),
        Some(&Transform3D::default())
    );
    assert_eq!(
        world_transform_3d(&world, mount),
        world_transform_3d(&world, tip)
    );
    assert_eq!(
        serde_json::to_value(export_scene(&world).unwrap()).unwrap()["entities"],
        serde_json::to_value(&scene).unwrap()["entities"]
    );
}

#[test]
fn a_script_can_attach_a_model_and_export_it_in_a_mount() {
    use phi_scene::{
        export_scene, load_scene_into_world, set_parent, world_transform_3d, KeepTransform,
    };
    let scene = scene_with_children(json!([model_node("Body"), model_node("Accessory")]));
    let mut world = model_world();
    load_scene_into_world(&mut world, &scene).unwrap();
    let body = named(&world, "Body");
    let tip = phi_scene::descendants(&world, body)
        .into_iter()
        .find(|&entity| {
            world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "Tip")
        })
        .unwrap();
    let accessory = named(&world, "Accessory");
    set_parent(&mut world, accessory, Some(tip), KeepTransform::Local).unwrap();
    let before = world_transform_3d(&world, accessory);
    let exported = export_scene(&world).unwrap();
    let json = serde_json::to_value(&exported).unwrap();
    let children = json["entities"][0]["children"].as_array().unwrap();
    assert_eq!(children.len(), 2);
    assert_eq!(
        children[1]["bone_attachment"],
        json!({"model":"Body","bone":"Tip"})
    );
    assert_eq!(children[1]["children"][0]["model"], MODEL);
    load_scene_into_world(&mut world, &exported).unwrap();
    let attachment = named(&world, "Accessory");
    assert_eq!(world_transform_3d(&world, attachment), before);
    let mount = world.get_component::<ChildOf>(attachment).unwrap().parent();
    let bone = world.get_component::<ChildOf>(mount).unwrap().parent();
    assert_eq!(world.get_component::<Name>(bone).unwrap().0, "Tip");
}

#[test]
fn duplicate_bone_names_resolve_in_file_order_even_after_live_tree_changes() {
    use phi_scene::{export_scene, load_scene_into_world, set_parent, KeepTransform, SceneError};
    let (mut root, bytes) = clip_name_model::model_with_clip_names(&[Some("Move")]);
    root["nodes"].as_array_mut().unwrap().extend([
        json!({"name":"OtherBranch", "children":[4]}),
        json!({"name":"Tip"}),
    ]);
    root["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!(3));
    let mut world = load_model(root, bytes);
    let scene = scene_with_children(json!([
        attachment_node("Mount", "Body", "Tip"),
        model_node("Body")
    ]));
    load_scene_into_world(&mut world, &scene).unwrap();
    let body = named(&world, "Body");
    let tips: Vec<_> = phi_scene::descendants(&world, body)
        .into_iter()
        .filter(|&entity| {
            world
                .get_component::<Name>(entity)
                .is_some_and(|n| n.0 == "Tip")
        })
        .collect();
    assert_eq!(tips.len(), 2);
    let mount = named(&world, "Mount");
    assert_eq!(
        world.get_component::<ChildOf>(mount).unwrap().parent(),
        tips[0]
    );

    let armature = named(&world, "Armature");
    set_parent(&mut world, armature, Some(body), KeepTransform::Local).unwrap();
    set_parent(&mut world, mount, Some(tips[1]), KeepTransform::Local).unwrap();
    assert!(
        matches!(export_scene(&world), Err(SceneError::AmbiguousExportBone { model, bone }) if model == "Body" && bone == "Tip")
    );
}

#[test]
fn export_refuses_a_body_reparented_under_a_bone() {
    use phi_scene::{export_scene, load_scene_into_world, set_parent, KeepTransform, SceneError};
    for (field, value) in [
        ("body", json!({"kind": "dynamic"})),
        ("character_body", json!({})),
    ] {
        let mount = json!({
            "name": "Mount",
            "transform3d": {"position": [0.25, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
            "collider3d": {},
            field: value
        });
        let scene = scene_with_children(json!([mount, model_node("Body")]));
        let mut world = model_world();
        load_scene_into_world(&mut world, &scene).unwrap();
        let mount = named(&world, "Mount");
        let tip = named(&world, "Tip");
        set_parent(&mut world, mount, Some(tip), KeepTransform::Local).unwrap();
        let error = export_scene(&world).unwrap_err();
        assert!(matches!(error, SceneError::Physics(_)));
        let place = format!("entity {} \"Mount\".{field}: ", mount.to_u64());
        assert!(error.to_string().starts_with(&place), "{error}");
    }
}

#[test]
fn an_implicit_3d_mount_cannot_have_only_a_2d_collider() {
    use phi_scene::{load_scene_into_world, SceneDocument, SceneNode};
    let mount = json!({
        "name": "Mount", "bone_attachment": {"model": "Body", "bone": "Tip"},
        "collider2d": {}
    });
    let scene_json = json!({"version": 17, "entities": [mount.clone(), model_node("Body")]});
    let error = serde_json::from_value::<SceneDocument>(scene_json)
        .unwrap_err()
        .to_string();
    assert!(error.contains("entities[0].collider2d"), "{error}");
    let prefab_json = json!({"version": 17, "root": {"children": [mount, model_node("Body")]}});
    let error = serde_json::from_value::<PrefabDocument>(prefab_json)
        .unwrap_err()
        .to_string();
    assert!(error.contains("root.children[0].collider2d"), "{error}");

    let mut scene: SceneDocument = serde_json::from_value(json!({
        "version": 17,
        "entities": [{"bone_attachment": {"model": "Body", "bone": "Tip"}}, model_node("Body")]
    }))
    .unwrap();
    let SceneNode::Entity(entity) = &mut scene.entities[0] else {
        panic!("expected an entity node");
    };
    entity.collider2d = Some(serde_json::from_value(json!({})).unwrap());
    let mut world = model_world();
    let previous = world.spawn();
    let error = load_scene_into_world(&mut world, &scene)
        .unwrap_err()
        .to_string();
    assert!(error.contains("entities[0].collider2d"), "{error}");
    assert_eq!(world.entities(), [previous]);
}

#[test]
fn export_refuses_a_live_mount_without_a_3d_transform() {
    use phi_scene::{
        export_scene, load_scene_into_world, set_parent, world_transform_3d, KeepTransform,
    };
    let scene = scene_with_children(json!([
        {"name":"Mount", "children":[
            {"name":"Marker", "transform3d":{"position":[0.5,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}}
        ]},
        model_node("Body")
    ]));
    let mut world = model_world();
    load_scene_into_world(&mut world, &scene).unwrap();
    let mount = named(&world, "Mount");
    let tip = named(&world, "Tip");
    set_parent(&mut world, mount, Some(tip), KeepTransform::Local).unwrap();
    assert_eq!(
        world_transform_3d(&world, named(&world, "Marker"))
            .unwrap()
            .0
            .translation
            .x,
        0.5
    );
    let error = export_scene(&world).unwrap_err().to_string();
    assert!(
        error.contains(&format!("entity {}", mount.to_u64())) && error.contains("3D transform"),
        "{error}"
    );
}

#[test]
fn export_refuses_a_mount_when_its_bone_is_detached_from_the_model() {
    use phi_scene::{export_scene, load_scene_into_world, set_parent, KeepTransform};
    let scene = scene_with_children(json!([
        attachment_node("Mount", "Body", "Tip"),
        model_node("Body"),
        {"name":"Detached"}
    ]));
    let mut world = model_world();
    load_scene_into_world(&mut world, &scene).unwrap();
    let mount = named(&world, "Mount");
    let tip = named(&world, "Tip");
    let detached = named(&world, "Detached");
    set_parent(&mut world, tip, Some(detached), KeepTransform::Local).unwrap();
    let error = export_scene(&world).unwrap_err().to_string();
    assert!(
        error.contains(&format!("entity {}", mount.to_u64())) && error.contains("model"),
        "{error}"
    );
}

#[path = "bone_attachment/mount_lifecycle.rs"]
mod mount_lifecycle;

/// The mount moves below its bone at the end of the load. The rest pose must have the bone in it.
#[test]
fn a_joint_below_a_bone_mount_starts_in_its_rest_pose() {
    let mut mount = attachment_node("Mount", "Body", "Tip");
    mount["children"] = json!([{
        "transform3d": {"position": [0, 0.5, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
        "body": {"kind": "dynamic"},
        "joint": {"kind": "ball"}
    }]);
    let character = json!({
        "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
        "body": {"kind": "kinematic"},
        "children": [mount, model_node("Body")]
    });
    let assert_at_rest = |world: &World| {
        let file = serde_json::to_value(phi_scene::export_scene(world).unwrap()).unwrap();
        let nodes = file["entities"][0]["children"].as_array().unwrap();
        let mount = nodes.iter().find(|node| node["name"] == "Mount").unwrap();
        assert_eq!(mount["children"][0]["joint"], json!({"kind": "ball"}));
    };

    let scene = json!({"version": 24, "entities": [character.clone()]});
    let mut world = model_world();
    phi_scene::load_scene_into_world(&mut world, &serde_json::from_value(scene).unwrap()).unwrap();
    assert_at_rest(&world);

    let prefab = serde_json::from_value(json!({"version": 24, "root": character})).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance = serde_json::from_value(json!({"prefab": PREFAB})).unwrap();
    let mut world = model_world();
    spawn_prefab(&mut world, &library, &instance, None).unwrap();
    assert_at_rest(&world);
}

/// A script mounts a model on the bone of another model. The export puts the mounted model in a
/// mount, and the joint below an attachment of the mounted model still has the body of the root.
#[test]
fn a_joint_below_a_mounted_model_exports_with_the_body_above_the_mount() {
    use phi_scene::{export_scene, load_scene_into_world, set_parent, KeepTransform};
    let mut grip = attachment_node("Grip", "Accessory", "Tip");
    grip["children"] = json!([{
        "name": "Charm",
        "transform3d": {"position": [0, 0.5, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
        "body": {"kind": "dynamic"},
        "joint": {"kind": "ball"}
    }]);
    let scene = json!({"version": 24, "entities": [{
        "name": "Character",
        "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
        "body": {"kind": "kinematic"},
        "children": [model_node("Body"), model_node("Accessory"), grip]
    }]});
    let mut world = model_world();
    load_scene_into_world(&mut world, &serde_json::from_value(scene).unwrap()).unwrap();
    let tip = phi_scene::descendants(&world, named(&world, "Body"))
        .into_iter()
        .find(|&entity| {
            world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "Tip")
        })
        .unwrap();
    let accessory = named(&world, "Accessory");
    set_parent(&mut world, accessory, Some(tip), KeepTransform::Local).unwrap();
    let exported = export_scene(&world).unwrap();
    load_scene_into_world(&mut world, &exported).unwrap();
}
