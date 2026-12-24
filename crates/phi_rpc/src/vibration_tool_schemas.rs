use phi_input::{MotorLevels, Pulse};
use serde_json::{json, Value};

const ANSWER: &str = "Gives status (ready, off, no-gamepad, no-motors or unsupported), motors (the levels low and high now, after the strength of the player) and pulses (the last 256 pulses, oldest first, each with step, low, high, seconds and the status at the call, with the levels before the strength of the player).";

pub(crate) fn vibration_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "input_vibration",
            "rpcMethod": "input.vibration",
            "description": format!("Read the gamepad vibration. {ANSWER}"),
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "input_vibrate",
            "rpcMethod": "input.vibrate",
            "description": format!("Play a pulse on the active gamepad, as Input.vibrate() of a script does. Give seconds and one strength, or a low and a high level. The pulse goes into the log, but the motors move only while the game window has the focus. {ANSWER}"),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "strength": level("The level of both motors."),
                    "low": level("The level of the large motor, with high."),
                    "high": level("The level of the small motor, with low."),
                    "seconds": {
                        "type": "number",
                        "exclusiveMinimum": 0,
                        "maximum": Pulse::MAX_SECONDS,
                        "description": "The time of the pulse."
                    }
                },
                "required": ["seconds"],
                "additionalProperties": false
            }
        }),
        json!({
            "name": "input_stop_vibration",
            "rpcMethod": "input.stop_vibration",
            "description": format!("Stop all pulses on the gamepad, as Input.stopVibration() of a script does. {ANSWER}"),
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
    ]
}

fn level(description: &str) -> Value {
    json!({
        "type": "number",
        "minimum": MotorLevels::RANGE.start(),
        "maximum": MotorLevels::RANGE.end(),
        "description": description
    })
}
