//! Tests the MCP schemas of the audio tools.

use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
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
fn audio_tool_schemas_accept_only_the_documented_fields() {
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
            "audio_state",
            "audio.state",
            json!({ "typo": 1 }),
            Value::Null,
            vec![],
        ),
        (
            "audio_play",
            "audio.play",
            json!({ "path": "assets/sounds/a.wav", "typo": 1 }),
            json!(["path"]),
            vec!["path", "bus", "volume", "loop", "fade_in_seconds"],
        ),
        (
            "audio_stop",
            "audio.stop",
            json!({ "id": 1, "typo": 1 }),
            json!(["id"]),
            vec!["id", "fade_seconds"],
        ),
        (
            "audio_set_sound_volume",
            "audio.set_sound_volume",
            json!({ "id": 1, "volume": 1, "typo": 1 }),
            json!(["id", "volume"]),
            vec!["id", "volume", "seconds"],
        ),
        (
            "audio_set_volume",
            "audio.set_volume",
            json!({ "volume": 1, "typo": 1 }),
            json!(["volume"]),
            vec!["volume"],
        ),
        (
            "audio_set_bus",
            "audio.set_bus",
            json!({ "bus": "music", "typo": 1 }),
            json!(["bus"]),
            vec!["bus", "volume", "muted", "seconds"],
        ),
        (
            "audio_stop_bus",
            "audio.stop_bus",
            json!({ "bus": "music", "typo": 1 }),
            json!(["bus"]),
            vec!["bus", "fade_seconds"],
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
        assert_eq!(error.code, INVALID_PARAMS);
        assert!(error.message.contains("typo"), "{}", error.message);
        for field in fields {
            assert!(properties.contains_key(field));
            assert!(error.message.contains(field), "{}", error.message);
        }
        let invalid = call(&mut mcp, &mut app, tool, args);
        assert_eq!(invalid["error"]["code"], INVALID_PARAMS);
    }
}

#[test]
fn audio_tools_refuse_bad_types_before_the_command() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for (method, args) in [
        ("audio.play", json!({ "path": "assets/images/a.png" })),
        (
            "audio.play",
            json!({ "path": "assets/sounds/a.wav", "loop": 1 }),
        ),
        ("audio.stop", json!({ "id": -1 })),
        (
            "audio.set_sound_volume",
            json!({ "id": 1, "volume": "loud" }),
        ),
        ("audio.set_bus", json!({ "bus": "music", "muted": "yes" })),
        ("audio.set_volume", json!({})),
    ] {
        let error = rpc.dispatch_with_code(&mut app, method, args).unwrap_err();
        assert_eq!(error.code, INVALID_PARAMS, "{method}: {}", error.message);
    }
}

#[test]
fn an_mp3_path_gives_the_sound_path_text_through_mcp() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let path = "assets/sounds/theme.mp3";
    let reply = call(&mut mcp, &mut app, "audio_play", json!({ "path": path }));
    assert_eq!(reply["error"]["code"], INVALID_PARAMS);
    assert_eq!(
        reply["error"]["message"],
        format!(
            "{path}: Phi supports .glb, .gltf, .png, .jpg, .jpeg, .wav, .ogg, .wesl, .mat and \
             .vfx files"
        )
    );
}
