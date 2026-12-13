use std::path::{Path, PathBuf};

use phi_animation::AnimationPlugin;
use phi_asset::{AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Transform3D, Vec3};
use phi_scene::{
    animator_state, spawn_model, AnimationTarget, Animator, Model, ModelInstance,
    ModelInstanceNode, PrefabDocument, PrefabLibrary, ScenePlugin, ScriptAttachment,
    ScriptComponents, SkinnedMesh3D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

#[path = "../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
mod skin;
#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod tracks;

const MODEL: &str = "assets/models/strip.glb";
const MOVES: &str = "assets/models/moves.glb";
const BAD: &str = "assets/models/bad.glb";
const UNREADY: &str = "assets/models/unready.glb";
const PREFAB: &str = "prefabs/animated-room.pfb";

fn model_glb() -> Vec<u8> {
    let (mut root, mut bytes) = skin::skinned_mesh();
    let run = tracks::add_animation(&mut root, Some("Run"));
    tracks::add_track(
        &mut root,
        &mut bytes,
        run,
        tracks::Track {
            node: 1,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]],
        },
    );
    glb::glb(root, bytes)
}

fn moves_glb(matching: bool) -> Vec<u8> {
    let (mut root, mut bytes) = clip_only::clip_only();
    if !matching {
        root["nodes"][1]["name"] = json!("OtherArmature");
    }
    let wave = tracks::add_animation(&mut root, Some("Wave"));
    tracks::add_track(
        &mut root,
        &mut bytes,
        wave,
        tracks::Track {
            node: 0,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0, 1.0, 0.0], [0.0, 3.0, 0.0]],
        },
    );
    glb::glb(root, bytes)
}

fn script_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/animator/index.ts")
}

fn start_app(component: Option<&str>, script: PathBuf) -> (App, Entity) {
    let (app, actor, _) = start_app_with_reader(component, script);
    (app, actor)
}

fn start_app_with_reader(component: Option<&str>, script: PathBuf) -> (App, Entity, MemoryReader) {
    let reader = MemoryReader::default();
    reader.insert(MODEL, model_glb()).unwrap();
    reader.insert(MOVES, moves_glb(true)).unwrap();
    reader.insert(BAD, moves_glb(false)).unwrap();
    reader.insert(UNREADY, moves_glb(true)).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader.clone()))
        .add_plugin(AssetPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)))
        .add_plugin(AnimationPlugin);
    let assets = app.world.get_resource_mut::<AssetServer>().unwrap();
    for path in [MODEL, MOVES, BAD] {
        assets.load::<Model>(path).unwrap();
    }
    assets.poll();
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 17,
        "root": {"name": "room", "children": [
            {"name": "mount", "bone_attachment": {"model": "body", "bone": "Tip"}},
            {"model": MODEL, "name": "body"}
        ]}
    }))
    .unwrap();
    app.insert_resource(PrefabLibrary::new([(PREFAB.to_owned(), prefab)].into()).unwrap());

    let actor = app.world.spawn();
    app.world.insert_component(actor, Transform3D::default());
    if let Some(component) = component {
        app.world.insert_component(
            actor,
            ScriptComponents(vec![ScriptAttachment {
                component: component.to_owned(),
                props: Default::default(),
            }]),
        );
    }
    (app, actor, reader)
}

fn place_model(app: &mut App, actor: Entity) -> Entity {
    let instance: ModelInstanceNode =
        serde_json::from_value(json!({"model": MODEL, "name": "body"})).unwrap();
    let root = spawn_model(&mut app.world, &instance, Some(actor)).unwrap();
    assert!(app.world.get_component::<Animator>(root).is_some());
    root
}

fn start(component: &str) -> (App, Entity, Entity) {
    let (mut app, actor) = start_app(Some(component), script_path());
    let root = place_model(&mut app, actor);
    (app, actor, root)
}

fn no_errors(app: &App) {
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
}

fn named(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, value)| value.0 == name)
        .unwrap()
        .0
}

#[test]
fn a_script_plays_a_looped_clip_and_reads_the_local_state_immediately() {
    let (mut app, actor, root) = start("PlayRun");
    app.tick(0.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        3.0
    );
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Run"));
    assert_eq!(state.from.as_deref(), Some(MODEL));
    assert!(state.looped);
    assert_eq!(state.speed, 1.0);
    assert_eq!(state.time, 0.0);
}

#[test]
fn an_animator_reads_the_fixed_clock_from_rust_in_each_phase() {
    let (mut app, actor, root) = start("ClockState");
    app.tick(0.0);
    app.step_frames(3, 1.0 / 60.0);
    no_errors(&app);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert!((state.time - 0.35).abs() < 0.00001);
    assert!(state.looped);
    assert_eq!(state.speed, 2.0);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        3.0
    );
    let tip = app
        .world
        .get_component::<Transform3D>(named(&app, "Tip"))
        .unwrap()
        .position;
    assert!(tip.abs_diff_eq(Vec3::new(0.7, 1.0, 0.0), 0.00001));
}

#[test]
fn sdk_checks_options_model_identity_binding_and_preload_at_the_call() {
    let (mut app, actor, root) = start("PlayErrors");
    app.tick(0.0);
    no_errors(&app);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        4.0
    );
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Wave"));
    assert_eq!(state.from.as_deref(), Some(MOVES));
    assert_eq!(state.time, 0.5);
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(named(&app, "Tip"))
            .unwrap()
            .position,
        Vec3::new(0.0, 2.0, 0.0)
    );
}

#[test]
fn a_preload_makes_a_second_clip_file_available_to_the_animator() {
    let (mut app, actor, root) = start("LoadMoves");
    app.tick(0.0);
    no_errors(&app);
    assert!(animator_state(&app.world, root.to_u64())
        .unwrap()
        .clip
        .is_none());
    app.step_frames(3, 1.0 / 60.0);
    no_errors(&app);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        5.0
    );
    assert_eq!(
        animator_state(&app.world, root.to_u64())
            .unwrap()
            .from
            .as_deref(),
        Some(UNREADY)
    );
}

#[test]
fn a_script_spawns_and_plays_a_skinned_prefab_in_the_same_phase() {
    let (mut app, actor) = start_app(Some("SpawnAnimatedPrefab"), script_path());
    app.tick(0.0);
    no_errors(&app);
    let root = named(&app, "body");
    let model = app.world.get_component::<ModelInstance>(root).unwrap();
    assert_eq!(model.path.to_string(), MODEL);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Run"));
    assert_eq!(state.time, 0.5);
    let mount = named(&app, "mount");
    let tip = named(&app, "Tip");
    assert_eq!(
        app.world
            .get_component::<phi_scene::ChildOf>(mount)
            .unwrap()
            .parent(),
        tip
    );
    assert_eq!(
        app.world
            .get_component::<Transform3D>(mount)
            .unwrap()
            .position
            .x,
        0.5
    );
    let (mesh, skin) = app.world.query::<SkinnedMesh3D>()[0];
    assert_eq!(skin.model_root, root);
    assert_eq!(skin.joints.len(), 2);
    assert!(app.world.is_alive(mesh));
    for bone in &skin.joints {
        assert!(app.world.is_alive(*bone));
        assert_eq!(
            app.world
                .get_component::<AnimationTarget>(*bone)
                .unwrap()
                .animator,
            root
        );
    }
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(named(&app, "Tip"))
            .unwrap()
            .position,
        Vec3::new(1.0, 1.0, 0.0)
    );
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        6.0
    );
}

#[test]
fn malformed_animation_commands_do_not_stop_the_rest_of_the_step() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("animation_commands");
    std::fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    std::fs::write(&entry, r#"globalThis.__phiProtocolVersion = 33;
let started = false;
globalThis.__phiStep = (json) => {
  if (started) return '[]';
  started = true;
  const payload = JSON.parse(json);
  const entity = payload.new_entities.find(e => e.name === 'body');
  if (!entity || entity.animator?.model !== 'assets/models/strip.glb' || entity.animator?.clip !== null) {
    throw new Error('the model/animator wire state is missing');
  }
  const play = { op: 'play_animation', id: entity.id, clip: 'Run', from: null, crossfade: 0, speed: 1, loop: true, time: null };
  return JSON.stringify([
    {...play, clip: 'Missing'},
    {...play, from: 'assets/images/wrong.png'},
    {...play, speed: -1},
    {...play, speed: 'fast'},
    {...play, extra: 123},
    play,
    {op: 'spawn', local_id: -1, name: 'still running'}
  ]);
};"#).unwrap();
    let (mut app, actor) = start_app(None, entry);
    let root = place_model(&mut app, actor);
    app.tick(0.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.first_error().unwrap().contains("no clip Missing"));
    assert!(runtime
        .last_error()
        .unwrap()
        .contains("invalid play_animation command"));
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Run"));
    assert!(state.looped);
    named(&app, "still running");
}

#[test]
fn a_failed_phase_does_not_replay_animation_commands_and_resyncs_the_object() {
    let (mut app, actor, root) = start("FailedPlay");
    app.tick(0.0);
    assert!(app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .unwrap()
        .contains("intentionally failed phase"));
    assert!(animator_state(&app.world, root.to_u64())
        .unwrap()
        .clip
        .is_none());
    app.tick(0.0);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        7.0
    );
    assert!(animator_state(&app.world, root.to_u64())
        .unwrap()
        .clip
        .is_none());
}

#[test]
fn destroying_the_only_matching_target_changes_the_next_call_validation() {
    let (mut app, actor, root) = start("DestroyTip");
    app.tick(0.0);
    no_errors(&app);
    assert!(!app
        .world
        .query::<Name>()
        .iter()
        .any(|(_, name)| name.0 == "Tip"));
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        8.0
    );
    assert!(animator_state(&app.world, root.to_u64())
        .unwrap()
        .clip
        .is_none());
}

#[test]
fn scene_end_callbacks_see_the_current_animation_snapshot() {
    use phi_scene::{
        apply_scene_command, PlayAnimationArgs, SceneCommand, SceneDocument, SceneLibrary,
    };

    let (mut app, _, root) = start("EndSceneAnimation");
    let next: SceneDocument =
        serde_json::from_value(json!({"version":16,"entities":[{"name":"next"}]})).unwrap();
    app.insert_resource(SceneLibrary::new(
        [("scenes/next.scn".to_owned(), next)].into(),
    ));
    app.tick(0.0);
    no_errors(&app);
    apply_scene_command(
        &mut app.world,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id: root.to_u64(),
            clip: "Run".to_owned(),
            from: None,
            crossfade: 0.0,
            speed: 0.0,
            looped: false,
            time: Some(0.8),
            layer: None,
        }),
    )
    .unwrap();
    app.tick(0.0);
    no_errors(&app);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    named(&app, "next");
}

#[test]
fn rust_refuses_a_repeated_play_when_its_last_bound_target_was_removed() {
    use phi_scene::{apply_scene_command, despawn_tree, PlayAnimationArgs, SceneCommand};

    let (mut app, _, root) = start("PlayRun");
    app.tick(0.0);
    no_errors(&app);
    let before = animator_state(&app.world, root.to_u64()).unwrap();
    let tip = named(&app, "Tip");
    despawn_tree(&mut app.world, tip);
    let error = apply_scene_command(
        &mut app.world,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id: root.to_u64(),
            clip: "Run".to_owned(),
            from: None,
            crossfade: 0.0,
            speed: 2.0,
            looped: true,
            time: None,
            layer: None,
        }),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("no track"), "{error}");
    assert_eq!(animator_state(&app.world, root.to_u64()).unwrap(), before);
}

#[test]
fn scripts_see_the_finished_clip_restart_at_the_play_call() {
    let (mut app, actor, root) = start("ReplayFinished");
    app.tick(0.0);
    no_errors(&app);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        10.0
    );
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.time, 0.0);
    assert!(!state.finished);
}

#[path = "animation/reload.rs"]
mod reload;

#[path = "animation/no_clips.rs"]
mod no_clips;

#[path = "animation/layers.rs"]
mod layers;
