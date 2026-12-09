use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use phi_engine::{GameState, LoadedProject, ProjectManifest};
use phi_input::{GamepadAxis, GamepadBackend, InputState, KeyCode};

fn project(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

#[test]
fn stick_up_and_w_agree_in_all_shipped_movement_maps() {
    for (folder, axis, expected) in [
        ("templates/2d", "move_y", 1.0),
        ("templates/3d", "move_z", -1.0),
        ("examples/crystal_runner_3d", "move_z", -1.0),
        ("examples/lampwarden", "move_forward", 1.0),
        ("examples/neon_survivors", "move_y", 1.0),
    ] {
        let manifest: ProjectManifest =
            toml::from_str(&fs::read_to_string(project(folder).join("phi.toml")).unwrap()).unwrap();
        let mut keyboard = InputState::with_map(manifest.input.clone());
        keyboard.set_key(KeyCode::W, true);
        keyboard.evaluate_frame();
        let mut gamepad = InputState::with_map(manifest.input);
        gamepad.set_gamepad_state(
            HashSet::new(),
            HashMap::from([(GamepadAxis::LeftStickY, 1.0)]),
        );
        gamepad.evaluate_frame();
        assert_eq!(keyboard.axis(axis), expected, "{folder}: W");
        assert_eq!(gamepad.axis(axis), expected, "{folder}: stick up");
    }
}

fn template_movement(input: impl FnOnce(&mut InputState)) -> f32 {
    let mut app = LoadedProject::load(project("templates/3d"))
        .unwrap()
        .build_app(true)
        .unwrap();
    app.world.remove_resource::<GamepadBackend>();
    let before = GameState::of(&app.world).positions["Player"][2];
    input(app.world.get_resource_mut::<InputState>().unwrap());
    app.step_frames(1, 1.0 / 60.0);
    GameState::of(&app.world).positions["Player"][2] - before
}

#[test]
fn the_3d_template_walks_forward_with_the_stick_and_w() {
    let keyboard = template_movement(|input| input.set_key(KeyCode::W, true));
    let stick = template_movement(|input| {
        input.set_gamepad_state(
            HashSet::new(),
            HashMap::from([(GamepadAxis::LeftStickY, 1.0)]),
        );
    });
    assert!(keyboard < 0.0, "W must move forward");
    assert_eq!(stick, keyboard, "stick up must move in the same direction");
}
