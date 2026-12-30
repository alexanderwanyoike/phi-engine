//! The environment tools of an agent.

use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::ProjectFolder;
use phi_scene::ScenePlugin;
use serde_json::{json, Value};

fn call(server: &mut McpServer, app: &mut App, tool: &str, arguments: Value) -> Value {
    let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments } });
    server.handle_message(app, message).unwrap()["result"].clone()
}

fn text(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

fn agent() -> (McpServer, App) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let server = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    (server, app)
}

#[test]
fn an_agent_turns_the_sky_and_reads_the_turn_in_the_state() {
    let (mut server, mut app) = agent();

    let result = call(
        &mut server,
        &mut app,
        "render_set_environment",
        json!({ "sky_turn": 1.5 }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let state = call(&mut server, &mut app, "engine_get_state", json!({}));
    let state: Value = serde_json::from_str(text(&state)).unwrap();

    assert_eq!(state["environment"]["sky_turn"], 1.5);
}

#[test]
fn an_agent_gets_an_error_for_a_turn_that_is_not_a_finite_number() {
    let (mut server, mut app) = agent();

    let result = call(
        &mut server,
        &mut app,
        "render_set_environment",
        json!({ "sky_turn": 1e39 }),
    );

    assert_eq!(result["isError"], true, "{result}");
    assert!(
        text(&result).contains("sky_turn must be a finite number of radians"),
        "{result}"
    );
}
