//! Tests that `InputPlugin` starts the input step in each fixed step of the app, and that a
//! frame that starts while the game is paused gives its input to no fixed step.

use phi_core::{App, PauseReason, Stage, Time, World};
use phi_input::{GamepadBackend, InputBinding, InputMap, InputPlugin, InputState, KeyCode};

const FIXED_DT: f32 = 1.0 / 60.0;

fn app() -> App {
    let mut map = InputMap::default();
    map.bind_action("jump", vec![InputBinding::Key(KeyCode::Space)]);
    let mut app = App::new();
    app.add_plugin(InputPlugin::with_map(map));
    app.world.remove_resource::<GamepadBackend>();
    app
}

fn input(app: &mut App) -> &mut InputState {
    app.world
        .get_resource_mut::<InputState>()
        .expect("the InputPlugin adds the InputState")
}

fn set_paused(app: &mut App, paused: bool) {
    app.world.resource_or_default::<Time>().paused = paused.then_some(PauseReason::Game);
}

fn escape_just_pressed(world: &World) -> bool {
    world
        .get_resource::<InputState>()
        .is_some_and(|input| input.is_key_just_pressed(KeyCode::Escape))
}

/// Resumes the game on a press of Escape, as a pause menu does.
fn resume_on_escape(world: &mut World) {
    if escape_just_pressed(world) {
        world.resource_or_default::<Time>().paused = None;
    }
}

/// Pauses the game on a press of Escape, as a pause action does.
fn pause_on_escape(world: &mut World) {
    if escape_just_pressed(world) {
        world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
    }
}

fn escape_pressed_step(app: &mut App) -> Option<u64> {
    input(app).step_key(KeyCode::Escape).pressed_step
}

/// Pauses the game, taps Escape in a paused frame, and gives the step of the Escape press
/// after the game resumes.
fn tap_escape_to_resume_in(stage: Stage) -> Option<u64> {
    let mut app = app();
    app.add_system(stage, resume_on_escape);
    app.tick(FIXED_DT);
    set_paused(&mut app, true);
    app.tick(FIXED_DT);
    input(&mut app).set_key(KeyCode::Escape, true);
    input(&mut app).set_key(KeyCode::Escape, false);
    app.tick(FIXED_DT);
    assert!(
        app.world.get_resource::<Time>().unwrap().paused.is_none(),
        "the tap resumes the game"
    );
    app.tick(FIXED_DT);
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step(), 3);
    escape_pressed_step(&mut app)
}

#[test]
fn the_press_that_resumes_the_game_in_pre_update_does_not_reach_the_steps() {
    assert_eq!(tap_escape_to_resume_in(Stage::PreUpdate), None);
}

#[test]
fn the_press_that_resumes_the_game_in_update_does_not_reach_the_steps() {
    assert_eq!(tap_escape_to_resume_in(Stage::Update), None);
}

/// Presses Escape in a frame that pauses the game in `stage`, releases it during the pause,
/// resumes the game, and gives the step of the Escape press. Step 1 runs before the pause.
fn press_escape_to_pause_in(stage: Stage, frame: f32) -> Option<u64> {
    let mut app = app();
    app.add_system(stage, pause_on_escape);
    app.tick(FIXED_DT);
    input(&mut app).set_key(KeyCode::Escape, true);
    app.tick(frame);
    assert_eq!(input(&mut app).step(), 1, "the pause stops the steps");
    input(&mut app).set_key(KeyCode::Escape, false);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT);
    set_paused(&mut app, false);
    app.tick(FIXED_DT);
    escape_pressed_step(&mut app)
}

#[test]
fn the_press_of_a_frame_that_pauses_the_game_in_pre_update_reaches_the_first_step_after_it() {
    assert_eq!(
        press_escape_to_pause_in(Stage::PreUpdate, FIXED_DT),
        Some(2)
    );
}

#[test]
fn the_press_of_a_frame_that_pauses_the_game_in_update_reaches_the_first_step_after_it() {
    assert_eq!(
        press_escape_to_pause_in(Stage::Update, FIXED_DT / 2.0),
        Some(2)
    );
}

#[test]
fn a_fixed_step_in_a_frame_that_starts_paused_gets_no_input_of_that_frame() {
    let mut app = app();
    app.add_system(Stage::FixedUpdate, |world: &mut World| {
        let first_step = world
            .get_resource::<InputState>()
            .is_some_and(|input| input.step() == 1);
        if first_step {
            world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
        }
    });
    app.add_system(Stage::PreUpdate, resume_on_escape);
    app.tick(FIXED_DT * 2.0);
    assert_eq!(input(&mut app).step(), 1, "the pause stops the second step");

    input(&mut app).set_key(KeyCode::Escape, true);
    app.tick(FIXED_DT);
    assert_eq!(
        input(&mut app).step(),
        2,
        "the time that the pause kept runs a step in the frame that resumes the game"
    );
    assert_eq!(escape_pressed_step(&mut app), None);

    app.tick(FIXED_DT);
    assert_eq!(
        escape_pressed_step(&mut app),
        Some(3),
        "the first frame that starts running gives the level of the held key"
    );
}

#[test]
fn each_fixed_step_of_the_app_is_one_input_step() {
    let mut app = app();
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step(), 1);
    app.tick(FIXED_DT * 2.0);
    assert_eq!(input(&mut app).step(), 3);
    app.tick(FIXED_DT / 4.0);
    assert_eq!(input(&mut app).step(), 3, "a short frame has no fixed step");
}

#[test]
fn a_press_in_a_frame_with_no_fixed_step_reaches_the_next_step() {
    let mut app = app();
    input(&mut app).set_key(KeyCode::Space, true);
    app.tick(FIXED_DT / 2.0);
    input(&mut app).set_key(KeyCode::Space, false);
    app.tick(FIXED_DT);
    let jump = input(&mut app).step_action("jump");
    assert!(
        jump.pressed,
        "the step shows the press of the frame before it"
    );
    assert_eq!(jump.pressed_step, Some(1));
}

#[test]
fn a_paused_frame_runs_no_input_step_and_gives_its_input_to_no_step() {
    let mut app = app();
    app.tick(FIXED_DT);
    set_paused(&mut app, true);
    input(&mut app).set_key(KeyCode::Space, true);
    input(&mut app).set_key(KeyCode::Space, false);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step(), 1);

    set_paused(&mut app, false);
    app.tick(FIXED_DT);
    let input = input(&mut app);
    assert_eq!(input.step(), 2);
    assert_eq!(
        input.step_action("jump").pressed_step,
        None,
        "a tap during the pause does not reach the steps"
    );
}
