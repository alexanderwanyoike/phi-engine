//! Tests that a script finds 2D colliders with rays and shapes.

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::AssetServer;
use phi_core::{App, Entity, Name, Transform2D, Vec2};
use phi_engine::LoadedProject;
use phi_scene::{Collider2D, ColliderShape2D, Sprite2D, TextureLink};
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
fn a_shape_cast_gives_the_distance_to_a_floor_that_is_much_larger_than_the_shape() {
    let mut app = app("WideFloorProbe");
    let floor = app.world.spawn();
    app.world
        .insert_component(floor, Name("Wide floor".to_owned()));
    app.world
        .insert_component(floor, Transform2D::from_xy(0.0, -100.0));
    app.world.insert_component(
        floor,
        Collider2D {
            shape: ColliderShape2D::Rectangle {
                half_extents: Vec2::new(200.0, 0.5),
            },
            ..Default::default()
        },
    );
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(first_error(&app), None);
    assert!(is_done(&app));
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
fn a_query_sees_a_new_2d_collider_from_the_next_phase_on() {
    let mut app = app("NewColliderProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(first_error(&app), None);

    let late = app.world.spawn();
    app.world.insert_component(late, Name("Late".to_owned()));
    app.world
        .insert_component(late, Transform2D::from_xy(3.0, -5.0));
    app.world.insert_component(late, Collider2D::default());
    // This frame has no fixed step, so only the sync before the phase can add the collider.
    app.step_frames(1, 1.0 / 120.0);
    assert_eq!(first_error(&app), None);
    assert!(is_done(&app));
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

/// The scripts cannot get the path of an image handle that comes from another server.
fn sprite_with_an_unknown_image() -> Sprite2D {
    let image = AssetServer::default().load("assets/other.png").unwrap();
    Sprite2D {
        image: Some(TextureLink::Image(image)),
        ..Default::default()
    }
}

/// Gives the sprite to the entity for one step, so the phases of this step stop before the
/// scripts run. The next step needs both worlds again.
#[track_caller]
fn assert_worlds_return_after_a_bad_sprite(app: &mut App, entity: Entity) {
    let done = find(app, "Done");
    app.world.insert_component(done, Transform2D::default());
    app.world
        .insert_component(entity, sprite_with_an_unknown_image());
    app.step_frames(1, 1.0 / 60.0);
    assert!(!is_done(app), "the scripts did run");

    app.world.remove_component::<Sprite2D>(entity);
    app.step_frames(1, 1.0 / 60.0);
    assert!(is_done(app));
}

#[test]
fn both_worlds_answer_after_an_error_in_the_data_of_a_known_entity() {
    let mut app = app("BothWorldsProbe");
    app.step_frames(1, 1.0 / 60.0);
    let wall = find(&app, "Wall");
    assert_worlds_return_after_a_bad_sprite(&mut app, wall);
}

#[test]
fn both_worlds_answer_after_an_error_in_the_data_of_a_new_entity() {
    let mut app = app("BothWorldsProbe");
    app.step_frames(1, 1.0 / 60.0);
    let new = app.world.spawn();
    assert_worlds_return_after_a_bad_sprite(&mut app, new);
}
