use super::*;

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

fn remove_after_rejected_update(reject_at: f32) {
    let (mut app, root, child) = start_child_script("LastPose");
    let scripts = app
        .world
        .get_component_mut::<ScriptComponents>(child)
        .unwrap();
    scripts.0[0]
        .props
        .insert("rejectAt".into(), reject_at.into());
    app.tick(0.0);
    if reject_at == 7.0 {
        assert_step_failed(&app, "reject pose 7");
    } else {
        assert_scripts_succeeded(&app);
    }
    app.world
        .get_component_mut::<Transform2D>(root)
        .unwrap()
        .position
        .x = 9.0;
    app.tick(0.0);
    assert_step_failed(&app, "reject pose 11");
    app.world.despawn(child);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(root).unwrap().z,
        11.0
    );
}

#[test]
fn cleanup_reads_the_last_pose_after_two_failed_updates() {
    remove_after_rejected_update(7.0);
}

#[test]
fn cleanup_reads_the_last_pose_after_a_successful_update_then_a_failure() {
    remove_after_rejected_update(11.0);
}
