//! Plays the project of the website guide "Let TypeScript check your names" without a window, so
//! the player code of the page runs in CI.

use phi_core::App;
use phi_engine::script::ScriptRuntime;
use phi_engine::{GameState, LoadedProject, ReplayInput};
use phi_input::GamepadBackend;

const PROJECT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/guides/typed-names"
);

const FLOOR_HEIGHT: f32 = 0.8;

fn start() -> App {
    let mut app = LoadedProject::load(PROJECT)
        .unwrap()
        .build_app(true)
        .unwrap();
    // A real gamepad on the test machine must not move the player.
    app.world.remove_resource::<GamepadBackend>();
    app
}

/// Plays one fixed step, and gives the position of the player after it.
fn step(app: &mut App, input: &ReplayInput) -> [f32; 3] {
    input.step_fixed(app).unwrap();
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(
        runtime.last_error().is_none(),
        "{:?}",
        runtime.first_error()
    );
    GameState::of(&app.world).positions["Player"]
}

/// The distance to the right after ten fixed steps, with or without the sprint action.
fn distance(sprint: bool) -> f32 {
    let mut app = start();
    let input = ReplayInput {
        actions: [("sprint".to_owned(), sprint)].into(),
        axes: [("move_x".to_owned(), 1.0)].into(),
        ..Default::default()
    };
    for _ in 1..10 {
        step(&mut app, &input);
    }
    step(&mut app, &input)[0]
}

#[test]
fn the_player_goes_faster_while_the_sprint_action_is_down() {
    let walk = distance(false);
    assert!(walk > 0.0, "the player walks");
    let sprint = distance(true);
    assert!(
        (sprint / walk - 1.6).abs() < 0.01,
        "walk {walk}, sprint {sprint}"
    );
}

/// The height on the landing step of a first jump, with a second press before that step.
fn height_on_landing(steps_before_landing: usize) -> f32 {
    const LANDING_STEP: usize = 47;
    let mut app = start();
    let mut height = 0.0;
    for number in 1..=LANDING_STEP {
        let pressed = number == 1 || number == LANDING_STEP - steps_before_landing;
        let input = ReplayInput {
            actions: [("jump".to_owned(), pressed)].into(),
            ..Default::default()
        };
        height = step(&mut app, &input)[1];
    }
    height
}

#[test]
fn a_press_just_before_the_landing_jumps_on_the_landing() {
    assert!(height_on_landing(5) > FLOOR_HEIGHT);
    assert_eq!(height_on_landing(9), FLOOR_HEIGHT, "the old press expires");
}
