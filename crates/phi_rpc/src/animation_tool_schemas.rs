use serde_json::{json, Value};

use crate::tool_schemas::model_file_schema;

pub(crate) fn animation_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "animation_play_clip",
            "rpcMethod": "animation.play",
            "description": "Play a glTF clip on the Animator of a model root, or on one of its layers. With time, the pose of that clip time shows in the next capture without a game step.",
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
                    "time": animation_number_schema(),
                    "layer": { "type": "string" }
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
        json!({
            "name": "animation_set_layer",
            "rpcMethod": "animation.set_layer",
            "description": "Add a layer to the Animator of a model root, or change its bones or weight. A layer plays its own clips on the named bones and all the bones below them, over the base clip. A new layer needs bones and has a weight of 1. The weight is from 0 to 1.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "layer"],
                "properties": {
                    "id": { "type": "integer" },
                    "layer": { "type": "string" },
                    "bones": { "type": "array", "items": { "type": "string" } },
                    "weight": { "type": "number" }
                }
            }
        }),
        json!({
            "name": "animation_stop_layer",
            "rpcMethod": "animation.stop",
            "description": "Stop the clip of a layer. With a crossfade, the layer fades out to the pose below. With no crossfade, the pose below shows in the next capture without a game step.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "layer"],
                "properties": {
                    "id": { "type": "integer" },
                    "layer": { "type": "string" },
                    "crossfade": animation_number_schema()
                }
            }
        }),
    ]
}

fn animation_number_schema() -> Value {
    json!({ "type": "number", "minimum": 0, "maximum": f64::from(f32::MAX) })
}
