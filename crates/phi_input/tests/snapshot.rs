//! Tests the two views of the input snapshot. The fixed step view gives the button facts of the
//! last fixed step, and the frame view gives the button facts of the frame with the press and
//! release steps of the fixed steps.

use phi_input::{ButtonRecord, InputBinding, InputMap, InputPhase, InputState, KeyCode};
use serde_json::json;

fn input() -> InputState {
    let mut map = InputMap::default();
    map.bind_action("jump", vec![InputBinding::Key(KeyCode::Space)]);
    map.bind_action("dash", vec![InputBinding::Key(KeyCode::Shift)]);
    InputState::with_map(map)
}

fn jump(input: &InputState, phase: InputPhase) -> Option<ButtonRecord> {
    input.snapshot(phase).actions.get("jump").copied()
}

fn space(input: &InputState, phase: InputPhase) -> Option<ButtonRecord> {
    input.snapshot(phase).keys.get(&KeyCode::Space).copied()
}

fn pressed_at(step: u64) -> ButtonRecord {
    ButtonRecord {
        down: true,
        pressed: true,
        pressed_step: Some(step),
        ..ButtonRecord::default()
    }
}

#[test]
fn the_fixed_step_view_shows_a_press_in_one_of_two_fixed_steps() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();

    input.begin_fixed_step();
    assert_eq!(input.snapshot(InputPhase::FixedStep).step, 1);
    assert_eq!(jump(&input, InputPhase::FixedStep), Some(pressed_at(1)));
    assert_eq!(space(&input, InputPhase::FixedStep), Some(pressed_at(1)));

    input.begin_fixed_step();
    let held = ButtonRecord {
        pressed: false,
        ..pressed_at(1)
    };
    assert_eq!(input.snapshot(InputPhase::FixedStep).step, 2);
    assert_eq!(jump(&input, InputPhase::FixedStep), Some(held));
    assert_eq!(space(&input, InputPhase::FixedStep), Some(held));
}

#[test]
fn the_frame_view_shows_the_frame_with_the_steps_of_the_fixed_steps() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.begin_fixed_step();
    input.begin_fixed_step();

    assert_eq!(input.snapshot(InputPhase::Frame).step, 2);
    assert_eq!(jump(&input, InputPhase::Frame), Some(pressed_at(1)));
    assert_eq!(space(&input, InputPhase::Frame), Some(pressed_at(1)));
}

#[test]
fn the_frame_view_shows_a_press_before_its_first_fixed_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();

    let frame_press = ButtonRecord {
        down: true,
        pressed: true,
        ..ButtonRecord::default()
    };
    assert_eq!(input.snapshot(InputPhase::Frame).step, 0);
    assert_eq!(jump(&input, InputPhase::Frame), Some(frame_press));
    assert_eq!(space(&input, InputPhase::Frame), Some(frame_press));
    assert_eq!(jump(&input, InputPhase::FixedStep), None);
    assert_eq!(space(&input, InputPhase::FixedStep), None);
}

#[test]
fn the_frame_view_shows_a_release_with_the_release_step() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.begin_fixed_step();
    input.end_frame();
    input.set_key(KeyCode::Space, false);
    input.evaluate_frame();
    input.begin_fixed_step();

    let released = ButtonRecord {
        released: true,
        pressed_step: Some(1),
        released_step: Some(2),
        ..ButtonRecord::default()
    };
    assert_eq!(jump(&input, InputPhase::Frame), Some(released));
    assert_eq!(jump(&input, InputPhase::FixedStep), Some(released));
}

#[test]
fn only_a_button_that_was_pressed_has_a_record() {
    let mut input = input();
    input.evaluate_frame();
    input.begin_fixed_step();

    for phase in [InputPhase::FixedStep, InputPhase::Frame] {
        let snapshot = input.snapshot(phase);
        assert!(
            snapshot.actions.is_empty(),
            "{phase:?}: {:?}",
            snapshot.actions
        );
        assert!(snapshot.keys.is_empty(), "{phase:?}: {:?}", snapshot.keys);
    }
}

#[test]
fn the_snapshot_gives_the_step_data_of_the_scripts() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.begin_fixed_step();

    let data = serde_json::to_value(input.snapshot(InputPhase::FixedStep)).unwrap();
    let record = json!({
        "down": true,
        "pressed": true,
        "released": false,
        "pressed_step": 1,
        "released_step": null,
    });
    assert_eq!(data["step"], json!(1));
    assert_eq!(data["actions"], json!({ "jump": record }));
    assert_eq!(data["keys"], json!({ "Space": record }));
}
