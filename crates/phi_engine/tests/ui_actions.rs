//! Tests that a project gets the UI actions and the pause action.

use std::path::Path;

use phi_core::{App, PauseReason, Time};
use phi_engine::LoadedProject;
use phi_input::{GamepadButton, InputBinding, InputState, KeyCode};

/// Lampwarden in its game scene, where Escape pauses. The title scene has no pause.
fn lampwarden() -> App {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden");
    let mut project = LoadedProject::load(folder).unwrap();
    project.manifest.project.entry_scene = "scenes/main.scene.json".to_owned();
    let mut app = project.build_app(true).unwrap();
    app.startup();
    app
}

#[test]
fn a_project_gets_the_ui_actions_and_keeps_its_own_actions() {
    let app = lampwarden();
    let map = &app.world.get_resource::<InputState>().unwrap().map;

    assert_eq!(
        map.actions.get("pause"),
        Some(&vec![
            InputBinding::Key(KeyCode::Escape),
            InputBinding::Gamepad(GamepadButton::Start),
        ])
    );
    for action in [
        "ui_up",
        "ui_down",
        "ui_left",
        "ui_right",
        "ui_accept",
        "ui_back",
    ] {
        assert!(map.actions.contains_key(action), "{action}");
    }
    assert!(map.actions.contains_key("light"));
}

#[test]
fn escape_pauses_a_game() {
    let mut app = lampwarden();
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_key(KeyCode::Escape, true);
    app.tick(1.0 / 60.0);

    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.paused, Some(PauseReason::Game));
}
