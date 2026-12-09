use phi_scene::{PrefabDocument, SceneDocument};
use serde_json::json;

#[test]
fn a_scene_props_error_names_the_entity_component_and_exact_key_path() {
    let error =
        serde_json::from_str::<SceneDocument>(include_str!("fixtures/reserved_script_props.scn"))
            .unwrap_err()
            .to_string();
    for part in [
        "lamp",
        "Lamp",
        "scene",
        "entities[0].children[0].scripts[0].props.scene",
    ] {
        assert!(error.contains(part), "{error}");
    }
}

#[test]
fn script_props_cannot_set_engine_members_or_lifecycle_hooks() {
    for key in [
        "constructor",
        "__proto__",
        "entity",
        "scene",
        "interfaceElements",
        "ui",
        "transform2d",
        "transform3d",
        "sprite2d",
        "mesh3d",
        "pointLight",
        "spotLight",
        "removeUi",
        "getComponent",
        "destroySelf",
        "log",
        "onStart",
        "onFixedUpdate",
        "onUpdate",
        "onDestroy",
    ] {
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version": 8,
            "entities": [{
                "name": "lamp",
                "scripts": [{ "component": "Lamp", "props": { (key): 1 } }]
            }]
        }))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains(&format!("entities[0].scripts[0].props.{key}")),
            "{error}"
        );
        assert!(error.contains("lamp") && error.contains("Lamp"), "{error}");
    }
}

#[test]
fn a_scene_accepts_game_defined_settings() {
    let scene = serde_json::from_value::<SceneDocument>(json!({
        "version": 8,
        "entities": [{
            "name": "lamp",
            "scripts": [{ "component": "Lamp", "props": { "speed": 2, "sceneName": "room" } }]
        }]
    }))
    .unwrap();
    let props = &scene.entities[0].as_entity().unwrap().scripts[0].props;
    assert_eq!(props["speed"], 2);
    assert_eq!(props["sceneName"], "room");
}

#[test]
fn a_prefab_script_props_error_gives_its_root_path() {
    let error = serde_json::from_str::<PrefabDocument>(
        r#"{"version":8,"root":{"name":"lamp","scripts":[{"component":"Lamp","props":{"onStart":1}}]}}"#,
    )
    .unwrap_err()
    .to_string();
    for part in ["lamp", "Lamp", "root.scripts[0].props.onStart"] {
        assert!(error.contains(part), "{error}");
    }
}

#[test]
fn a_scene_prefab_override_cannot_set_a_reserved_script_prop() {
    let error = serde_json::from_value::<SceneDocument>(json!({
        "version": 8,
        "entities": [{
            "prefab": "prefabs/lamp.pfb",
            "name": "placed lamp",
            "props": { "Lamp": { "entity": 1 } }
        }]
    }))
    .unwrap_err()
    .to_string();
    for part in ["placed lamp", "Lamp", "entities[0].props.Lamp.entity"] {
        assert!(error.contains(part), "{error}");
    }
}
