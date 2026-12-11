use super::{animated_glb, animated_glb_with_bend, animation, glb, posed_strip, skin, start};
use phi_animation::AnimationPlugin;
use phi_asset::{AssetPath, AssetServer, LoadState, MemoryReader};
use phi_core::{App, Name, Quat, Transform3D, Vec3};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{spawn_model, GlobalTransform3D, ModelInstanceNode, ScenePlugin};
use serde_json::json;

const EXTERNAL: &str = "assets/models/external.glb";

fn app_with_external(bytes: Vec<u8>) -> (App, MemoryReader) {
    let reader = MemoryReader::default();
    reader
        .insert(posed_strip::STRIP_PATH, animated_glb())
        .unwrap();
    reader.insert(EXTERNAL, bytes).unwrap();
    let mut app = App::new();
    app.add_plugin(ScenePlugin).add_plugin(AnimationPlugin);
    app.world = posed_strip::strip_world_from_reader(reader.clone());
    (app, reader)
}

#[test]
fn rpc_waits_for_a_failed_reload_and_reuses_the_last_good_clip() {
    let (mut app, reader) = app_with_external(animated_glb());
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(640, 400, ProjectFolder::new(folder.path()));
    let root = app.world.query::<phi_scene::Animator>()[0].0.to_u64();
    let play = |rpc: &mut RpcDispatcher, app: &mut App, clip: &str| {
        rpc.dispatch(
            app,
            "animation.play",
            json!({"id": root, "clip": clip, "from": EXTERNAL, "speed": 0.0, "time": 0.25}),
        )
    };
    play(&mut rpc, &mut app, "Bend").unwrap();

    reader.insert(EXTERNAL, b"not a model".to_vec()).unwrap();
    let path = AssetPath::new(EXTERNAL).unwrap();
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .reload(path.file());
    assert_eq!(play(&mut rpc, &mut app, "Bend").unwrap()["time"], 0.25);
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert!(matches!(server.state(&path), Some(LoadState::Failed(_))));
    assert_eq!(play(&mut rpc, &mut app, "Bend").unwrap()["time"], 0.25);
    let failed = play(&mut rpc, &mut app, "New").unwrap_err();
    assert!(
        failed.contains("Animator.play cannot use") && failed.contains(EXTERNAL),
        "{failed}"
    );
}

#[test]
fn rpc_waits_for_a_reloaded_clip_and_uses_its_new_pose() {
    let (mut app, reader) = app_with_external(animated_glb());
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(640, 400, ProjectFolder::new(folder.path()));
    let id = app.world.query::<phi_scene::Animator>()[0].0.to_u64();
    let tip = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Tip")
        .unwrap()
        .0;
    let play = |rpc: &mut RpcDispatcher, app: &mut App| {
        rpc.dispatch(
            app,
            "animation.play",
            json!({
                "id": id, "clip": "Bend", "from": EXTERNAL, "speed": 0.0, "time": 0.25
            }),
        )
        .unwrap()
    };
    let pose = |app: &App| {
        app.world
            .get_component::<Transform3D>(tip)
            .unwrap()
            .rotation
    };
    play(&mut rpc, &mut app);
    let old = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2 * 0.25);
    assert!(pose(&app).dot(old).abs() > 0.99999);

    let angle = std::f32::consts::FRAC_PI_3;
    reader
        .insert(EXTERNAL, animated_glb_with_bend(angle))
        .unwrap();
    let path = AssetPath::new(EXTERNAL).unwrap();
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .reload(path.file());
    assert_eq!(
        app.world
            .get_resource::<AssetServer>()
            .unwrap()
            .state(&path),
        Some(&LoadState::Loading)
    );

    assert_eq!(play(&mut rpc, &mut app)["time"], 0.25);
    let expected = Quat::from_rotation_z(angle * 0.25);
    assert!(
        pose(&app).dot(expected).abs() > 0.99999,
        "rotation: {:?}",
        pose(&app)
    );
    assert_eq!(
        app.world
            .get_resource::<AssetServer>()
            .unwrap()
            .state(&path),
        Some(&LoadState::Ready)
    );
}

fn broken_glb() -> Vec<u8> {
    let (mut root, mut bin) = skin::skinned_mesh();
    let clip = animation::add_animation(&mut root, Some("Broken"));
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 1,
            property: "rotation",
            interpolation: "CUBICSPLINE",
            times: &[0.0, 1.0],
            values: &[
                [0.0; 4],
                [0.0, 0.0, 0.0, 1.0],
                [0.0; 4],
                [0.0; 4],
                [0.0, 0.0, 0.0, -1.0],
                [0.0; 4],
            ],
        },
    );
    glb::glb(root, bin)
}

#[test]
fn a_failed_rpc_seek_still_propagates_the_healthy_simulation_pose() {
    let (mut app, _) = app_with_external(broken_glb());
    let healthy_tip = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Tip")
        .unwrap()
        .0;
    start(&mut app, 1.0, None);
    let instance: ModelInstanceNode =
        serde_json::from_value(json!({"model": posed_strip::STRIP_PATH})).unwrap();
    let other = spawn_model(&mut app.world, &instance, None).unwrap();
    app.tick(1.0 / 60.0);
    app.tick(1.0 / 120.0);
    let rotation = app
        .world
        .get_component::<phi_core::Transform3D>(healthy_tip)
        .unwrap()
        .rotation;
    let expected = rotation * Vec3::Y;
    let shown = |app: &App| {
        app.world
            .get_component::<GlobalTransform3D>(healthy_tip)
            .unwrap()
            .0
            .transform_vector3(Vec3::Y)
    };
    assert!(!shown(&app).abs_diff_eq(expected, 0.00001));

    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(640, 400, ProjectFolder::new(folder.path()));
    let error = rpc
        .dispatch(
            &mut app,
            "animation.play",
            json!({
                "id": other.to_u64(), "clip": "Broken", "from": EXTERNAL, "time": 0.5, "speed": 0.0
            }),
        )
        .unwrap_err();
    assert!(error.contains("cannot sample animation pose"), "{error}");
    assert!(shown(&app).abs_diff_eq(expected, 0.00001));

    let healthy = app
        .world
        .query::<phi_scene::Animator>()
        .into_iter()
        .find(|(id, _)| *id != other)
        .unwrap()
        .0;
    let state = rpc
        .dispatch(
            &mut app,
            "animation.play",
            json!({"id": healthy.to_u64(), "clip": "Bend", "time": 0.5, "speed": 0}),
        )
        .unwrap();
    assert_eq!(state["time"], 0.5);
}
