use phi_core::World;
use phi_render::FrameDesc;
use phi_scene::{load_scene_into_world, SceneDocument, ViewLayerNames, ViewLayerSelection};
use serde_json::json;

#[test]
fn the_frame_gives_each_light_the_mask_of_its_shadow_caster_layers() {
    let names = ViewLayerNames::new(vec!["lamp_fittings".to_owned()]).unwrap();
    let colour = json!({"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0});
    let doc: SceneDocument = serde_json::from_value(json!({
        "version": 24,
        "directional_light": {"direction": [0.0, -1.0, 0.0], "color": colour,
                              "intensity": 1.0, "shadow_caster_layers": ["lamp_fittings"]},
        "entities": [
            {"transform3d": {"position": [0, 2, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
             "point_light": {"color": colour, "intensity": 8.0, "radius": 6.0,
                             "shadow_caster_layers": ["default"]}},
            {"transform3d": {"position": [1, 2, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
             "spot_light": {"color": colour, "intensity": 8.0, "range": 9.0,
                            "inner_angle": 0.3, "outer_angle": 0.6,
                            "shadow_caster_layers": []}}
        ]
    }))
    .unwrap();
    let mut world = World::new();
    world.insert_resource(names.clone());
    load_scene_into_world(&mut world, &doc).unwrap();
    let frame = FrameDesc::extract(&world);
    let mask = |names_of: &[&str]| {
        names
            .mask(&ViewLayerSelection::Names(
                names_of.iter().map(|&name| name.to_owned()).collect(),
            ))
            .unwrap()
    };
    assert_eq!(frame.sun.shadow_caster_mask, mask(&["lamp_fittings"]));
    assert_eq!(frame.point_lights[0].shadow_caster_mask, mask(&["default"]));
    assert_eq!(frame.spot_lights[0].shadow_caster_mask, mask(&[]));
}
