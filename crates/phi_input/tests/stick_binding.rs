//! Tests that an action can use a direction of a gamepad stick, as a menu does.

use std::collections::{HashMap, HashSet};

use phi_input::{GamepadAxis, InputBinding, InputMap, InputState, StickDirection};

fn down_with(binding: InputBinding, axis: GamepadAxis, value: f32) -> bool {
    let mut map = InputMap::default();
    map.bind_action("move", vec![binding]);
    let mut input = InputState::with_map(map);
    input.set_gamepad_state(HashSet::new(), HashMap::from([(axis, value)]));
    input.evaluate_frame();
    input.is_action_pressed("move")
}

#[test]
fn a_stick_direction_is_pressed_when_the_stick_is_more_than_half_way_in_that_direction() {
    let down = InputBinding::GamepadStick(StickDirection::LeftStickDown);
    let up = InputBinding::GamepadStick(StickDirection::LeftStickUp);
    let right = InputBinding::GamepadStick(StickDirection::LeftStickRight);

    // gilrs gives a positive Y value when the player pushes the stick up.
    assert!(down_with(down.clone(), GamepadAxis::LeftStickY, -0.8));
    assert!(!down_with(down.clone(), GamepadAxis::LeftStickY, -0.3));
    assert!(!down_with(down, GamepadAxis::LeftStickY, 0.8));
    assert!(down_with(up, GamepadAxis::LeftStickY, 0.8));
    assert!(down_with(right.clone(), GamepadAxis::LeftStickX, 0.6));
    assert!(!down_with(right, GamepadAxis::LeftStickY, 0.6));
}

#[test]
fn phi_toml_gives_a_stick_direction_as_a_gamepad_stick_device() {
    let binding: InputBinding =
        serde_json::from_str(r#"{ "device": "gamepad_stick", "code": "RightStickLeft" }"#)
            .expect("a stick direction is a valid binding");
    assert_eq!(
        binding,
        InputBinding::GamepadStick(StickDirection::RightStickLeft)
    );
}

#[test]
fn a_diagonal_stick_presses_only_the_direction_of_its_larger_axis() {
    let mut map = InputMap::default();
    map.bind_action(
        "down",
        vec![InputBinding::GamepadStick(StickDirection::LeftStickDown)],
    );
    map.bind_action(
        "right",
        vec![InputBinding::GamepadStick(StickDirection::LeftStickRight)],
    );
    let mut input = InputState::with_map(map);
    input.set_gamepad_state(
        HashSet::new(),
        HashMap::from([
            (GamepadAxis::LeftStickX, 0.6),
            (GamepadAxis::LeftStickY, -0.8),
        ]),
    );
    input.evaluate_frame();

    assert!(input.is_action_pressed("down"));
    assert!(
        !input.is_action_pressed("right"),
        "a move goes one way only"
    );
}
