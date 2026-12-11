use phi_core::{App, Color, Transform2D};
use phi_render::{RenderPreference, RenderSettings};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{PostProcessSettings, RenderTextureSize, RenderTextures, TextureCamera2D, Tonemap};
use serde_json::json;

#[test]
fn capture_saves_the_named_texture_after_the_scene_tone_map() {
    for (level, blue) in [
        (RenderPreference::Full, 232),
        (RenderPreference::Standard, 206),
    ] {
        let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("texture_capture_{level:?}_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut app = App::new();
        let textures =
            RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(40, 24))].into())
                .unwrap();
        let target = textures.get("map").unwrap().0;
        app.insert_resource(textures)
            .insert_resource(RenderSettings { level })
            .insert_resource(PostProcessSettings {
                tonemap: Tonemap::Aces,
                exposure: 0.5,
                saturation: 0.0,
                vignette: 0.9,
                ..Default::default()
            });
        let camera = app.world.spawn();
        app.world.insert_component(camera, Transform2D::default());
        app.world.insert_component(
            camera,
            TextureCamera2D {
                clear_color: Color::rgb(0.25, 0.5, 2.0),
                ..TextureCamera2D::new(target)
            },
        );
        let mut rpc = RpcDispatcher::new(96, 64, ProjectFolder::new(&folder));
        let captured = rpc
            .dispatch(
                &mut app,
                "render.capture",
                json!({"file_name":"map.png","render_texture":"map"}),
            )
            .unwrap();
        assert_eq!(captured["render_texture"], "map");
        assert_eq!(captured["width"], 40);
        assert_eq!(captured["height"], 24);
        let path = captured["saved_path"].as_str().unwrap();
        let picture = image::open(path).unwrap().to_rgba8();
        assert_eq!(picture.dimensions(), (40, 24));
        // ACES of the exposed linear channels 0.125, 0.25, 1.0 (Full) or 0.5
        // (Standard), then sRGB encoding. Grading and vignette must not change the result.
        for pixel in picture.pixels() {
            let expected = [115_u8, 165, blue, 255];
            assert!(
                pixel
                    .0
                    .into_iter()
                    .zip(expected)
                    .all(|(a, b)| a.abs_diff(b) <= 2),
                "{:?} differs from {expected:?} at {level:?}",
                pixel.0
            );
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
