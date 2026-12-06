//! Tests the button states of the fixed steps. Each press and release of a frame reaches the
//! fixed steps once, also when a frame has zero or two fixed steps, and a pause stops the steps.

use phi_input::{ButtonRecord, InputBinding, InputMap, InputState, KeyCode};

fn input() -> InputState {
    let mut map = InputMap::default();
    map.bind_action("jump", vec![InputBinding::Key(KeyCode::Space)]);
    map.bind_action("light", vec![InputBinding::Key(KeyCode::Enter)]);
    map.bind_action("ui_accept", vec![InputBinding::Key(KeyCode::Enter)]);
    InputState::with_map(map)
}

/// Runs one frame that the game runs, with `steps` fixed steps, and gives the record of the
/// jump action in each step.
fn frame(input: &mut InputState, steps: usize) -> Vec<ButtonRecord> {
    input.evaluate_frame();
    let records = (0..steps)
        .map(|_| {
            input.begin_fixed_step();
            input.step_action("jump")
        })
        .collect();
    input.end_frame();
    records
}

/// Runs one frame that starts while the game is paused, so it has no fixed step.
fn paused_frame(input: &mut InputState) {
    input.evaluate_paused_frame();
    input.end_frame();
}

fn up() -> ButtonRecord {
    ButtonRecord::default()
}

fn pressed_at(step: u64) -> ButtonRecord {
    ButtonRecord {
        down: true,
        pressed: true,
        pressed_step: Some(step),
        ..ButtonRecord::default()
    }
}

fn held_since(step: u64) -> ButtonRecord {
    ButtonRecord {
        pressed: false,
        ..pressed_at(step)
    }
}

fn released_at(pressed: u64, released: u64) -> ButtonRecord {
    ButtonRecord {
        down: false,
        pressed: false,
        released: true,
        pressed_step: Some(pressed),
        released_step: Some(released),
    }
}

fn up_since(pressed: u64, released: u64) -> ButtonRecord {
    ButtonRecord {
        released: false,
        ..released_at(pressed, released)
    }
}

#[test]
fn the_steps_count_from_one() {
    let mut input = input();
    assert_eq!(input.step(), 0, "no fixed step ran yet");
    frame(&mut input, 2);
    frame(&mut input, 0);
    frame(&mut input, 1);
    assert_eq!(input.step(), 3);
}

#[test]
fn a_press_in_a_frame_with_one_step_shows_in_that_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    assert_eq!(frame(&mut input, 1), [pressed_at(1)]);
    assert_eq!(frame(&mut input, 1), [held_since(1)]);
}

#[test]
fn a_press_in_a_frame_with_two_steps_shows_only_in_the_first_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    assert_eq!(frame(&mut input, 2), [pressed_at(1), held_since(1)]);
}

#[test]
fn a_press_in_a_frame_with_no_step_shows_once_in_the_next_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    assert_eq!(frame(&mut input, 0), []);
    assert_eq!(frame(&mut input, 0), []);
    assert_eq!(frame(&mut input, 2), [pressed_at(1), held_since(1)]);
    assert_eq!(frame(&mut input, 1), [held_since(1)]);
}

#[test]
fn a_tap_between_two_steps_gives_a_press_step_then_a_release_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    assert_eq!(frame(&mut input, 0), [], "the press frame has no step");
    input.set_key(KeyCode::Space, false);
    assert_eq!(frame(&mut input, 1), [pressed_at(1)], "the release frame");
    assert_eq!(frame(&mut input, 1), [released_at(1, 2)]);
    assert_eq!(frame(&mut input, 1), [up_since(1, 2)]);
}

#[test]
fn a_tap_inside_one_frame_gives_a_press_step_then_a_release_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.set_key(KeyCode::Space, false);
    assert_eq!(frame(&mut input, 1), [pressed_at(1)]);
    assert_eq!(frame(&mut input, 1), [released_at(1, 2)]);
}

#[test]
fn the_taps_of_many_frames_with_no_step_give_one_tap() {
    let mut input = input();
    for _ in 0..3 {
        input.set_key(KeyCode::Space, true);
        frame(&mut input, 0);
        input.set_key(KeyCode::Space, false);
        frame(&mut input, 0);
    }
    assert_eq!(
        frame(&mut input, 3),
        [pressed_at(1), released_at(1, 2), up_since(1, 2)],
        "at most one tap waits"
    );
    assert_eq!(frame(&mut input, 1), [up_since(1, 2)]);
}

#[test]
fn the_steps_record_the_step_of_the_last_press_and_the_last_release() {
    let mut input = input();
    frame(&mut input, 2);
    input.set_key(KeyCode::Space, true);
    assert_eq!(frame(&mut input, 1), [pressed_at(3)]);
    frame(&mut input, 2);
    input.set_key(KeyCode::Space, false);
    assert_eq!(frame(&mut input, 1), [released_at(3, 6)]);
    frame(&mut input, 1);
    input.set_key(KeyCode::Space, true);
    assert_eq!(
        frame(&mut input, 1),
        [ButtonRecord {
            released_step: Some(6),
            ..pressed_at(8)
        }]
    );
}

#[test]
fn the_steps_since_the_press_count_the_fixed_steps_of_the_hold() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    frame(&mut input, 1);
    frame(&mut input, 2);
    frame(&mut input, 0);
    frame(&mut input, 1);
    let jump = input.step_action("jump");
    assert_eq!(jump.pressed_step.map(|step| input.step() - step), Some(3));
}

#[test]
fn a_pause_stops_the_step_count_and_keeps_the_records() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    frame(&mut input, 1);
    input.set_key(KeyCode::Space, false);
    for _ in 0..3 {
        paused_frame(&mut input);
    }
    assert_eq!(input.step(), 1);
    assert_eq!(input.step_action("jump"), pressed_at(1));
}

#[test]
fn a_tap_during_a_pause_does_not_reach_the_steps() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    paused_frame(&mut input);
    input.set_key(KeyCode::Space, false);
    paused_frame(&mut input);
    assert_eq!(frame(&mut input, 1), [up()]);
}

#[test]
fn the_first_step_after_a_pause_gets_the_level_of_its_frame() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    paused_frame(&mut input);
    paused_frame(&mut input);
    assert_eq!(frame(&mut input, 1), [pressed_at(1)]);
}

#[test]
fn a_lost_focus_releases_the_button_in_the_next_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    frame(&mut input, 1);
    input.set_focused(false);
    assert_eq!(frame(&mut input, 1), [released_at(1, 2)]);
}

#[test]
fn an_action_that_a_menu_holds_back_does_not_reach_the_steps() {
    let mut input = input();
    input.set_key(KeyCode::Enter, true);
    input.evaluate_frame();
    input.hold_back_actions(&["ui_accept"]);
    input.begin_fixed_step();
    assert_eq!(input.step_action("light"), up());
    assert_eq!(input.step_action("ui_accept"), pressed_at(1));
}

#[test]
fn a_synthetic_action_reaches_the_steps() {
    let mut input = input();
    input.set_synthetic_action("dash", true);
    input.evaluate_frame();
    input.begin_fixed_step();
    assert_eq!(input.step_action("dash"), pressed_at(1));
}

#[test]
fn the_steps_record_the_keys() {
    let mut input = input();
    input.set_key(KeyCode::Digit1, true);
    input.evaluate_frame();
    input.begin_fixed_step();
    assert_eq!(input.step_key(KeyCode::Digit1), pressed_at(1));
    assert_eq!(input.step_key(KeyCode::Space), up());
}

#[test]
fn the_frame_queries_do_not_change() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.begin_fixed_step();
    input.begin_fixed_step();
    assert!(input.is_action_just_pressed("jump"));
    assert!(input.is_key_just_pressed(KeyCode::Space));
}
