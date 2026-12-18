use serde_json::{json, Value};

pub(crate) fn particle_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "particles_set",
            "rpcMethod": "particles.set",
            "description": "Put an effect file on an entity, or change its Particles. A field that is not given keeps its value. With effect, the entity gets Particles, or plays the new effect from the start with no emitter values. The call waits until the effect file loads. tint is [r, g, b, a]. With despawn_when_done, the entity despawns when the effect is finished.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "integer" },
                    "effect": effect_file_schema(),
                    "playing": { "type": "boolean" },
                    "tint": {
                        "type": "array",
                        "items": { "type": "number" },
                        "minItems": 4,
                        "maxItems": 4
                    },
                    "seed": { "type": "integer", "minimum": 0, "maximum": u32::MAX },
                    "despawn_when_done": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "particles_clear",
            "rpcMethod": "particles.clear",
            "description": "Remove the live particles of an entity at the next step. The effect plays on.",
            "inputSchema": id_schema()
        }),
    ]
}

fn id_schema() -> Value {
    json!({
        "type": "object",
        "required": ["id"],
        "properties": { "id": { "type": "integer" } }
    })
}

fn effect_file_schema() -> Value {
    json!({ "type": "string", "pattern": "^assets/.+\\.vfx$" })
}
