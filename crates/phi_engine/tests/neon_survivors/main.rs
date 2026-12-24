//! Plays Neon Survivors without a window.

mod audio;
mod hits;
mod menu;
mod saves;
#[path = "../support/styled_text.rs"]
mod styled_text;
mod vibration;
#[path = "../support/visible_elements.rs"]
mod visible_elements;

use std::path::Path;

use phi_core::{App, Time};
use phi_engine::asset::step_frames_after_held_loads;
use phi_engine::LoadedProject;

const FRAME: f32 = 1.0 / 60.0;

/// The game before its first frame.
fn build() -> App {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/neon_survivors");
    LoadedProject::load(dir)
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads")
}

fn start() -> App {
    let mut app = build();
    app.startup();
    app
}

/// Starts the game and waits until its files are ready, so the game time runs.
fn start_after_loads() -> App {
    let mut app = start();
    // The player preloads an effect in its first frame, and the game time stands still until
    // the file is ready, so the second frame waits for it.
    step_frames_after_held_loads(&mut app, 2, FRAME).unwrap();
    let paused = app.world.get_resource::<Time>().unwrap().paused;
    assert_eq!(paused, None, "the game runs after its loads");
    app
}

/// The frames of `seconds` of game time.
fn frames(seconds: f32) -> u32 {
    (seconds / FRAME).round() as u32
}

fn run_for(app: &mut App, seconds: f32) {
    app.step_frames(frames(seconds), FRAME);
}
