//! Tests the input that a menu holds back from the game, so that a press in the menu does
//! not also act in the game.

use phi_core::Vec2;
use phi_input::{AxisConfig, InputBinding, InputMap, InputPhase, InputState, KeyCode, MouseButton};

const MENU: &[&str] = &["ui_accept"];

fn input() -> InputState {
    let mut map = InputMap::default();
    map.bind_action("light", vec![InputBinding::Key(KeyCode::Space)]);
    map.bind_action("ui_accept", vec![InputBinding::Key(KeyCode::Space)]);
    map.bind_axis(
        "move_x",
        AxisConfig {
            positive: vec![InputBinding::Key(KeyCode::D)],
            ..AxisConfig::default()
        },
    );
    InputState::with_map(map)
}

#[test]
fn a_held_back_action_stays_hidden_until_the_player_releases_it() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.hold_back_actions(MENU);
    assert!(!input.is_action_pressed("light"));
    assert!(
        input.is_action_just_pressed("ui_accept"),
        "menu actions stay"
    );
    input.end_frame();

    // The menu closed, but the key is still down.
    input.evaluate_frame();
    assert!(!input.is_action_pressed("light"));
    assert!(input.is_action_pressed("ui_accept"));
    input.end_frame();

    input.set_key(KeyCode::Space, false);
    input.evaluate_frame();
    assert!(!input.is_action_just_released("light"));
    input.end_frame();

    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    assert!(input.is_action_just_pressed("light"));
}

#[test]
fn a_held_back_axis_reads_zero_until_the_player_releases_it() {
    let mut input = input();
    input.set_key(KeyCode::D, true);
    input.evaluate_frame();
    input.hold_back_actions(MENU);
    assert_eq!(input.axis("move_x"), 0.0);
    assert_eq!(
        input.snapshot(InputPhase::Frame).axes.get("move_x"),
        Some(&0.0)
    );
    input.end_frame();

    input.evaluate_frame();
    assert_eq!(input.axis("move_x"), 0.0);
    input.end_frame();

    input.set_key(KeyCode::D, false);
    input.evaluate_frame();
    input.end_frame();
    input.set_key(KeyCode::D, true);
    input.evaluate_frame();
    assert_eq!(input.axis("move_x"), 1.0);
}

#[test]
fn the_snapshot_does_not_show_a_held_back_action() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.hold_back_actions(MENU);

    let snapshot = input.snapshot(InputPhase::Frame);
    assert_eq!(snapshot.actions.get("light"), None);
}

#[test]
fn a_cursor_lock_hides_the_next_held_actions_and_mouse_movement() {
    let mut input = input();
    input
        .map
        .bind_action("fire", vec![InputBinding::Mouse(MouseButton::Left)]);
    input.set_mouse_button(MouseButton::Left, true);
    input.set_key(KeyCode::Space, true);
    input.add_mouse_motion(Vec2::new(5.0, 2.0));
    input.hold_back_next_frame();
    input.evaluate_frame();
    assert!(!input.is_action_pressed("fire"));
    assert!(!input.is_action_pressed("ui_accept"));
    assert_eq!(input.mouse_delta(), Vec2::ZERO);
    input.begin_fixed_step();
    assert!(!input.step_action("fire").down);
    assert_eq!(input.step_mouse_delta(), Vec2::ZERO);
    input.end_frame();

    input.evaluate_frame();
    assert!(!input.is_action_pressed("fire"));
    input.end_frame();
    input.set_mouse_button(MouseButton::Left, false);
    input.evaluate_frame();
    input.end_frame();
    input.set_mouse_button(MouseButton::Left, true);
    input.evaluate_frame();
    assert!(input.is_action_just_pressed("fire"));
}

#[test]
fn a_cursor_lock_hides_a_click_that_waits_behind_a_release() {
    let mut input = input();
    input
        .map
        .bind_action("fire", vec![InputBinding::Mouse(MouseButton::Left)]);
    input.map.bind_axis(
        "click_axis",
        AxisConfig {
            positive: vec![InputBinding::Mouse(MouseButton::Left)],
            ..AxisConfig::default()
        },
    );
    input.set_mouse_button(MouseButton::Left, true);
    input.evaluate_frame();
    assert!(input.is_action_pressed("fire"));
    input.begin_fixed_step();
    assert!(input.step_action("fire").down);
    input.end_frame();

    input.set_mouse_button(MouseButton::Left, false);
    input.set_mouse_button(MouseButton::Left, true);
    input.hold_back_next_frame();
    input.evaluate_frame();
    assert!(!input.is_action_pressed("fire"));
    assert_eq!(input.axis("click_axis"), 0.0);
    input.begin_fixed_step();
    assert!(!input.step_action("fire").down);
    input.end_frame();

    input.evaluate_frame();
    assert!(!input.is_action_pressed("fire"));
    assert_eq!(input.axis("click_axis"), 0.0);
    input.begin_fixed_step();
    assert!(!input.step_action("fire").down);
    input.end_frame();

    input.set_mouse_button(MouseButton::Left, false);
    input.evaluate_frame();
    input.end_frame();
    input.set_mouse_button(MouseButton::Left, true);
    input.evaluate_frame();
    assert!(input.is_action_just_pressed("fire"));
    assert_eq!(input.axis("click_axis"), 1.0);
}

#[test]
fn a_cursor_lock_hides_a_queued_synthetic_tap() {
    let mut input = input();
    input.set_synthetic_action("fire", true);
    input.evaluate_frame();
    input.end_frame();

    input.set_synthetic_action("fire", false);
    input.set_synthetic_action("fire", true);
    input.set_synthetic_action("fire", false);
    input.hold_back_next_frame();
    for _ in 0..3 {
        input.evaluate_frame();
        assert!(!input.is_action_pressed("fire"));
        input.end_frame();
    }

    input.set_synthetic_action("fire", true);
    input.evaluate_frame();
    assert!(input.is_action_just_pressed("fire"));
}

#[test]
fn a_queued_menu_press_keeps_only_the_menu_action_visible() {
    let mut input = input();
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.end_frame();

    input.set_key(KeyCode::Space, false);
    input.set_key(KeyCode::Space, true);
    input.evaluate_frame();
    input.hold_back_actions(MENU);
    input.end_frame();

    input.evaluate_frame();
    assert!(!input.is_action_pressed("light"));
    assert!(input.is_action_just_pressed("ui_accept"));
}

#[test]
fn a_click_after_the_locking_click_is_released_reaches_the_game() {
    let mut input = input();
    input
        .map
        .bind_action("fire", vec![InputBinding::Mouse(MouseButton::Left)]);
    input.map.bind_axis(
        "click_axis",
        AxisConfig {
            positive: vec![InputBinding::Mouse(MouseButton::Left)],
            ..AxisConfig::default()
        },
    );
    input.set_mouse_button(MouseButton::Left, true);
    input.set_mouse_button(MouseButton::Left, false);
    input.hold_back_next_frame();
    input.evaluate_frame();
    assert!(!input.is_action_pressed("fire"));
    input.begin_fixed_step();
    assert!(!input.step_action("fire").down);
    input.end_frame();

    input.set_mouse_button(MouseButton::Left, true);
    input.evaluate_frame();
    assert!(!input.is_action_pressed("fire"));
    input.begin_fixed_step();
    input.end_frame();

    input.evaluate_frame();
    assert!(input.is_action_just_pressed("fire"));
    assert_eq!(input.axis("click_axis"), 1.0);
    input.begin_fixed_step();
    assert!(input.step_action("fire").pressed);
}

#[test]
fn an_action_pressed_after_a_lock_is_not_held_back() {
    let mut input = input();
    input
        .map
        .bind_action("fire", vec![InputBinding::Mouse(MouseButton::Left)]);
    input
        .map
        .bind_action("pause", vec![InputBinding::Key(KeyCode::Escape)]);

    input.set_mouse_button(MouseButton::Left, true);
    input.hold_back_next_frame();
    input.set_key(KeyCode::Escape, true);
    input.evaluate_frame();

    assert!(!input.is_action_pressed("fire"));
    assert!(input.is_action_just_pressed("pause"));
}

#[test]
fn a_lock_hides_both_the_current_and_a_later_queued_press() {
    let mut input = input();
    input
        .map
        .bind_action("fire", vec![InputBinding::Mouse(MouseButton::Left)]);
    input.set_mouse_button(MouseButton::Left, true);
    input.set_mouse_button(MouseButton::Left, false);
    input.set_mouse_button(MouseButton::Left, true);
    input.hold_back_next_frame();

    for _ in 0..3 {
        input.evaluate_frame();
        assert!(!input.is_action_pressed("fire"));
        input.begin_fixed_step();
        assert!(!input.step_action("fire").down);
        input.end_frame();
    }

    input.set_mouse_button(MouseButton::Left, false);
    input.evaluate_frame();
    input.end_frame();
    input.set_mouse_button(MouseButton::Left, true);
    input.evaluate_frame();
    assert!(input.is_action_just_pressed("fire"));
}
