use std::path::{Path, PathBuf};

use super::{glb, named, no_errors, place_model, skin, start_app_with_reader, tracks, MODEL};
use phi_asset::{AssetPath, AssetServer};
use phi_core::{App, Entity, Transform3D, Vec3};
use phi_scene::{animator_state, apply_scene_command, SceneCommand, SetAnimationLayerArgs};

fn layers_script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/animator_layers/index.ts")
}

/// The strip with a second clip: Run moves the tip along X, and Lift holds it up at Y 3.
fn model_with_two_clips() -> Vec<u8> {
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
    let lift = tracks::add_animation(&mut root, Some("Lift"));
    tracks::add_track(
        &mut root,
        &mut bytes,
        lift,
        tracks::Track {
            node: 1,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0, 3.0, 0.0], [0.0, 3.0, 0.0]],
        },
    );
    glb::glb(root, bytes)
}

fn start_layers(component: &str) -> (App, Entity, Entity) {
    let (mut app, actor, reader) = start_app_with_reader(Some(component), layers_script());
    reader.insert(MODEL, model_with_two_clips()).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(AssetPath::new(MODEL).unwrap().file());
    server.poll();
    let root = place_model(&mut app, actor);
    (app, actor, root)
}

fn actor_x(app: &App, actor: Entity) -> f32 {
    app.world
        .get_component::<Transform3D>(actor)
        .unwrap()
        .position
        .x
}

fn tip(app: &App) -> Vec3 {
    app.world
        .get_component::<Transform3D>(named(app, "Tip"))
        .unwrap()
        .position
}

#[test]
fn a_script_plays_a_clip_on_a_layer_over_the_base_clip() {
    let (mut app, actor, root) = start_layers("LayerPose");
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 1.0);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Run"));
    assert_eq!(state.layers.len(), 1);
    let arm = &state.layers[0];
    assert_eq!(arm.name, "arm");
    assert_eq!(arm.bones, ["Tip"]);
    assert_eq!(arm.weight, 0.5);
    assert_eq!(arm.clip.as_deref(), Some("Lift"));
    assert!(
        tip(&app).abs_diff_eq(Vec3::new(0.5, 2.0, 0.0), 0.00001),
        "{}",
        tip(&app)
    );
}

#[test]
fn a_script_stops_a_layer_and_its_bones_go_back_to_the_base_clip() {
    let (mut app, actor, root) = start_layers("LayerStop");
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 2.0);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.layers[0].clip, None);
    assert!(
        tip(&app).abs_diff_eq(Vec3::new(1.0, 1.0, 0.0), 0.00001),
        "{}",
        tip(&app)
    );
}

#[test]
fn the_sdk_refuses_wrong_layer_values_at_the_call() {
    let (mut app, actor, root) = start_layers("LayerErrors");
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 3.0);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.layers.len(), 1);
    assert_eq!(state.layers[0].weight, 1.0);
    assert_eq!(state.layers[0].clip, None);
}

#[test]
fn the_first_layer_call_gives_the_engine_layer_the_declared_bones() {
    let (mut app, actor, root) = start_layers("LayerRebind");
    apply_scene_command(
        &mut app.world,
        SceneCommand::SetAnimationLayer(SetAnimationLayerArgs {
            id: root.to_u64(),
            layer: "arm".to_owned(),
            bones: Some(vec!["Root".to_owned()]),
            weight: Some(0.25),
        }),
    )
    .unwrap();
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 4.0);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.layers[0].bones, ["Tip"]);
    assert_eq!(state.layers[0].weight, 0.25);
}

#[test]
fn the_engine_gets_the_declared_layers_in_the_order_of_the_declaration() {
    let (mut app, actor, root) = start_layers("LayerOrder");
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 6.0);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    let names: Vec<_> = state
        .layers
        .iter()
        .map(|layer| layer.name.as_str())
        .collect();
    assert_eq!(names, ["low", "high"]);
}

#[test]
fn a_repeated_play_on_a_layer_keeps_its_clip_time() {
    let (mut app, actor, root) = start_layers("LayerRepeat");
    app.tick(0.0);
    app.step_frames(3, 1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 3.0);
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert!((state.layers[0].time - 3.0 / 60.0).abs() < 0.00001);
}

#[test]
fn a_layer_stop_with_a_crossfade_fades_back_to_the_base_clip() {
    let (mut app, actor, root) = start_layers("LayerFadeOut");
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 7.0);
    assert_eq!(
        animator_state(&app.world, root.to_u64()).unwrap().layers[0].clip,
        None
    );
    let fading = tip(&app);
    assert!(fading.y > 1.0 && fading.y < 3.0, "{fading}");
    app.step_frames(12, 1.0 / 60.0);
    no_errors(&app);
    assert!(
        tip(&app).abs_diff_eq(Vec3::new(1.0, 1.0, 0.0), 0.00001),
        "{}",
        tip(&app)
    );
}

#[test]
fn layer_calls_on_a_destroyed_model_name_the_call() {
    let (mut app, actor, _) = start_layers("LayerDead");
    app.tick(1.0 / 60.0);
    no_errors(&app);
    assert_eq!(actor_x(&app, actor), 5.0);
}
