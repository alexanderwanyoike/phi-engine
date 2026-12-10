use super::*;
use phi_asset::{AssetPath, LoadState};

#[test]
fn a_failed_model_reload_keeps_repeated_script_play_working() {
    let (mut app, actor, reader) = start_app_with_reader(Some("ReloadRun"), script_path());
    let root = place_model(&mut app, actor);
    app.step_frames(2, 1.0 / 60.0);
    no_errors(&app);
    let previous = app
        .world
        .get_component::<Transform3D>(actor)
        .unwrap()
        .position
        .x;
    reader.insert(MODEL, b"invalid model".to_vec()).unwrap();
    let path = AssetPath::new(MODEL).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    assert!(matches!(server.state(&path), Some(LoadState::Failed(_))));
    app.step_frames(3, 1.0 / 60.0);
    no_errors(&app);
    assert!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x
            >= previous + 3.0
    );
    assert_eq!(
        animator_state(&app.world, root.to_u64()).unwrap().speed,
        2.0
    );
}

#[test]
fn the_sdk_reports_the_asset_error_for_a_file_that_failed_to_load() {
    let (mut app, actor, reader) = start_app_with_reader(Some("FailedSource"), script_path());
    place_model(&mut app, actor);
    reader.insert(UNREADY, b"invalid model".to_vec()).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.load::<Model>(UNREADY).unwrap();
    server.poll();
    app.tick(0.0);
    no_errors(&app);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        11.0
    );
}
