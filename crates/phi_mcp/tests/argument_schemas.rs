use phi_core::App;
use phi_mcp::{map_tool_to_rpc_method, McpServer};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

fn call(mcp: &mut McpServer, app: &mut App, name: &str, arguments: Value) -> Value {
    mcp.handle_message(
        app,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": name, "arguments": arguments}}),
    )
    .unwrap()
}

#[test]
fn each_native_rpc_method_refuses_the_same_unlisted_name_as_the_mcp_tool() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let list = mcp
        .handle_message(
            &mut app,
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        )
        .unwrap();
    for tool in list["result"]["tools"].as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        let method = map_tool_to_rpc_method(name).unwrap();
        let error = rpc
            .dispatch(&mut app, method, json!({"unlisted_argument": true}))
            .unwrap_err();
        assert!(error.contains("unlisted_argument"), "{name}: {error}");
        let fields = tool["inputSchema"]["properties"].as_object().unwrap();
        for field in fields.keys() {
            assert!(error.contains(field), "{name}: {error}");
        }
    }
    assert_eq!(app.world.entity_count(), 0);
}

#[test]
fn closed_nested_objects_and_open_input_maps_follow_the_same_schema() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let light = call(
        &mut mcp,
        &mut app,
        "scene_spawn_spot_light",
        json!({"light": {"unknown": 1}}),
    );
    assert_eq!(light["error"]["code"], -32602, "{light}");
    let message = light["error"]["message"].as_str().unwrap();
    for name in ["light", "unknown", "range"] {
        assert!(message.contains(name), "{message}");
    }
    let input = call(
        &mut mcp,
        &mut app,
        "playtest_inject_input",
        json!({"actions": {"custom_action": true}, "axes": {"custom_axis": 0.5}}),
    );
    assert_eq!(input["result"]["isError"], false, "{input}");
    assert_eq!(app.world.entity_count(), 0);
}

#[test]
fn step_counts_must_be_integers_but_accept_exact_json_integer_values() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for count in [json!("2"), json!(2.5)] {
        let result = call(
            &mut mcp,
            &mut app,
            "playtest_step_frames",
            json!({"count": count}),
        );
        assert_eq!(result["error"]["code"], -32602, "{result}");
        assert!(result["error"]["message"]
            .as_str()
            .unwrap()
            .contains("count"));
    }
    let result = call(
        &mut mcp,
        &mut app,
        "playtest_step_frames",
        json!({"count": 2.0}),
    );
    let payload: Value =
        serde_json::from_str(result["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(payload["stepped"], 2);
    assert_eq!(payload["frame"], 2);
}

#[test]
fn a_wrong_colour_length_is_an_invalid_parameter() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let response = call(
        &mut mcp,
        &mut app,
        "scene_update_entity",
        json!({"id": 1, "color": [1, 0, 1]}),
    );
    assert_eq!(response["error"]["code"], -32602, "{response}");
    let message = response["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("color") && message.contains("4"),
        "{message}"
    );
}

#[test]
fn an_rpc_method_without_a_schema_cannot_pass_validation() {
    let error = phi_rpc::validate_rpc_params("unregistered.method", &json!({})).unwrap_err();
    assert!(
        error.message.contains("unregistered.method"),
        "{}",
        error.message
    );
}

#[test]
fn the_update_tool_takes_a_material_patch_and_refuses_a_bad_one() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let list = mcp
        .handle_message(
            &mut app,
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        )
        .unwrap();
    let tool = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "scene_update_entity")
        .unwrap();
    let material = &tool["inputSchema"]["properties"]["material"]["properties"];
    for field in [
        "unlit",
        "normal_scale",
        "occlusion_strength",
        "texture_mapping",
        "base_color_texture",
        "emissive_texture",
        "metallic_roughness_texture",
        "occlusion_texture",
        "normal_texture",
    ] {
        assert!(material.get(field).is_some(), "{field}: {material}");
    }

    for patch in [
        json!({"texture_mapping": "sphere"}),
        json!({"normal_texture": 3}),
        json!({"base_color_texture": {"render_texture": "view", "size": 2}}),
        json!({"tint": [1, 0, 0, 1]}),
    ] {
        let response = call(
            &mut mcp,
            &mut app,
            "scene_update_entity",
            json!({"id": 1, "material": patch}),
        );
        assert_eq!(response["error"]["code"], -32602, "{patch}: {response}");
    }
}
