use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_scene::{Collider3D, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptRuntime, ScriptSource};

const MANIFEST: &str = include_str!("fixtures/physics_ray_queries/phi.toml");
const SCENE: &str = include_str!("fixtures/physics_ray_queries/scenes/main.scn");

fn app_with(component: &str) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_ray_queries/scripts/index.ts");
    LoadedProject::from_sources(
        MANIFEST,
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            SCENE.replace("RayProbe", component),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn app() -> App {
    app_with("RayProbe")
}

fn position(app: &App, name: &str) -> Vec3 {
    let entity = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap()
        .0;
    app.world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
}

fn assert_no_script_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

#[test]
fn scripts_query_the_masked_wall_in_fixed_update_and_update() {
    let mut app = app();
    app.step_frames(1, 1.0 / 60.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Fixed hit"), Vec3::new(3.5, 3.5, -1.0));
    assert_eq!(position(&app, "Update hit"), Vec3::new(1.5, 0.5, 3.5));
    assert_eq!(position(&app, "Results").x, 2.5);
}

#[test]
fn an_update_without_a_fixed_step_sees_a_new_scene_body() {
    let mut app = app();
    app.step_frames(1, 1.0 / 60.0);
    assert_no_script_error(&app);
    let wall = app.world.spawn();
    app.world
        .insert_component(wall, Name("Scene wall".to_owned()));
    app.world
        .insert_component(wall, Transform3D::from_xyz(1.0, 0.0, 3.0));
    app.world.insert_component(wall, Collider3D::default());
    app.step_frames(1, 1.0 / 120.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Results").y, 0.5);
}

#[test]
fn invalid_queries_do_not_stop_valid_queries_in_the_same_phase() {
    let mut app = app_with("RayValidationProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Results"), Vec3::new(13.0, 1.0, 3.5));
}

#[test]
fn a_query_uses_the_phase_start_pose_until_the_next_phase() {
    let mut app = app_with("RayRemovalProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Fixed hit").x, 1.5);
    assert_eq!(position(&app, "Update hit").x, 3.5);
}

#[test]
fn an_end_scene_ray_sees_a_collider_added_after_the_last_phase() {
    let mut app = app_with("RayEndSceneProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_no_script_error(&app);
    let wall = app.world.spawn();
    app.world
        .insert_component(wall, Name("Scene wall".to_owned()));
    app.world
        .insert_component(wall, Transform3D::from_xyz(1.0, 0.0, 3.0));
    app.world.insert_component(wall, Collider3D::default());
    app.world.insert_component(
        wall,
        ScriptComponents(vec![ScriptAttachment {
            component: "LateConstructorProbe".into(),
            props: Default::default(),
        }]),
    );
    app.step_frames(2, 1.0 / 60.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Results").x, 1.0);
}

#[test]
fn a_failed_despawn_keeps_the_phase_start_entity_for_rays_until_rust_removes_it() {
    let mut app = app_with("RayFailedDespawnProbe");
    // A trigger phase would retry the failed despawn before the update phase.
    let sensor = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Sensor")
        .unwrap()
        .0;
    app.world.remove_component::<Collider3D>(sensor);
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime
        .first_error()
        .unwrap()
        .contains("Expected failed phase."));
    assert_eq!(position(&app, "Update hit").x, 1.5);
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(position(&app, "Update hit").y, 3.5);
}

#[test]
fn a_throwing_destroy_hook_does_not_lose_the_collider_despawn() {
    let mut app = app_with("RayDestroyCallbackProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_no_script_error(&app);
    assert_eq!(position(&app, "Fixed hit").x, 1.5);
    assert_eq!(position(&app, "Update hit").x, 3.5);
}
