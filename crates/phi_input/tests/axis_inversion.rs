use std::collections::{HashMap, HashSet};

use phi_input::{GamepadAxis, InputMap, InputPhase, InputState, KeyCode};
use serde_json::json;

fn input(invert: Option<bool>) -> InputState {
    let mut axis = json!({
        "positive": [{"device": "key", "code": "S"}],
        "negative": [{"device": "key", "code": "W"}],
        "gamepad_axis": "LeftStickY"
    });
    if let Some(invert) = invert {
        axis["invert_gamepad_axis"] = json!(invert);
    }
    let map: InputMap = serde_json::from_value(json!({
        "axes": {"move_z": axis},
        "actions": {"stick_up": [{"device": "gamepad_stick", "code": "LeftStickUp"}]}
    }))
    .unwrap();
    InputState::with_map(map)
}

fn tilt(input: &mut InputState, value: f32) {
    input.set_gamepad_state(
        HashSet::new(),
        HashMap::from([(GamepadAxis::LeftStickY, value)]),
    );
    input.evaluate_frame();
    input.begin_fixed_step();
}

#[test]
fn invert_changes_only_the_mapped_analog_axis() {
    let mut input = input(Some(true));
    for (raw, expected) in [(1.0, -1.0), (0.5, -0.5), (-0.75, 0.75), (0.1, 0.0)] {
        tilt(&mut input, raw);
        assert_eq!(input.gamepad_axis(GamepadAxis::LeftStickY), raw);
        assert_eq!(input.axis("move_z"), expected);
        assert_eq!(
            input.snapshot(InputPhase::FixedStep).axes["move_z"],
            expected
        );
        input.end_frame();
    }
    tilt(&mut input, 1.0);
    assert!(input.is_action_pressed("stick_up"));
}

#[test]
fn invert_keeps_digital_and_synthetic_axis_values() {
    let mut input = input(Some(true));
    input.set_key(KeyCode::W, true);
    input.evaluate_frame();
    assert_eq!(input.axis("move_z"), -1.0);
    input.set_key(KeyCode::W, false);
    input.set_key(KeyCode::S, true);
    input.end_frame();
    input.evaluate_frame();
    assert_eq!(input.axis("move_z"), 1.0);
    input.set_synthetic_axis("move_z", 0.6);
    tilt(&mut input, 1.0);
    assert_eq!(input.axis("move_z"), 0.6);
}

#[test]
fn a_legacy_axis_keeps_the_stick_direction() {
    for invert in [None, Some(false)] {
        let mut input = input(invert);
        tilt(&mut input, 0.75);
        assert_eq!(input.axis("move_z"), 0.75);
    }
}
