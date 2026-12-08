//! Tests the sums of the mouse movement. A frame gets the movement that came since the last
//! frame, and a fixed step gets the movement that no fixed step read yet, so that no movement
//! is lost and no movement counts twice.

use phi_core::{App, PauseReason, Stage, Time, Vec2, World};
use phi_input::{GamepadBackend, InputDevice, InputPhase, InputPlugin, InputState};

const FIXED_DT: f32 = 1.0 / 60.0;

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Runs one frame that starts while the game runs, with `steps` fixed steps, and gives the
/// movement of each step.
fn frame(input: &mut InputState, steps: usize) -> Vec<Vec2> {
    input.evaluate_frame();
    let moves = (0..steps)
        .map(|_| {
            input.begin_fixed_step();
            input.step_mouse_delta()
        })
        .collect();
    input.end_frame();
    moves
}

#[test]
fn the_frame_movement_is_the_sum_of_the_movement_since_the_last_frame() {
    let mut input = InputState::default();
    assert_eq!(input.mouse_delta(), Vec2::ZERO, "no movement came yet");
    input.add_mouse_motion(v(3.0, -1.0));
    input.add_mouse_motion(v(2.0, 4.0));
    input.evaluate_frame();
    assert_eq!(input.mouse_delta(), v(5.0, 3.0));
    input.end_frame();

    input.evaluate_frame();
    assert_eq!(
        input.mouse_delta(),
        Vec2::ZERO,
        "the next frame had no movement"
    );
}

#[test]
fn a_frame_with_one_step_gives_its_movement_to_that_step() {
    let mut input = InputState::default();
    input.add_mouse_motion(v(5.0, 0.0));
    assert_eq!(frame(&mut input, 1), [v(5.0, 0.0)]);
    assert_eq!(frame(&mut input, 1), [Vec2::ZERO]);
}

#[test]
fn a_frame_with_two_steps_gives_its_movement_only_to_the_first_step() {
    let mut input = InputState::default();
    input.add_mouse_motion(v(3.0, 0.0));
    input.add_mouse_motion(v(2.0, 0.0));
    assert_eq!(frame(&mut input, 2), [v(5.0, 0.0), Vec2::ZERO]);
}

#[test]
fn the_snapshot_gives_both_mouse_sums_in_each_phase() {
    let mut input = InputState::default();
    input.add_mouse_motion(v(5.0, -3.0));
    input.evaluate_frame();
    input.begin_fixed_step();
    let first = serde_json::to_value(input.snapshot(InputPhase::FixedStep)).unwrap();
    assert_eq!(first["mouse_delta"], serde_json::json!([5.0, -3.0]));
    assert_eq!(first["step_mouse_delta"], serde_json::json!([5.0, -3.0]));

    input.begin_fixed_step();
    let second = serde_json::to_value(input.snapshot(InputPhase::FixedStep)).unwrap();
    assert_eq!(second["mouse_delta"], serde_json::json!([5.0, -3.0]));
    assert_eq!(second["step_mouse_delta"], serde_json::json!([0.0, 0.0]));
    let frame = serde_json::to_value(input.snapshot(InputPhase::Frame)).unwrap();
    assert_eq!(frame["mouse_delta"], serde_json::json!([5.0, -3.0]));
    assert_eq!(frame["step_mouse_delta"], serde_json::json!([0.0, 0.0]));
}

#[test]
fn a_frame_with_no_step_keeps_its_movement_for_the_next_step() {
    let mut input = InputState::default();
    input.add_mouse_motion(v(4.0, 0.0));
    assert_eq!(frame(&mut input, 0), []);
    assert_eq!(
        input.mouse_delta(),
        v(4.0, 0.0),
        "the frame shows its movement"
    );
    input.add_mouse_motion(v(1.0, 2.0));
    assert_eq!(frame(&mut input, 2), [v(5.0, 2.0), Vec2::ZERO]);
}

#[test]
fn the_sum_of_the_step_movement_is_the_sum_of_the_frame_movement() {
    let mut input = InputState::default();
    let steps_of_each_frame = [1, 0, 2, 0, 0, 3, 1, 0, 1];
    let mut frame_sum = Vec2::ZERO;
    let mut step_sum = Vec2::ZERO;
    for (index, &steps) in steps_of_each_frame.iter().enumerate() {
        let n = index as f32;
        input.add_mouse_motion(v(n, 1.0));
        input.add_synthetic_mouse_motion(v(-1.0, n * 2.0));
        let moves = frame(&mut input, steps);
        frame_sum += input.mouse_delta();
        step_sum += moves.into_iter().sum::<Vec2>();
    }
    // The movements are whole numbers, so f32 adds them exactly in each order. Fractional
    // movements can give sums that differ by a few ULP.
    assert_eq!(step_sum, frame_sum);
}

#[test]
fn a_frame_that_starts_paused_has_no_movement() {
    let mut input = InputState::default();
    input.add_mouse_motion(v(7.0, 7.0));
    input.evaluate_paused_frame();
    assert_eq!(input.mouse_delta(), Vec2::ZERO);
    input.end_frame();

    input.add_mouse_motion(v(1.0, 0.0));
    assert_eq!(frame(&mut input, 1), [v(1.0, 0.0)]);
}

#[test]
fn a_lost_focus_drops_the_device_movement() {
    let mut input = InputState::default();
    input.set_focused(false);
    input.add_mouse_motion(v(9.0, 9.0));
    assert_eq!(frame(&mut input, 1), [Vec2::ZERO]);
    assert_eq!(input.mouse_delta(), Vec2::ZERO);

    input.set_focused(true);
    input.add_mouse_motion(v(1.0, 1.0));
    assert_eq!(frame(&mut input, 1), [v(1.0, 1.0)]);
}

#[test]
fn a_lost_focus_keeps_the_synthetic_movement() {
    let mut input = InputState::default();
    input.set_focused(false);
    input.add_synthetic_mouse_motion(v(120.0, 0.0));
    assert_eq!(frame(&mut input, 1), [v(120.0, 0.0)]);
    assert_eq!(input.mouse_delta(), v(120.0, 0.0));
}

#[test]
fn a_modal_layer_hides_all_the_movement() {
    let mut input = InputState::default();
    input.add_mouse_motion(v(1.0, 0.0));
    frame(&mut input, 1);
    input.add_mouse_motion(v(2.0, 0.0));
    frame(&mut input, 0);

    input.add_mouse_motion(v(4.0, 0.0));
    input.evaluate_frame();
    input.hold_back_actions(&[]);
    assert_eq!(input.mouse_delta(), Vec2::ZERO);
    assert_eq!(input.step_mouse_delta(), Vec2::ZERO);
    input.begin_fixed_step();
    assert_eq!(
        input.step_mouse_delta(),
        Vec2::ZERO,
        "the movement of the frame with no step is also hidden"
    );
    input.end_frame();

    input.add_mouse_motion(v(8.0, 0.0));
    assert_eq!(frame(&mut input, 1), [v(8.0, 0.0)], "the layer closed");
}

#[test]
fn movement_makes_the_mouse_the_last_device() {
    let mut input = InputState::default();
    input.add_mouse_motion(Vec2::ZERO);
    assert_eq!(
        input.snapshot(InputPhase::Frame).last_device,
        InputDevice::Keyboard
    );
    input.add_mouse_motion(v(0.0, 1.0));
    assert_eq!(
        input.snapshot(InputPhase::Frame).last_device,
        InputDevice::Mouse
    );

    let mut input = InputState::default();
    input.add_synthetic_mouse_motion(v(1.0, 0.0));
    assert_eq!(
        input.snapshot(InputPhase::Frame).last_device,
        InputDevice::Mouse
    );

    let mut input = InputState::default();
    input.set_focused(false);
    input.add_mouse_motion(v(1.0, 0.0));
    assert_eq!(
        input.snapshot(InputPhase::Frame).last_device,
        InputDevice::Keyboard,
        "dropped movement is no input"
    );
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugin(InputPlugin::default());
    app.world.remove_resource::<GamepadBackend>();
    app
}

fn input(app: &mut App) -> &mut InputState {
    app.world
        .get_resource_mut::<InputState>()
        .expect("the InputPlugin adds the InputState")
}

fn set_paused(world: &mut World, paused: bool) {
    world.resource_or_default::<Time>().paused = paused.then_some(PauseReason::Game);
}

#[test]
fn each_fixed_step_of_the_app_takes_the_movement_that_waits() {
    let mut app = app();
    input(&mut app).add_mouse_motion(v(2.0, 0.0));
    app.tick(FIXED_DT / 2.0);
    assert_eq!(input(&mut app).step(), 0, "a short frame has no fixed step");
    input(&mut app).add_mouse_motion(v(3.0, 0.0));
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step_mouse_delta(), v(5.0, 0.0));
}

#[test]
fn the_movement_of_a_frame_that_resumes_the_game_reaches_no_step() {
    let mut app = app();
    app.add_system(Stage::Update, |world: &mut World| set_paused(world, false));
    app.tick(FIXED_DT);
    set_paused(&mut app.world, true);
    input(&mut app).add_mouse_motion(v(6.0, 0.0));
    app.tick(FIXED_DT);
    app.tick(FIXED_DT);
    let input = input(&mut app);
    assert_eq!(input.step(), 2);
    assert_eq!(input.step_mouse_delta(), Vec2::ZERO);
}

#[test]
fn the_movement_of_a_frame_that_pauses_before_its_step_waits_for_the_first_step_after_it() {
    let mut app = app();
    app.add_system(Stage::PreUpdate, |world: &mut World| {
        if world.resource_or_default::<Time>().frame == 1 {
            set_paused(world, true);
        }
    });
    input(&mut app).add_mouse_motion(v(6.0, 0.0));
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step(), 0, "the pause stops the step");
    input(&mut app).add_mouse_motion(v(1.0, 0.0));
    app.tick(FIXED_DT);

    set_paused(&mut app.world, false);
    input(&mut app).add_mouse_motion(v(2.0, 0.0));
    // The time that the pause kept and this half step make one fixed step.
    app.tick(FIXED_DT / 2.0);
    let input = input(&mut app);
    assert_eq!(input.step(), 1);
    assert_eq!(
        input.step_mouse_delta(),
        v(8.0, 0.0),
        "the frame that started running and the frame after the pause"
    );
}

#[test]
fn a_frame_that_starts_paused_and_resumes_before_its_step_gives_the_step_only_the_movement_before_the_pause(
) {
    let mut app = app();
    // Pauses in the first frame after its input, and resumes in the second frame, as the
    // pause action does in `PreUpdate`.
    app.add_system(Stage::PreUpdate, |world: &mut World| {
        match world.resource_or_default::<Time>().frame {
            1 => set_paused(world, true),
            2 => set_paused(world, false),
            _ => {}
        }
    });
    input(&mut app).add_mouse_motion(v(6.0, 0.0));
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step(), 0, "the pause stops the step");

    input(&mut app).add_mouse_motion(v(1.0, 0.0));
    app.tick(FIXED_DT);
    let input = input(&mut app);
    assert_eq!(
        input.step(),
        1,
        "the time that the pause kept runs a step in the frame that resumes the game"
    );
    assert_eq!(input.step_mouse_delta(), v(6.0, 0.0));
    assert_eq!(input.mouse_delta(), Vec2::ZERO);
}
