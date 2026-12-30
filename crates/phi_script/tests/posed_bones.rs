//! Tests how the scripts read and write a bone that a Rust system poses, such as a free bone of
//! cloth: an entity with a `ClipPose` and no body (ADR 0018).

use std::path::Path;

use phi_core::{App, Color, Entity, Name, Quat, Transform3D, Vec3};
use phi_input::InputPlugin;
use phi_scene::{
    set_parent, Body, BodyKind, BodyPose3D, BodyPoses3D, ClipPose, KeepTransform, PointLight,
    SceneDocument, SceneLibrary, ScenePlugin, ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

const MODEL_X: f32 = 10.0;

fn start() -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/posed_bones/index.ts"),
        )));
    app
}

fn named(app: &mut App, name: &str, transform: Transform3D) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_owned()));
    app.world.insert_component(entity, transform);
    entity
}

/// The bone `Bone` with a clip pose below the model `Model`, which is at x = 10.
fn posed_bone(app: &mut App) -> Entity {
    let model = named(app, "Model", Transform3D::from_xyz(MODEL_X, 0.0, 0.0));
    let bone = named(app, "Bone", Transform3D::default());
    app.world
        .insert_component(bone, ClipPose(Transform3D::default()));
    set_parent(&mut app.world, bone, Some(model), KeepTransform::Local).unwrap();
    bone
}

fn add_scripted(app: &mut App, component: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    entity
}

fn last_error(app: &App) -> Option<&str> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
}

fn run(app: &mut App) {
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(app), None);
}

fn position(app: &App, entity: Entity) -> Vec3 {
    app.world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
}

fn place(app: &mut App, entity: Entity) -> &mut Vec3 {
    &mut app
        .world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .position
}

fn signal(app: &mut App, entity: Entity) {
    place(app, entity).z = 1.0;
}

#[test]
fn a_bone_that_rust_poses_goes_in_no_entity_update() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    let other = named(&mut app, "Other", Transform3D::default());
    let watch = add_scripted(&mut app, "UpdateWatch");
    run(&mut app);

    for x in 1..=5 {
        place(&mut app, bone).x = x as f32;
        place(&mut app, other).x = x as f32;
        run(&mut app);
    }

    let counts = position(&app, watch);
    assert!(counts.y > 0.0, "the watch did not see the moves of Other");
    assert_eq!(counts.x, 0.0);
}

#[test]
fn a_good_step_ends_the_updates_that_a_failed_step_repeats() {
    let mut app = start();
    posed_bone(&mut app);
    let other = named(&mut app, "Other", Transform3D::default());
    let breaker = add_scripted(&mut app, "ReadAndThrowOnSignal");
    let watch = add_scripted(&mut app, "UpdateWatch");
    run(&mut app);
    assert_eq!(position(&app, watch).y, 0.0);

    place(&mut app, other).x = 2.0;
    signal(&mut app, breaker);
    app.tick(0.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");
    place(&mut app, other).x = 0.0;
    app.step_frames(3, 1.0 / 60.0);

    assert_eq!(position(&app, watch).y, 2.0);
}

#[test]
fn a_rust_change_of_another_component_of_the_bone_sends_no_transform_from_the_scripts() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    app.world
        .insert_component(bone, PointLight::new(Color::WHITE, 0.0, 1.0));
    let watch = add_scripted(&mut app, "UpdateWatch");
    run(&mut app);

    for x in 1..=5 {
        place(&mut app, bone).x = x as f32;
        app.world
            .get_component_mut::<PointLight>(bone)
            .unwrap()
            .intensity = x as f32;
        run(&mut app);
    }

    assert!(position(&app, watch).x > 0.0, "Rust sent no light change");
    assert_eq!(position(&app, watch).z, 0.0);
}

#[test]
fn the_scripts_read_the_pose_of_the_phase_also_through_a_kept_transform() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    let reader = add_scripted(&mut app, "BoneReader");
    run(&mut app);

    for x in 1..=5 {
        let x = x as f32;
        place(&mut app, bone).x = x;
        run(&mut app);
        assert_eq!(position(&app, reader), Vec3::new(x, x, MODEL_X + x));
    }
}

#[test]
fn a_script_write_of_one_field_keeps_the_other_fields_that_rust_gave_the_bone() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    let writer = add_scripted(&mut app, "WriteOnSignal");
    run(&mut app);
    place(&mut app, bone).x = 2.0;
    run(&mut app);

    signal(&mut app, writer);
    run(&mut app);

    assert_eq!(position(&app, bone), Vec3::new(2.0, 7.0, 0.0));
}

#[test]
fn a_new_transform_from_a_script_replaces_the_pose_that_rust_gave_the_bone() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    let writer = add_scripted(&mut app, "ReplaceOnSignal");
    run(&mut app);
    place(&mut app, bone).x = 2.0;
    run(&mut app);

    signal(&mut app, writer);
    run(&mut app);

    assert_eq!(position(&app, bone), Vec3::ZERO);
}

#[test]
fn a_failed_step_keeps_the_script_write_of_the_bone() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    let writer = add_scripted(&mut app, "WriteAndThrowOnSignal");
    run(&mut app);
    place(&mut app, bone).x = 2.0;
    run(&mut app);
    signal(&mut app, writer);
    app.step_frames(1, 1.0 / 60.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");

    place(&mut app, bone).x = 3.0;
    // The runtime keeps the last error after later steps succeed.
    app.step_frames(2, 1.0 / 60.0);

    assert_eq!(position(&app, bone), Vec3::new(2.0, 7.0, 0.0));
}

#[test]
fn a_failed_step_keeps_the_script_write_of_a_bone_that_physics_moves() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    app.world.insert_component(
        bone,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );
    let writer = add_scripted(&mut app, "WriteAndThrowOnSignal");
    run(&mut app);
    signal(&mut app, writer);
    app.tick(0.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");

    let moved = Vec3::new(3.0, 0.0, 0.0);
    *place(&mut app, bone) = moved;
    app.insert_resource(BodyPoses3D(vec![BodyPose3D {
        entity: bone,
        position: moved,
        rotation: Quat::IDENTITY,
        linear_velocity: Vec3::ZERO,
        angular_velocity: Vec3::ZERO,
    }]));
    app.tick(0.0);

    assert_eq!(position(&app, bone).y, 7.0);
}

#[test]
fn the_scripts_read_a_bone_that_rust_stops_posing_with_no_move_after() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    let reader = add_scripted(&mut app, "ReadOnSignal");
    run(&mut app);
    for x in [1.0, 2.0] {
        place(&mut app, bone).x = x;
        run(&mut app);
    }

    app.world.remove_component::<ClipPose>(bone);
    run(&mut app);
    signal(&mut app, reader);
    run(&mut app);

    assert_eq!(position(&app, reader).x, 2.0);
}

#[test]
fn the_scripts_read_a_bone_that_rust_posed_only_in_a_failed_step() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    app.world.remove_component::<ClipPose>(bone);
    let reader = add_scripted(&mut app, "ReadAndThrowOnSignal");
    run(&mut app);

    app.world
        .insert_component(bone, ClipPose(Transform3D::default()));
    place(&mut app, bone).x = 2.0;
    signal(&mut app, reader);
    // A tick of no time is one script step.
    app.tick(0.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");

    app.world.remove_component::<ClipPose>(bone);
    place(&mut app, bone).x = 0.0;
    place(&mut app, reader).x = 9.0;
    app.tick(0.0);

    assert_eq!(position(&app, reader).x, 0.0);
}

#[test]
fn a_bone_that_had_no_transform_in_a_failed_step_takes_a_script_write() {
    let mut app = start();
    let bone = posed_bone(&mut app);
    let breaker = add_scripted(&mut app, "ReadAndThrowOnSignal");
    let writer = add_scripted(&mut app, "WriteOnSignal");
    run(&mut app);

    app.world.remove_component::<Transform3D>(bone);
    signal(&mut app, breaker);
    app.tick(0.0);
    assert!(last_error(&app).is_some(), "the script step did not fail");

    app.world.insert_component(bone, Transform3D::default());
    signal(&mut app, writer);
    app.tick(0.0);

    assert_eq!(position(&app, bone).y, 7.0);
}

#[test]
fn the_end_of_the_scene_reads_the_pose_of_the_last_phase() {
    let mut app = start();
    let next: SceneDocument =
        serde_json::from_value(json!({ "version": 16, "entities": [{ "name": "next" }] })).unwrap();
    app.insert_resource(SceneLibrary::new(
        [("scenes/next.scn".to_owned(), next)].into(),
    ));
    let bone = posed_bone(&mut app);
    let reader = add_scripted(&mut app, "ReadAtSceneEnd");
    run(&mut app);

    place(&mut app, bone).x = 5.0;
    signal(&mut app, reader);
    run(&mut app);

    assert!(app
        .world
        .query::<Name>()
        .into_iter()
        .any(|(_, name)| name.0 == "next"));
}
