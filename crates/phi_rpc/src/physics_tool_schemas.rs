use serde_json::{json, Value};

const HIT: &str =
    "Gives hit, the nearest hit with id, name, point, normal and distance, or null with no hit.";
const SYNC: &str =
    "The query sees the scene as it is now, also in a paused game, and runs no physics step.";

pub(crate) fn physics_tool_definitions() -> Vec<Value> {
    vec![json!({
        "name": "physics_ray_cast",
        "rpcMethod": "physics.ray_cast",
        "description": format!("Ask what a ray hits in the 2D or the 3D physics world. {HIT} {SYNC}"),
        "inputSchema": schema(&["dimension", "from", "direction", "max_distance"], ray())
    })]
}

fn schema(required: &[&str], properties: Value) -> Value {
    json!({
        "type": "object",
        "required": required,
        "properties": properties,
        "additionalProperties": false
    })
}

fn ray() -> Value {
    let mut properties = filter();
    properties["from"] = vector("The start point in the world.");
    properties["direction"] = vector("The direction. Its length has no effect.");
    properties["max_distance"] = json!({
        "type": "number", "minimum": 0, "description": "The length of the ray in world units."
    });
    properties
}

/// The arguments of each query.
fn filter() -> Value {
    json!({
        "dimension": { "type": "string", "enum": ["2d", "3d"] },
        "mask": {
            "type": "array",
            "items": { "type": "string" },
            "description": "The collision layers to hit, with names from physics.layers in phi.toml. No mask hits all layers."
        },
        "exclude": {
            "type": "array",
            "items": { "type": "integer" },
            "description": "The ids of entities that the query must not hit."
        },
        "include_sensors": { "type": "boolean", "description": "True also hits sensors. The default is false." }
    })
}

fn vector(description: &str) -> Value {
    json!({
        "type": "array",
        "items": { "type": "number" },
        "minItems": 2,
        "maxItems": 3,
        "description": format!("{description} 2 numbers for 2d and 3 numbers for 3d.")
    })
}
