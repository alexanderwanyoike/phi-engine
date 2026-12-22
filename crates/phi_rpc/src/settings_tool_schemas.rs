use phi_ui::UiViewport;
use serde_json::{json, Value};

pub(crate) fn settings_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "settings_state",
            "rpcMethod": "settings.state",
            "description": "Read the settings of the player. settings has the values that settings.save writes: version (of the file), display, graphics, render and ui. A display change that waits for a confirm is not in them. save_state gives the state of the last save in this run: none, saving, saved or failed with a reason.",
            "inputSchema": no_arguments()
        }),
        json!({
            "name": "settings_set",
            "rpcMethod": "settings.set",
            "description": "Set the text scale of the player. It changes no file, so call settings.save to keep it. A script gets the value in the next step of the game. render.set_display, render.set_graphics and render.level change the other settings. Gives the fields of settings.state.",
            "inputSchema": {
                "type": "object",
                "required": ["text_scale"],
                "properties": {
                    "text_scale": {
                        "type": "number",
                        "minimum": UiViewport::TEXT_SCALES.start(),
                        "maximum": UiViewport::TEXT_SCALES.end(),
                        "description": "The size of all text in the interface. 1.5 makes it 50 percent larger."
                    }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "settings_save",
            "rpcMethod": "settings.save",
            "description": "Save all settings of the player, as Settings.save() of a script does. The next start of the game uses them. A game with a window writes the settings file of the player. With --saves, a game writes settings.toml in that folder. A game with no window and no --saves keeps the settings only in memory. Gives the fields of settings.state. With a file, save_state is saving until the file is on the disk.",
            "inputSchema": no_arguments()
        }),
        json!({
            "name": "settings_reset",
            "rpcMethod": "settings.reset",
            "description": "Give each setting the value that the game has with no saved settings, as Settings.reset() of a script does. It changes no file, so call settings.save to keep the values. A change of the window mode, the window size or the monitor waits for render.confirm_display, and the old window comes back if nobody confirms in time. Until then, settings has the old window values. Gives the fields of settings.state.",
            "inputSchema": no_arguments()
        }),
    ]
}

fn no_arguments() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}
