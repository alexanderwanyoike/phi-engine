#![cfg(all(not(target_arch = "wasm32"), feature = "live_tools"))]

use std::path::Path;

use phi_animation::{write_poses, AnimationPlugin};
use phi_core::{App, Name, Quat, Transform3D};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    animator_state, apply_scene_command, render_world_transform_3d, Animator, PlayAnimationArgs,
    SceneCommand, ScenePlugin,
};
use serde_json::json;

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/posed_strip.rs"]
mod posed_strip;
use posed_strip::{glb, mesh as skin};

fn animated_glb() -> Vec<u8> {
    animated_glb_with_bend(std::f32::consts::FRAC_PI_2)
}

fn animated_glb_with_bend(angle: f32) -> Vec<u8> {
    let (mut root, mut bin) = skin::skinned_mesh();
    let bend = animation::add_animation(&mut root, Some("Bend"));
    animation::add_track(
        &mut root,
        &mut bin,
        bend,
        animation::Track {
            node: 1,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[
                Quat::IDENTITY.to_array(),
                Quat::from_rotation_z(angle).to_array(),
            ],
        },
    );
    let idle = animation::add_animation(&mut root, Some("Idle"));
    animation::add_track(
        &mut root,
        &mut bin,
        idle,
        animation::Track {
            node: 1,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[Quat::IDENTITY.to_array(); 2],
        },
    );
    glb::glb(root, bin)
}

fn animated_strip() -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin).add_plugin(AnimationPlugin);
    app.world = posed_strip::strip_world_from_glb(animated_glb());
    app
}

fn start(app: &mut App, speed: f32, time: Option<f32>) -> u64 {
    let id = app.world.query::<Animator>()[0].0.to_u64();
    apply_scene_command(
        &mut app.world,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id,
            clip: "Bend".to_owned(),
            from: None,
            crossfade: 0.0,
            speed,
            looped: false,
            time,
            layer: None,
        }),
    )
    .unwrap();
    id
}

#[test]
fn a_full_capture_at_the_clip_end_matches_the_independent_rigid_pose() {
    let mut app = animated_strip();
    let id = start(&mut app, 0.0, Some(1.0));
    write_poses(&mut app.world).unwrap();
    assert_eq!(animator_state(&app.world, id).unwrap().time, 1.0);
    let mut renderer = HeadlessRenderer::new_with_level(640, 400, Some(RenderLevel::Full)).unwrap();
    assert_eq!(renderer.caps().level, RenderLevel::Full);
    let expected = renderer
        .render_to_rgba8(&FrameDesc::extract(&posed_strip::strip_world(true)), None)
        .unwrap();
    let actual = renderer
        .render_to_rgba8(&FrameDesc::extract(&app.world), None)
        .unwrap();
    assert!(
        expected
            .chunks_exact(4)
            .filter(|pixel| pixel[1] > 128 && pixel[1].saturating_sub(pixel[0]) > 40)
            .count()
            > 1000
    );
    let different = differing_pixels(&expected, &actual);
    assert!(
        different <= 32,
        "Full capture differs at {different} pixels"
    );
    if let Some(dir) = std::env::var_os("PHI_ANIMATION_CAPTURE_DIR") {
        let dir = Path::new(&dir);
        for (name, pixels) in [("clip-time.png", actual), ("reference.png", expected)] {
            image::save_buffer(dir.join(name), &pixels, 640, 400, image::ColorType::Rgba8).unwrap();
        }
    }
}

#[test]
fn stepping_the_same_number_of_frames_through_rpc_repeats_the_pose() {
    let mut observations = Vec::new();
    for _ in 0..2 {
        let mut app = animated_strip();
        let id = start(&mut app, 1.0, None);
        let tip = app
            .world
            .query::<Name>()
            .into_iter()
            .find(|(_, name)| name.0 == "Tip")
            .unwrap()
            .0;
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        let mut rpc = RpcDispatcher::new(640, 400, folder);
        rpc.dispatch(&mut app, "playtest.step", json!({"count": 30}))
            .unwrap();
        let state = animator_state(&app.world, id).unwrap();
        assert!((state.time - 0.5).abs() < 0.00001);
        let pose = *app.world.get_component::<Transform3D>(tip).unwrap();
        assert!(pose
            .rotation
            .abs_diff_eq(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4), 0.00001));
        observations.push((
            state,
            pose,
            render_world_transform_3d(&app.world, tip).unwrap(),
        ));
    }
    assert_eq!(observations[0], observations[1]);
}

#[test]
fn a_full_capture_in_the_middle_of_a_crossfade_matches_the_hand_pose() {
    let mut app = animated_strip();
    let id = app.world.query::<Animator>()[0].0.to_u64();
    let mut renderer = HeadlessRenderer::new_with_level(640, 400, Some(RenderLevel::Full)).unwrap();
    assert_eq!(renderer.caps().level, RenderLevel::Full);
    apply_scene_command(
        &mut app.world,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id,
            clip: "Idle".to_owned(),
            from: None,
            crossfade: 0.0,
            speed: 0.0,
            looped: false,
            time: Some(0.0),
            layer: None,
        }),
    )
    .unwrap();
    write_poses(&mut app.world).unwrap();
    let start = renderer
        .render_to_rgba8(&FrameDesc::extract(&app.world), None)
        .unwrap();

    apply_scene_command(
        &mut app.world,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id,
            clip: "Bend".to_owned(),
            from: None,
            crossfade: 0.2,
            speed: 0.0,
            looped: false,
            time: Some(1.0),
            layer: None,
        }),
    )
    .unwrap();
    app.step_frames(6, 1.0 / 60.0);
    write_poses(&mut app.world).unwrap();
    let middle = renderer
        .render_to_rgba8(&FrameDesc::extract(&app.world), None)
        .unwrap();

    let mut reference_world = posed_strip::strip_world(false);
    let tip = reference_world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Tip")
        .unwrap()
        .0;
    reference_world
        .get_component_mut::<Transform3D>(tip)
        .unwrap()
        .rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
    let reference = renderer
        .render_to_rgba8(&FrameDesc::extract(&reference_world), None)
        .unwrap();
    let different = differing_pixels(&reference, &middle);
    assert!(different <= 32, "middle pose differs at {different} pixels");

    app.step_frames(6, 1.0 / 60.0);
    write_poses(&mut app.world).unwrap();
    let end = renderer
        .render_to_rgba8(&FrameDesc::extract(&app.world), None)
        .unwrap();
    assert_ne!(start, middle);
    assert_ne!(middle, end);
    if let Some(dir) = std::env::var_os("PHI_ANIMATION_CAPTURE_DIR") {
        let dir = Path::new(&dir);
        for (name, pixels) in [
            ("fade-start.png", start),
            ("fade-middle.png", middle),
            ("fade-reference.png", reference),
            ("fade-end.png", end),
        ] {
            image::save_buffer(dir.join(name), &pixels, 640, 400, image::ColorType::Rgba8).unwrap();
        }
    }
}

/// Counts the pixels where a channel differs by more than the noise of two GPU renders.
fn differing_pixels(expected: &[u8], actual: &[u8]) -> usize {
    assert_eq!(expected.len(), actual.len(), "the captures differ in size");
    expected
        .chunks_exact(4)
        .zip(actual.chunks_exact(4))
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(&a, &b)| a.abs_diff(b) > 6))
        .count()
}

fn rigid_quarter_pose() -> phi_core::World {
    let (mut root, mut bin) = skin::skinned_mesh();
    let pivot = phi_core::Vec3::Y;
    let rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_8);
    let positions: Vec<_> = (0..6)
        .flat_map(|row| {
            [-0.5, 0.5].map(move |x| {
                let rest = phi_core::Vec3::new(x, row as f32 * 0.5, 0.0);
                let tip = pivot + rotation * (rest - pivot);
                match row {
                    0 | 1 => rest,
                    2 => rest.lerp(tip, 0.5),
                    _ => tip,
                }
            })
        })
        .flat_map(|position| position.to_array())
        .flat_map(f32::to_le_bytes)
        .collect();
    bin[..positions.len()].copy_from_slice(&positions);
    root["accessors"][0]["min"] = json!([-2.0, 0.0, 0.0]);
    root["accessors"][0]["max"] = json!([1.0, 3.0, 0.0]);
    root["nodes"] = json!([{"name": "Strip", "mesh": 0}]);
    root["scenes"] = json!([{"nodes": [0]}]);
    root.as_object_mut().unwrap().remove("skins");
    let attributes = root["meshes"][0]["primitives"][0]["attributes"]
        .as_object_mut()
        .unwrap();
    attributes.remove("JOINTS_0");
    attributes.remove("WEIGHTS_0");
    posed_strip::strip_world_from_glb(glb::glb(root, bin))
}

#[test]
fn rpc_play_then_capture_shows_the_exact_quarter_clip_pose_without_a_step() {
    let mut app = animated_strip();
    let id = start(&mut app, 1.0, None);
    app.step_frames(6, 1.0 / 60.0);
    assert!(!app.world.query::<phi_scene::RenderPose3D>().is_empty());
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(640, 400, ProjectFolder::new(folder.path()));
    app.world.insert_resource(phi_render::RenderSettings {
        level: phi_render::RenderPreference::Full,
    });
    let before = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();
    let state = rpc
        .dispatch(
            &mut app,
            "animation.play",
            json!({"id": id, "clip": "Bend", "time": 0.25, "speed": 0}),
        )
        .unwrap();
    assert_eq!(state["time"], 0.25);
    assert_eq!(state["speed"].as_f64(), Some(0.0));
    assert_eq!(state["clip"], "Bend");
    assert!(app.world.query::<phi_scene::RenderPose3D>().is_empty());
    let tip = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Tip")
        .unwrap()
        .0;
    let expected_rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_8);
    let global = app
        .world
        .get_component::<phi_scene::GlobalTransform3D>(tip)
        .unwrap();
    assert!(global
        .0
        .transform_vector3(phi_core::Vec3::Y)
        .abs_diff_eq(expected_rotation * phi_core::Vec3::Y, 0.00001));
    assert_eq!(
        rpc.dispatch(&mut app, "animation.state", json!({"id": id}))
            .unwrap(),
        state
    );
    let capture = rpc
        .dispatch(
            &mut app,
            "render.capture",
            json!({"file_name": "quarter.png"}),
        )
        .unwrap();
    let actual = image::open(capture["saved_path"].as_str().unwrap())
        .unwrap()
        .to_rgba8()
        .into_raw();
    let mut renderer = HeadlessRenderer::new_with_level(640, 400, Some(RenderLevel::Full)).unwrap();
    assert_eq!(renderer.caps().level, RenderLevel::Full);
    let expected = renderer
        .render_to_rgba8(&FrameDesc::extract(&rigid_quarter_pose()), None)
        .unwrap();
    let after = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();
    assert_eq!(before["frame"], after["frame"]);
    assert_eq!(before["elapsed_seconds"], after["elapsed_seconds"]);
    assert!(
        expected
            .chunks_exact(4)
            .filter(|pixel| pixel[1] > 128 && pixel[1].saturating_sub(pixel[0]) > 40)
            .count()
            > 1000
    );
    let different = differing_pixels(&expected, &actual);
    assert!(
        different <= 32,
        "quarter pose differs at {different} pixels"
    );
    if let Some(dir) = std::env::var_os("PHI_ANIMATION_CAPTURE_DIR") {
        let dir = Path::new(&dir);
        for (name, pixels) in [
            ("rpc-quarter.png", actual),
            ("rpc-quarter-reference.png", expected),
        ] {
            image::save_buffer(dir.join(name), &pixels, 640, 400, image::ColorType::Rgba8).unwrap();
        }
    }
}

#[test]
fn mcp_plays_an_unloaded_external_clip_and_lists_the_animator() {
    use phi_asset::{AssetPath, AssetServer, LoadState, MemoryReader};
    use phi_mcp::McpServer;
    let reader = MemoryReader::default();
    let external = "assets/models/external.GlB";
    reader
        .insert(posed_strip::STRIP_PATH, animated_glb())
        .unwrap();
    reader.insert(external, animated_glb()).unwrap();
    let mut app = App::new();
    app.add_plugin(ScenePlugin).add_plugin(AnimationPlugin);
    app.world = posed_strip::strip_world_from_reader(reader);
    let path = AssetPath::new(external).unwrap();
    assert_eq!(
        app.world
            .get_resource::<AssetServer>()
            .unwrap()
            .state(&path),
        None
    );
    let entity = app.world.query::<Animator>()[0].0;
    let id = entity.to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(640, 400, ProjectFolder::new(folder.path()));
    let mut mcp = McpServer::new(640, 400, ProjectFolder::new(folder.path()));
    let idle = rpc
        .dispatch(&mut app, "animation.state", json!({"id":id}))
        .unwrap();
    assert_eq!(idle["clip"], serde_json::Value::Null);
    let response = mcp
        .handle_message(
            &mut app,
            json!({
                "jsonrpc":"2.0", "id":1, "method":"tools/call",
                "params":{"name":"animation_play_clip","arguments":{
                    "id":id,"clip":"Bend","from":external,"time":0.25,"speed":0,"loop":true
                }}
            }),
        )
        .unwrap();
    assert_ne!(response["result"]["isError"], true, "{response}");
    let state: serde_json::Value =
        serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(state["from"], external);
    assert_eq!(state["time"], 0.25);
    assert_eq!(state["loop"], true);
    assert_eq!(
        app.world
            .get_resource::<AssetServer>()
            .unwrap()
            .state(&path),
        Some(&LoadState::Ready)
    );
    let response = mcp
        .handle_message(
            &mut app,
            json!({
                "jsonrpc":"2.0", "id":2, "method":"tools/call",
                "params":{"name":"animation_get_state","arguments":{"id":id}}
            }),
        )
        .unwrap();
    let actual: serde_json::Value =
        serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(actual, state);
    for method in ["scene.list", "scene.tree"] {
        let listing = rpc.dispatch(&mut app, method, json!({})).unwrap();
        let entities = listing["entities"].as_array().unwrap();
        let root = entities.iter().find(|e| e["id"] == id).unwrap();
        assert_eq!(root["animator"], state);
        assert_eq!(
            entities
                .iter()
                .filter(|e| e.get("animator").is_some())
                .count(),
            1
        );
        if method == "scene.tree" {
            assert!(listing["roots"].as_array().unwrap().contains(&json!(id)));
            let children = root["children"].as_array().unwrap();
            assert!(!children.is_empty());
            for child in children {
                assert_eq!(
                    entities.iter().find(|e| &e["id"] == child).unwrap()["parent"],
                    id
                );
            }
        }
    }
    let failed = rpc
        .dispatch(
            &mut app,
            "animation.play",
            json!({
                "id":id,"clip":"Bend","from":"assets/models/absent.glb"
            }),
        )
        .unwrap_err();
    assert!(failed.contains("absent.glb"), "{failed}");
    assert_eq!(
        rpc.dispatch(&mut app, "animation.state", json!({"id":id}))
            .unwrap(),
        state
    );
}

#[test]
fn rpc_and_mcp_return_invalid_params_for_animation_ranges() {
    use phi_mcp::McpServer;
    let mut app = animated_strip();
    let id = app.world.query::<Animator>()[0].0.to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(640, 400, ProjectFolder::new(folder.path()));
    let mut mcp = McpServer::new(640, 400, ProjectFolder::new(folder.path()));
    let idle = rpc
        .dispatch(&mut app, "animation.state", json!({"id":id}))
        .unwrap();
    for (field, value) in [
        ("time", 2.0),
        ("time", 1e100),
        ("speed", 1e100),
        ("crossfade", 1e100),
    ] {
        let mut args = json!({"id":id,"clip":"Bend"});
        args[field] = json!(value);
        let error = rpc
            .dispatch_with_code(&mut app, "animation.play", args.clone())
            .unwrap_err();
        assert_eq!(error.code, -32602, "{field}: {}", error.message);
        let response = mcp
            .handle_message(
                &mut app,
                json!({
                    "jsonrpc":"2.0", "id":1, "method":"tools/call",
                    "params":{"name":"animation_play_clip","arguments":args}
                }),
            )
            .unwrap();
        assert_eq!(response["error"]["code"], -32602, "{response}");
        assert_eq!(
            rpc.dispatch(&mut app, "animation.state", json!({"id":id}))
                .unwrap(),
            idle
        );
    }
}

#[path = "animation_capture/mount.rs"]
mod mount;

#[path = "animation_capture/recovery.rs"]
mod recovery;

#[path = "animation_capture/layers.rs"]
mod layers;
