//! Tests a press and a release that both come before one frame update, as a quick tap on a
//! slow frame does.

use std::collections::{HashMap, HashSet};

use phi_input::{GamepadButton, InputBinding, InputMap, InputState, KeyCode, MouseButton};

fn input_with(binding: InputBinding) -> InputState {
    let mut map = InputMap::default();
    map.bind_action("accept", vec![binding]);
    InputState::with_map(map)
}

fn set_pad(input: &mut InputState, buttons: &[GamepadButton]) {
    let buttons: HashSet<GamepadButton> = buttons.iter().copied().collect();
    input.set_gamepad_state(buttons, HashMap::new());
}

/// Gives (pressed, just pressed, just released) of the action in the next frame.
fn next_frame(input: &mut InputState) -> (bool, bool, bool) {
    input.evaluate_frame();
    let edges = (
        input.is_action_pressed("accept"),
        input.is_action_just_pressed("accept"),
        input.is_action_just_released("accept"),
    );
    input.end_frame();
    edges
}

/// Taps inside one frame, and checks one press frame, then one release frame.
fn assert_tap_is_kept(mut input: InputState, tap: impl Fn(&mut InputState)) {
    tap(&mut input);
    assert_eq!(
        next_frame(&mut input),
        (true, true, false),
        "the frame of the tap shows the press"
    );
    assert_eq!(
        next_frame(&mut input),
        (false, false, true),
        "the next frame shows the release"
    );
    assert_eq!(next_frame(&mut input), (false, false, false));
}

#[test]
fn a_key_tap_inside_one_frame_gives_a_press_frame_then_a_release_frame() {
    assert_tap_is_kept(input_with(InputBinding::Key(KeyCode::Enter)), |input| {
        input.set_key(KeyCode::Enter, true);
        input.set_key(KeyCode::Enter, false);
    });
}

#[test]
fn a_mouse_click_inside_one_frame_gives_a_press_frame_then_a_release_frame() {
    let input = input_with(InputBinding::Mouse(MouseButton::Left));
    assert_tap_is_kept(input, |input| {
        input.set_mouse_button(MouseButton::Left, true);
        input.set_mouse_button(MouseButton::Left, false);
    });
}

#[test]
fn a_gamepad_tap_inside_one_frame_gives_a_press_frame_then_a_release_frame() {
    let input = input_with(InputBinding::Gamepad(GamepadButton::South));
    assert_tap_is_kept(input, |input| {
        set_pad(input, &[GamepadButton::South]);
        set_pad(input, &[]);
    });
}

#[test]
fn a_synthetic_tap_inside_one_frame_gives_a_press_frame_then_a_release_frame() {
    let input = input_with(InputBinding::Key(KeyCode::Enter));
    assert_tap_is_kept(input, |input| {
        input.set_synthetic_action("accept", true);
        input.set_synthetic_action("accept", false);
    });
}

#[test]
fn clearing_the_synthetic_input_drops_a_waiting_release() {
    let mut input = input_with(InputBinding::Key(KeyCode::Enter));
    input.set_synthetic_action("accept", true);
    input.set_synthetic_action("accept", false);
    input.clear_synthetic();
    input.set_synthetic_action("accept", true);

    assert_eq!(next_frame(&mut input), (true, true, false));
    assert_eq!(
        next_frame(&mut input),
        (true, false, false),
        "the release of the cleared tap does not show"
    );
}

#[test]
fn the_raw_key_and_mouse_queries_also_keep_a_tap() {
    let mut input = InputState::default();
    input.set_key(KeyCode::Space, true);
    input.set_key(KeyCode::Space, false);
    input.set_mouse_button(MouseButton::Right, true);
    input.set_mouse_button(MouseButton::Right, false);
    input.evaluate_frame();
    assert!(input.is_key_just_pressed(KeyCode::Space));
    assert!(input.is_mouse_just_pressed(MouseButton::Right));
    input.end_frame();

    input.evaluate_frame();
    assert!(input.is_key_just_released(KeyCode::Space));
    assert!(input.is_mouse_just_released(MouseButton::Right));
}

#[test]
fn a_held_key_released_and_pressed_inside_one_frame_gives_a_release_then_a_press() {
    let mut input = input_with(InputBinding::Key(KeyCode::Enter));
    input.set_key(KeyCode::Enter, true);
    assert_eq!(next_frame(&mut input), (true, true, false));
    assert_eq!(next_frame(&mut input), (true, false, false), "a held key");

    input.set_key(KeyCode::Enter, false);
    input.set_key(KeyCode::Enter, true);
    assert_eq!(next_frame(&mut input), (false, false, true));
    assert_eq!(next_frame(&mut input), (true, true, false));
    assert_eq!(next_frame(&mut input), (true, false, false));
}

#[test]
fn a_second_tap_in_the_frame_after_a_tap_waits_for_its_own_frame() {
    let mut input = input_with(InputBinding::Key(KeyCode::Enter));
    input.set_key(KeyCode::Enter, true);
    input.set_key(KeyCode::Enter, false);
    assert_eq!(next_frame(&mut input), (true, true, false));

    input.set_key(KeyCode::Enter, true);
    input.set_key(KeyCode::Enter, false);
    assert_eq!(next_frame(&mut input), (false, false, true));
    assert_eq!(next_frame(&mut input), (true, true, false));
    assert_eq!(next_frame(&mut input), (false, false, true));
    assert_eq!(next_frame(&mut input), (false, false, false));
}

#[test]
fn many_taps_before_one_update_give_one_tap_and_do_not_act_later() {
    let mut input = input_with(InputBinding::Key(KeyCode::Enter));
    for _ in 0..8 {
        input.set_key(KeyCode::Enter, true);
        input.set_key(KeyCode::Enter, false);
    }
    assert_eq!(next_frame(&mut input), (true, true, false));
    assert_eq!(next_frame(&mut input), (false, false, true));
    for _ in 0..4 {
        assert_eq!(
            next_frame(&mut input),
            (false, false, false),
            "the taps of a long frame do not press a menu that opens later"
        );
    }
}

#[test]
fn a_lost_focus_drops_a_waiting_press() {
    let mut input = input_with(InputBinding::Key(KeyCode::Enter));
    input.set_key(KeyCode::Enter, true);
    input.set_key(KeyCode::Enter, false);
    assert_eq!(next_frame(&mut input), (true, true, false));

    // This press waits behind the release of the tap.
    input.set_key(KeyCode::Enter, true);
    input.set_focused(false);
    assert_eq!(next_frame(&mut input), (false, false, true));
    assert_eq!(
        next_frame(&mut input),
        (false, false, false),
        "a window without the focus presses nothing"
    );
}
