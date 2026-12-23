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
                clear: phi_scene::CameraClear::Color(Color::rgb(0.25, 0.5, 2.0)),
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

#[test]
fn a_scaled_texture_capture_follows_the_window_without_changing_main_capture_size() {
    use phi_render::{RenderInfo, RenderLevel};
    use phi_ui::UiViewport;

    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("scaled_texture_capture_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = App::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Scale(0.5))].into()).unwrap();
    let target = textures.get("view").unwrap().0;
    app.insert_resource(textures)
        .insert_resource(RenderInfo {
            level: RenderLevel::Standard,
            adapter: "window adapter".to_owned(),
        })
        .insert_resource(UiViewport::new(401, 201, 1.0));
    let camera = app.world.spawn();
    app.world.insert_component(camera, Transform2D::default());
    app.world
        .insert_component(camera, TextureCamera2D::new(target));
    let mut rpc = RpcDispatcher::new(96, 64, ProjectFolder::new(&folder));
    for (window, size) in [
        ((401, 201), (201, 101)),
        ((321, 181), (161, 91)),
        ((10, 100), (5, 50)),
    ] {
        app.world
            .get_resource_mut::<UiViewport>()
            .unwrap()
            .resize(window.0, window.1, 1.0);
        let list = rpc
            .dispatch(&mut app, "render.textures", json!({}))
            .unwrap();
        let capture = rpc
            .dispatch(
                &mut app,
                "render.capture",
                json!({"file_name":"view.png","render_texture":"view"}),
            )
            .unwrap();
        assert_eq!(list["level"], "standard");
        assert_eq!(list["textures"][0]["width"], size.0);
        assert_eq!(list["textures"][0]["height"], size.1);
        assert_eq!(capture["width"], size.0);
        assert_eq!(capture["height"], size.1);
        assert_eq!(
            image::image_dimensions(capture["saved_path"].as_str().unwrap()).unwrap(),
            size
        );
    }
    let main = rpc.dispatch(&mut app, "render.capture", json!({})).unwrap();
    assert_eq!(main["width"], 96);
    assert_eq!(main["height"], 64);
    assert!(main.get("render_texture").is_none());
    assert_eq!(
        image::image_dimensions(main["saved_path"].as_str().unwrap()).unwrap(),
        (96, 64)
    );
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_wrong_texture_name_or_basic_capture_does_not_make_a_file() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("texture_capture_errors_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = App::new();
    let textures = RenderTextures::new(
        [
            ("map".to_owned(), RenderTextureSize::Pixels(64, 32)),
            ("portal".to_owned(), RenderTextureSize::Scale(0.5)),
        ]
        .into(),
    )
    .unwrap();
    app.insert_resource(textures)
        .insert_resource(RenderSettings {
            level: RenderPreference::Basic,
        });
    let mut rpc = RpcDispatcher::new(96, 64, ProjectFolder::new(&folder));
    let unknown = rpc
        .dispatch(
            &mut app,
            "render.capture",
            json!({"render_texture":"missing"}),
        )
        .unwrap_err();
    for name in ["missing", "map", "portal"] {
        assert!(unknown.contains(name), "{unknown}");
    }
    let basic = rpc
        .dispatch(&mut app, "render.capture", json!({"render_texture":"map"}))
        .unwrap_err();
    assert_eq!(basic, "Basic does not draw render textures");
    let wrong = rpc
        .dispatch_with_code(&mut app, "render.capture", json!({"render_texture":4}))
        .unwrap_err();
    assert_eq!(wrong.code, phi_rpc::INVALID_PARAMS);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_capture_with_a_render_texture_above_the_gpu_limit_gives_its_name_and_size() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("huge_texture_capture_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = App::new();
    // No GPU permits 65536 pixels on an axis.
    let textures =
        RenderTextures::new([("huge".to_owned(), RenderTextureSize::Pixels(65536, 16))].into())
            .unwrap();
    app.insert_resource(textures)
        .insert_resource(RenderSettings {
            level: RenderPreference::Standard,
        });
    let mut rpc = RpcDispatcher::new(96, 64, ProjectFolder::new(&folder));

    for params in [
        json!({}),
        json!({"file_name": "huge.png", "render_texture": "huge"}),
    ] {
        let error = rpc
            .dispatch(&mut app, "render.capture", params)
            .unwrap_err()
            .to_string();

        assert!(
            error.contains(
                "render texture \"huge\" in phi.toml has size 65536 by 16, but this GPU permits at \
                 most"
            ),
            "{error}"
        );
    }
    std::fs::remove_dir_all(&folder).unwrap();
}
