use serde_json::{json, Value};

const HIT: &str =
    "Gives hit, the nearest hit with id, name, point, normal and distance, or null with no hit.";
const SYNC: &str =
    "The query sees the scene as it is now, also in a paused game, and runs no physics step.";

pub(crate) fn physics_tool_definitions() -> Vec<Value> {
    let mut shape_cast = ray();
    shape_cast["shape"] = shape();
    let mut overlap = filter();
    overlap["shape"] = shape();
    overlap["position"] = vector("The centre of the shape in the world.");
    vec![
        json!({
            "name": "physics_ray_cast",
            "rpcMethod": "physics.ray_cast",
            "description": format!("Ask what a ray hits in the 2D or the 3D physics world. {HIT} {SYNC}"),
            "inputSchema": schema(&["dimension", "from", "direction", "max_distance"], ray())
        }),
        json!({
            "name": "physics_shape_cast",
            "rpcMethod": "physics.shape_cast",
            "description": format!("Move a shape along a line and ask what it hits first in the 2D or the 3D physics world. {HIT} {SYNC}"),
            "inputSchema": schema(&["dimension", "shape", "from", "direction", "max_distance"], shape_cast)
        }),
        json!({
            "name": "physics_overlap",
            "rpcMethod": "physics.overlap",
            "description": format!("Ask which entities a shape touches at a place in the 2D or the 3D physics world. Gives entities, a list with the id and the name of each one. {SYNC}"),
            "inputSchema": schema(&["dimension", "shape", "position"], overlap)
        }),
        json!({
            "name": "physics_apply_impulse",
            "rpcMethod": "physics.apply_impulse",
            "description": "Push a dynamic body with an impulse, as applyImpulse() of a script does. The answer tells that the game took the impulse. The body moves at the next fixed step, and in a paused game the impulse waits for the end of the pause.",
            "inputSchema": schema(&["id", "impulse"], json!({
                "id": { "type": "integer", "description": "The entity with the body." },
                "impulse": {
                    "type": "array",
                    "items": { "type": "number" },
                    "minItems": 2,
                    "maxItems": 3,
                    "description": "The mass times the change of the velocity. 2 numbers for an entity in 2D physics and 3 numbers for one in 3D physics."
                }
            }))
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

fn shape() -> Value {
    json!({
        "type": "object",
        "description": "The shape in the form of a collider in a scene file. 2d has rectangle, circle, capsule and polygon, such as {\"circle\": {\"radius\": 0.5}}. 3d has box, sphere, capsule and cylinder, such as {\"sphere\": {\"radius\": 0.5}}."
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
