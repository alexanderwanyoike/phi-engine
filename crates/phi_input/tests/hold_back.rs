//! Tests the input that a menu holds back from the game, so that a press in the menu does
//! not also act in the game.

use phi_input::{AxisConfig, InputBinding, InputMap, InputState, KeyCode};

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
    assert_eq!(input.snapshot().axes.get("move_x"), Some(&0.0));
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

    let snapshot = input.snapshot();
    assert_eq!(snapshot.actions_pressed.get("light"), Some(&false));
    assert_eq!(snapshot.actions_just_pressed.get("light"), Some(&false));
}
