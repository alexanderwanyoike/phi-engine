use phi_core::World;
use phi_scene::{export_scene, load_scene_into_world, SceneDocument};
use serde_json::json;

#[test]
fn a_spot_light_survives_loading_and_exporting_a_scene() {
    let spot = json!({
        "color": {"r": 1.0, "g": 0.5, "b": 0.25, "a": 1.0},
        "intensity": 8.0,
        "range": 6.0,
        "inner_angle": 0.25,
        "outer_angle": 0.5,
        "shadows": true
    });
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 2,
        "entities": [{
            "transform3d": {
                "position": [0.0, 3.0, 0.0],
                "rotation": [0.0, 0.0, 0.0, 1.0],
                "scale": [1.0, 1.0, 1.0]
            },
            "spot_light": spot
        }]
    }))
    .unwrap();

    let mut world = World::new();
    load_scene_into_world(&mut world, &scene);

    assert_eq!(
        serde_json::to_value(export_scene(&world)).unwrap()["entities"][0]["spot_light"],
        spot
    );
}

#[test]
fn a_scene_with_reversed_spot_angles_loads_a_hard_edge() {
    let scene: SceneDocument = serde_json::from_value(json!({
        "entities": [{
            "spot_light": {
                "color": {"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0},
                "intensity": 1.0, "range": 3.0,
                "inner_angle": 0.6, "outer_angle": 0.4
            }
        }]
    }))
    .unwrap();
    let mut world = World::new();
    load_scene_into_world(&mut world, &scene);
    let spot = world.query::<phi_scene::SpotLight>()[0].1;
    assert_eq!(spot.inner_angle, 0.4);
    assert_eq!(spot.outer_angle, 0.4);
}
