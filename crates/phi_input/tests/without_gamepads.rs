//! Tests that an app without the gamepad backend keeps the gamepad state that a test gives.

use std::collections::{HashMap, HashSet};

use phi_core::App;
use phi_input::{GamepadBackend, GamepadButton, InputBinding, InputMap, InputPlugin, InputState};

#[test]
fn an_app_without_the_gamepad_backend_reads_the_gamepad_state_that_a_test_gives() {
    let mut map = InputMap::default();
    map.bind_action("light", vec![InputBinding::Gamepad(GamepadButton::South)]);
    let mut app = App::new();
    app.add_plugin(InputPlugin::with_map(map));
    app.world.remove_resource::<GamepadBackend>();

    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_gamepad_state(HashSet::from([GamepadButton::South]), HashMap::new());
    app.tick(1.0 / 60.0);

    let input = app.world.get_resource::<InputState>().unwrap();
    assert!(input.is_action_pressed("light"));
}
