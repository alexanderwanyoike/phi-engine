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
