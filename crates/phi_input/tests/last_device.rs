//! Tests that the input snapshot gives the device of the last input of the player.

use std::collections::{HashMap, HashSet};

use phi_core::Vec2;
use phi_input::{
    GamepadAxis, GamepadButton, InputDevice, InputPhase, InputState, KeyCode, MouseButton,
};

fn last_device(input: &InputState) -> InputDevice {
    input.snapshot(InputPhase::Frame).last_device
}

fn pad(
    buttons: &[GamepadButton],
    axes: &[(GamepadAxis, f32)],
) -> (HashSet<GamepadButton>, HashMap<GamepadAxis, f32>) {
    (
        buttons.iter().copied().collect(),
        axes.iter().copied().collect(),
    )
}

#[test]
fn the_last_device_is_the_keyboard_before_any_input() {
    assert_eq!(last_device(&InputState::default()), InputDevice::Keyboard);
}

#[test]
fn the_last_device_is_the_device_of_the_last_press_or_move() {
    let mut input = InputState::default();

    let (buttons, axes) = pad(&[GamepadButton::South], &[]);
    input.set_gamepad_state(buttons, axes);
    assert_eq!(last_device(&input), InputDevice::Gamepad);

    input.set_key(KeyCode::A, true);
    assert_eq!(last_device(&input), InputDevice::Keyboard);

    input.set_mouse_ndc(Vec2::new(0.5, 0.5));
    assert_eq!(last_device(&input), InputDevice::Mouse);

    let (buttons, axes) = pad(&[GamepadButton::South], &[(GamepadAxis::LeftStickX, 0.9)]);
    input.set_gamepad_state(buttons, axes);
    assert_eq!(last_device(&input), InputDevice::Gamepad);

    input.set_mouse_button(MouseButton::Left, true);
    assert_eq!(last_device(&input), InputDevice::Mouse);
}

#[test]
fn a_held_button_a_resting_stick_or_a_release_does_not_change_the_last_device() {
    let mut input = InputState::default();
    let (buttons, axes) = pad(&[GamepadButton::South], &[]);
    input.set_gamepad_state(buttons, axes);
    input.set_key(KeyCode::A, true);

    // The gamepad backend gives the full pad state on each frame.
    let (buttons, axes) = pad(&[GamepadButton::South], &[(GamepadAxis::LeftStickX, 0.1)]);
    input.set_gamepad_state(buttons, axes);
    input.set_mouse_ndc(Vec2::ZERO);
    input.set_mouse_button(MouseButton::Left, false);
    assert_eq!(last_device(&input), InputDevice::Keyboard);

    input.set_mouse_ndc(Vec2::new(0.2, 0.0));
    input.set_key(KeyCode::A, false);
    assert_eq!(last_device(&input), InputDevice::Mouse);
}

#[test]
fn a_gamepad_button_held_during_a_focus_change_does_not_change_the_last_device() {
    let mut input = InputState::default();
    input.set_key(KeyCode::A, true);
    input.set_focused(false);
    input.set_focused(true);

    for _ in 0..2 {
        let (buttons, axes) = pad(&[GamepadButton::South], &[]);
        input.set_gamepad_state(buttons, axes);
        assert_eq!(last_device(&input), InputDevice::Keyboard);
    }
}

#[test]
fn a_new_place_of_a_mouse_that_did_not_move_does_not_change_the_last_device() {
    let mut input = InputState::default();
    input.set_key(KeyCode::A, true);

    input.place_mouse_ndc(Vec2::new(0.5, 0.5));
    assert_eq!(last_device(&input), InputDevice::Keyboard);
    assert_eq!(input.mouse_ndc(), Vec2::new(0.5, 0.5));
}
