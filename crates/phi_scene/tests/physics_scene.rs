use phi_scene::SceneDocument;
use serde_json::{json, Value};

fn scene_with(entity: Value) -> Value {
    json!({"version": 7, "entities": [entity]})
}

#[test]
fn a_scene_keeps_body_collider_and_character_data() {
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 7,
        "entities": [
            {
                "name": "Crate",
                "transform3d": {"position": [0, 4, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
                "body": {"kind": "dynamic", "ccd": true},
                "collider3d": {"shape": {"box": {}}, "restitution": 0.25}
            },
            {
                "name": "Player",
                "transform2d": {"position": [0, 1], "rotation": 0, "scale": [1, 1], "z": 0},
                "collider2d": {"shape": {"capsule": {"radius": 0.25, "height": 1.5}}},
                "character_body": {"floor_snap_length": 0.25}
            }
        ]
    }))
    .unwrap();
    let encoded = serde_json::to_value(&scene).unwrap();
    let entities = encoded["entities"].as_array().unwrap();
    assert_eq!(entities[0]["body"]["kind"], "dynamic");
    assert_eq!(entities[0]["body"]["ccd"], true);
    assert_eq!(entities[0]["body"]["gravity_scale"], 1.0);
    assert_eq!(
        entities[0]["collider3d"]["shape"]["box"]["half_extents"],
        json!([0.5, 0.5, 0.5])
    );
    assert_eq!(entities[0]["collider3d"]["restitution"], 0.25);
    assert_eq!(entities[1]["collider2d"]["shape"]["capsule"]["height"], 1.5);
    assert_eq!(entities[1]["character_body"]["floor_snap_length"], 0.25);
    assert_eq!(
        entities[1]["character_body"]["safe_margin"],
        serde_json::to_value(0.01_f32).unwrap()
    );
    let reloaded: SceneDocument = serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(serde_json::to_value(reloaded).unwrap(), encoded);
}

#[test]
fn version_three_loads_with_no_physics_fields() {
    let legacy = json!({"version": 3, "entities": [{"name": "Tree"}]});
    let scene: SceneDocument = serde_json::from_value(legacy).unwrap();
    let encoded = serde_json::to_value(scene).unwrap();
    assert_eq!(encoded["version"], phi_scene::SCENE_VERSION);
    let entity = &encoded["entities"][0];
    assert_eq!(entity["name"], "Tree");
    for key in ["body", "collider2d", "collider3d", "character_body"] {
        assert!(
            entity.get(key).is_none(),
            "{key} was added during the upgrade"
        );
    }
}

#[test]
fn a_legacy_version_cannot_declare_physics_components() {
    for (field, physics) in [
        ("body", json!({"kind": "dynamic"})),
        ("collider2d", json!({})),
        ("collider3d", json!({})),
        ("character_body", json!({})),
    ] {
        let mut entity = json!({});
        entity[field] = physics;
        let scene = json!({"version": 3, "entities": [entity]});
        let error = serde_json::from_value::<SceneDocument>(scene)
            .expect_err("physics data needs scene version 7")
            .to_string();
        assert!(error.contains(&format!("entities[0].{field}")), "{error}");
        assert!(error.contains("version 7"), "{error}");
    }
}

#[test]
fn a_version_four_child_cannot_declare_a_collider() {
    let scene = json!({"version": 4, "entities": [{"children": [{}, {"collider3d": {}}]}]});
    let error = serde_json::from_value::<SceneDocument>(scene)
        .expect_err("physics data needs scene version 7")
        .to_string();
    assert!(
        error.contains("entities[0].children[1].collider3d"),
        "{error}"
    );
    assert!(error.contains("version 7"), "{error}");
}

#[test]
fn loading_and_exporting_a_scene_keeps_its_physics_data() {
    use phi_core::World;
    use phi_scene::{export_scene, load_scene_into_world};

    let scene: SceneDocument = serde_json::from_value(scene_with(json!({
        "body": {"kind": "kinematic", "lock_rotation": true},
        "collider2d": {"shape": {"polygon": {"points": [[0, 0], [1, 0], [0, 1]]}}, "sensor": true, "mask": []},
        "children": [{
            "character_body": {"floor_snap_length": 0.25},
            "collider3d": {"shape": {"capsule": {"radius": 0.25, "height": 1.5}}, "contact_events": true}
        }]
    })))
    .unwrap();
    let mut world = World::new();
    load_scene_into_world(&mut world, &scene).unwrap();

    let expected = serde_json::to_value(scene).unwrap();
    let actual = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(actual["entities"], expected["entities"]);
    let listing = phi_scene::snapshot_entities(&world).unwrap();
    assert_eq!(listing.len(), 2);
    assert!(listing[1].character_body.is_some());
    let collider = serde_json::to_value(&listing[1]).unwrap();
    assert_eq!(
        collider["collider3d"],
        expected["entities"][0]["children"][0]["collider3d"]
    );
}

#[test]
fn an_entity_cannot_use_both_collider_dimensions() {
    let mut entity = json!({"collider2d": {}, "collider3d": {}});
    let mut with_transforms = entity.clone();
    with_transforms["transform2d"] =
        json!({"position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0});
    with_transforms["transform3d"] =
        json!({"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]});
    let without_transforms = entity.clone();
    entity["character_body"] = json!({});

    for entity in [without_transforms, with_transforms, entity] {
        let error = serde_json::from_value::<SceneDocument>(scene_with(entity))
            .expect_err("an entity can have one collider dimension")
            .to_string();
        assert!(error.contains("entities[0].collider3d"), "{error}");
    }
}

#[test]
fn invalid_physics_data_reports_the_field_in_the_scene() {
    let transform2d = json!({"position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0});
    let transform3d = json!({"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]});
    let cases = [
        (
            json!({"body": {"kind": "dynamic"}, "character_body": {}, "collider3d": {}}),
            "character_body",
        ),
        (
            json!({"character_body": {"safe_margin": 0}, "collider3d": {}}),
            "character_body.safe_margin",
        ),
        (
            json!({"character_body": {"floor_max_angle": 2}, "collider3d": {}}),
            "character_body.floor_max_angle",
        ),
        (json!({"character_body": {}}), "character_body"),
        (
            json!({"collider3d": {}, "transform2d": transform2d}),
            "collider3d",
        ),
        (
            json!({"collider2d": {}, "transform3d": transform3d}),
            "collider2d",
        ),
        (
            json!({"collider3d": {"shape": {"box": {"half_extents": [1, -1, 1]}}}}),
            "collider3d.shape.box.half_extents[1]",
        ),
        (
            json!({"collider3d": {"shape": {"sphere": {"radius": 0}}}}),
            "collider3d.shape.sphere.radius",
        ),
        (
            json!({"collider3d": {"shape": {"capsule": {"radius": 0.25, "height": -1}}}}),
            "collider3d.shape.capsule.height",
        ),
        (
            json!({"collider3d": {"shape": {"cylinder": {"radius": -1, "height": 1}}}}),
            "collider3d.shape.cylinder.radius",
        ),
        (
            json!({"collider2d": {"shape": {"rectangle": {"half_extents": [0, 1]}}}}),
            "collider2d.shape.rectangle.half_extents[0]",
        ),
        (
            json!({"collider2d": {"shape": {"circle": {"radius": -1}}}}),
            "collider2d.shape.circle.radius",
        ),
        (
            json!({"collider2d": {"shape": {"capsule": {"radius": 0.25, "height": 0}}}}),
            "collider2d.shape.capsule.height",
        ),
    ];
    for (entity, path) in cases {
        let error = serde_json::from_value::<SceneDocument>(scene_with(entity))
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("entities[0].{path}")), "{error}");
    }
}

#[test]
fn polygon_points_must_form_a_convex_area() {
    for points in [
        json!([]),
        json!([[0, 0], [1, 0]]),
        json!([[0, 0], [1, 0], [2, 0]]),
        json!([[0, 0], [2, 0], [1, 0.5], [2, 1], [0, 1]]),
        json!([[0, 0], [2, 1], [0, 1], [2, 0]]),
    ] {
        let entity = json!({"collider2d": {"shape": {"polygon": {"points": points}}}});
        let error = serde_json::from_value::<SceneDocument>(scene_with(entity))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("entities[0].collider2d.shape.polygon.points"),
            "{error}"
        );
    }
}

#[test]
fn the_scene_load_event_follows_a_successful_load() {
    use phi_core::World;
    use phi_scene::{load_scene_into_world, SceneLoaded};

    let mut world = World::new();
    let scene: SceneDocument = serde_json::from_value(scene_with(json!({
        "character_body": {},
        "collider3d": {}
    })))
    .unwrap();
    assert!(world.read_events::<SceneLoaded>().is_empty());
    let entities = load_scene_into_world(&mut world, &scene).unwrap();
    assert!(world
        .get_component::<phi_scene::CharacterBody>(entities[0])
        .is_some());
    assert_eq!(world.read_events::<SceneLoaded>().len(), 1);
}

#[test]
fn a_scene_refuses_layer_names_that_the_world_does_not_have() {
    use phi_core::World;
    use phi_scene::{load_scene_into_world, CollisionLayerNames, SceneLoaded};

    let cases = [
        (
            json!({"collider2d": {"layers": ["props"]}}),
            "collider2d.layers[0]",
        ),
        (
            json!({"children": [{"collider3d": {"mask": ["default", "props"]}}]}),
            "children[0].collider3d.mask[1]",
        ),
    ];
    let mut world = World::new();
    let survivor = world.spawn();
    for (entity, path) in cases {
        let scene: SceneDocument = serde_json::from_value(scene_with(entity)).unwrap();
        let error = load_scene_into_world(&mut world, &scene)
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("entities[0].{path}")), "{error}");
        assert!(error.contains("props"), "{error}");
        assert_eq!(world.entities(), [survivor]);
        assert!(world.read_events::<SceneLoaded>().is_empty());
    }

    world
        .insert_resource(CollisionLayerNames::new(vec!["default".into(), "props".into()]).unwrap());
    let scene: SceneDocument = serde_json::from_value(scene_with(json!({
        "collider2d": {"layers": ["props"], "mask": ["default"]}
    })))
    .unwrap();
    let entities = load_scene_into_world(&mut world, &scene).unwrap();
    assert_eq!(
        world
            .get_component::<phi_scene::Collider2D>(entities[0])
            .unwrap()
            .layers,
        ["props"]
    );
}

#[test]
fn physics_values_must_fit_in_finite_floats() {
    let overflow = 1e39;
    let cases = [
        (
            json!({"body": {"gravity_scale": overflow}}),
            "body.gravity_scale",
        ),
        (
            json!({"collider2d": {"offset": [0, overflow]}}),
            "collider2d.offset[1]",
        ),
        (
            json!({"collider3d": {"density": overflow}}),
            "collider3d.density",
        ),
        (
            json!({"character_body": {"safe_margin": overflow}, "collider3d": {}}),
            "character_body.safe_margin",
        ),
    ];
    for (entity, path) in cases {
        let error = serde_json::from_value::<SceneDocument>(scene_with(entity))
            .expect_err("physics data must have finite values")
            .to_string();
        assert!(error.contains(&format!("entities[0].{path}")), "{error}");
    }
}

#[test]
fn physics_lengths_materials_and_damping_can_be_zero_but_not_negative() {
    let cases: [(&str, &[&str]); 4] = [
        ("body", &["linear_damping", "angular_damping"]),
        (
            "character_body",
            &[
                "floor_max_angle",
                "floor_snap_length",
                "max_step_height",
                "min_step_width",
            ],
        ),
        ("collider2d", &["density", "friction", "restitution"]),
        ("collider3d", &["density", "friction", "restitution"]),
    ];
    for (component, fields) in cases {
        for field in fields {
            let mut entity = json!({});
            if component == "character_body" {
                entity["collider3d"] = json!({});
            }
            entity[component] = json!({*field: -0.3});
            let error = serde_json::from_value::<SceneDocument>(scene_with(entity.clone()))
                .expect_err("the value must be at least zero")
                .to_string();
            assert!(
                error.contains(&format!("entities[0].{component}.{field}")),
                "{error}"
            );

            entity[component][*field] = json!(0);
            serde_json::from_value::<SceneDocument>(scene_with(entity))
                .expect("the value can be zero");
        }
    }

    let signed_values = scene_with(json!({
        "body": {"gravity_scale": -1},
        "collider2d": {"offset": [-1, 0]}
    }));
    serde_json::from_value::<SceneDocument>(signed_values)
        .expect("gravity scale and offsets can be negative");
}

#[test]
fn a_capsule_height_includes_both_rounded_ends() {
    for dimension in ["collider2d", "collider3d"] {
        let mut entity = json!({});
        entity[dimension] = json!({"shape": {"capsule": {"radius": 2, "height": 1}}});
        let error = serde_json::from_value::<SceneDocument>(scene_with(entity.clone()))
            .expect_err("the capsule height must include its two ends")
            .to_string();
        assert!(
            error.contains(&format!("entities[0].{dimension}.shape.capsule.height")),
            "{error}"
        );
        entity[dimension]["shape"]["capsule"]["height"] = json!(4);
        serde_json::from_value::<SceneDocument>(scene_with(entity))
            .expect("the capsule may be as tall as its diameter");
    }
}

#[test]
fn each_collider_shape_round_trips_through_a_scene() {
    let shapes = [
        (
            "collider2d",
            json!({"rectangle": {"half_extents": [1.0, 2.0]}}),
        ),
        ("collider2d", json!({"circle": {"radius": 0.25}})),
        (
            "collider2d",
            json!({"capsule": {"radius": 0.25, "height": 1.5}}),
        ),
        (
            "collider2d",
            json!({"polygon": {"points": [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]}}),
        ),
        (
            "collider3d",
            json!({"box": {"half_extents": [1.0, 2.0, 3.0]}}),
        ),
        ("collider3d", json!({"sphere": {"radius": 0.25}})),
        (
            "collider3d",
            json!({"capsule": {"radius": 0.25, "height": 1.5}}),
        ),
        (
            "collider3d",
            json!({"cylinder": {"radius": 0.25, "height": 1.5}}),
        ),
    ];
    for (collider, shape) in shapes {
        let mut entity = json!({});
        entity[collider] = json!({"shape": shape});
        let scene: SceneDocument = serde_json::from_value(scene_with(entity)).unwrap();
        let exported = serde_json::to_value(scene).unwrap();
        assert_eq!(exported["entities"][0][collider]["shape"], shape);
    }
}

#[test]
fn a_physics_number_beyond_json_float_range_reports_its_path() {
    use std::error::Error;

    let error = phi_scene::parse_scene_json(
        br#"{"version":7,"entities":[{"collider3d":{"shape":{"sphere":{"radius":1e400}}}}]}"#,
    )
    .expect_err("the radius exceeds the JSON float range");
    let source = error
        .source()
        .unwrap()
        .downcast_ref::<serde_json::Error>()
        .unwrap();
    assert!(source.is_syntax(), "{source}");
    let error = error.to_string();
    assert!(
        error.contains("entities[0].collider3d.shape.sphere.radius"),
        "{error}"
    );
}

#[test]
fn raw_json_errors_keep_their_parser_category() {
    use std::io;

    let truncated =
        serde_json::from_str::<SceneDocument>(r#"{"version":4,"entities":["#).unwrap_err();
    assert!(truncated.is_eof(), "{truncated}");

    let malformed =
        serde_json::from_str::<SceneDocument>(r#"{"version":4,"entities":[?]}"#).unwrap_err();
    assert!(malformed.is_syntax(), "{malformed}");

    struct TimedOutReader;

    impl io::Read for TimedOutReader {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::TimedOut.into())
        }
    }

    let io_error = serde_json::from_reader::<_, SceneDocument>(TimedOutReader).unwrap_err();
    assert_eq!(io_error.io_error_kind(), Some(io::ErrorKind::TimedOut));
}

#[test]
fn a_version_four_spot_light_exports_in_the_current_version_without_physics() {
    use phi_core::World;
    use phi_scene::{export_scene, load_scene_into_world};

    let spot = json!({
        "color": {"r": 1.0, "g": 0.5, "b": 0.25, "a": 1.0},
        "intensity": 8.0,
        "range": 6.0,
        "inner_angle": 0.25,
        "outer_angle": 0.5,
        "shadows": true
    });
    let entities = json!([{"name": "Parent", "children": [{"spot_light": spot}]}]);
    let scene: SceneDocument =
        serde_json::from_value(json!({"version": 4, "entities": entities})).unwrap();
    assert_eq!(
        serde_json::to_value(&scene).unwrap()["version"],
        phi_scene::SCENE_VERSION
    );

    let mut world = World::new();
    load_scene_into_world(&mut world, &scene).unwrap();
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(exported["version"], phi_scene::SCENE_VERSION);
    let mut expected = entities;
    expected[0]["children"][0]["spot_light"]["shadow_depth_bias"] = json!(0.02_f32);
    expected[0]["children"][0]["spot_light"]["shadow_normal_bias"] = json!(1.8_f32);
    assert_eq!(exported["entities"], expected);
}
