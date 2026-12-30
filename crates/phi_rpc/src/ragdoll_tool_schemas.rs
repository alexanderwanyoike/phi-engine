use serde_json::{json, Value};

const STATE: &str = "Gives the state of ragdoll_get_state after the change.";

pub(crate) fn ragdoll_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "ragdoll_start",
            "rpcMethod": "ragdoll.start",
            "description": format!("Start a ragdoll on the physics rig of a model root, as PhysicsRig.startRagdoll() of a script does. strength is from 0 to 1. 0 (the default) is limp, and above 0 each started part drives toward its clip pose. With from, only the part on that bone and the parts below it start. A second start sets the strength on all started parts. {STATE}"),
            "inputSchema": schema(&["id"], json!({
                "id": model(),
                "strength": { "type": "number", "description": "From 0 to 1." },
                "from": { "type": "string", "description": "The bone of a part, such as Spine02." }
            }))
        }),
        json!({
            "name": "ragdoll_stop",
            "rpcMethod": "ragdoll.stop",
            "description": format!("Stop the ragdoll of a model root. The started parts become kinematic and their bones blend back to the clip in blend seconds (0.2 by default, as PhysicsRig.stopRagdoll() of a script). With 0, the clip pose is back at once. A stop in a blend can only make the blend shorter. {STATE}"),
            "inputSchema": schema(&["id"], json!({
                "id": model(),
                "blend": { "type": "number", "description": "0 or more seconds." }
            }))
        }),
        json!({
            "name": "ragdoll_get_state",
            "rpcMethod": "ragdoll.state",
            "description": "Read the ragdoll of a model root. Gives ragdoll (off, limp, powered or blending), settled, strength (null with no powered part), the parts in the order of the rig file, source and file_error. Each part has bone, the entity id and kind (kinematic or dynamic). A part with a ball has angles {swing, twist}, and a part with a hinge angles {angle}, in degrees from the rest pose of its joint in the part above, also for an animated part. outside_limits tells if these angles are past the limits of the joint. The joint solver lets a dynamic part go up to about 1 degree past its limit, so outside_limits can be true for a limp part at its limit. source gives the scene or prefab file and the JSON path of the placement, so an agent knows which file to save. file_error is the last error of a reload of that file, or null.",
            "inputSchema": schema(&["id"], json!({ "id": model() }))
        }),
        json!({
            "name": "ragdoll_set_rig",
            "rpcMethod": "ragdoll.set_rig",
            "description": format!("Give a model root a new physics rig, with the checks of a scene file. A new rig stops the ragdoll at once and makes new parts. A piece of cloth that the new rig changes starts again with the new values and loses the values of cloth_set, and the other pieces stay as they are. The same rig changes nothing. A rig with a cloth list and no parts needs only the cloth plugin, so it works in a game with ragdoll = false and cloth = true. A refused rig changes nothing. scene_export_json then writes the new rig. {STATE}"),
            "inputSchema": schema(&["id", "rig"], json!({
                "id": model(),
                "rig": {
                    "type": "object",
                    "description": "The physics_rig field of a scene file: layers, mask and parts. Each part has bone, shape, mass and, below another part, joint (ball or hinge). Such as {\"layers\": [\"parts\"], \"mask\": [\"world\"], \"parts\": [{\"bone\": \"Hips\", \"shape\": {\"capsule\": {\"radius\": 0.1, \"height\": 0.3}}, \"mass\": 10}]}."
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

fn model() -> Value {
    json!({ "type": "integer", "description": "The ID of the model root." })
}
