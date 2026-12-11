use super::{animated_strip, differing_pixels, rigid_quarter_pose};
use phi_core::{App, Name, Quat, Transform3D};
use phi_mcp::McpServer;
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::Animator;
use serde_json::{json, Value};
use std::path::Path;

fn rpc_for(folder: &Path) -> RpcDispatcher {
    RpcDispatcher::new(640, 400, ProjectFolder::new(folder))
}

fn call(rpc: &mut RpcDispatcher, app: &mut App, method: &str, params: Value) -> Value {
    rpc.dispatch(app, method, params).unwrap()
}

#[test]
fn rpc_captures_a_layer_clip_over_a_base_clip_without_a_step() {
    let mut app = animated_strip();
    let id = app.world.query::<Animator>()[0].0.to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = rpc_for(folder.path());
    app.world.insert_resource(phi_render::RenderSettings {
        level: phi_render::RenderPreference::Full,
    });
    let set = call(
        &mut rpc,
        &mut app,
        "animation.set_layer",
        json!({"id": id, "layer": "upperBody", "bones": ["Tip"]}),
    );
    assert_eq!(
        set["layers"],
        json!([{"name": "upperBody", "bones": ["Tip"], "weight": 1.0,
                "clip": null, "from": null, "time": 0.0, "length": 0.0,
                "speed": 1.0, "loop": false, "finished": false}])
    );
    call(
        &mut rpc,
        &mut app,
        "animation.play",
        json!({"id": id, "clip": "Idle", "time": 0, "speed": 0}),
    );
    let state = call(
        &mut rpc,
        &mut app,
        "animation.play",
        json!({"id": id, "clip": "Bend", "layer": "upperBody", "time": 0.25, "speed": 0}),
    );
    assert_eq!(state["clip"], "Idle");
    assert_eq!(state["layers"][0]["clip"], "Bend");
    assert_eq!(state["layers"][0]["time"], 0.25);
    assert_eq!(
        call(&mut rpc, &mut app, "animation.state", json!({"id": id})),
        state
    );
    for method in ["scene.list", "scene.tree"] {
        let listed = call(&mut rpc, &mut app, method, json!({}));
        let root = listed["entities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entity| entity["id"] == id)
            .unwrap();
        assert_eq!(root["animator"]["layers"], state["layers"], "{method}");
    }
    let capture = call(
        &mut rpc,
        &mut app,
        "render.capture",
        json!({"file_name": "walk-and-aim.png"}),
    );
    let actual = image::open(capture["saved_path"].as_str().unwrap())
        .unwrap()
        .to_rgba8()
        .into_raw();
    let mut renderer = HeadlessRenderer::new_with_level(640, 400, Some(RenderLevel::Full)).unwrap();
    let expected = renderer
        .render_to_rgba8(&FrameDesc::extract(&rigid_quarter_pose()), None)
        .unwrap();
    let different = differing_pixels(&expected, &actual);
    assert!(different <= 32, "layer pose differs at {different} pixels");
    if let Some(dir) = std::env::var_os("PHI_ANIMATION_CAPTURE_DIR") {
        let dir = Path::new(&dir);
        for (name, pixels) in [
            ("rpc-layer.png", actual),
            ("rpc-layer-reference.png", expected),
        ] {
            image::save_buffer(dir.join(name), &pixels, 640, 400, image::ColorType::Rgba8).unwrap();
        }
    }
}

#[test]
fn rpc_stops_a_layer_and_keeps_its_weight() {
    let mut app = animated_strip();
    let id = app.world.query::<Animator>()[0].0.to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = rpc_for(folder.path());
    call(
        &mut rpc,
        &mut app,
        "animation.set_layer",
        json!({"id": id, "layer": "upperBody", "bones": ["Tip"], "weight": 0.5}),
    );
    call(
        &mut rpc,
        &mut app,
        "animation.play",
        json!({"id": id, "clip": "Bend", "layer": "upperBody", "time": 0.5, "speed": 0}),
    );
    let stopped = call(
        &mut rpc,
        &mut app,
        "animation.stop",
        json!({"id": id, "layer": "upperBody", "crossfade": 0.15}),
    );
    assert_eq!(stopped["layers"][0]["clip"], Value::Null);
    assert_eq!(stopped["layers"][0]["weight"], 0.5);
    let empty = call(
        &mut rpc,
        &mut app,
        "animation.stop",
        json!({"id": id, "layer": "upperBody"}),
    );
    assert_eq!(empty["layers"][0]["clip"], Value::Null);
}

#[test]
fn rpc_and_mcp_return_invalid_params_for_wrong_layer_arguments() {
    let mut app = animated_strip();
    let id = app.world.query::<Animator>()[0].0.to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = rpc_for(folder.path());
    let mut mcp = McpServer::new(640, 400, ProjectFolder::new(folder.path()));
    call(
        &mut rpc,
        &mut app,
        "animation.set_layer",
        json!({"id": id, "layer": "upperBody", "bones": ["Tip"]}),
    );
    call(
        &mut rpc,
        &mut app,
        "animation.set_layer",
        json!({"id": id, "layer": "mesh", "bones": ["Strip"]}),
    );
    let before = call(&mut rpc, &mut app, "animation.state", json!({"id": id}));
    for (tool, method, args, message) in [
        (
            "animation_set_layer",
            "animation.set_layer",
            json!({"id": id, "layer": "arms", "bones": ["Spine9"]}),
            format!(
                "The layer arms found no bone Spine9 in {}.",
                super::posed_strip::STRIP_PATH
            ),
        ),
        (
            "animation_set_layer",
            "animation.set_layer",
            json!({"id": id, "layer": "arms"}),
            "The layer arms needs one bone or more, such as ['Spine01'].".to_owned(),
        ),
        (
            "animation_set_layer",
            "animation.set_layer",
            json!({"id": id, "layer": "arms", "bones": []}),
            "The layer arms needs one bone or more, such as ['Spine01'].".to_owned(),
        ),
        (
            "animation_set_layer",
            "animation.set_layer",
            json!({"id": id, "layer": "", "bones": ["Tip"]}),
            "A layer needs a name, such as upperBody.".to_owned(),
        ),
        (
            "animation_set_layer",
            "animation.set_layer",
            json!({"id": id, "layer": "upperBody", "weight": 2}),
            "The layer upperBody needs a weight from 0 to 1, such as 0.5. It got 2.".to_owned(),
        ),
        (
            "animation_play_clip",
            "animation.play",
            json!({"id": id, "clip": "Bend", "layer": "uperBody"}),
            "The Animator has no layer uperBody. It has upperBody, mesh.".to_owned(),
        ),
        (
            "animation_play_clip",
            "animation.play",
            json!({"id": id, "clip": "Bend", "layer": "mesh"}),
            "Animator.play found no track of Bend that moves a bone of the layer mesh.".to_owned(),
        ),
        (
            "animation_stop_layer",
            "animation.stop",
            json!({"id": id, "layer": "uperBody"}),
            "The Animator has no layer uperBody. It has upperBody, mesh.".to_owned(),
        ),
    ] {
        let error = rpc
            .dispatch_with_code(&mut app, method, args.clone())
            .unwrap_err();
        assert_eq!(error.code, -32602, "{method} {args}: {}", error.message);
        assert!(error.message.contains(&message), "{}", error.message);
        let response = mcp
            .handle_message(
                &mut app,
                json!({
                    "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                    "params": {"name": tool, "arguments": args}
                }),
            )
            .unwrap();
        assert_eq!(response["error"]["code"], -32602, "{response}");
        assert_eq!(
            call(&mut rpc, &mut app, "animation.state", json!({"id": id})),
            before
        );
    }
}

#[test]
fn rpc_stop_with_no_crossfade_shows_the_base_pose_without_a_step() {
    let mut app = animated_strip();
    let id = app.world.query::<Animator>()[0].0.to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = rpc_for(folder.path());
    let tip = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Tip")
        .unwrap()
        .0;
    call(
        &mut rpc,
        &mut app,
        "animation.set_layer",
        json!({"id": id, "layer": "upperBody", "bones": ["Tip"]}),
    );
    call(
        &mut rpc,
        &mut app,
        "animation.play",
        json!({"id": id, "clip": "Idle", "time": 0, "speed": 0}),
    );
    call(
        &mut rpc,
        &mut app,
        "animation.play",
        json!({"id": id, "clip": "Bend", "layer": "upperBody", "time": 0.5, "speed": 0}),
    );
    let bent = app
        .world
        .get_component::<Transform3D>(tip)
        .unwrap()
        .rotation;
    assert!(bent.abs_diff_eq(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4), 0.00001));
    call(
        &mut rpc,
        &mut app,
        "animation.stop",
        json!({"id": id, "layer": "upperBody", "crossfade": 0}),
    );
    let rest = app
        .world
        .get_component::<Transform3D>(tip)
        .unwrap()
        .rotation;
    assert!(rest.abs_diff_eq(Quat::IDENTITY, 0.00001), "{rest}");
}
