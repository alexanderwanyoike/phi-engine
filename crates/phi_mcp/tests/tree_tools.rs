use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::ProjectFolder;
use serde_json::{json, Value};

/// The answer of a tool, or the text of its error.
fn call(mcp: &mut McpServer, app: &mut App, name: &str, arguments: Value) -> Result<Value, String> {
    let response = mcp
        .handle_message(
            app,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": name, "arguments": arguments } }),
        )
        .unwrap();
    let result = &response["result"];
    let text = result["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{response}"));
    if result["isError"] == true {
        return Err(text.to_owned());
    }
    Ok(serde_json::from_str(text).unwrap())
}

#[test]
fn an_agent_builds_moves_and_removes_a_tree() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut call = |name: &str, arguments: Value| call(&mut mcp, &mut app, name, arguments);
    let mut spawn = |arguments| call("scene_spawn_mesh3d", arguments).unwrap()["id"].clone();
    let root = spawn(json!({ "position": [5, 0, 0], "scale": [2, 2, 2] }));
    let child = spawn(json!({ "parent": root }));
    let other = spawn(json!({}));

    call(
        "scene_set_parent",
        json!({ "id": other, "parent": child, "keep_world": false }),
    )
    .unwrap();
    call(
        "scene_set_world_position",
        json!({ "id": other, "position": [9, 0, 0] }),
    )
    .unwrap();

    let tree = call("scene_get_tree", json!({})).unwrap();
    assert_eq!(tree["roots"], json!([root]));
    let last = &tree["entities"][2];
    assert_eq!(last["parent"], child);
    assert_eq!(last["transform3d"]["position"], json!([2.0, 0.0, 0.0]));

    let cycle = json!({ "id": root, "parent": other });
    let error = call("scene_set_parent", cycle).unwrap_err();
    assert!(error.contains("so it cannot be its parent"), "{error}");

    call("scene_despawn_entity", json!({ "id": root })).unwrap();
    assert_eq!(call("scene_list_entities", json!({})).unwrap()["count"], 0);
}
