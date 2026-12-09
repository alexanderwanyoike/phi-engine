//! Runs scene physics through the project loader without a window.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Stage, Transform3D, Vec3, World};
use phi_engine::{LoadedProject, ProjectError};
use phi_scene::{load_scene_into_world, SceneDocument};
use phi_script::ScriptSource;
use serde_json::json;

const FIXED_DT: f32 = 1.0 / 60.0;

fn physics_scene() -> SceneDocument {
    serde_json::from_value(json!({
        "version": 7,
        "entities": [
            {
                "name": "Floor",
                "transform3d": {"position": [0, -0.5, 0], "rotation": [0, 0, 0, 1], "scale": [8, 1, 8]},
                "collider3d": {}
            },
            {
                "name": "Box",
                "transform3d": {"position": [2, 4, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
                "body": {"kind": "dynamic"},
                "collider3d": {}
            }
        ]
    }))
    .unwrap()
}

fn load_project(settings: &str) -> Result<LoadedProject, ProjectError> {
    let manifest = format!("[project]\nname = \"Headless physics\"\n{settings}");
    let script_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &manifest,
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            serde_json::to_string(&physics_scene()).unwrap(),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(script_path),
    )
}

fn build_app(settings: &str) -> App {
    load_project(settings).unwrap().build_app(true).unwrap()
}

fn named(world: &World, name: &str) -> Entity {
    world
        .entities()
        .into_iter()
        .find(|&id| world.get_component::<Name>(id).is_some_and(|n| n.0 == name))
        .expect("scene has the named entity")
}

fn position(app: &App, entity: Entity) -> Vec3 {
    app.world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
}

#[test]
fn a_box_falls_and_rests_on_a_static_floor() {
    let mut app = build_app("");
    let floor = named(&app.world, "Floor");
    let body = named(&app.world, "Box");

    app.step_frames(30, FIXED_DT);
    assert!(position(&app, body).y < 3.0, "the box must fall");
    app.step_frames(180, FIXED_DT);
    let resting_y = position(&app, body).y;
    assert!((resting_y - 0.5).abs() < 0.02, "resting height {resting_y}");
    app.step_frames(60, FIXED_DT);
    assert!((position(&app, body).y - resting_y).abs() < 0.001);
    assert_eq!(position(&app, floor), Vec3::new(0.0, -0.5, 0.0));
}

#[test]
fn a_removed_floor_stops_supporting_the_box() {
    let mut app = build_app("");
    let floor = named(&app.world, "Floor");
    let body = named(&app.world, "Box");

    app.step_frames(180, FIXED_DT);
    app.world.despawn(floor);
    assert_eq!(app.world.spawn().index, floor.index);
    app.step_frames(60, FIXED_DT);
    assert!(
        position(&app, body).y < -1.0,
        "the old collider must be gone"
    );
}

#[test]
fn a_teleport_in_fixed_update_does_not_keep_the_old_velocity() {
    let mut app = build_app("");
    let body = named(&app.world, "Box");
    app.step_frames(30, FIXED_DT);
    app.add_system(Stage::FixedUpdate, move |world| {
        world
            .get_component_mut::<Transform3D>(body)
            .unwrap()
            .position
            .y = 10.0;
    });
    app.tick(FIXED_DT);

    let y = position(&app, body).y;
    assert!((9.99..10.0).contains(&y), "only one step of gravity: {y}");
}

#[test]
fn scene_load_restarts_the_same_fall() {
    let mut app = build_app("");
    let old_body = named(&app.world, "Box");
    app.step_frames(30, FIXED_DT);
    let first_fall = position(&app, old_body);
    assert!(first_fall.y < 3.0, "the first scene must step");
    app.step_frames(180, FIXED_DT);

    load_scene_into_world(&mut app.world, &physics_scene()).unwrap();
    let new_body = named(&app.world, "Box");
    assert_ne!(new_body, old_body);
    app.step_frames(30, FIXED_DT);
    assert_eq!(position(&app, new_body), first_fall);
}

#[test]
fn the_project_can_set_gravity_on_each_axis() {
    let mut app = build_app("[physics]\ngravity = [9.81, 0.0, 0.0]\n");
    let body = named(&app.world, "Box");

    app.step_frames(30, FIXED_DT);
    let position = position(&app, body);
    assert!(position.x > 3.0, "the box must move along X");
    assert_eq!(position.y, 4.0);
}

#[test]
fn the_project_rejects_non_finite_gravity() {
    let error = load_project("[physics]\ngravity = [0.0, inf, 0.0]\n")
        .expect_err("infinite gravity is invalid");
    assert!(
        error.to_string().contains("gravity must be finite"),
        "{error}"
    );
}

#[test]
fn a_dynamic_box_from_a_prefab_lands_on_the_floor() {
    let mut document = serde_json::to_value(physics_scene()).unwrap();
    let root = document["entities"][1].take();
    document["entities"][1] = json!({"prefab":"prefabs/box.pfb"});
    let script_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    let mut app = LoadedProject::from_sources(
        "[project]\nname='Physics prefab'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), document.to_string())]),
        BTreeMap::from([(
            "prefabs/box.pfb".to_owned(),
            json!({"version":7,"root":root}).to_string(),
        )]),
        BTreeMap::new(),
        ScriptSource::Watched(script_path),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    let body = named(&app.world, "Box");
    app.step_frames(30, FIXED_DT);
    assert!(position(&app, body).y < 3.0);
    app.step_frames(180, FIXED_DT);
    let resting_y = position(&app, body).y;
    assert!((resting_y - 0.5).abs() < 0.02, "resting height {resting_y}");
}
