use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

fn tools(mcp: &mut McpServer, app: &mut App) -> Vec<Value> {
    let response = mcp
        .handle_message(
            app,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
        )
        .unwrap();
    response["result"]["tools"].as_array().unwrap().clone()
}

#[test]
fn ragdoll_tool_schemas_accept_only_the_documented_fields() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let tools = tools(&mut mcp, &mut app);
    for (tool, method, required, fields) in [
        (
            "ragdoll_start",
            "ragdoll.start",
            json!(["id"]),
            vec!["id", "strength", "from"],
        ),
        (
            "ragdoll_stop",
            "ragdoll.stop",
            json!(["id"]),
            vec!["id", "blend"],
        ),
        (
            "ragdoll_get_state",
            "ragdoll.state",
            json!(["id"]),
            vec!["id"],
        ),
        (
            "ragdoll_set_rig",
            "ragdoll.set_rig",
            json!(["id", "rig"]),
            vec!["id", "rig"],
        ),
    ] {
        let schema = &tools.iter().find(|found| found["name"] == tool).unwrap()["inputSchema"];
        assert_eq!(schema["additionalProperties"], false, "{tool}");
        assert_eq!(schema["required"], required, "{tool}");
        let properties = schema["properties"].as_object().unwrap();
        assert_eq!(properties.len(), fields.len(), "{tool}");
        let mut args = json!({ "id": 0, "rig": {}, "typo": 1 });
        args.as_object_mut()
            .unwrap()
            .retain(|name, _| name == "typo" || fields.contains(&name.as_str()));
        let error = rpc.dispatch_with_code(&mut app, method, args).unwrap_err();
        assert_eq!(error.code, -32602, "{tool}");
        for field in fields {
            assert!(properties.contains_key(field), "{tool} {field}");
            assert!(error.message.contains(field), "{}", error.message);
        }
    }
}

#[test]
fn a_ragdoll_tool_on_an_entity_with_no_rig_gives_the_error_of_the_engine() {
    let mut app = App::new();
    let id = app.world.spawn().to_u64();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for (method, args) in [
        ("ragdoll.state", json!({ "id": id })),
        ("ragdoll.start", json!({ "id": id })),
        ("ragdoll.stop", json!({ "id": id, "blend": 0 })),
    ] {
        let error = rpc.dispatch_with_code(&mut app, method, args).unwrap_err();
        assert_eq!(error.code, -32000, "{method}");
    }
    let error = rpc
        .dispatch_with_code(&mut app, "ragdoll.state", json!({ "id": id }))
        .unwrap_err();
    assert!(
        error.message.contains("no model with a physics rig"),
        "{}",
        error.message
    );
}
