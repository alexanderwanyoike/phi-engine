use serde_json::{json, Value};

pub(crate) fn particle_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "particles_set",
            "rpcMethod": "particles.set",
            "description": "Put an effect file on an entity, or change its Particles. A field that is not given keeps its value. With effect, the entity gets Particles, or plays the new effect from the start with no emitter values. The call waits until the effect file loads. tint is [r, g, b, a]. With despawn_when_done, the entity despawns when the effect is finished. reset removes all emitter values of the entity before the other fields, also for emitter names that the effect does not have, so their error clears.",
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
                    "despawn_when_done": { "type": "boolean" },
                    "reset": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "particles_clear",
            "rpcMethod": "particles.clear",
            "description": "Remove the live particles of an entity at the next step. The effect plays on.",
            "inputSchema": id_schema()
        }),
        json!({
            "name": "particles_set_emitter",
            "rpcMethod": "particles.set_emitter",
            "description": "Change the values of one emitter of the Particles of an entity. set takes the emitter fields of an effect file, except name, such as {\"rate\": 20, \"emitting\": false}. A value that is not given keeps its value. reset removes the values of the entity first, so the emitter has the values of the effect file.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "emitter"],
                "properties": {
                    "id": { "type": "integer" },
                    "emitter": { "type": "string" },
                    "set": { "type": "object" },
                    "reset": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "particles_burst",
            "rpcMethod": "particles.burst",
            "description": "Spawn count particles of one emitter at the next step, also when the emitter does not emit. A one-shot effect with despawn_when_done despawns its entity when the burst is over.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "emitter", "count"],
                "properties": {
                    "id": { "type": "integer" },
                    "emitter": { "type": "string" },
                    "count": { "type": "integer", "minimum": 1, "maximum": u32::MAX }
                }
            }
        }),
        json!({
            "name": "particles_get_state",
            "rpcMethod": "particles.state",
            "description": "Read the effect file of an entity and the state of its Particles after the last step: playing, finished, and the name, emitting and live particle count of each emitter. error is the first emitter value that the effect could not take. Before the first step, emitters is empty.",
            "inputSchema": id_schema()
        }),
        json!({
            "name": "particles_list_effects",
            "rpcMethod": "particles.effects",
            "description": "List each effect file that the game loaded, with its state (loading, ready or failed), its emitter names, the IDs of the entities that play it, and its load error.",
            "inputSchema": { "type": "object", "properties": {} }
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
