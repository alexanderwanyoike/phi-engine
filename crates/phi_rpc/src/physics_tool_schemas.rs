use serde_json::{json, Value};

const HIT: &str =
    "Gives hit, the nearest hit with id, name, point, normal and distance, or null with no hit.";
const SYNC: &str =
    "The query sees the scene as it is now, also in a paused game, and runs no physics step.";

const COMPONENT: &str = "A field that you do not give keeps its value, or gets the default of a scene file in a new component. null removes the component. The checks are those of a scene file, and a refused change changes nothing. A bone with a part of a physics rig refuses a change. Change the physics_rig field of its model.";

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
                    "description": "The mass times the change of the velocity. Give 2 numbers for a 2D body and 3 numbers for a 3D body."
                },
                "at": {
                    "type": "array",
                    "items": { "type": "number" },
                    "description": "The point in the world where the impulse acts, such as the point of physics_ray_cast. Give 2 numbers for a 2D body and 3 numbers for a 3D body. A point away from the centre of mass also turns the body. Without it, the impulse acts at the centre of mass."
                }
            }))
        }),
        json!({
            "name": "physics_set_body",
            "rpcMethod": "physics.set_body",
            "description": format!("Add, change or remove the body of an entity. {COMPONENT} An entity with a character body cannot have a body. Read the result with scene.list."),
            "inputSchema": schema(&["id", "body"], json!({
                "id": entity(),
                "body": component("The fields of body in a scene file: kind (static, kinematic or dynamic), linear_damping, angular_damping, gravity_scale, ccd and lock_rotation. Such as {\"kind\": \"dynamic\"}.")
            }))
        }),
        json!({
            "name": "physics_set_collider",
            "rpcMethod": "physics.set_collider",
            "description": format!("Add, change or remove the 2D or the 3D collider of an entity. {COMPONENT} An entity cannot have both colliders. A physics query finds the new collider at once. Read the result with scene.list."),
            "inputSchema": schema(&["id", "dimension", "collider"], json!({
                "id": entity(),
                "dimension": dimension(),
                "collider": component("The fields of collider2d or collider3d in a scene file: shape, offset, sensor, friction, restitution, density, layers, mask and contact_events. A new shape replaces the old one. 2d has rectangle, circle, capsule and polygon, such as {\"shape\": {\"circle\": {\"radius\": 0.5}}}. 3d has box, sphere, capsule and cylinder, such as {\"shape\": {\"box\": {\"half_extents\": [1, 1, 1]}}}.")
            }))
        }),
        json!({
            "name": "physics_set_character_body",
            "rpcMethod": "physics.set_character_body",
            "description": format!("Add, change or remove the character body of an entity. {COMPONENT} A character body needs a collider and cannot share an entity with a body. Physics does not move it. moveAndSlide() of a script uses these fields in 2D and 3D. Read the result with scene.list."),
            "inputSchema": schema(&["id", "character_body"], json!({
                "id": entity(),
                "character_body": component("The fields of character_body in a scene file: motion_mode, floor_max_angle (in radians), floor_snap_length, safe_margin, max_step_height and min_step_width. Such as {\"max_step_height\": 0.5}. motion_mode is \"grounded\" (the default) or \"floating\". A floating character does not use floor_max_angle, floor_snap_length, max_step_height and min_step_width, and these fields keep their values.")
            }))
        }),
        json!({
            "name": "physics_set_joint",
            "rpcMethod": "physics.set_joint",
            "description": format!("Add, change or remove the joint that holds a body to the nearest body above it. {COMPONENT} A new joint needs kind and the two bodies, and rests in the pose of this moment. With another kind, the fields that the new kind does not have go away. Read the result with scene.list."),
            "inputSchema": schema(&["id", "joint"], json!({
                "id": entity(),
                "joint": component("The fields of joint in a scene file: kind (fixed, hinge, ball or slider), enabled, anchor, axis, limits_degrees, limits, swing_degrees, twist_degrees and rest. Such as {\"kind\": \"hinge\", \"axis\": [0, 0, 1], \"limits_degrees\": [-80, 10]}. anchor and axis are in the space of the entity and have 2 numbers in 2D and 3 numbers in 3D. A hinge has limits_degrees, a slider has limits (distances), and a ball has swing_degrees and twist_degrees. null in one of these four fields removes the limit. 2D has no ball, and a 2D hinge has no axis. {\"enabled\": false} breaks the joint.")
            }))
        }),
        json!({
            "name": "physics_settings",
            "rpcMethod": "physics.settings",
            "description": "Read the physics settings of the running game. Gives gravity (3D), gravity_2d, interpolation, debug_view and layers, the names of the collision layers.",
            "inputSchema": schema(&[], json!({}))
        }),
        json!({
            "name": "physics_set_settings",
            "rpcMethod": "physics.set_settings",
            "description": "Change the physics settings of the running game. Give one or more of gravity, gravity_2d, interpolation and debug_view. A wrong value changes nothing. The change ends with the game, because phi.toml does not change. To keep a value, write it in [physics] of phi.toml. The layers cannot change in a running game. Gives the fields of physics.settings after the change.",
            "inputSchema": schema(&[], json!({
                "gravity": gravity(3, "The acceleration of the 3D bodies in world units per second squared, such as [0, -9.81, 0]."),
                "gravity_2d": gravity(2, "The acceleration of the 2D bodies in world units per second squared, such as [0, -9.81]."),
                "interpolation": { "type": "boolean", "description": "True draws a moving body and an animated pose between their last two steps." },
                "debug_view": { "type": "boolean", "description": "True draws the lines of the 2D and the 3D colliders. The next render.capture shows them." }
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
        "dimension": dimension(),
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

fn dimension() -> Value {
    json!({ "type": "string", "enum": ["2d", "3d"] })
}

fn entity() -> Value {
    json!({ "type": "integer", "description": "The ID of the entity." })
}

fn component(description: &str) -> Value {
    json!({ "type": ["object", "null"], "description": description })
}

fn shape() -> Value {
    json!({
        "type": "object",
        "description": "The shape in the form of a collider in a scene file. 2d has rectangle, circle, capsule and polygon, such as {\"circle\": {\"radius\": 0.5}}. 3d has box, sphere, capsule and cylinder, such as {\"sphere\": {\"radius\": 0.5}}."
    })
}

fn gravity(numbers: usize, description: &str) -> Value {
    json!({
        "type": "array",
        "items": { "type": "number" },
        "minItems": numbers,
        "maxItems": numbers,
        "description": description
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
