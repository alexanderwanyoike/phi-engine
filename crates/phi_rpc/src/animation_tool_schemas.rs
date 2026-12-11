use serde_json::{json, Value};

use crate::tool_schemas::model_file_schema;

pub(crate) fn animation_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "animation_play_clip",
            "rpcMethod": "animation.play",
            "description": "Play a glTF clip on the Animator of a model root. With time, the pose of that clip time shows in the next capture without a game step.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "clip"],
                "properties": {
                    "id": { "type": "integer" },
                    "clip": { "type": "string", "minLength": 1 },
                    "from": model_file_schema(),
                    "crossfade": animation_number_schema(),
                    "speed": animation_number_schema(),
                    "loop": { "type": "boolean" },
                    "time": animation_number_schema()
                }
            }
        }),
        json!({
            "name": "animation_get_state",
            "rpcMethod": "animation.state",
            "description": "Read the animation state of a model root.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": { "id": { "type": "integer" } }
            }
        }),
    ]
}

fn animation_number_schema() -> Value {
    json!({ "type": "number", "minimum": 0, "maximum": f64::from(f32::MAX) })
}
