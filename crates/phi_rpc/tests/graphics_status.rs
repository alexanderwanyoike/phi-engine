use phi_core::App;
use phi_render::{FrameStats, RenderInfo, RenderLevel};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::json;

#[test]
fn graphics_reports_the_requested_and_effective_sample_counts() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let unknown = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(unknown["msaa"], 4);
    assert!(unknown["msaa4_available"].is_null());
    assert!(unknown["effective_msaa"].is_null());

    app.world.insert_resource(FrameStats::new(RenderInfo {
        level: RenderLevel::Standard,
        adapter: "Adapter without four-sample resolve".to_owned(),
    }));
    let unsupported = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(unsupported["msaa"], 4);
    assert_eq!(unsupported["msaa4_available"], false);
    assert_eq!(unsupported["effective_msaa"], 1);

    app.world
        .get_resource_mut::<FrameStats>()
        .unwrap()
        .msaa4_available = true;
    let supported = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(supported["effective_msaa"], 4);
    let off = rpc
        .dispatch(&mut app, "render.set_graphics", json!({"msaa": 1}))
        .unwrap();
    assert_eq!(off["msaa"], 1);
    assert_eq!(off["msaa4_available"], true);
    assert_eq!(off["effective_msaa"], 1);
    let on = rpc
        .dispatch(&mut app, "render.set_graphics", json!({"msaa": 4}))
        .unwrap();
    assert_eq!(on["effective_msaa"], 4);
}

#[test]
fn graphics_reports_fxaa_fallback_when_msaa_is_unavailable() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let unknown = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert!(unknown["effective_fxaa"].is_null());

    app.world.insert_resource(FrameStats::new(RenderInfo {
        level: RenderLevel::Standard,
        adapter: "No four-sample resolve".to_owned(),
    }));
    let fallback = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(fallback["fxaa"], false);
    assert_eq!(fallback["effective_fxaa"], true);

    app.world
        .get_resource_mut::<FrameStats>()
        .unwrap()
        .msaa4_available = true;
    let supported = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(supported["effective_fxaa"], false);

    let requested = rpc
        .dispatch(&mut app, "render.set_graphics", json!({"fxaa":true}))
        .unwrap();
    assert_eq!(requested["effective_fxaa"], true);
    app.world.insert_resource(FrameStats::new(RenderInfo {
        level: RenderLevel::Basic,
        adapter: "CPU".to_owned(),
    }));
    let basic = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(basic["fxaa"], true);
    assert_eq!(basic["effective_fxaa"], false);
}

#[test]
fn graphics_reports_ao_availability_and_effective_quality() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let unknown = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert!(unknown["ambient_occlusion_available"].is_null());
    assert!(unknown["effective_ambient_occlusion"].is_null());
    app.world.insert_resource(FrameStats::new(RenderInfo {
        level: RenderLevel::Full,
        adapter: "Adapter with four storage textures".to_owned(),
    }));
    let unavailable = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(unavailable["ambient_occlusion"], "high");
    assert_eq!(unavailable["ambient_occlusion_available"], false);
    assert_eq!(unavailable["effective_ambient_occlusion"], "off");
    app.world
        .get_resource_mut::<FrameStats>()
        .unwrap()
        .ambient_occlusion_available = true;
    let supported = rpc
        .dispatch(
            &mut app,
            "render.set_graphics",
            json!({"ambient_occlusion":"ultra"}),
        )
        .unwrap();
    assert_eq!(supported["ambient_occlusion_available"], true);
    assert_eq!(supported["effective_ambient_occlusion"], "ultra");
    app.world.insert_resource(FrameStats::new(RenderInfo {
        level: RenderLevel::Standard,
        adapter: "Standard".to_owned(),
    }));
    let standard = rpc
        .dispatch(&mut app, "render.graphics", json!({}))
        .unwrap();
    assert_eq!(standard["ambient_occlusion"], "ultra");
    assert_eq!(standard["effective_ambient_occlusion"], "off");
}
