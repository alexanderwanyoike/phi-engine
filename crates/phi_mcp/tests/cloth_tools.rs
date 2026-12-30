use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::ClothEnabled;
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
fn cloth_tool_schemas_accept_only_the_documented_fields() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let tools = tools(&mut mcp, &mut app);
    for (tool, method, required, fields) in [
        (
            "cloth_set",
            "cloth.set",
            json!(["id", "cloth"]),
            vec!["id", "cloth", "enabled", "set", "reset"],
        ),
        ("cloth_get_state", "cloth.state", json!(["id"]), vec!["id"]),
    ] {
        let schema = &tools.iter().find(|found| found["name"] == tool).unwrap()["inputSchema"];
        assert_eq!(schema["additionalProperties"], false, "{tool}");
        assert_eq!(schema["required"], required, "{tool}");
        let properties = schema["properties"].as_object().unwrap();
        assert_eq!(properties.len(), fields.len(), "{tool}");
        let mut args = json!({ "id": 0, "cloth": "tail_a", "typo": 1 });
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
fn a_cloth_tool_on_an_entity_with_no_cloth_gives_the_error_of_the_engine() {
    let mut app = App::new();
    app.world.insert_resource(ClothEnabled);
    let id = app.world.spawn().to_u64();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for (method, args) in [
        ("cloth.state", json!({ "id": id })),
        (
            "cloth.set",
            json!({ "id": id, "cloth": "tail_a", "reset": true }),
        ),
    ] {
        let error = rpc.dispatch_with_code(&mut app, method, args).unwrap_err();
        assert_eq!(error.code, -32000, "{method}");
        assert!(
            error.message.contains("is no model with cloth"),
            "{}",
            error.message
        );
    }
    app.world.remove_resource::<ClothEnabled>();
    let error = rpc
        .dispatch_with_code(&mut app, "cloth.state", json!({ "id": id }))
        .unwrap_err();
    assert!(
        error.message.contains("needs the cloth plugin"),
        "{}",
        error.message
    );
}
