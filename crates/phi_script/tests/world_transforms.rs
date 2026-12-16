//! Tests what scripts read and change when an entity has a parent.

use std::f32::consts::FRAC_PI_2;
use std::path::Path;

use phi_core::{App, Entity, Name, Quat, Transform2D, Transform3D, Vec2, Vec3};
use phi_scene::{set_parent, KeepTransform, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn start(component: &str, root2d: Transform2D, root3d: Transform3D) -> (App, Entity, Entity) {
    let entry =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/world_transforms/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let root = app.world.spawn();
    let child = app.world.spawn();
    app.world.insert_component(root, root2d);
    app.world.insert_component(root, root3d);
    app.world.insert_component(child, Name("child".into()));
    app.world
        .insert_component(child, Transform2D::from_xy(2.0, 0.0));
    app.world.insert_component(child, Transform3D::default());
    app.world.insert_component(
        root,
        ScriptComponents(vec![ScriptAttachment {
            component: component.into(),
            props: serde_json::Map::new(),
        }]),
    );
    set_parent(&mut app.world, child, Some(root), KeepTransform::Local).unwrap();
    (app, root, child)
}

fn assert_scripts_succeeded(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

#[test]
fn each_fixed_step_reads_the_child_at_the_start_of_its_phase() {
    let (mut app, root, _) = start(
        "ReadWorld",
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    app.step_frames(1, 2.0 / 60.0);

    assert_scripts_succeeded(&app);
    let root = app.world.get_component::<Transform2D>(root).unwrap();
    assert_eq!(root.position, Vec2::new(13.0, 11.0));
}

#[test]
fn world_commands_use_the_fresh_parent_and_return_the_new_local_transforms() {
    let (mut app, root, child) = start(
        "MoveChild",
        Transform2D::from_xy(3.0, 5.0)
            .with_rotation(FRAC_PI_2)
            .with_scale(2.0, 3.0),
        Transform3D::from_xyz(1.0, 2.0, 3.0)
            .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
            .with_scale(Vec3::new(2.0, 3.0, 4.0)),
    );
    app.step_frames(2, 1.0 / 60.0);

    assert_scripts_succeeded(&app);
    let child2d = app.world.get_component::<Transform2D>(child).unwrap();
    let child3d = app.world.get_component::<Transform3D>(child).unwrap();
    assert!(child2d.position.abs_diff_eq(Vec2::new(2.0, 2.0), 0.00001));
    assert!(child3d
        .position
        .abs_diff_eq(Vec3::new(2.0, 2.0, 3.0), 0.00001));
    let root = app.world.get_component::<Transform2D>(root).unwrap();
    assert_eq!(
        root.z, 1.0,
        "the script did not get the new local and world transforms"
    );
}

#[test]
fn retry_restores_world_data_that_returned_to_the_previous_value() {
    let (mut app, root, _) = start(
        "RetryWorld",
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    app.tick(0.0);
    app.world
        .get_component_mut::<Transform2D>(root)
        .unwrap()
        .position
        .x = 9.0;
    app.tick(0.0);
    assert_step_failed(&app, "retry world snapshot");
    app.world
        .get_component_mut::<Transform2D>(root)
        .unwrap()
        .position
        .x = 5.0;
    app.tick(0.0);

    assert_eq!(app.world.get_component::<Transform2D>(root).unwrap().z, 1.0);
}

#[test]
fn retry_preserves_a_script_edit_after_a_local_acknowledgment() {
    let (mut app, _, child) = start(
        "RetryLocal",
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    app.tick(0.0);
    app.tick(0.0);
    assert_step_failed(&app, "retry local acknowledgment");
    app.tick(0.0);

    assert_eq!(
        app.world
            .get_component::<Transform2D>(child)
            .unwrap()
            .position
            .x,
        19.0
    );
}

fn assert_step_failed(app: &App, message: &str) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(
        runtime
            .last_error()
            .is_some_and(|error| error.contains(message)),
        "{:?}",
        runtime.last_error()
    );
}

#[test]
fn rust_reparenting_changes_world_reads_even_when_the_script_link_stays_fixed() {
    let (mut app, reader, child) = start(
        "ObserveExternalTree",
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    let parent = app.world.spawn();
    app.world
        .insert_component(parent, Transform2D::from_xy(20.0, 0.0));
    app.tick(0.0);
    set_parent(&mut app.world, child, None, KeepTransform::World).unwrap();
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(reader).unwrap().z,
        7.0
    );

    set_parent(&mut app.world, child, Some(parent), KeepTransform::Local).unwrap();
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(reader).unwrap().z,
        27.0
    );
}

#[test]
fn a_script_root_uses_world_data_only_while_it_is_a_rust_child() {
    let (mut app, reader, child) = start(
        "ObserveExternalTree",
        Transform2D::from_xy(20.0, 0.0),
        Transform3D::default(),
    );
    set_parent(&mut app.world, child, None, KeepTransform::Local).unwrap();
    app.tick(0.0);
    set_parent(&mut app.world, child, Some(reader), KeepTransform::Local).unwrap();
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(reader).unwrap().z,
        22.0
    );
    set_parent(&mut app.world, child, None, KeepTransform::Local).unwrap();
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(reader).unwrap().z,
        2.0
    );
}

#[test]
fn on_destroy_reads_the_surviving_child_at_the_start_of_the_phase() {
    let (mut app, root, child) = start(
        "ReadOnDestroy",
        Transform2D::default(),
        Transform3D::default(),
    );
    let parent = app.world.spawn();
    app.world
        .insert_component(parent, Transform2D::from_xy(5.0, 0.0));
    app.world.insert_component(child, Name("survivor".into()));
    set_parent(&mut app.world, child, Some(parent), KeepTransform::Local).unwrap();
    app.tick(0.0);
    app.world
        .get_component_mut::<Transform2D>(parent)
        .unwrap()
        .position
        .x = 9.0;
    app.world.despawn(root);
    app.tick(0.0);

    assert_eq!(
        app.world.get_component::<Transform2D>(child).unwrap().z,
        11.0
    );
}

#[test]
fn a_detached_child_reads_local_values_when_its_old_parent_dies() {
    let (mut app, reader, child) = start(
        "ReadDetachedRoot",
        Transform2D::default(),
        Transform3D::default(),
    );
    let old_parent = app.world.spawn();
    app.world
        .insert_component(old_parent, Transform2D::from_xy(5.0, 0.0));
    set_parent(
        &mut app.world,
        child,
        Some(old_parent),
        KeepTransform::Local,
    )
    .unwrap();
    app.tick(0.0);
    set_parent(&mut app.world, child, None, KeepTransform::Local).unwrap();
    app.world.despawn(old_parent);
    app.tick(0.0);

    assert_eq!(
        app.world.get_component::<Transform2D>(reader).unwrap().z,
        19.0
    );
}

#[test]
fn a_world_move_acknowledges_only_the_local_transform_it_set() {
    let (mut app, reader, child) = start(
        "ReadWorldMove",
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    app.tick(0.0);
    app.world
        .get_component_mut::<Transform2D>(child)
        .unwrap()
        .position
        .x = 33.0;
    app.tick(0.0);

    assert_eq!(
        app.world.get_component::<Transform2D>(reader).unwrap().z,
        10.0
    );
    assert_eq!(
        app.world
            .get_component::<Transform2D>(child)
            .unwrap()
            .position
            .x,
        33.0
    );
}

#[test]
fn a_despawn_supersedes_a_world_move_of_one_of_its_children() {
    let (mut app, root, child) = start(
        "DestroyAfterWorldMove",
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    app.tick(0.0);

    assert_scripts_succeeded(&app);
    assert!(!app.world.is_alive(root));
    assert!(!app.world.is_alive(child));
}

#[test]
fn a_bad_script_position_is_refused_before_the_command_is_queued() {
    let (mut app, root, _) = start(
        "RejectBadWorldMove",
        Transform2D::default(),
        Transform3D::default(),
    );
    app.tick(0.0);

    assert_scripts_succeeded(&app);
    assert_eq!(app.world.get_component::<Transform2D>(root).unwrap().z, 1.0);
}

#[test]
fn a_surviving_child_reads_local_values_when_its_script_spawned_parent_dies() {
    let (mut app, reader, original_child) = start(
        "ReadRetainedChild",
        Transform2D::default(),
        Transform3D::default(),
    );
    app.world.despawn(original_child);
    app.tick(0.0);
    let (parent, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "script parent")
        .unwrap();
    let child = app.world.spawn();
    app.world.insert_component(child, Name("child".into()));
    app.world
        .insert_component(child, Transform2D::from_xy(2.0, 0.0));
    set_parent(&mut app.world, child, Some(parent), KeepTransform::Local).unwrap();
    app.tick(0.0);
    set_parent(&mut app.world, child, None, KeepTransform::Local).unwrap();
    app.world.despawn(parent);
    app.tick(0.0);

    assert_eq!(
        app.world.get_component::<Transform2D>(reader).unwrap().z,
        19.0
    );
}

#[test]
fn a_removing_parent_reads_the_survivor_snapshot_before_its_link_is_cleared() {
    let (mut app, old_parent, child) = start(
        "ReadOnDestroy",
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    app.world.insert_component(child, Name("survivor".into()));
    app.tick(0.0);
    app.world
        .get_component_mut::<Transform2D>(old_parent)
        .unwrap()
        .position
        .x = 9.0;
    set_parent(&mut app.world, child, None, KeepTransform::World).unwrap();
    app.world.despawn(old_parent);
    app.tick(0.0);

    assert_eq!(
        app.world.get_component::<Transform2D>(child).unwrap().z,
        11.0
    );
}

fn start_child_script(component: &str) -> (App, Entity, Entity) {
    let (mut app, root, child) = start(
        component,
        Transform2D::from_xy(5.0, 0.0),
        Transform3D::default(),
    );
    let scripts = app
        .world
        .remove_component::<ScriptComponents>(root)
        .unwrap();
    app.world.insert_component(child, scripts);
    app.world.insert_component(root, Name("reader".into()));
    (app, root, child)
}

#[test]
fn a_removed_child_can_read_its_last_pose_for_the_first_time_in_on_destroy() {
    let (mut app, root, child) = start_child_script("LastPose");
    app.tick(0.0);
    assert_scripts_succeeded(&app);
    app.world.despawn(child);
    app.tick(0.0);
    assert_scripts_succeeded(&app);
    assert_eq!(app.world.get_component::<Transform2D>(root).unwrap().z, 7.0);
}

fn detached_child(change_scene: bool) -> (App, Entity, Entity) {
    let (mut app, root, child) = start_child_script("DetachChild");
    let scripts = app
        .world
        .get_component_mut::<ScriptComponents>(child)
        .unwrap();
    scripts.0[0]
        .props
        .insert("changeScene".into(), change_scene.into());
    (app, root, child)
}

fn assert_no_cleanup_error(app: &App) {
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
}

fn add_next_scene(app: &mut App) {
    use phi_scene::{SceneDocument, SceneLibrary};

    let next: SceneDocument = serde_json::from_value(serde_json::json!({
        "version": 16,
        "entities": [{
            "name": "next",
            "transform2d": {"position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0}
        }]
    }))
    .unwrap();
    app.insert_resource(SceneLibrary::new(
        [("scenes/next.scn".to_owned(), next)].into(),
    ));
}

#[test]
fn a_deferred_script_despawn_keeps_the_child_pose_for_cleanup() {
    let (mut app, root, child) = detached_child(false);
    app.tick(0.0);
    assert_no_cleanup_error(&app);
    assert!(!app.world.is_alive(child));
    app.tick(0.0);
    assert_no_cleanup_error(&app);
    assert_eq!(app.world.get_component::<Transform2D>(root).unwrap().z, 7.0);
}

#[test]
fn ending_the_scene_after_detaching_a_child_keeps_its_last_pose() {
    let (mut app, _, child) = detached_child(true);
    add_next_scene(&mut app);
    app.tick(0.0);
    assert_no_cleanup_error(&app);
    app.tick(0.0);
    assert!(!app.world.is_alive(child));
    assert_no_cleanup_error(&app);
}

#[test]
fn a_failed_end_step_keeps_the_pose_until_the_new_scene_runs_cleanup() {
    let (mut app, _, child) = detached_child(true);
    let scripts = app
        .world
        .get_component_mut::<ScriptComponents>(child)
        .unwrap();
    scripts.0[0].props.insert("rejectEnd".into(), true.into());
    add_next_scene(&mut app);
    app.tick(0.0);
    app.tick(0.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime
        .first_error()
        .unwrap()
        .contains("End rejected before cleanup"));
    let (next, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "next")
        .unwrap();
    assert_eq!(
        app.world.get_component::<Transform2D>(next).unwrap().z,
        7.0,
        "{:?}",
        runtime.last_error()
    );
}

#[test]
fn a_child_removed_after_its_first_failed_step_can_read_its_pose() {
    let (mut app, root, child) = start_child_script("LastPose");
    let scripts = app
        .world
        .get_component_mut::<ScriptComponents>(child)
        .unwrap();
    scripts.0[0].props.insert("rejectFirst".into(), true.into());
    app.tick(0.0);
    assert_step_failed(&app, "reject first update");
    app.world.despawn(child);
    app.tick(0.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), runtime.first_error());
    assert_eq!(app.world.get_component::<Transform2D>(root).unwrap().z, 7.0);
}
