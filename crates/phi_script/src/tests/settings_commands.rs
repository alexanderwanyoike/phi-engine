use phi_core::World;
use serde_json::json;

use super::save_commands::apply;

#[test]
fn an_app_with_no_settings_actions_gives_an_error() {
    let commands = json!([{ "op": "save_settings" }, { "op": "reset_settings" }]);

    let errors = apply(&mut World::new(), commands);

    let error =
        "the scripts cannot save or reset the settings, because this app has no SettingsActions";
    assert_eq!(errors, [error; 2]);
}

#[test]
fn the_vibration_command_sets_a_strength_from_0_to_1_and_refuses_other_strengths() {
    let mut world = World::new();
    let commands = json!([
        { "op": "set_vibration", "strength": 0.4 },
        { "op": "set_vibration", "strength": 1.5 },
    ]);

    let errors = apply(&mut world, commands);

    let error =
        "the scripts cannot set the vibration strength: the strength must be from 0 to 1, but it is 1.5";
    assert_eq!(errors, [error]);
    let vibration = world.get_resource::<phi_input::Vibration>().unwrap();
    assert_eq!(vibration.strength().get(), 0.4);
}
