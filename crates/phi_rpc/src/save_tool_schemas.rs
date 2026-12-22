use serde_json::{json, Value};

pub(crate) fn save_tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "saves_list",
            "rpcMethod": "saves.list",
            "description": "List the saves of the player. Each save has file, slot, version (null with no data that the game can use), size (the bytes of its JSON) and state: new, loaded, recovered (only damaged data), newer (a newer version of the game or of Phi wrote the file), saving, saved or failed with a reason. unlisted has each save folder that Phi could not list, with the reason. file is null there for all saves.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "saves_read",
            "rpcMethod": "saves.read",
            "description": "Read one slot of a save, which SaveFile of a script uses. slot is main if not given. Gives the fields of saves_list and data, which is null if the slot has no data that the game can use.",
            "inputSchema": {
                "type": "object",
                "required": ["file"],
                "properties": { "file": { "type": "string" }, "slot": { "type": "string" } }
            }
        }),
        json!({
            "name": "saves_write",
            "rpcMethod": "saves.write",
            "description": "Replace the data of one slot. A script loads it in the next step of the game. version is the version of the data in SaveFile.define(). A version lower than the version in the slot is an error. An older version than the one of the game tests the upgrade steps of the game. slot is main if not given. Gives the fields of saves_list. With files, state is saving until the file is on the disk.",
            "inputSchema": {
                "type": "object",
                "required": ["file", "version", "data"],
                "properties": {
                    "file": { "type": "string" },
                    "slot": { "type": "string" },
                    "version": { "type": "integer", "minimum": 1, "maximum": 4294967295u32 },
                    "data": { "type": ["object", "array"] }
                }
            }
        }),
        json!({
            "name": "saves_delete",
            "rpcMethod": "saves.delete",
            "description": "Delete the data of one slot and its backup. A script sees an empty slot in the next step of the game. slot is main if not given. Gives the fields of saves_list.",
            "inputSchema": {
                "type": "object",
                "required": ["file"],
                "properties": { "file": { "type": "string" }, "slot": { "type": "string" } }
            }
        }),
    ]
}
