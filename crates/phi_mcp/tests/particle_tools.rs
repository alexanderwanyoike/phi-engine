use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

fn call(server: &mut McpServer, app: &mut App, tool: &str, args: Value) -> Value {
    server
        .handle_message(
            app,
            json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {"name": tool, "arguments": args}
            }),
        )
        .unwrap()
}

#[test]
fn particle_tool_schemas_accept_only_the_documented_fields() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let response = mcp
        .handle_message(
            &mut app,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
        )
        .unwrap();
    let tools = response["result"]["tools"].as_array().unwrap();
    for (tool, method, args, required, fields) in [
        (
            "particles_set",
            "particles.set",
            json!({ "id": 0, "typo": 1 }),
            json!(["id"]),
            vec![
                "id",
                "effect",
                "playing",
                "tint",
                "seed",
                "despawn_when_done",
                "reset",
            ],
        ),
        (
            "particles_clear",
            "particles.clear",
            json!({ "id": 0, "typo": 1 }),
            json!(["id"]),
            vec!["id"],
        ),
        (
            "particles_set_emitter",
            "particles.set_emitter",
            json!({ "id": 0, "emitter": "sparks", "typo": 1 }),
            json!(["id", "emitter"]),
            vec!["id", "emitter", "set", "reset"],
        ),
        (
            "particles_burst",
            "particles.burst",
            json!({ "id": 0, "emitter": "sparks", "count": 1, "typo": 1 }),
            json!(["id", "emitter", "count"]),
            vec!["id", "emitter", "count"],
        ),
        (
            "particles_get_state",
            "particles.state",
            json!({ "id": 0, "typo": 1 }),
            json!(["id"]),
            vec!["id"],
        ),
        (
            "particles_list_effects",
            "particles.effects",
            json!({ "typo": 1 }),
            Value::Null,
            vec![],
        ),
    ] {
        let schema = &tools.iter().find(|t| t["name"] == tool).unwrap()["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["required"], required, "{tool}");
        let properties = schema["properties"].as_object().unwrap();
        assert_eq!(properties.len(), fields.len(), "{tool}");
        let error = rpc
            .dispatch_with_code(&mut app, method, args.clone())
            .unwrap_err();
        assert_eq!(error.code, -32602);
        assert!(error.message.contains("typo"), "{}", error.message);
        for field in fields {
            assert!(properties.contains_key(field));
            assert!(error.message.contains(field), "{}", error.message);
        }
        let invalid = call(&mut mcp, &mut app, tool, args);
        assert_eq!(invalid["error"]["code"], -32602);
    }
}

#[test]
fn particle_tools_refuse_bad_values_before_the_command() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for (method, args) in [
        (
            "particles.set",
            json!({ "id": 0, "effect": "assets/effects/a.png" }),
        ),
        ("particles.set", json!({ "id": 0, "tint": [1, 1, 1] })),
        ("particles.set", json!({ "id": 0, "seed": -1 })),
        (
            "particles.set_emitter",
            json!({ "id": 0, "emitter": "a", "set": 3 }),
        ),
        (
            "particles.burst",
            json!({ "id": 0, "emitter": "a", "count": 0 }),
        ),
    ] {
        let error = rpc.dispatch_with_code(&mut app, method, args).unwrap_err();
        assert_eq!(error.code, -32602, "{method}: {}", error.message);
    }
}
