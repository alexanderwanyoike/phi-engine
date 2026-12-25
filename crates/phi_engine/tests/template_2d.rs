//! Plays the 2D template without a window.

use std::path::Path;

use phi_core::App;
use phi_engine::{GameState, LoadedProject};
use phi_input::{GamepadBackend, InputState, KeyCode};

const FRAME: f32 = 1.0 / 60.0;

/// Half of the thickness of a wall.
const HALF_WALL: f32 = 0.5;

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

fn position2d(app: &App, name: &str) -> [f32; 2] {
    GameState::of(&app.world).positions2d[name]
}

fn seconds(app: &mut App, seconds: f32) {
    app.step_frames((seconds / FRAME).round() as u32, FRAME);
}

/// Holds the keys for 5 s, and gives the position at which the player stopped.
fn stop_at_walls(keys: [KeyCode; 2]) -> (App, [f32; 2]) {
    let mut app = start();
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    for key in keys {
        input.set_key(key, true);
    }

    seconds(&mut app, 5.0);
    let stopped = position2d(&app, "Player");
    seconds(&mut app, 1.0);

    assert_eq!(
        position2d(&app, "Player"),
        stopped,
        "the player still moves at the walls"
    );
    (app, stopped)
}

/// Checks that `at` is inside the inner face of a wall, and near it.
fn assert_at_wall(at: f32, face: f32, wall: &str) {
    assert!(
        (at - face).abs() < 2.0 && at.abs() < face.abs(),
        "the player is at {at}, and the inner face of {wall} is at {face}"
    );
}

#[test]
fn the_player_runs_into_the_top_right_walls_and_stops() {
    let (app, [x, y]) = stop_at_walls([KeyCode::D, KeyCode::W]);

    assert_at_wall(x, position2d(&app, "WallRight")[0] - HALF_WALL, "WallRight");
    assert_at_wall(y, position2d(&app, "WallTop")[1] - HALF_WALL, "WallTop");
}

#[test]
fn the_player_runs_into_the_bottom_left_walls_and_stops() {
    let (app, [x, y]) = stop_at_walls([KeyCode::A, KeyCode::S]);

    assert_at_wall(x, position2d(&app, "WallLeft")[0] + HALF_WALL, "WallLeft");
    assert_at_wall(
        y,
        position2d(&app, "WallBottom")[1] + HALF_WALL,
        "WallBottom",
    );
}
