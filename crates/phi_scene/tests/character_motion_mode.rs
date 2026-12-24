//! The `motion_mode` field of a character body, from scene version 24.

use phi_scene::{MotionMode, PrefabDocument, SceneDocument};
use serde_json::{json, Value};

fn scene(version: u32, character_body: Value) -> Result<SceneDocument, serde_json::Error> {
    serde_json::from_value(json!({
        "version": version,
        "entities": [{
            "name": "Player",
            "transform2d": {"position": [0, 1], "rotation": 0, "scale": [1, 1], "z": 0},
            "collider2d": {"shape": {"circle": {"radius": 0.5}}},
            "character_body": character_body
        }]
    }))
}

fn motion_mode(scene: &SceneDocument) -> MotionMode {
    let entity = scene.entities[0].as_entity().unwrap();
    entity.character_body.unwrap().motion_mode
}

#[test]
fn a_character_body_with_no_motion_mode_is_grounded() {
    assert_eq!(
        motion_mode(&scene(23, json!({})).unwrap()),
        MotionMode::Grounded
    );
    assert_eq!(
        motion_mode(&scene(24, json!({})).unwrap()),
        MotionMode::Grounded
    );
}

#[test]
fn a_version_24_scene_keeps_a_floating_character_when_it_is_written_again() {
    let floating = scene(24, json!({"motion_mode": "floating"})).unwrap();
    assert_eq!(motion_mode(&floating), MotionMode::Floating);
    let encoded = serde_json::to_value(&floating).unwrap();
    assert_eq!(
        encoded["entities"][0]["character_body"]["motion_mode"],
        "floating"
    );
    let grounded = serde_json::to_value(scene(24, json!({})).unwrap()).unwrap();
    assert_eq!(
        grounded["entities"][0]["character_body"]["motion_mode"],
        "grounded"
    );
}

#[test]
fn an_unknown_motion_mode_names_the_two_modes() {
    let error = scene(24, json!({"motion_mode": "flying"}))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("unknown variant `flying`, expected `grounded` or `floating`"),
        "{error}"
    );
}

#[test]
fn a_motion_mode_below_version_24_is_a_version_error() {
    let error = scene(23, json!({"motion_mode": "floating"}))
        .unwrap_err()
        .to_string();
    assert_eq!(
        error,
        "entities[0].character_body.motion_mode: motion_mode needs scene version 24"
    );
    let error = serde_json::from_value::<PrefabDocument>(json!({
        "version": 23,
        "root": {
            "name": "Player",
            "children": [{
                "name": "Body",
                "collider2d": {"shape": {"circle": {"radius": 0.5}}},
                "character_body": {"motion_mode": "floating"}
            }]
        }
    }))
    .unwrap_err()
    .to_string();
    assert_eq!(
        error,
        "root.children[0].character_body.motion_mode: motion_mode needs prefab version 24"
    );
}

#[test]
fn a_motion_mode_in_the_props_of_a_prefab_instance_below_version_24_is_a_version_error() {
    let instance = json!({
        "prefab": "prefabs/player.pfb",
        "props": {"CharacterBody": {"motion_mode": "floating"}}
    });
    let error = serde_json::from_value::<SceneDocument>(json!({
        "version": 23,
        "entities": [instance.clone()]
    }))
    .unwrap_err()
    .to_string();
    assert_eq!(
        error,
        "entities[0].props.CharacterBody.motion_mode: motion_mode needs scene version 24"
    );
    let error = serde_json::from_value::<PrefabDocument>(json!({
        "version": 23,
        "root": {"name": "Squad", "children": [instance]}
    }))
    .unwrap_err()
    .to_string();
    assert_eq!(
        error,
        "root.children[0].props.CharacterBody.motion_mode: motion_mode needs prefab version 24"
    );
}
