//! Tests the MCP tools for the settings of the player. No test has a file.

use phi_core::App;
use phi_mcp::McpServer;
use phi_rpc::{ProjectFolder, INVALID_PARAMS};
use phi_storage::{SettingsActions, Storage};
use phi_ui::UiViewport;
use serde_json::{json, Value};

struct Agent {
    app: App,
    mcp: McpServer,
}

impl Agent {
    /// Small settings in place of the ones that `phi_engine` gives.
    fn new() -> Self {
        let mut app = App::new();
        app.insert_resource(SettingsActions {
            read: |world| json!(world.get_resource::<UiViewport>().map(|ui| ui.text_scale)),
            save: |world| {
                let storage = world.resource_or_default::<Storage>();
                storage.write_settings("text".to_owned(), |_| Ok(()))
            },
            reset: |world| *world.resource_or_default::<UiViewport>() = UiViewport::default(),
        });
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
}

#[test]
fn the_settings_tools_change_save_reset_and_read() {
    let mut agent = Agent::new();
    for (tool, arguments, text_scale, save) in [
        ("settings_set", json!({ "text_scale": 1.5 }), 1.5, "none"),
        ("settings_save", json!({}), 1.5, "saved"),
        ("settings_reset", json!({}), 1.0, "saved"),
        ("settings_state", json!({}), 1.0, "saved"),
    ] {
        let reply = agent.call(tool, arguments);
        assert_eq!(reply["result"]["isError"], false, "{reply}");
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        let answer: Value = serde_json::from_str(text).unwrap();
        assert_eq!(answer["settings"], text_scale, "{tool}");
        assert_eq!(answer["save_state"], json!({ "state": save }), "{tool}");
    }
}

#[test]
fn the_settings_tool_schemas_accept_only_the_documented_fields() {
    let mut agent = Agent::new();
    let list = agent.send("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    for (tool, required, properties) in [
        ("settings_state", Value::Null, vec![]),
        ("settings_set", Value::Null, vec!["text_scale", "vibration"]),
        ("settings_save", Value::Null, vec![]),
        ("settings_reset", Value::Null, vec![]),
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
fn a_wrong_text_scale_gives_the_field_and_the_limits() {
    let mut agent = Agent::new();
    let error = &agent.call("settings_set", json!({ "text_scale": 3 }))["error"];
    assert_eq!(error["code"], INVALID_PARAMS);
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("/text_scale must be between 1.0 and 2.0"),
        "{message}"
    );
}
