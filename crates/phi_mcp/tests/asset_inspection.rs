#![cfg(not(target_arch = "wasm32"))]

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
mod skin;

#[path = "../../phi_scene/tests/gltf_fixture/inspection.rs"]
mod warning_fixture;

use std::fs;
use std::path::{Path, PathBuf};

use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

const FILE: &str = "assets/models/actor.gltf";

fn project(name: &str, file: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(folder.join("assets/models")).unwrap();
    let (mut root, bin) = warning_fixture::model_with_inspect_warnings();
    root["buffers"][0]["uri"] = json!("actor.bin");
    fs::write(folder.join(file), serde_json::to_vec(&root).unwrap()).unwrap();
    fs::write(folder.join("assets/models/actor.bin"), bin).unwrap();
    folder
}

fn call(server: &mut McpServer, app: &mut App, arguments: Value) -> Value {
    server
        .handle_message(
            app,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": "assets_inspect_file", "arguments": arguments }
            }),
        )
        .unwrap()
}

#[test]
fn rpc_and_mcp_return_the_same_model_report() {
    let project = project("inspect_model", FILE);
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(&project));
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(&project));
    let args = json!({"path":FILE});
    let report = rpc
        .dispatch(&mut app, "assets.inspect", args.clone())
        .unwrap();
    let response = call(&mut mcp, &mut app, args);
    assert_ne!(response["result"]["isError"], true, "{response}");
    let mcp_report: Value =
        serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(report, mcp_report);
    assert_eq!(report["path"], FILE);
    assert_eq!(report["skins"].as_array().unwrap().len(), 2);
    assert_eq!(report["skins"][0]["joint_count"], 2);
    assert_eq!(report["meshes"][0]["changed_weights"], 1);
    assert_eq!(report["clips"][0]["name"], "Animation0");
    assert_eq!(report["clips"][0]["interpolation"], json!(["STEP"]));
    assert!(report["warnings"].as_array().unwrap().len() >= 7);

    let invalid = json!({"path":FILE, "format":"json"});
    let rpc_error = rpc
        .dispatch_with_code(&mut app, "assets.inspect", invalid.clone())
        .unwrap_err();
    assert_eq!(rpc_error.code, -32602);
    assert!(rpc_error.message.contains("path") && rpc_error.message.contains("format"));
    let mcp_error = call(&mut mcp, &mut app, invalid);
    assert_eq!(mcp_error["error"]["code"], -32602);
}

#[test]
fn the_inspect_tool_schema_names_the_local_model_file_argument() {
    let mut app = App::new();
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let response = mcp
        .handle_message(
            &mut app,
            json!({
                "jsonrpc":"2.0", "id":1, "method":"tools/list"
            }),
        )
        .unwrap();
    let tool = response["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "assets_inspect_file")
        .unwrap();
    assert_eq!(tool["inputSchema"]["required"], json!(["path"]));
    assert_eq!(
        tool["inputSchema"]["properties"]["path"]["pattern"],
        "^assets/.+\\.[gG][lL]([bB]|[tT][fF])$"
    );
    assert_eq!(tool["inputSchema"]["additionalProperties"], false);
}

#[test]
fn rpc_and_mcp_accept_the_same_model_extensions_as_the_loader() {
    let file = "assets/models/actor.GlTF";
    let project = project("inspect_mixed_case", file);
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(&project));
    let mut mcp = McpServer::new(64, 64, ProjectFolder::new(&project));
    let args = json!({"path":file});
    let report = rpc
        .dispatch(&mut app, "assets.inspect", args.clone())
        .unwrap();
    let response = call(&mut mcp, &mut app, args);
    let mcp_report: Value =
        serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(report, mcp_report);
    assert_eq!(report["path"], file);
    assert_eq!(report["clips"][0]["name"], "Animation0");
}
