use phi_core::{App, Name, Transform2D, Transform3D};
use phi_render::{FrameStats, RenderInfo, RenderLevel};
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use phi_scene::{RenderTextureSize, RenderTextures, TextureCamera2D, TextureCamera3D};
use phi_ui::UiViewport;
use serde_json::json;

#[test]
fn lists_texture_sizes_and_all_cameras_in_draw_order() {
    let mut app = App::new();
    let textures = RenderTextures::new(
        [
            ("empty".to_owned(), RenderTextureSize::Pixels(64, 32)),
            ("view".to_owned(), RenderTextureSize::Scale(0.5)),
        ]
        .into(),
    )
    .unwrap();
    let target = textures.get("view").unwrap().0;
    app.insert_resource(textures)
        .insert_resource(RenderInfo {
            level: RenderLevel::Standard,
            adapter: "test adapter".to_owned(),
        })
        .insert_resource(UiViewport::new(401, 201, 1.0));

    let later = app.world.spawn();
    app.world.insert_component(later, Name("Map".to_owned()));
    app.world.insert_component(later, Transform2D::default());
    app.world.insert_component(
        later,
        TextureCamera2D {
            order: 4,
            ..TextureCamera2D::new(target)
        },
    );
    let earlier = app.world.spawn();
    app.world
        .insert_component(earlier, Name("Portal".to_owned()));
    app.world.insert_component(earlier, Transform3D::default());
    app.world.insert_component(
        earlier,
        TextureCamera3D {
            order: -2,
            ..TextureCamera3D::new(target)
        },
    );
    let inactive = app.world.spawn();
    app.world.insert_component(inactive, Transform3D::default());
    app.world
        .insert_component(inactive, Name("Idle".to_owned()));
    app.world.insert_component(
        inactive,
        TextureCamera3D {
            active: false,
            ..TextureCamera3D::new(target)
        },
    );

    let mut rpc = RpcDispatcher::new(320, 180, ProjectFolder::new(std::env::temp_dir()));
    let response = rpc
        .dispatch(&mut app, "render.textures", json!({}))
        .unwrap();
    assert_eq!(
        response,
        json!({
            "level": "standard",
            "textures": [
                {"name": "empty", "width": 64, "height": 32, "cameras": [], "drawn": false},
                {"name": "view", "width": 201, "height": 101, "drawn": true, "cameras": [
                    {"id": earlier.to_u64(), "name": "Portal", "order": -2, "kind": "3d", "active": true, "state": "drawing"},
                    {"id": inactive.to_u64(), "name": "Idle", "order": 0, "kind": "3d", "active": false, "state": "inactive"},
                    {"id": later.to_u64(), "name": "Map", "order": 4, "kind": "2d", "active": true, "state": "drawing"}
                ]}
            ]
        })
    );

    app.world
        .get_resource_mut::<UiViewport>()
        .unwrap()
        .resize(640, 360, 1.0);
    app.world.get_resource_mut::<RenderInfo>().unwrap().level = RenderLevel::Basic;
    let response = rpc
        .dispatch(&mut app, "render.textures", json!(null))
        .unwrap();
    assert_eq!(response["level"], "basic");
    assert_eq!(response["textures"][0]["width"], 64);
    assert_eq!(response["textures"][1]["width"], 320);
    assert_eq!(response["textures"][1]["height"], 180);
    assert_eq!(response["textures"][1]["drawn"], false);
    assert_eq!(
        response["textures"][1]["cameras"].as_array().unwrap().len(),
        3
    );
    assert_eq!(
        response["textures"][1]["cameras"][0]["state"],
        "unsupported"
    );
    let error = rpc
        .dispatch_with_code(&mut app, "render.textures", json!({"name": "view"}))
        .unwrap_err();
    assert_eq!(error.code, INVALID_PARAMS);
}

#[test]
fn an_empty_project_lists_no_textures_at_the_actual_headless_level() {
    use phi_render::{RenderPreference, RenderSettings};

    let mut app = App::new();
    app.insert_resource(RenderSettings {
        level: RenderPreference::Basic,
    });
    let mut rpc = RpcDispatcher::new(96, 64, ProjectFolder::new(std::env::temp_dir()));
    assert_eq!(
        rpc.dispatch(&mut app, "render.textures", json!({}))
            .unwrap(),
        json!({"level":"basic","textures":[]})
    );
}

#[test]
fn a_skipped_camera_reports_why_its_target_stays_black() {
    use phi_core::Vec3;
    use phi_scene::ClipPlane;

    let mut app = App::new();
    let textures =
        RenderTextures::new([("portal".to_owned(), RenderTextureSize::Pixels(64, 32))].into())
            .unwrap();
    let target = textures.get("portal").unwrap().0;
    app.insert_resource(textures)
        .insert_resource(RenderInfo {
            level: RenderLevel::Standard,
            adapter: "test adapter".to_owned(),
        })
        .insert_resource(UiViewport::new(320, 180, 1.0));
    let entity = app.world.spawn();
    app.world
        .insert_component(entity, Name("Portal".to_owned()));
    let mut camera = TextureCamera3D::new(target);
    let mut rpc = RpcDispatcher::new(320, 180, ProjectFolder::new(std::env::temp_dir()));
    let mut check = |app: &mut App, camera: TextureCamera3D, state: &str| {
        app.world.insert_component(entity, camera);
        let response = rpc.dispatch(app, "render.textures", json!({})).unwrap();
        let texture = &response["textures"][0];
        assert_eq!(texture["drawn"], state == "drawing", "{texture}");
        let view = &texture["cameras"][0];
        assert_eq!(view["name"], "Portal", "{texture}");
        assert_eq!(view["state"], state);
        assert_eq!(view["active"], camera.active);
    };
    check(&mut app, camera, "missing_transform");
    app.world.insert_component(entity, Transform3D::default());
    camera.active = false;
    check(&mut app, camera, "inactive");
    camera.active = true;
    camera.near = -1.0;
    check(&mut app, camera, "bad_projection");
    camera.near = 0.1;
    for point in [Vec3::Z, Vec3::NEG_Z * 300.0] {
        camera.clip_plane = Some(ClipPlane {
            point,
            normal: Vec3::NEG_Z,
        });
        check(&mut app, camera, "bad_clip_plane");
    }
    camera.clip_plane = None;
    check(&mut app, camera, "drawing");
}

#[test]
fn a_scaled_texture_above_the_gpu_limit_lists_the_size_that_the_renderer_uses() {
    let mut app = App::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Scale(2.0))].into()).unwrap();
    let info = RenderInfo {
        level: RenderLevel::Standard,
        adapter: "test adapter".to_owned(),
    };
    let mut stats = FrameStats::new(info.clone());
    stats.max_texture_size = Some(64);
    app.insert_resource(textures)
        .insert_resource(info)
        .insert_resource(stats)
        .insert_resource(UiViewport::new(100, 50, 1.0));

    let mut rpc = RpcDispatcher::new(320, 180, ProjectFolder::new(std::env::temp_dir()));
    let response = rpc
        .dispatch(&mut app, "render.textures", json!({}))
        .unwrap();

    let view = &response["textures"][0];
    assert_eq!((&view["width"], &view["height"]), (&json!(64), &json!(32)));
}
