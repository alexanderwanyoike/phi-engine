use std::path::Path;

use image::RgbaImage;
use phi_core::World;
use phi_render::{FrameDesc, RenderLevel, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{load_scene_into_world, SceneDocument};
use serde_json::{json, Value};

const WIDTH: u32 = 480;
const HEIGHT: u32 = 288;

fn frame(skip_casting: bool, skip_receiving: bool) -> FrameDesc {
    let mut scene: Value = serde_json::from_str(include_str!("fixtures/sun-shadow.scn")).unwrap();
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
    load_scene_into_world(&mut world, &doc);
    let mut frame = FrameDesc::extract(&world);
    frame.graphics.shadow_quality = ShadowQuality::High;
    frame
}

fn changed_area(before: &[u8], after: &[u8]) -> usize {
    before
        .as_chunks::<4>()
        .0
        .iter()
        .zip(after.as_chunks::<4>().0)
        .filter(|(before, after)| before[0].abs_diff(after[0]) > 18)
        .count()
}

#[test]
fn each_marker_only_removes_its_side_of_the_shadow() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut draw = |frame: FrameDesc| renderer.render_to_rgba8(&frame, None).unwrap();
        let both = draw(frame(true, true));
        let normal = draw(frame(false, false));
        let skip_casting = draw(frame(true, false));
        let skip_receiving = draw(frame(false, true));
        let mut lit = frame(false, false);
        lit.graphics.shadow_quality = ShadowQuality::Off;
        let lit = draw(lit);

        assert!(
            changed_area(&normal, &skip_casting) > 100,
            "{level:?} caster"
        );
        assert!(
            changed_area(&normal, &skip_receiving) > 100,
            "{level:?} receiver"
        );
        assert!(
            changed_area(&both, &lit) > 50,
            "{level:?} the receiver casts a shadow"
        );
        assert!(
            changed_area(&both, &skip_casting) < 10,
            "{level:?} no caster remains above the receiver"
        );

        if let Some(dir) = std::env::var_os("PHI_SHADOW_MARKER_SCREENSHOT_DIR") {
            for (name, pixels) in [("normal", normal), ("markers", both)] {
                RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
                    .unwrap()
                    .save(Path::new(&dir).join(format!("{level:?}-{name}.png")))
                    .unwrap();
            }
        }
    }
}
