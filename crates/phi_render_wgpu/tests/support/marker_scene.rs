use phi_core::World;
use phi_render::{FrameDesc, ShadowQuality};
use phi_scene::{load_scene_into_world, SceneDocument};
use serde_json::{json, Value};

pub fn frame(skip_casting: bool, skip_receiving: bool) -> FrameDesc {
    let mut scene: Value =
        serde_json::from_str(include_str!("../fixtures/sun-shadow.scn")).unwrap();
    scene["camera3d"]["position"] = json!([0.0, 5.2, 8.0]);
    scene["camera3d"]["target"] = json!([0.0, 1.0, 0.0]);
    scene["directional_light"]["direction"] = json!([1.0, -0.7, 0.0]);
    let mut caster = scene["entities"][1].clone();
    caster["name"] = json!("Caster");
    caster["transform3d"]["position"] = json!([-1.3, 2.2, 0.0]);
    caster["transform3d"]["scale"] = json!([1.0, 1.5, 1.7]);
    if skip_casting {
        caster["not_shadow_caster"] = json!(true);
    }
    let receiver = &mut scene["entities"][1];
    receiver["name"] = json!("Receiver");
    receiver["transform3d"]["position"] = json!([0.8, 0.55, 0.0]);
    receiver["transform3d"]["scale"] = json!([1.2, 1.1, 1.2]);
    if skip_receiving {
        receiver["not_shadow_receiver"] = json!(true);
    }
    scene["entities"].as_array_mut().unwrap().push(caster);
    let doc: SceneDocument = serde_json::from_value(scene).expect("read the two cube scene");
    let mut world = World::new();
    load_scene_into_world(&mut world, &doc).unwrap();
    let mut frame = FrameDesc::extract(&world);
    frame.graphics.shadow_quality = ShadowQuality::High;
    frame
}
