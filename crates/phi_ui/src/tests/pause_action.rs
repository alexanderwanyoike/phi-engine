use phi_core::{App, PauseReason, Time};
use phi_input::{GamepadButton, InputBinding, InputMap, KeyCode};

use super::focus_support::{app_with, app_with_map, tap_button, tap_key};

fn paused(app: &App) -> Option<PauseReason> {
    app.world.get_resource::<Time>().unwrap().paused
}

#[test]
fn escape_pauses_the_game_and_resumes_it() {
    let mut app = app_with(Vec::new());

    tap_key(&mut app, KeyCode::Escape);
    assert_eq!(paused(&app), Some(PauseReason::Game));
    tap_key(&mut app, KeyCode::Escape);
    assert_eq!(paused(&app), None);
}

#[test]
fn start_on_a_gamepad_pauses_the_game() {
    let mut app = app_with(Vec::new());
    tap_button(&mut app, GamepadButton::Start);
    assert_eq!(paused(&app), Some(PauseReason::Game));
}

#[test]
fn the_pause_action_does_not_change_a_focus_pause() {
    let mut app = app_with(Vec::new());
    app.world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Focus);

    tap_key(&mut app, KeyCode::Escape);
    assert_eq!(paused(&app), Some(PauseReason::Focus));
}

#[test]
fn a_game_that_binds_the_pause_action_keeps_its_own_keys() {
    let mut map = InputMap::default();
    map.bind_action("pause", vec![InputBinding::Key(KeyCode::P)]);
    let mut app = app_with_map(map, Vec::new());

    tap_key(&mut app, KeyCode::Escape);
    assert_eq!(paused(&app), None);
    tap_key(&mut app, KeyCode::P);
    assert_eq!(paused(&app), Some(PauseReason::Game));
}
