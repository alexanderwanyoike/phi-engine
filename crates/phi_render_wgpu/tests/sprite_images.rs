use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{load_scene_into_world, Camera2D, PostProcessSettings, SceneDocument, ScenePlugin};

const SIZE: u32 = 64;
const PATH: &str = "assets/images/sheet.png";

fn frame() -> FrameDesc {
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(
            &[255, 0, 0, 255, 0, 255, 0, 255],
            2,
            1,
            ExtendedColorType::Rgba8,
        )
        .unwrap();
    let reader = MemoryReader::default();
    reader.insert(PATH, png).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let path = AssetPath::new(PATH).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([path.clone()]);
    server.wait_ready(&[path], Duration::from_secs(2)).unwrap();
    let scene: SceneDocument = serde_json::from_value(serde_json::json!({
        "version": 8,
        "entities": [{
            "name": "Region",
            "transform2d": { "position": [0,0], "rotation": 0, "scale": [1,1], "z": 0 },
            "sprite2d": {
                "color": Color::WHITE, "emissive": 1.0, "shape": "quad", "visible": true,
                "image": PATH, "region": { "x": 1, "y": 0, "width": 1, "height": 1 },
                "filter": "pixelated"
            }
        }]
    }))
    .unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    app.world.insert_resource(Camera2D {
        half_height: 2.0,
        clear_color: Color::BLACK,
        ..Default::default()
    });
    app.world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        exposure: 1.0,
        saturation: 1.0,
        vibrance: 0.0,
        contrast: 1.0,
        ..Default::default()
    });
    FrameDesc::extract(&app.world)
}

#[test]
fn a_pixelated_sprite_draws_the_selected_sheet_region_on_both_gpu_levels() {
    let frame = frame();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIZE, SIZE, Some(level)).unwrap();
        let rgba = renderer.render_to_rgba8(&frame, None).unwrap();
        let center = ((SIZE / 2 * SIZE + SIZE / 2) * 4) as usize;
        let pixel = &rgba[center..center + 4];
        assert!(
            pixel[1] > 180 && pixel[0] < 20 && pixel[2] < 20,
            "{level:?}: {pixel:?}"
        );
    }
}
