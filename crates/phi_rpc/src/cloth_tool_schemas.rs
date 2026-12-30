use serde_json::{json, Value};

pub(crate) fn cloth_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "cloth_set",
            "rpcMethod": "cloth.set",
            "description": "Change one piece of the cloth of a model root, as ClothPiece of a script does. It runs reset, then set, then enabled. enabled false gives the free bones of the piece to the clip, and enabled true after false starts the piece again from its rest shape at the place of now. set takes stretch_stiffness and bend_stiffness (above 0 up to 1), damping (0 or more), mass (above 0, in kilograms, for the whole piece) and mask (layers of phi.toml). A value that is not given keeps its value, and the values stay until reset, also while the piece is off. set keeps the particles where they are. reset gives the piece the values of the rig file. Gives the state of cloth_get_state after the change.",
            "inputSchema": schema(&["id", "cloth"], json!({
                "id": model(),
                "cloth": { "type": "string", "description": "The name of the piece in the cloth list of the rig, such as tail_a." },
                "enabled": { "type": "boolean" },
                "set": {
                    "type": "object",
                    "properties": {
                        "stretch_stiffness": { "type": "number" },
                        "bend_stiffness": { "type": "number" },
                        "damping": { "type": "number" },
                        "mass": { "type": "number" },
                        "mask": { "type": "array", "items": { "type": "string" } }
                    },
                    "additionalProperties": false
                },
                "reset": { "type": "boolean" }
            }))
        }),
        json!({
            "name": "cloth_get_state",
            "rpcMethod": "cloth.state",
            "description": "Read the cloth of a model root. Gives the pieces in the order of the cloth list of the rig, source and file_error. Each piece has name, enabled, values (the values of now, with the values of cloth_set) and file (the values of the rig file): stretch_stiffness, bend_stiffness, damping, mass and mask. A piece with no mask in the file has the mask of the rig in values and null in file. source gives the scene or prefab file and the JSON path of the placement, so an agent knows which file to save. file_error is the last error of a reload of that file, or null. Use render_capture_viewport to see the cloth.",
            "inputSchema": schema(&["id"], json!({ "id": model() }))
        }),
    ]
}

fn schema(required: &[&str], properties: Value) -> Value {
    json!({
        "type": "object",
        "required": required,
        "properties": properties,
        "additionalProperties": false
    })
}

fn model() -> Value {
    json!({ "type": "integer", "description": "The ID of the model root." })
}
