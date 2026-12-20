use phi_core::World;
use phi_scene::{export_scene, load_scene_into_world, SceneDocument};
use serde_json::json;

#[test]
fn shadow_markers_survive_a_scene_round_trip_and_default_to_false() {
    let document: SceneDocument = serde_json::from_value(json!({
        "version": 4,
        "entities": [
            { "name": "Lamp", "not_shadow_caster": true, "children": [
                { "name": "Glass", "not_shadow_receiver": true }
            ] },
            { "name": "Floor" }
        ]
    }))
    .unwrap();
    let mut world = World::new();
    load_scene_into_world(&mut world, &document).unwrap();
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();

    assert_eq!(exported["version"], phi_scene::SCENE_VERSION);
    let lamp = &exported["entities"][0];
    assert_eq!(lamp["not_shadow_caster"], true);
    assert_eq!(lamp["children"][0]["not_shadow_receiver"], true);
    let floor = &exported["entities"][1];
    assert!(floor.get("not_shadow_caster").is_none());
    assert!(floor.get("not_shadow_receiver").is_none());
}
