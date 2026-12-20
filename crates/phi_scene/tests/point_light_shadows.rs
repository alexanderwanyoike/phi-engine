use phi_scene::SceneDocument;
use serde_json::{json, to_value};

#[test]
fn point_shadow_settings_survive_scene_read_and_write() {
    let old = json!({
        "version": 9,
        "entities": [{"point_light": {
            "color": {"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0},
            "intensity": 8.0,
            "radius": 14.0
        }}]
    });
    let read = |value| -> serde_json::Value {
        let scene: SceneDocument = serde_json::from_value(value).unwrap();
        to_value(scene).unwrap()
    };
    let default = read(old.clone());
    let point = &default["entities"][0]["point_light"];
    assert_eq!(point["shadows"], false);
    assert_eq!(point["shadow_depth_bias"].as_f64().unwrap() as f32, 0.08);
    assert_eq!(point["shadow_normal_bias"].as_f64().unwrap() as f32, 0.6);

    let mut explicit = old;
    explicit["entities"][0]["point_light"]["shadows"] = json!(true);
    explicit["entities"][0]["point_light"]["shadow_depth_bias"] = json!(0.25);
    explicit["entities"][0]["point_light"]["shadow_normal_bias"] = json!(0.5);
    let saved = read(explicit);
    let point = &saved["entities"][0]["point_light"];
    assert_eq!(point["shadows"], true);
    assert_eq!(point["shadow_depth_bias"], 0.25);
    assert_eq!(point["shadow_normal_bias"], 0.5);
    assert_eq!(saved["version"], phi_scene::SCENE_VERSION);
}
