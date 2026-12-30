//! Tests the MCP tools for the gamepad vibration. The app has no gamepad and no motor device.

use phi_core::App;
use phi_input::Vibration;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use serde_json::{json, Value};

struct Agent {
    app: App,
    mcp: McpServer,
}

impl Agent {
    fn new() -> Self {
        let mut app = App::new();
        app.insert_resource(Vibration::default());
        Self {
            app,
            mcp: McpServer::new(64, 64, ProjectFolder::new(std::env::temp_dir())),
        }
    }

    fn send(&mut self, method: &str, params: Value) -> Value {
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        self.mcp.handle_message(&mut self.app, message).unwrap()
    }

    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.send(
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        )
    }

    /// The answer of a tool that must work.
    fn answer(&mut self, tool: &str, arguments: Value) -> Value {
        let reply = self.call(tool, arguments);
        assert_eq!(reply["result"]["isError"], false, "{reply}");
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        serde_json::from_str(text).unwrap()
    }
}

#[test]
fn the_vibration_tools_give_the_same_data_as_the_rpc() {
    let mut agent = Agent::new();
    let mut app = App::new();
    app.insert_resource(Vibration::default());
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    for (tool, method, arguments) in [
        (
            "input_vibrate",
            "input.vibrate",
            json!({ "low": 0.75, "high": 0.25, "seconds": 0.5 }),
        ),
        ("input_vibration", "input.vibration", json!({})),
        ("input_stop_vibration", "input.stop_vibration", json!({})),
    ] {
        let expected = rpc.dispatch(&mut app, method, arguments.clone()).unwrap();
        assert_eq!(agent.answer(tool, arguments), expected, "{tool}");
    }
}

#[test]
fn the_vibration_tool_schemas_accept_only_the_documented_fields() {
    let mut agent = Agent::new();
    let list = agent.send("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    for (tool, required, properties) in [
        ("input_vibration", Value::Null, vec![]),
        (
            "input_vibrate",
            json!(["seconds"]),
            vec!["strength", "low", "high", "seconds"],
        ),
        ("input_stop_vibration", Value::Null, vec![]),
    ] {
        let schema = tools.iter().find(|found| found["name"] == tool);
        let schema = &schema.unwrap_or_else(|| panic!("no tool {tool}"))["inputSchema"];
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["required"], required, "{tool}");
        let names: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
        assert_eq!(names, properties, "{tool}");
    }
}

#[test]
fn a_wrong_pulse_gives_the_field_and_the_limits() {
    let mut agent = Agent::new();
    let error = &agent.call("input_vibrate", json!({ "strength": 2, "seconds": 0.2 }))["error"];
    assert_eq!(error["code"], INVALID_PARAMS);
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("/strength must be between 0.0 and 1.0"),
        "{message}"
    );
}
