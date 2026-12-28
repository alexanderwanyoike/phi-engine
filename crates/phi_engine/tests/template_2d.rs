//! Plays the 2D template without a window.

use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Vec2};
use phi_engine::scene::{Collider2D, ColliderShape2D, Sprite2D};
use phi_engine::LoadedProject;
use phi_input::{GamepadBackend, InputState, KeyCode};

const FRAME: f32 = 1.0 / 60.0;

/// How far the edge of the player can stop from the drawn face of a wall.
const TOLERANCE: f32 = 0.05;

const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../templates/2d");

/// The size of one frame of the sprite sheet of the player, in pixels.
const FRAME_SIZE: [u32; 2] = [16, 24];

fn start() -> App {
    let mut app = LoadedProject::load(PROJECT)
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

fn player_collider(app: &App) -> Collider2D {
    app.world
        .get_component::<Collider2D>(named(app, "Player"))
        .unwrap()
        .clone()
}

/// The half extents of the rectangle collider of the player, in local units.
fn player_half_extents(app: &App) -> Vec2 {
    let ColliderShape2D::Rectangle { half_extents } = player_collider(app).shape else {
        panic!("the player collider is not a rectangle");
    };
    half_extents
}

/// The lowest and the highest corner of the player collider, in world units.
fn player_box(app: &App, at: Vec2) -> (Vec2, Vec2) {
    let scale = transform(app, "Player").scale;
    let center = at + player_collider(app).offset * scale;
    let half = player_half_extents(app) * scale;
    (center - half, center + half)
}

/// The half size of the drawn wall, in world units.
fn drawn_half_size(app: &App, wall: &str) -> Vec2 {
    let sprite = app
        .world
        .get_component::<Sprite2D>(named(app, wall))
        .unwrap();
    transform(app, wall).scale * sprite.shape_half_size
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
    let (_, edge) = player_box(&app, stopped);

    let right = transform(&app, "WallRight").position.x - drawn_half_size(&app, "WallRight").x;
    let top = transform(&app, "WallTop").position.y - drawn_half_size(&app, "WallTop").y;
    assert_at_face(edge.x, right, "WallRight");
    assert_at_face(edge.y, top, "WallTop");
}

#[test]
fn the_player_runs_into_the_bottom_left_walls_and_stops_at_their_faces() {
    let (app, stopped) = stop_at_walls([KeyCode::A, KeyCode::S]);
    let (edge, _) = player_box(&app, stopped);

    let left = transform(&app, "WallLeft").position.x + drawn_half_size(&app, "WallLeft").x;
    let bottom = transform(&app, "WallBottom").position.y + drawn_half_size(&app, "WallBottom").y;
    assert_at_face(edge.x, left, "WallLeft");
    assert_at_face(edge.y, bottom, "WallBottom");
}

#[test]
fn the_player_collider_covers_the_robot_of_the_first_frame() {
    let app = start();
    let sheet = image::open(Path::new(PROJECT).join("assets/images/player.png"))
        .unwrap()
        .to_rgba8();
    let (columns, rows): (Vec<u32>, Vec<u32>) = (0..FRAME_SIZE[0])
        .flat_map(|x| (0..FRAME_SIZE[1]).map(move |y| (x, y)))
        .filter(|&(x, y)| sheet.get_pixel(x, y)[3] > 0)
        .unzip();
    let pixel_box = |low: u32, high: u32, size: u32| {
        // An image goes from -1 to 1, and the rows of an image go down.
        let unit = 2.0 / size as f32;
        (low as f32 * unit - 1.0, (high + 1) as f32 * unit - 1.0)
    };
    let (left, right) = pixel_box(
        *columns.iter().min().unwrap(),
        *columns.iter().max().unwrap(),
        FRAME_SIZE[0],
    );
    let (top, bottom) = pixel_box(
        *rows.iter().min().unwrap(),
        *rows.iter().max().unwrap(),
        FRAME_SIZE[1],
    );
    let robot_half = Vec2::new(right - left, bottom - top) / 2.0;
    let robot_center = Vec2::new(left + right, -(top + bottom)) / 2.0;

    let half = player_half_extents(&app);
    let offset = player_collider(&app).offset;
    assert!(
        (half - robot_half).abs().max_element() < 1e-4
            && (offset - robot_center).abs().max_element() < 1e-4,
        "the collider has half extents {half} at {offset}, and the robot {robot_half} at {robot_center}"
    );
}
