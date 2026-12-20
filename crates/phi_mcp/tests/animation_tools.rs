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
fn animation_tool_schemas_accept_only_the_documented_fields() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let response = mcp
        .handle_message(
            &mut app,
            json!({
                "jsonrpc":"2.0", "id":1, "method":"tools/list"
            }),
        )
        .unwrap();
    let tools = response["result"]["tools"].as_array().unwrap();
    for (tool, method, args, required, fields) in [
        (
            "animation_play_clip",
            "animation.play",
            json!({"id":0,"clip":"Bend","typo":1}),
            json!(["id", "clip"]),
            vec![
                "id",
                "clip",
                "from",
                "time",
                "speed",
                "crossfade",
                "loop",
                "layer",
            ],
        ),
        (
            "animation_set_layer",
            "animation.set_layer",
            json!({"id":0,"layer":"upperBody","typo":1}),
            json!(["id", "layer"]),
            vec!["id", "layer", "bones", "weight"],
        ),
        (
            "animation_stop_layer",
            "animation.stop",
            json!({"id":0,"layer":"upperBody","typo":1}),
            json!(["id", "layer"]),
            vec!["id", "layer", "crossfade"],
        ),
        (
            "animation_get_markers",
            "animation.markers",
            json!({"id":0,"typo":1}),
            json!(["id"]),
            vec!["id"],
        ),
        (
            "animation_set_markers",
            "animation.set_markers",
            json!({"id":0,"clip":"Bend","markers":{},"typo":1}),
            json!(["id", "clip", "markers"]),
            vec!["id", "clip", "from", "markers"],
        ),
        (
            "prefab_export_json",
            "prefab.export",
            json!({"path":"prefabs/harrow.pfb","id":0,"typo":1}),
            json!(["path", "id"]),
            vec!["path", "id"],
        ),
        (
            "animation_get_state",
            "animation.state",
            json!({"id":0,"typo":1}),
            json!(["id"]),
            vec!["id"],
        ),
        (
            "scene_get_tree",
            "scene.tree",
            json!({"typo":1}),
            json!([]),
            vec![],
        ),
    ] {
        let schema = &tools.iter().find(|t| t["name"] == tool).unwrap()["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["required"], required);
        let properties = schema["properties"].as_object().unwrap();
        assert_eq!(properties.len(), fields.len());
        let error = rpc
            .dispatch_with_code(&mut app, method, args.clone())
            .unwrap_err();
        assert_eq!(error.code, -32602);
        assert!(error.message.contains("typo"));
        for field in fields {
            assert!(properties.contains_key(field));
            assert!(error.message.contains(field), "{}", error.message);
        }
        let invalid = call(&mut mcp, &mut app, tool, args);
        assert_eq!(invalid["error"]["code"], -32602);
    }
}

#[test]
fn animation_requires_an_animator_and_rejects_invalid_values() {
    let mut app = App::new();
    let id = app.world.spawn().to_u64();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for args in [
        json!({"id":id,"clip":""}),
        json!({"id":id,"clip":"Bend","speed":-1}),
        json!({"id":id,"clip":"Bend","time":-1}),
        json!({"id":id,"clip":"Bend","crossfade":-1}),
        json!({"id":id,"clip":"Bend","from":"assets/models/file.png"}),
        json!({"id":id,"clip":"Bend","from":"assets/models/absent.glb","speed":1e100}),
        json!({"id":id,"clip":"Bend","from":"assets/models/absent.glb","crossfade":1e100}),
        json!({"id":id,"clip":"Bend","from":"assets/models/absent.glb","time":1e100}),
    ] {
        assert_eq!(
            rpc.dispatch_with_code(&mut app, "animation.play", args)
                .unwrap_err()
                .code,
            -32602
        );
    }
    let error = rpc
        .dispatch(&mut app, "animation.play", json!({"id":id,"clip":"Bend"}))
        .unwrap_err();
    assert!(error.contains("has no Animator"), "{error}");
    assert!(rpc
        .dispatch(&mut app, "animation.state", json!({"id":id}))
        .unwrap_err()
        .contains("has no Animator"));
}

#[test]
fn layer_methods_require_an_animator_and_reject_invalid_values() {
    let mut app = App::new();
    let id = app.world.spawn().to_u64();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for (method, args) in [
        (
            "animation.stop",
            json!({"id":id,"layer":"upperBody","crossfade":-1}),
        ),
        (
            "animation.stop",
            json!({"id":id,"layer":"upperBody","crossfade":1e100}),
        ),
        (
            "animation.set_layer",
            json!({"id":id,"layer":"upperBody","weight":"high"}),
        ),
        (
            "animation.set_layer",
            json!({"id":id,"layer":"upperBody","bones":"Spine01"}),
        ),
    ] {
        let error = rpc.dispatch_with_code(&mut app, method, args).unwrap_err();
        assert_eq!(error.code, -32602, "{method}: {}", error.message);
    }
    for (method, args) in [
        ("animation.stop", json!({"id":id,"layer":"upperBody"})),
        (
            "animation.set_layer",
            json!({"id":id,"layer":"upperBody","bones":["Spine01"]}),
        ),
    ] {
        let error = rpc.dispatch_with_code(&mut app, method, args).unwrap_err();
        assert_eq!(error.code, -32000, "{method}: {}", error.message);
        assert!(
            error.message.contains("has no Animator"),
            "{}",
            error.message
        );
    }
}

#[test]
fn marker_tools_require_an_animator_and_reject_invalid_values() {
    let mut app = App::new();
    let id = app.world.spawn().to_u64();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for args in [
        json!({"id":id,"clip":"","markers":{}}),
        json!({"id":id,"clip":"Bend","markers":{"hit":"late"}}),
        json!({"id":id,"clip":"Bend","markers":{"hit":[0.1,"late"]}}),
        json!({"id":id,"clip":"Bend","markers":[0.1]}),
        json!({"id":id,"clip":"Bend","markers":{},"from":"assets/models/file.png"}),
    ] {
        let response = call(&mut mcp, &mut app, "animation_set_markers", args.clone());
        assert_eq!(response["error"]["code"], -32602, "{args}: {response}");
    }
    for (tool, args) in [
        ("animation_get_markers", json!({"id":id})),
        (
            "animation_set_markers",
            json!({"id":id,"clip":"Bend","markers":{}}),
        ),
    ] {
        let response = call(&mut mcp, &mut app, tool, args);
        let text = response.to_string();
        assert!(text.contains("has no Animator"), "{tool}: {text}");
    }
}
