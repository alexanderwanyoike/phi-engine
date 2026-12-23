use phi_render::Confirm;
use serde_json::{json, Value};

pub(crate) fn display_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "render_display",
            "rpcMethod": "render.display",
            "description": "Read the display of the game: what the target supports, the monitors, window_monitor (the id of the monitor that has the window, also when the player selected none), the video modes of that monitor, the current values and the state of the last change. A change that is waiting gives the seconds that are left. A target with no list of monitors or modes gives an empty list. window_monitor is null when the target gives no list of monitors, or when the system gives no monitor of the list for the window.",
            "inputSchema": no_arguments()
        }),
        json!({
            "name": "render_set_display",
            "rpcMethod": "render.set_display",
            "description": "Change the display of the game while it runs. A missing value keeps its setting. vsync and frame_limit apply at once. A window mode, a mode, a size or a monitor waits for render.confirm_display, and the old values come back if nobody confirms in time. Use keep to skip the wait. render.display gives the modes and the monitors. A value that the target does not have, such as fullscreen on Wayland, is an error. The result gives the change and the current values. A game with no window, such as phi run --mcp, has a test display, and the steps of the game advance the wait.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "vsync": { "type": "boolean", "description": "True waits for each refresh of the display." },
                    "frame_limit": { "type": "integer", "minimum": 0, "description": "The largest number of frames in each second, 20 or more. 0 removes the limit." },
                    "window_mode": { "type": "string", "enum": ["windowed", "borderless", "fullscreen"], "description": "A window, a window with no frame that covers the display, or the display for the game only." },
                    "mode": {
                        "type": "object",
                        "description": "Goes to exclusive fullscreen at this video mode, which is an item of the modes of render.display. Not together with size.",
                        "required": ["width", "height", "refresh_rate"],
                        "properties": {
                            "width": pixels(),
                            "height": pixels(),
                            "refresh_rate": { "type": "integer", "minimum": 0, "description": "In hertz." }
                        },
                        "additionalProperties": false
                    },
                    "size": {
                        "type": "object",
                        "description": "Goes to a window of this size. Not together with mode.",
                        "required": ["width", "height"],
                        "properties": { "width": pixels(), "height": pixels() },
                        "additionalProperties": false
                    },
                    "monitor": { "type": "string", "description": "Moves the window to the monitor with this id of render.display." },
                    "confirm_seconds": {
                        "type": "number",
                        "minimum": Confirm::MIN_SECONDS,
                        "maximum": Confirm::MAX_SECONDS,
                        "description": format!("The time of the wait. The default is {} seconds. Needs a window_mode, mode, size or monitor. Not together with keep.", Confirm::DEFAULT_SECONDS)
                    },
                    "keep": { "type": "boolean", "description": "True keeps the change at once, with no wait. Needs a window_mode, mode, size or monitor. If a different change waits, its values go away. render.confirm_display keeps the change that waits." }
                },
                "additionalProperties": false
            }
        }),
        json!({
            "name": "render_confirm_display",
            "rpcMethod": "render.confirm_display",
            "description": "Keep the display change that waits. With no change that waits, it changes nothing. The result gives the change and the current values.",
            "inputSchema": no_arguments()
        }),
        json!({
            "name": "render_revert_display",
            "rpcMethod": "render.revert_display",
            "description": "Put the old display values back now, if a change waits. With no change that waits, it changes nothing. The result gives the change and the current values.",
            "inputSchema": no_arguments()
        }),
    ]
}

fn no_arguments() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}

fn pixels() -> Value {
    json!({ "type": "integer", "minimum": 1, "description": "In physical pixels." })
}
