use phi_core::{App, Name, Transform2D, Transform3D};
use phi_render::{RenderInfo, RenderLevel};
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use phi_scene::{RenderTextureSize, RenderTextures, TextureCamera2D, TextureCamera3D};
use phi_ui::UiViewport;
use serde_json::json;

#[test]
fn lists_texture_sizes_and_active_cameras_in_draw_order() {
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
                    {"id": earlier.to_u64(), "name": "Portal", "order": -2, "kind": "3d"},
                    {"id": later.to_u64(), "name": "Map", "order": 4, "kind": "2d"}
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
        2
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
