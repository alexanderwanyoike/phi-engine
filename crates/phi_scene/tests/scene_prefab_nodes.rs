use phi_scene::SceneDocument;
use serde_json::json;

#[test]
fn a_scene_reads_and_writes_instance_nodes_among_entity_nodes() {
    let nodes = json!([
        { "prefab": "prefabs/room.pfb", "name": "First room" },
        { "name": "Group", "children": [
            { "name": "Beacon" },
            { "prefab": "prefabs/door.pfb", "transform2d": { "z": 3.0 } }
        ] }
    ]);
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 4,
        "entities": nodes
    }))
    .expect("a scene can place a prefab next to an entity");
    let encoded = serde_json::to_value(scene).unwrap();
    assert_eq!(encoded["version"], phi_scene::SCENE_VERSION);
    assert_eq!(encoded["entities"], nodes);
}

#[test]
fn a_scene_places_a_prefab_under_a_parent_and_changes_only_its_root() {
    use phi_core::{Name, Quat, Tag, Transform2D, Transform3D, Vec2, Vec3, World};
    use phi_scene::{
        load_scene_into_world, ChildOf, GlobalTransform2D, PrefabInstance, ScriptComponents,
    };

    let prefab = json!({
        "version": 4,
        "root": {
            "name": "Door",
            "tag": "timber",
            "transform2d": { "position": [1, 0], "rotation": 0, "scale": [1, 1], "z": 2 },
            "transform3d": { "position": [0, 2, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
            "scripts": [{ "component": "Door", "props": { "speed": 2, "locked": true } }],
            "children": [{ "name": "Hinge", "scripts": [{ "component": "Door", "props": { "speed": 10 } }] }]
        }
    });
    let library = prefab_library(prefab);
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 8,
        "entities": [{
            "name": "Parent",
            "transform2d": { "position": [10, 0], "rotation": 0, "scale": [2, 2], "z": 1 },
            "children": [{
                "prefab": "prefabs/door.pfb",
                "name": "Entrance",
                "tag": "exit",
                "transform2d": { "z": 4 },
                "transform3d": { "rotation": [0, 2, 0, 0], "scale": [2, 3, 4] },
                "props": { "Door": { "speed": 5 } }
            }, { "name": "Light" }]
        }]
    }))
    .unwrap();
    let mut world = World::new();
    world.insert_resource(library);

    let entities = load_scene_into_world(&mut world, &scene).unwrap();

    let [parent, root, hinge, light] = entities[..] else {
        panic!("scene entity order: {entities:?}")
    };
    let name = |entity| world.get_component::<Name>(entity).unwrap().0.as_str();
    assert_eq!(
        [name(parent), name(root), name(hinge), name(light)],
        ["Parent", "Entrance", "Hinge", "Light"]
    );
    assert_eq!(world.get_component::<Tag>(root).unwrap().0, "exit");
    assert_eq!(
        world.get_component::<ChildOf>(root).unwrap().parent(),
        parent
    );
    assert_eq!(
        world.get_component::<ChildOf>(hinge).unwrap().parent(),
        root
    );
    assert_eq!(
        world.get_component::<PrefabInstance>(root).unwrap().path,
        "prefabs/door.pfb"
    );
    let local2 = world.get_component::<Transform2D>(root).unwrap();
    assert_eq!(local2.position, Vec2::X);
    assert_eq!(local2.z, 4.0);
    let global2 = world.get_component::<GlobalTransform2D>(root).unwrap();
    assert_eq!(global2.affine.translation, Vec2::new(12.0, 0.0));
    assert_eq!(global2.z, 5.0);
    let local3 = world.get_component::<Transform3D>(root).unwrap();
    assert_eq!(local3.position, Vec3::new(0.0, 2.0, 0.0));
    assert_eq!(local3.rotation, Quat::from_xyzw(0.0, 1.0, 0.0, 0.0));
    assert_eq!(local3.scale, Vec3::new(2.0, 3.0, 4.0));
    let props = |entity| &world.get_component::<ScriptComponents>(entity).unwrap().0[0].props;
    assert_eq!(props(root)["speed"], 5);
    assert_eq!(props(root)["locked"], true);
    assert_eq!(props(hinge)["speed"], 10);
}

#[test]
fn a_bad_instance_field_reports_its_path_in_the_scene() {
    for (node, field) in [
        (
            json!({ "prefab": "prefabs/door.pfb", "transform3d": { "rotation": [0, 0, 0, 0] } }),
            "transform3d.rotation",
        ),
        (json!({ "prefab": null }), "prefab"),
        (
            json!({ "prefab": "prefabs/door.pfb", "children": [] }),
            "children",
        ),
        (
            json!({ "prefab": "prefabs/door.pfb", "mesh3d": {} }),
            "mesh3d",
        ),
        (
            json!({ "prefab": "prefabs/door.pfb", "transform3d": { "position": false } }),
            "transform3d.position",
        ),
        (
            json!({ "prefab": "prefabs/door.pfb", "props": { "Door": false } }),
            "props.Door",
        ),
    ] {
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version": 8,
            "entities": [{ "children": [node] }]
        }))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains(&format!("entities[0].children[0].{field}")),
            "{error}"
        );
    }
}

#[test]
fn a_bad_prefab_placement_keeps_the_old_scene() {
    use phi_core::{Name, World};
    use phi_scene::{load_scene_into_world, Camera2D};

    let mut world = World::new();
    let old = world.spawn();
    world.insert_component(old, Name("Old scene".into()));
    world.insert_resource(Camera2D {
        half_height: 20.0,
        ..Default::default()
    });
    world.insert_resource(prefab_library(json!({ "version": 4, "root": {} })));

    for (node, message) in [
        (
            json!({ "prefab": "prefabs/missing.pfb" }),
            "prefabs/missing.pfb",
        ),
        (
            json!({ "prefab": "../outside.pfb" }),
            "not a path in the project",
        ),
        (
            json!({ "prefab": "prefabs/door.pfb", "props": { "Door": { "speed": 4 } } }),
            "no component Door",
        ),
    ] {
        let scene = serde_json::from_value::<SceneDocument>(json!({
            "version": 8,
            "entities": [{ "name": "New entity" }, { "children": [node] }]
        }))
        .unwrap();

        let error = load_scene_into_world(&mut world, &scene)
            .unwrap_err()
            .to_string();
        assert!(error.contains(message), "{error}");
        assert_eq!(world.entities(), vec![old]);
        assert_eq!(world.get_component::<Name>(old).unwrap().0, "Old scene");
        assert_eq!(world.get_resource::<Camera2D>().unwrap().half_height, 20.0);
    }
}

#[test]
fn empty_overrides_do_not_add_transforms_to_a_prefab() {
    use phi_core::{Transform2D, Transform3D, World};
    use phi_scene::load_scene_into_world;

    let mut world = World::new();
    world.insert_resource(prefab_library(json!({ "version": 4, "root": {} })));
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 8,
        "entities": [{ "prefab": "prefabs/door.pfb", "transform2d": {}, "transform3d": {} }]
    }))
    .unwrap();

    let root = load_scene_into_world(&mut world, &scene).unwrap()[0];

    assert!(world.get_component::<Transform2D>(root).is_none());
    assert!(world.get_component::<Transform3D>(root).is_none());
}

fn prefab_library(prefab: serde_json::Value) -> phi_scene::PrefabLibrary {
    phi_scene::PrefabLibrary::new(std::collections::BTreeMap::from([(
        "prefabs/door.pfb".to_owned(),
        serde_json::from_str(&prefab.to_string()).unwrap(),
    )]))
    .unwrap()
}

#[test]
fn spawning_a_prefab_under_a_removed_parent_gives_the_hierarchy_error() {
    use phi_core::World;
    use phi_scene::{spawn_prefab, HierarchyError, SceneError};

    let mut world = World::new();
    let parent = world.spawn();
    world.despawn(parent);
    let library = prefab_library(json!({ "version": 4, "root": {} }));
    let instance = serde_json::from_value(json!({ "prefab": "prefabs/door.pfb" })).unwrap();

    let error = spawn_prefab(&mut world, &library, &instance, Some(parent)).unwrap_err();

    assert!(matches!(
        error,
        SceneError::Hierarchy(HierarchyError::ParentNotFound(id)) if id == parent.to_u64()
    ));
    assert!(world.entities().is_empty());
}

#[test]
fn a_prefab_placement_sets_the_given_engine_component_properties() {
    use phi_core::{Color, World};
    use phi_scene::{load_scene_into_world, PointLight, PointLightFile, Sprite2D, SpriteFile};

    let mut world = World::new();
    world.insert_resource(prefab_library(json!({
        "version": 4,
        "root": {
            "point_light": PointLightFile::new(Color::WHITE, 2.0, 8.0),
            "sprite2d": SpriteFile::default()
        }
    })));
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 8,
        "entities": [{
            "prefab": "prefabs/door.pfb",
            "props": {
                "PointLight": { "intensity": 3.0 },
                "Sprite2D": { "visible": false }
            }
        }, { "prefab": "prefabs/door.pfb" }]
    }))
    .unwrap();

    let roots = load_scene_into_world(&mut world, &scene).unwrap();
    let light = world.get_component::<PointLight>(roots[0]).unwrap();
    assert_eq!(*light, PointLight::new(Color::WHITE, 3.0, 8.0));
    assert!(!world.get_component::<Sprite2D>(roots[0]).unwrap().visible);
    assert_eq!(
        world
            .get_component::<PointLight>(roots[1])
            .unwrap()
            .intensity,
        2.0
    );
    assert!(world.get_component::<Sprite2D>(roots[1]).unwrap().visible);
}

#[test]
fn an_invalid_engine_component_property_keeps_the_current_scene() {
    use phi_core::{Color, World};
    use phi_scene::{load_scene_into_world, PointLightFile};

    let mut world = World::new();
    let old = world.spawn();
    world.insert_resource(prefab_library(json!({
        "version": 4,
        "root": { "point_light": PointLightFile::new(Color::WHITE, 2.0, 8.0) }
    })));
    for (field, props) in [
        ("radius", json!({ "radius": "far" })),
        ("radius_m", json!({ "radius_m": 12 })),
        ("intensity", json!({ "intensity": 1e100 })),
        ("color", json!({ "color": [1e100, 1, 1, 1] })),
        (
            "color.alpha",
            json!({ "color": { "r": 1, "g": 1, "b": 1, "a": 1, "alpha": 0 } }),
        ),
    ] {
        let scene = serde_json::from_value::<SceneDocument>(json!({
            "version": 8,
            "entities": [{ "prefab": "prefabs/door.pfb", "props": { "PointLight": props } }]
        }))
        .unwrap();

        let error = load_scene_into_world(&mut world, &scene)
            .unwrap_err()
            .to_string();

        assert!(
            error.contains(&format!("props.PointLight.{field}")),
            "{error}"
        );
        assert_eq!(world.entities(), vec![old]);
    }
}

#[test]
fn invalid_prefab_physics_leaves_the_active_scene_unchanged() {
    use phi_core::World;
    use phi_scene::load_scene_into_world;

    for (root, placement, field) in [
        (
            json!({"children":[{"collider3d":{"layers":["absent"]}}]}),
            json!({"prefab":"prefabs/door.pfb"}),
            "root.children[0].collider3d.layers[0]",
        ),
        (
            json!({"collider3d":{}}),
            json!({"prefab":"prefabs/door.pfb","transform2d":{"z":1}}),
            "root.collider3d",
        ),
    ] {
        let mut world = World::new();
        let old = world.spawn();
        world.insert_resource(prefab_library(json!({"version":7,"root":root})));
        let scene: SceneDocument = serde_json::from_value(json!({
            "version":8,"entities":[placement]
        }))
        .unwrap();
        let error = load_scene_into_world(&mut world, &scene)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("prefabs/door.pfb") && error.contains(field),
            "{error}"
        );
        assert_eq!(world.entities(), vec![old]);
    }
}

#[test]
fn prefab_physics_overrides_apply_only_to_the_root() {
    use phi_core::World;
    use phi_scene::{load_scene_into_world, Body, BodyKind, ChildOf, Collider3D, ColliderShape3D};

    let mut world = World::new();
    world.insert_resource(prefab_library(json!({
        "version": 7,
        "root": {
            "body": {"kind": "dynamic"},
            "collider3d": {},
            "children": [{"body": {}, "collider3d": {"sensor": true}}]
        }
    })));
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 8,
        "entities": [
            {"prefab": "prefabs/door.pfb", "props": {
                "Body": {"gravity_scale": 0.5},
                "Collider3D": {"friction": 0.25, "shape": {"sphere": {"radius": 0.3}}}
            }},
            {"prefab": "prefabs/door.pfb"}
        ]
    }))
    .unwrap();

    let entities = load_scene_into_world(&mut world, &scene).unwrap();
    let [root, sensor, default_root, default_sensor] = entities[..] else {
        panic!("unexpected prefab entity order: {entities:?}");
    };
    assert_eq!(
        world.get_component::<Body>(root).unwrap().kind,
        BodyKind::Dynamic
    );
    assert_eq!(
        world.get_component::<Body>(root).unwrap().gravity_scale,
        0.5
    );
    assert_eq!(
        world.get_component::<Collider3D>(root).unwrap().friction,
        0.25
    );
    assert!(!world.get_component::<Collider3D>(root).unwrap().sensor);
    assert_eq!(
        world.get_component::<Collider3D>(root).unwrap().shape,
        ColliderShape3D::Sphere { radius: 0.3 }
    );
    for (child, parent) in [(sensor, root), (default_sensor, default_root)] {
        assert_eq!(
            world.get_component::<ChildOf>(child).unwrap().parent(),
            parent
        );
        assert_eq!(
            world.get_component::<Body>(child).unwrap().kind,
            BodyKind::Static
        );
        assert!(world.get_component::<Collider3D>(child).unwrap().sensor);
        assert_eq!(
            world.get_component::<Collider3D>(child).unwrap().friction,
            0.5
        );
    }
    assert_eq!(
        world
            .get_component::<Body>(default_root)
            .unwrap()
            .gravity_scale,
        1.0
    );
    assert_eq!(
        world
            .get_component::<Collider3D>(default_root)
            .unwrap()
            .friction,
        0.5
    );
}

#[test]
fn invalid_physics_overrides_refuse_the_placement_before_it_changes_the_world() {
    use phi_core::World;
    use phi_scene::load_scene_into_world;

    let mut world = World::new();
    let old = world.spawn();
    world.insert_resource(prefab_library(json!({
        "version": 7,
        "root": {"body": {"kind": "dynamic"}, "collider3d": {}}
    })));
    for (props, field) in [
        (
            json!({"Body": {"linear_damping": -1}}),
            "root.body.linear_damping",
        ),
        (
            json!({"Collider3D": {"mask": ["missing"]}}),
            "root.collider3d.mask[0]",
        ),
    ] {
        let scene: SceneDocument = serde_json::from_value(json!({
            "version": 8,
            "entities": [{"prefab": "prefabs/door.pfb", "props": props}]
        }))
        .unwrap();
        let error = load_scene_into_world(&mut world, &scene)
            .unwrap_err()
            .to_string();
        assert!(error.contains(field), "{error}");
        assert_eq!(world.entities(), vec![old]);
    }
}

#[test]
fn a_prefab_sets_character_and_2d_collider_properties() {
    use phi_core::World;
    use phi_scene::{load_scene_into_world, CharacterBody, Collider2D};

    let mut world = World::new();
    world.insert_resource(prefab_library(json!({
        "version": 7,
        "root": {"character_body": {}, "collider2d": {}}
    })));
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 8,
        "entities": [{"prefab": "prefabs/door.pfb", "props": {
            "CharacterBody": {"floor_snap_length": 0.5},
            "Collider2D": {"density": 2.0}
        }}]
    }))
    .unwrap();

    let root = load_scene_into_world(&mut world, &scene).unwrap()[0];
    assert_eq!(
        world
            .get_component::<CharacterBody>(root)
            .unwrap()
            .floor_snap_length,
        0.5
    );
    assert_eq!(
        world.get_component::<Collider2D>(root).unwrap().density,
        2.0
    );
}
