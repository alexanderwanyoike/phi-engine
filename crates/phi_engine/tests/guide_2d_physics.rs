//! Plays the project of the website guide "Add 2D physics" without a window, so each code part
//! of the page runs in CI.

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer};
use phi_core::{App, Entity, Name, Transform2D, Vec2};
use phi_engine::physics::PhysicsSettings;
use phi_engine::scene::{Collider2D, ColliderShape2D, Image, Sprite2D};
use phi_engine::script::ScriptRuntime;
use phi_engine::LoadedProject;
use phi_input::{GamepadBackend, InputState, KeyCode};

const FRAME: f32 = 1.0 / 60.0;

const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/guides/2d-physics");

const TOLERANCE: f32 = 0.05;

const PLAYER_IMAGE: &str = "assets/images/player.png";

fn start() -> App {
    let mut app = LoadedProject::load(PROJECT)
        .unwrap()
        .build_app(true)
        .unwrap();
    // A real gamepad on the test machine must not move the player.
    app.world.remove_resource::<GamepadBackend>();
    app
}

/// The half size of the drawn shape of an entity at a scale of 1.
fn shape_half_size(app: &App, entity: Entity) -> f32 {
    app.world
        .get_component::<Sprite2D>(entity)
        .unwrap()
        .shape_half_size
}

fn find(app: &App, name: &str) -> Option<Entity> {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, entity_name)| entity_name.0 == name)
        .map(|(entity, _)| entity)
}

fn position(app: &App, name: &str) -> Vec2 {
    let entity = find(app, name).unwrap_or_else(|| panic!("no entity {name}"));
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
}

fn seconds(app: &mut App, seconds: f32) {
    app.step_frames((seconds / FRAME).round() as u32, FRAME);
}

fn hold(app: &mut App, key: KeyCode, time: f32) {
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .set_key(key, true);
    seconds(app, time);
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .set_key(key, false);
}

fn press(app: &mut App, key: KeyCode) {
    hold(app, key, FRAME);
}

fn first_error(app: &App) -> Option<String> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .map(str::to_owned)
}

/// Gives the position after `settle` seconds, and asserts that it does not change in the next
/// second.
fn rest_position(app: &mut App, name: &str, settle: f32) -> Vec2 {
    seconds(app, settle);
    let rest = position(app, name);
    seconds(app, 1.0);
    let later = position(app, name);
    assert!(
        rest.distance(later) < 0.01,
        "{name} still moves: from {rest} to {later}"
    );
    later
}

#[test]
fn the_player_walks_to_a_wall_and_stops_at_its_drawn_face() {
    let mut app = start();
    hold(&mut app, KeyCode::A, 4.0);

    let player = find(&app, "Player").unwrap();
    let scale = app
        .world
        .get_component::<Transform2D>(player)
        .unwrap()
        .scale;
    let collider = app.world.get_component::<Collider2D>(player).unwrap();
    let ColliderShape2D::Rectangle { half_extents } = collider.shape else {
        panic!("the player collider is not a rectangle");
    };
    let edge = position(&app, "Player").x + (collider.offset.x - half_extents.x) * scale.x;
    let wall = find(&app, "WallLeft").unwrap();
    let wall_transform = app.world.get_component::<Transform2D>(wall).unwrap();
    let face = wall_transform.position.x + wall_transform.scale.x * shape_half_size(&app, wall);
    assert!(
        (edge - face).abs() < TOLERANCE,
        "the edge of the player is at {edge}, and the face of the wall is at {face}"
    );
}

#[test]
fn space_pushes_the_crate_in_front_of_the_player_and_the_crate_stops_again() {
    let mut app = start();
    let before = position(&app, "Crate");
    hold(&mut app, KeyCode::D, 0.3);
    let player_x = position(&app, "Player").x;
    assert!(
        before.x - player_x < 3.0 + 1.0,
        "the crate is out of the reach of the ray"
    );

    press(&mut app, KeyCode::Space);
    let after = rest_position(&mut app, "Crate", 3.0);

    assert!(
        after.x - before.x > 1.0 && (after.y - before.y).abs() < 0.01,
        "the push moved the crate from {before} to {after}"
    );
}

#[test]
fn space_does_not_push_the_crate_when_the_player_looks_away() {
    let mut app = start();
    let before = position(&app, "Crate");
    hold(&mut app, KeyCode::D, 0.3);
    hold(&mut app, KeyCode::A, FRAME);

    press(&mut app, KeyCode::Space);
    seconds(&mut app, 1.0);

    assert!(
        position(&app, "Crate").distance(before) < 0.01,
        "the crate moved, but the player looked away from it"
    );
}

#[test]
fn space_next_to_a_wall_does_not_push_the_wall() {
    let mut app = start();
    hold(&mut app, KeyCode::A, 4.0);

    press(&mut app, KeyCode::Space);
    seconds(&mut app, 0.5);

    let error = first_error(&app);
    assert!(
        error.is_none(),
        "the ray of the push must not find the wall: {error:?}"
    );
}

#[test]
fn the_player_takes_the_coin_and_the_coin_goes() {
    let mut app = start();
    assert!(find(&app, "Coin").is_some());

    hold(&mut app, KeyCode::W, 5.0 / 8.0);
    hold(&mut app, KeyCode::A, 1.0);

    assert!(
        find(&app, "Coin").is_none(),
        "the coin is still there, and the player is at {}",
        position(&app, "Player")
    );
}

#[test]
fn the_ghost_floats_through_the_wall_and_goes_back_when_it_touches_the_player() {
    let mut app = start();
    let start_position = position(&app, "Ghost");
    let wall_x = position(&app, "WallLeft").x;
    let mut inside = false;
    let mut back = false;
    for _ in 0..(10.0 / FRAME) as u32 {
        app.step_frames(1, FRAME);
        let ghost = position(&app, "Ghost");
        if ghost.x > wall_x + 1.0 {
            inside = true;
        }
        if inside && ghost.distance(start_position) < 0.01 {
            back = true;
            break;
        }
    }
    assert!(inside, "the ghost did not go through the wall");
    assert!(back, "the ghost did not touch the player");
    assert!(
        position(&app, "Player").distance(Vec2::ZERO) < 0.01,
        "the ghost pushed the player"
    );
    assert_eq!(first_error(&app), None);
}

#[test]
fn with_a_downward_gravity_the_crate_falls_to_the_floor() {
    let mut app = start();
    app.world
        .get_resource_mut::<PhysicsSettings>()
        .unwrap()
        .gravity_2d = Vec2::new(0.0, -9.81);

    let floor = find(&app, "WallBottom").unwrap();
    let floor_transform = *app.world.get_component::<Transform2D>(floor).unwrap();
    let crate_entity = find(&app, "Crate").unwrap();
    let crate_scale = app
        .world
        .get_component::<Transform2D>(crate_entity)
        .unwrap()
        .scale;

    // The damping of the crate also slows its fall.
    let rest = rest_position(&mut app, "Crate", 5.0);
    let bottom = rest.y - crate_scale.y * shape_half_size(&app, crate_entity);
    let face = floor_transform.position.y + floor_transform.scale.y * shape_half_size(&app, floor);
    assert!(
        (bottom - face).abs() < TOLERANCE,
        "the crate stopped with its bottom at {bottom}, and the floor is at {face}"
    );
}

#[test]
fn the_sprite_sheet_of_the_player_loads() {
    let mut app = start();
    let player = find(&app, "Player").unwrap();
    let handle = app
        .world
        .get_component::<Sprite2D>(player)
        .and_then(|sprite| sprite.image)
        .and_then(|image| image.image_handle())
        .expect("the player sprite has no image");

    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server
        .wait_ready(
            &[AssetPath::new(PLAYER_IMAGE).unwrap()],
            Duration::from_secs(5),
        )
        .unwrap_or_else(|error| panic!("{PLAYER_IMAGE} did not load: {error}"));
    let image = server.assets::<Image>().get(handle).unwrap().clone();
    assert_eq!(
        (image.width(), image.height()),
        (64, 24),
        "the player image is not the sheet of four frames of 16 x 24 pixels"
    );
}
