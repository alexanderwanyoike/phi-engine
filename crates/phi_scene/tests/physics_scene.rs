use phi_scene::SceneDocument;
use serde_json::{json, Value};

fn scene_with(entity: Value) -> Value {
    json!({"version": 3, "entities": [entity]})
}

#[test]
fn a_scene_keeps_body_collider_and_character_data() {
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 3,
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
    let scene: SceneDocument = serde_json::from_value(scene_with(json!({"name": "Tree"}))).unwrap();
    let encoded = serde_json::to_value(scene).unwrap();
    assert_eq!(encoded["version"], 4);
    let entity = &encoded["entities"][0];
    assert_eq!(entity["name"], "Tree");
    for key in ["body", "collider2d", "collider3d", "character_body"] {
        assert!(
            entity.get(key).is_none(),
            "{key} was added during the upgrade"
        );
    }
}
