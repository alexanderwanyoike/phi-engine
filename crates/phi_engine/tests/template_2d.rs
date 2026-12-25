//! Plays the 2D template without a window.

use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Vec2};
use phi_engine::scene::{Collider2D, ColliderShape2D};
use phi_engine::LoadedProject;
use phi_input::{GamepadBackend, InputState, KeyCode};

const FRAME: f32 = 1.0 / 60.0;

/// A quad sprite without an image is drawn from -0.82 to 0.82 at a scale of 1.
const DRAWN_QUAD: f32 = 0.82;

/// How far the edge of the player can stop from the drawn face of a wall.
const TOLERANCE: f32 = 0.05;

fn start() -> App {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/2d");
    let mut app = LoadedProject::load(project)
        .unwrap()
        .build_app(true)
        .unwrap();
    // A real gamepad on the test machine must not move the player.
    app.world.remove_resource::<GamepadBackend>();
    app
}

fn named(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, entity_name)| entity_name.0 == name)
        .map(|(entity, _)| entity)
        .unwrap_or_else(|| panic!("no entity {name}"))
}

fn transform(app: &App, name: &str) -> Transform2D {
    *app.world
        .get_component::<Transform2D>(named(app, name))
        .unwrap()
}

/// The half size of the rectangle collider of the player, in world units.
fn player_half_size(app: &App) -> Vec2 {
    let collider = app
        .world
        .get_component::<Collider2D>(named(app, "Player"))
        .unwrap();
    let ColliderShape2D::Rectangle { half_extents } = collider.shape else {
        panic!("the player collider is not a rectangle");
    };
    half_extents * transform(app, "Player").scale
}

/// The half size of the drawn wall, in world units.
fn drawn_half_size(app: &App, wall: &str) -> Vec2 {
    transform(app, wall).scale * DRAWN_QUAD
}

fn seconds(app: &mut App, seconds: f32) {
    app.step_frames((seconds / FRAME).round() as u32, FRAME);
}

/// Holds the keys for 5 s, and gives the position at which the player stopped.
fn stop_at_walls(keys: [KeyCode; 2]) -> (App, Vec2) {
    let mut app = start();
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    for key in keys {
        input.set_key(key, true);
    }

    seconds(&mut app, 5.0);
    let stopped = transform(&app, "Player").position;
    seconds(&mut app, 1.0);

    assert_eq!(
        transform(&app, "Player").position,
        stopped,
        "the player still moves at the walls"
    );
    (app, stopped)
}

fn assert_at_face(edge: f32, face: f32, wall: &str) {
    assert!(
        (edge - face).abs() < TOLERANCE,
        "the edge of the player is at {edge}, and the drawn face of {wall} is at {face}"
    );
}

#[test]
fn the_player_runs_into_the_top_right_walls_and_stops_at_their_faces() {
    let (app, stopped) = stop_at_walls([KeyCode::D, KeyCode::W]);
    let edge = stopped + player_half_size(&app);

    let right = transform(&app, "WallRight").position.x - drawn_half_size(&app, "WallRight").x;
    let top = transform(&app, "WallTop").position.y - drawn_half_size(&app, "WallTop").y;
    assert_at_face(edge.x, right, "WallRight");
    assert_at_face(edge.y, top, "WallTop");
}

#[test]
fn the_player_runs_into_the_bottom_left_walls_and_stops_at_their_faces() {
    let (app, stopped) = stop_at_walls([KeyCode::A, KeyCode::S]);
    let edge = stopped - player_half_size(&app);

    let left = transform(&app, "WallLeft").position.x + drawn_half_size(&app, "WallLeft").x;
    let bottom = transform(&app, "WallBottom").position.y + drawn_half_size(&app, "WallBottom").y;
    assert_at_face(edge.x, left, "WallLeft");
    assert_at_face(edge.y, bottom, "WallBottom");
}
