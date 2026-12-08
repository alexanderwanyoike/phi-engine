use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::json;

fn app(component: &str) -> App {
    let scene = json!({
        "version": 5,
        "entities": [
            {"name":"Floor","transform3d":{"position":[0,-0.5,0],"rotation":[0,0,0,1],"scale":[12,1,12]},"collider3d":{}},
            {"name":"Wall","transform3d":{"position":[3,2,0],"rotation":[0,0,0,1],"scale":[1,4,12]},"collider3d":{}},
            {"name":"Ceiling","transform3d":{"position":[-2,3.5,0],"rotation":[0,0,0,1],"scale":[2,1,2]},"collider3d":{}},
            {"name":"Player","transform3d":{"position":[0,2,0],"rotation":[0,0,0,1],"scale":[1,1,1]},"character_body":{},"collider3d":{},"scripts":[{"component":component,"props":{}}]},
            {"name":"Results","transform3d":{"position":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}}
        ]
    });
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_character/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Character movement'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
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
