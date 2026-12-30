use serde_json::{json, Value};

pub(crate) fn tree_tool_definitions() -> Vec<Value> {
    vec![json!({
        "name": "scene_set_parent",
        "rpcMethod": "scene.set_parent",
        "description": "Put an entity and the tree below it under another entity, as the last child, or make it a root with a null parent, as setParent() of a script does. A parent in the tree of the entity is an error, and nothing changes.",
        "inputSchema": {
            "type": "object",
            "required": ["id", "parent"],
            "properties": {
                "id": { "type": "integer" },
                "parent": { "type": ["integer", "null"], "description": "The ID of the new parent. null makes the entity a root." },
                "keep_world": { "type": "boolean", "description": "true (the default) keeps the world transform of the entity. false keeps its local transform, so the entity moves with its new parent." }
            }
        }
    })]
}
