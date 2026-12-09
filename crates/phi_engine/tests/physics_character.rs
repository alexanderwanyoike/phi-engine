use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};

fn app(component: &str) -> App {
    app_from_scene(
        &include_str!("fixtures/physics_character/scenes/main.scn")
            .replace("CharacterProbe", component),
    )
}

fn app_from_scene(scene: &str) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_character/scripts/index.ts");
    LoadedProject::from_sources(
        include_str!("fixtures/physics_character/phi.toml"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn position(app: &App, name: &str) -> Vec3 {
    let id = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, n)| n.0 == name)
        .unwrap()
        .0;
    app.world.get_component::<Transform3D>(id).unwrap().position
}

#[test]
fn a_character_lands_slides_and_stops_at_the_ceiling_in_the_same_step() {
    let mut app = app("CharacterProbe");
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    let results = position(&app, "Results");
    assert!((results.x - 0.51).abs() < 0.03, "landing: {results:?}");
    assert!((results.y - 1.99).abs() < 0.03, "wall: {results:?}");
    assert!((results.z - 2.49).abs() < 0.03, "ceiling: {results:?}");
    let player = position(&app, "Player");
    assert!((player.x + 2.0).abs() < 0.03);
    assert!((player.y - 2.49).abs() < 0.03);
}

#[test]
fn a_character_cannot_move_and_slide_in_update() {
    let mut app = app("WrongPhaseProbe");
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    let error = runtime.first_error().expect("move in update is an error");
    assert!(
        error.contains("moveAndSlide") && error.contains("onFixedUpdate"),
        "{error}"
    );
}

#[test]
fn a_character_can_stand_still_on_a_floor() {
    let mut app = app("IdleCharacterProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert!((position(&app, "Results").x - 0.51).abs() < 0.03);
}

#[test]
fn a_character_spawned_in_the_phase_can_move_at_the_next_sync() {
    let mut app = app("NewCharacterProbe");
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert!((position(&app, "New character").y - 0.51).abs() < 0.03);
}

#[test]
fn a_character_script_reads_the_local_pose_that_keeps_its_world_position() {
    use phi_scene::world_transform_3d;
    use serde_json::json;

    let mut scene: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/physics_character/scenes/main.scn")).unwrap();
    let entities = scene["entities"].as_array_mut().unwrap();
    let mut player = entities.remove(3);
    player["transform3d"]["position"] = json!([-3, 2, 0]);
    player["scripts"][0]["component"] = json!("ParentCharacterProbe");
    entities.push(json!({
        "name": "Parent",
        "transform3d": {"position": [3, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
        "children": [player]
    }));
    let mut app = app_from_scene(&scene.to_string());
    app.step_frames(1, 1.0 / 60.0);
    let compensated = position(&app, "Player").x;
    assert!((compensated + 10.0).abs() < 1e-4);
    app.step_frames(1, 1.0 / 60.0);

    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let player = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Player")
        .unwrap()
        .0;
    let world_position: Vec3 = world_transform_3d(&app.world, player)
        .unwrap()
        .0
        .translation
        .into();
    assert!(
        world_position.x.abs() < 1e-4 && (world_position.y - 0.51).abs() < 0.03,
        "{world_position:?}"
    );
    assert_eq!(position(&app, "Results").x, compensated);
}

#[test]
fn character_settings_are_rejected_when_they_are_set() {
    let mut app = app("CharacterSettingsProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
}

#[test]
fn a_stationary_character_near_a_wall_still_has_a_floor() {
    let mut app = app("CornerProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(position(&app, "Results").x, 1.0);
}

#[test]
fn a_character_can_move_only_in_the_fixed_update_hook() {
    let mut app = app("CharacterPhaseProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(position(&app, "Results"), Vec3::new(1.0, 1.0, 0.0));
}
