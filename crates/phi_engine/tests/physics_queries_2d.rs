//! Tests that a script finds 2D colliders with rays and shapes.

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::AssetServer;
use phi_core::{App, Entity, Name, Transform2D};
use phi_engine::LoadedProject;
use phi_scene::{Sprite2D, TextureLink};
use phi_script::{ScriptRuntime, ScriptSource};

/// The 2D sensor, player and wall are at 1, 2 and 4 on the x axis. A 3D body is at the place of
/// the player.
fn app(probe: &str) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/physics_queries_2d/scripts/index.ts");
    LoadedProject::from_sources(
        include_str!("fixtures/physics_queries_2d/phi.toml"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            include_str!("fixtures/physics_queries_2d/scenes/main.scn")
                .replace("QueryProbe", probe),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn first_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(ToString::to_string)
}

fn find(app: &App, name: &str) -> Entity {
    let entities = app.world.query::<Name>();
    let found = entities.iter().find(|(_, candidate)| candidate.0 == name);
    found.unwrap().0
}

/// The script makes the checks. It moves the entity `Done` after the last one.
fn is_done(app: &App) -> bool {
    let done = find(app, "Done");
    let place = app.world.get_component::<Transform2D>(done).unwrap();
    place.position.x == 1.0
}

#[track_caller]
fn assert_probe_passes(probe: &str) {
    let mut app = app(probe);
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(first_error(&app), None);
    assert!(is_done(&app));
}

#[test]
fn a_ray_gives_the_first_2d_collider_and_follows_its_options() {
    assert_probe_passes("RayProbe");
}

#[test]
fn a_wrong_value_for_a_ray_gives_an_error_that_names_the_2d_service() {
    assert_probe_passes("WrongRayProbe");
}

#[test]
fn a_shape_cast_stops_at_the_first_2d_collider_and_follows_its_options() {
    assert_probe_passes("CastProbe");
}

#[test]
fn a_wrong_value_for_a_shape_cast_gives_an_error_that_names_the_2d_service() {
    assert_probe_passes("WrongCastProbe");
}

#[test]
fn an_overlap_gives_the_2d_entities_in_index_order_and_follows_its_options() {
    assert_probe_passes("OverlapProbe");
}

#[test]
fn a_wrong_value_for_an_overlap_gives_an_error_that_names_the_2d_service() {
    assert_probe_passes("WrongOverlapProbe");
}

#[test]
fn each_service_finds_only_the_colliders_of_its_own_world() {
    assert_probe_passes("BothWorldsProbe");
}

#[test]
fn both_worlds_answer_after_a_script_error_in_the_phase_before() {
    let mut app = app("FailedPhaseProbe");
    app.step_frames(1, 1.0 / 60.0);
    let error = first_error(&app).unwrap();
    assert!(error.contains("Expected failed phase."), "{error}");
    assert!(is_done(&app));
}

#[test]
fn both_worlds_answer_after_an_error_before_the_scripts_run() {
    let mut app = app("BothWorldsProbe");
    app.step_frames(1, 1.0 / 60.0);
    let known = find(&app, "Wall");
    let done = find(&app, "Done");
    let new = app.world.spawn();
    for entity in [known, new] {
        app.world.insert_component(done, Transform2D::default());
        // This handle comes from another server, so the scripts cannot get its path.
        let image = AssetServer::default().load("assets/other.png").unwrap();
        let sprite = Sprite2D {
            image: Some(TextureLink::Image(image)),
            ..Default::default()
        };
        app.world.insert_component(entity, sprite);
        app.step_frames(1, 1.0 / 60.0);
        assert!(!is_done(&app), "the phase did not stop before the scripts");

        app.world.remove_component::<Sprite2D>(entity);
        app.step_frames(1, 1.0 / 60.0);
        assert!(is_done(&app), "a world is missing");
    }
}
