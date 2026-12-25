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

#[test]
fn the_player_runs_into_the_top_right_walls_and_stops() {
    let mut app = start();
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_key(KeyCode::D, true);
    input.set_key(KeyCode::W, true);

    seconds(&mut app, 5.0);
    let stopped = position2d(&app, "Player");
    seconds(&mut app, 1.0);
    let [x, y] = position2d(&app, "Player");

    assert_eq!([x, y], stopped, "the player still moves at the walls");
    let right = position2d(&app, "WallRight")[0] - HALF_WALL;
    let top = position2d(&app, "WallTop")[1] - HALF_WALL;
    assert!(
        x < right && x > right - 2.0,
        "the player is at x {x}, and the right wall is at {right}"
    );
    assert!(
        y < top && y > top - 2.0,
        "the player is at y {y}, and the top wall is at {top}"
    );
}
