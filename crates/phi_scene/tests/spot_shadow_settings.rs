use phi_scene::SceneDocument;
use serde_json::{json, to_value};

#[test]
fn spot_shadow_biases_survive_scene_read_and_write() {
    let old = json!({
        "version": 10,
        "entities": [{"spot_light": {
            "color": {"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0},
            "intensity": 8.0,
            "range": 14.0,
            "inner_angle": 0.2,
            "outer_angle": 0.6
        }}]
    });
    let read = |value| -> serde_json::Value {
        let scene: SceneDocument = serde_json::from_value(value).unwrap();
        to_value(scene).unwrap()
    };
    let default = read(old.clone());
    let spot = &default["entities"][0]["spot_light"];
    assert_eq!(spot["shadows"], false);
    assert_eq!(spot["shadow_depth_bias"].as_f64().unwrap() as f32, 0.02);
    assert_eq!(spot["shadow_normal_bias"].as_f64().unwrap() as f32, 1.8);

    let mut explicit = old;
    explicit["entities"][0]["spot_light"]["shadows"] = json!(true);
    explicit["entities"][0]["spot_light"]["shadow_depth_bias"] = json!(0.25);
    explicit["entities"][0]["spot_light"]["shadow_normal_bias"] = json!(0.5);
    let saved = read(explicit);
    let spot = &saved["entities"][0]["spot_light"];
    assert_eq!(spot["shadows"], true);
    assert_eq!(spot["shadow_depth_bias"], 0.25);
    assert_eq!(spot["shadow_normal_bias"], 0.5);
    assert_eq!(saved["version"], phi_scene::SCENE_VERSION);
}
