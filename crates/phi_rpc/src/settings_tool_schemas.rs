use phi_input::VibrationStrength;
use phi_ui::UiViewport;
use serde_json::{json, Value};

pub(crate) fn settings_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "settings_state",
            "rpcMethod": "settings.state",
            "description": "Read the settings of the player. settings has the values that settings.save writes: version (of the file), display, graphics, render, audio, input (the vibration strength) and ui. A display change that waits for a confirm is not in them. save_state gives the state of the last save in this run: none, saving, saved or failed with a reason.",
            "inputSchema": no_arguments()
        }),
        json!({
            "name": "settings_set",
            "rpcMethod": "settings.set",
            "description": "Set the text scale or the vibration strength of the player, or both. Give one of them at least. A wrong value changes nothing. It changes no file, so call settings.save to keep it. The scripts and the picture get the values in the next step of the game, and a new strength changes the pulses that play now. render.set_display, render.set_graphics, render.level, audio.set_volume and audio.set_bus change the other settings. Gives the fields of settings.state.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text_scale": {
                        "type": "number",
                        "minimum": UiViewport::TEXT_SCALES.start(),
                        "maximum": UiViewport::TEXT_SCALES.end(),
                        "description": "The size of all text in the interface. 1.5 makes it 50 percent larger."
                    },
                    "vibration": {
                        "type": "number",
                        "minimum": VibrationStrength::RANGE.start(),
                        "maximum": VibrationStrength::RANGE.end(),
                        "description": "The strength of all gamepad vibration. 0 is off, and 0.5 makes each pulse half as strong."
                    }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "settings_save",
            "rpcMethod": "settings.save",
            "description": "Save all settings of the player, as Settings.save() of a script does. The next start of the game uses them. A game with a window writes the settings file of the player. With --saves, a game writes settings.toml in that folder. A game with no window and no --saves keeps the settings only in memory. Gives the fields of settings.state. With a file, save_state is first saving. Call settings.state until it is saved, or failed with the reason. The answer of settings.save can also have failed.",
            "inputSchema": no_arguments()
        }),
        json!({
            "name": "settings_reset",
            "rpcMethod": "settings.reset",
            "description": "Give each setting the value that the game has with no saved settings, as Settings.reset() of a script does. It changes no file. A change of the window mode, the window size or the monitor waits for a confirm. The answer then has display, with the change, the seconds that are left, the next call and the current values, as render.set_display gives them. Until the confirm, settings has the old window values. To keep all values, call render.confirm_display first and then settings.save. With no change that waits, call only settings.save. Gives the fields of settings.state.",
            "inputSchema": no_arguments()
        }),
    ]
}

fn no_arguments() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}
