//! The display tools of an agent, on the headless display. No test needs a window.

use phi_core::App;
use phi_mcp::McpServer;
use phi_render::RenderPlugin;
use phi_rpc::ProjectFolder;
use serde_json::{json, Value};

struct Agent {
    app: App,
    server: McpServer,
}

impl Agent {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugin(RenderPlugin);
        // These tests save no capture.
        let server = McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
        Self { app, server }
    }

    fn send(&mut self, method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        self.server.handle_message(&mut self.app, message).unwrap()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        let response = self.send(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        );
        assert_eq!(response["result"]["isError"], false, "{response}");
        let text = response["result"]["content"][0]["text"].as_str().unwrap();
        serde_json::from_str(text).unwrap()
    }
}

#[test]
fn an_agent_changes_the_display_with_the_mcp_tools() {
    let mut agent = Agent::new();

    let result = agent.call("render_set_display", json!({ "window_mode": "borderless" }));
    assert_eq!(result["change"], "waiting");
    let next = result["next"].as_str().unwrap();
    assert!(next.contains("render.confirm_display"), "{next}");
    assert!(next.contains("keep"), "{next}");
    let result = agent.call("render_confirm_display", json!({}));
    assert_eq!(result["change"], "kept");

    let size = json!({ "width": 800, "height": 600 });
    agent.call("render_set_display", json!({ "size": size }));
    let result = agent.call("render_revert_display", json!({}));
    assert_eq!(result["change"], "reverted");

    let result = agent.call("render_set_display", json!({ "size": size, "keep": true }));
    assert_eq!(result["change"], "kept");
    let state = agent.call("render_display", json!({}));
    assert_eq!(state["current"]["window_size"], size);
    assert_eq!(state["monitors"][0]["id"], "headless-1");
}

#[test]
fn a_change_that_nobody_confirms_goes_back_in_the_headless_mcp_mode() {
    let mut agent = Agent::new();
    agent.call("render_set_display", json!({ "window_mode": "borderless" }));

    agent.call("playtest_step_frames", json!({ "count": 16 * 60 }));

    let state = agent.call("render_display", json!({}));
    assert_eq!(state["reason"], "timeout");
    assert_eq!(state["current"]["window_mode"], "windowed");
}

#[test]
fn the_tools_that_read_confirm_and_revert_take_no_arguments() {
    let mut agent = Agent::new();
    for tool in [
        "render_display",
        "render_confirm_display",
        "render_revert_display",
    ] {
        let response = agent.send(
            "tools/call",
            json!({ "name": tool, "arguments": { "keep": true } }),
        );
        assert_eq!(response["error"]["code"], -32602, "{response}");
    }
}
